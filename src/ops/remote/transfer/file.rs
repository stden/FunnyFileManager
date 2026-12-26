//! Purpose: Stream local/remote file transfers directly, staging on disk only for host-to-host copies.

use crate::models::remote_work::FileLocation;
use crate::remote::{RemoteError, WriteMode};
use std::{
    fs,
    io::{BufReader, BufWriter, Seek, SeekFrom, Write},
    path::Path,
};

const STREAM_BUFFER_BYTES: usize = 256 * 1024;

pub(super) fn copy_file(
    source: &FileLocation,
    destination: &FileLocation,
    expected_size: Option<u64>,
) -> Result<(), RemoteError> {
    match (source, destination) {
        (FileLocation::Local(src), FileLocation::Remote { link, path }) => {
            let mut reader = open_buffered_local(src)?;
            let written = link
                .lock()
                .upload(path, &mut reader, WriteMode::CreateNew)?;
            check_size(expected_size, written)
        }
        (FileLocation::Remote { link, path }, FileLocation::Local(dst)) => {
            download_to_local(link, path, dst, expected_size)
        }
        (FileLocation::Local(src), FileLocation::Local(dst)) => {
            copy_local_to_local(src, dst, expected_size)
        }
        (
            FileLocation::Remote {
                link: src_link,
                path: src_path,
            },
            FileLocation::Remote {
                link: dst_link,
                path: dst_path,
            },
        ) => copy_remote_to_remote(src_link, src_path, dst_link, dst_path, expected_size),
    }
}

fn download_to_local(
    link: &crate::remote::RemoteLink,
    path: &crate::models::RemotePath,
    dst: &Path,
    expected_size: Option<u64>,
) -> Result<(), RemoteError> {
    write_created_local(dst, |output| {
        let mut writer = BufWriter::with_capacity(STREAM_BUFFER_BYTES, output);
        let received = link.lock().download(path, &mut writer)?;
        writer.flush()?;
        check_size(expected_size, received)
    })
}

fn copy_local_to_local(
    src: &Path,
    dst: &Path,
    expected_size: Option<u64>,
) -> Result<(), RemoteError> {
    let mut reader = open_buffered_local(src)?;
    write_created_local(dst, |output| {
        let written = std::io::copy(&mut reader, output)?;
        check_size(expected_size, written)
    })
}

fn open_buffered_local(path: &Path) -> std::io::Result<BufReader<fs::File>> {
    let (file, meta) = crate::utils::open_regular_file_with_metadata(path)?;
    let cap = usize::try_from(meta.len())
        .unwrap_or(STREAM_BUFFER_BYTES)
        .clamp(8 * 1024, STREAM_BUFFER_BYTES);
    Ok(BufReader::with_capacity(cap, file))
}

fn copy_remote_to_remote(
    src_link: &crate::remote::RemoteLink,
    src_path: &crate::models::RemotePath,
    dst_link: &crate::remote::RemoteLink,
    dst_path: &crate::models::RemotePath,
    expected_size: Option<u64>,
) -> Result<(), RemoteError> {
    let mut staged = tempfile::tempfile()?;
    let received = src_link.lock().download(src_path, &mut staged)?;
    check_size(expected_size, received)?;
    staged.seek(SeekFrom::Start(0))?;
    let written = dst_link
        .lock()
        .upload(dst_path, &mut staged, WriteMode::CreateNew)?;
    check_size(expected_size, written)
}

fn check_size(expected: Option<u64>, transferred: u64) -> Result<(), RemoteError> {
    if expected.is_some_and(|size| size != transferred) {
        return Err(RemoteError::Failed(
            "copied byte count differs from the source; source kept",
        ));
    }
    Ok(())
}

pub(in crate::ops::remote) fn write_created_local(
    path: &Path,
    write_into: impl FnOnce(&mut fs::File) -> Result<(), RemoteError>,
) -> Result<(), RemoteError> {
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    if let Err(error) = write_into(&mut output) {
        drop(output);
        drop(fs::remove_file(path)); // Only the file exclusively created above is cleaned up.
        return Err(error);
    }
    Ok(())
}
