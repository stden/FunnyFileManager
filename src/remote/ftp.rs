//! Purpose: Binary passive FTP transfers and Linux SITE CHMOD, without credential logs.

use super::{connection, Credentials, RemoteError, RemoteFs, RemoteMetadata, UnixMode, WriteMode};
use crate::values::{entry::DirEntry, remote_path::RemotePath, session::Session};
use std::{
    io::{BufReader, BufWriter, Read, Write},
    net::{IpAddr, SocketAddr, TcpStream},
};
use suppaftp::{FtpError, FtpStream, ImplFtpStream, TlsStream, TransferStream};

const FTP_IO_BUFFER_BYTES: usize = 256 * 1024;

mod errors;
mod listing;
mod stat;
#[cfg(test)]
mod tests;
mod tls;

use errors::{argument, failed, unsupported};
pub(super) use tls::connect as connect_tls;

struct FtpFs<T: TlsStream> {
    client: ImplFtpStream<T>,
}

pub(super) fn connect(
    session: &Session,
    credentials: &Credentials,
    user: &str,
) -> Result<Box<dyn RemoteFs>, RemoteError> {
    let socket = connection::socket(session)?;
    let peer = socket.peer_addr()?.ip();
    let client = FtpStream::connect_with_stream(socket).map_err(failed)?;
    finish_login(client, peer, user, credentials.password.as_str())
}

pub(super) fn finish_login<T: TlsStream + Send + 'static>(
    client: ImplFtpStream<T>,
    peer: IpAddr,
    user: &str,
    password: &str,
) -> Result<Box<dyn RemoteFs>, RemoteError> {
    let mut client = client.passive_stream_builder(move |addr| passive_socket(peer, addr.port()));
    let pass = if user == "anonymous" && password.is_empty() {
        "anonymous@"
    } else {
        password
    };
    client
        .login(user, pass)
        .map_err(|_login_error| RemoteError::Failed("FTP authentication failed"))?;
    client
        .transfer_type(suppaftp::types::FileType::Binary)
        .map_err(failed)?;
    Ok(Box::new(FtpFs { client }))
}

fn passive_socket(peer: IpAddr, port: u16) -> suppaftp::FtpResult<TcpStream> {
    let addr = SocketAddr::new(peer, port);
    let socket = TcpStream::connect_timeout(&addr, connection::TIMEOUT)
        .map_err(FtpError::ConnectionError)?;
    socket
        .set_read_timeout(Some(connection::TIMEOUT))
        .map_err(FtpError::ConnectionError)?;
    socket
        .set_write_timeout(Some(connection::TIMEOUT))
        .map_err(FtpError::ConnectionError)?;
    Ok(socket)
}

impl<T: TlsStream + Send> RemoteFs for FtpFs<T> {
    fn list(&mut self, dir: &RemotePath) -> Result<Vec<DirEntry>, RemoteError> {
        let dir = argument(dir)?;
        match self.client.mlsd(Some(dir)) {
            Ok(lines) => listing::parse(&lines, true),
            Err(error) if unsupported(&error) => {
                let lines = self.client.list(Some(dir)).map_err(failed)?;
                listing::parse(&lines, false)
            }
            Err(error) => Err(failed(error)),
        }
    }

    fn stat(&mut self, path: &RemotePath) -> Result<RemoteMetadata, RemoteError> {
        self.stat_one(path)
    }

    fn download(&mut self, path: &RemotePath, output: &mut dyn Write) -> Result<u64, RemoteError> {
        let mut stream = self
            .client
            .retr_as_stream(argument(path)?)
            .map_err(failed)?;
        let copied = std::io::copy(
            &mut BufReader::with_capacity(FTP_IO_BUFFER_BYTES, &mut stream),
            output,
        );
        finish_transfer(stream, copied)
    }

    fn upload(
        &mut self,
        path: &RemotePath,
        input: &mut dyn Read,
        mode: WriteMode,
    ) -> Result<u64, RemoteError> {
        let remote_path = argument(path)?;
        if mode == WriteMode::CreateNew {
            self.require_missing(path)?;
        }
        let mut stream = self.client.put_with_stream(remote_path).map_err(failed)?;
        let copied = copy_buffered_write(input, &mut stream);
        let uploaded = finish_transfer(stream, copied);
        if uploaded.is_err() && mode == WriteMode::CreateNew {
            // The name was free, so the partial file is this call's to remove.
            drop(self.client.rm(remote_path));
        }
        uploaded
    }

    fn mkdir(&mut self, path: &RemotePath) -> Result<(), RemoteError> {
        self.client.mkdir(argument(path)?).map_err(failed)
    }

    fn remove_file(&mut self, path: &RemotePath) -> Result<(), RemoteError> {
        self.client.rm(argument(path)?).map_err(failed)
    }

    fn rmdir(&mut self, path: &RemotePath) -> Result<(), RemoteError> {
        self.client.rmdir(argument(path)?).map_err(failed)
    }

    fn rename(&mut self, from: &RemotePath, to: &RemotePath) -> Result<(), RemoteError> {
        let from_arg = argument(from)?;
        let to_arg = argument(to)?;
        self.require_missing(to)?;
        self.client.rename(from_arg, to_arg).map_err(failed)
    }

    fn chmod(&mut self, path: &RemotePath, mode: UnixMode) -> Result<(), RemoteError> {
        match self
            .client
            .site(format!("CHMOD {mode} {}", argument(path)?))
        {
            Ok(_) => Ok(()),
            Err(error) if unsupported(&error) => Err(RemoteError::Unsupported("SITE CHMOD")),
            Err(error) => Err(failed(error)),
        }
    }

    fn replace_file(
        &mut self,
        temporary: &RemotePath,
        target: &RemotePath,
    ) -> Result<(), RemoteError> {
        self.client
            .rename(argument(temporary)?, argument(target)?)
            .map_err(failed)
    }
}

impl<T: TlsStream + Send> FtpFs<T> {
    fn require_missing(&mut self, path: &RemotePath) -> Result<(), RemoteError> {
        match self.stat(path) {
            Err(RemoteError::NotFound(_)) => Ok(()),
            Ok(_) => Err(RemoteError::AlreadyExists(path.clone())),
            Err(error) => Err(error),
        }
    }
}

fn copy_buffered_write(input: &mut dyn Read, output: &mut impl Write) -> std::io::Result<u64> {
    let mut buffered = BufWriter::with_capacity(FTP_IO_BUFFER_BYTES, output);
    let bytes = std::io::copy(input, &mut buffered)?;
    buffered.flush()?;
    Ok(bytes)
}

/// Close the passive data socket and read the server's completion reply before
fn finish_transfer<T: TlsStream>(
    stream: TransferStream<T>,
    copied: std::io::Result<u64>,
) -> Result<u64, RemoteError> {
    let finished = stream.finish().map_err(failed);
    let bytes = copied?;
    finished?;
    Ok(bytes)
}
