//! A throwaway OpenSSH container that listens on the loopback only.

use std::io::Write;
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use tempfile::TempDir;

use crate::values::session::{HostName, Port, Protocol, Session, UserName};

const IMAGE: &str = "ffm-test-sftp:3";
const USER: &str = "ffm";
/// Guards nothing: the server lives for one test, on 127.0.0.1.
pub(super) const PASSWORD: &str = "fixture";

const RECIPE: &str = r#"FROM alpine:3.22
RUN apk add --no-cache openssh-server openssh-sftp-server \
 && ssh-keygen -A \
 && adduser -D -h /var/lib/sftp ffm && echo "ffm:fixture" | chpasswd \
 && mkdir -p /data /var/lib/sftp/.ssh && chown ffm /data /var/lib/sftp/.ssh
CMD ["/usr/sbin/sshd", "-D", "-e", "-o", "PasswordAuthentication=yes", "-o", "UseDNS=no"]
"#;

pub(super) struct Container {
    id: String,
    port: u16,
    keys: TempDir,
}

fn docker(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new("docker")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("docker is required when FFM_TEST_SFTP_DOCKER=1");
    let mut stdin = child.stdin.take().expect("docker input");
    stdin.write_all(input).expect("docker input");
    drop(stdin);
    let output = child.wait_with_output().expect("docker");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "docker {args:?}: {error}");
    output
}

fn text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

impl Container {
    pub(super) fn start() -> Self {
        docker(&["build", "-q", "-t", IMAGE, "-"], RECIPE.as_bytes());
        let run = ["run", "-d", "--rm", "-p", "127.0.0.1::22", IMAGE];
        let id = text(&docker(&run, b""));
        let mut server = Self {
            id,
            port: 0,
            keys: tempfile::tempdir().expect("key folder"),
        };
        let address = text(&docker(&["port", &server.id, "22/tcp"], b""));
        let (_, port) = address.rsplit_once(':').expect("a published port");
        server.port = port.parse().expect("port number");
        server.authorize_client();
        server.wait_until_ready();
        server
    }

    fn authorize_client(&self) {
        let key = self.client_key();
        let made = Command::new("ssh-keygen")
            .args(["-q", "-t", "ecdsa", "-m", "PEM", "-N", "", "-f"])
            .arg(&key)
            .status()
            .expect("ssh-keygen");
        assert!(made.success(), "ssh-keygen failed");
        let public = std::fs::read(key.with_extension("pub")).expect("public key");
        let store = "cat > /var/lib/sftp/.ssh/authorized_keys";
        docker(
            &["exec", "-i", "-u", USER, &self.id, "sh", "-c", store],
            &public,
        );
    }

    /// Docker reports no event for a program that began to listen, so the
    /// greeting of the server is asked for until it comes.
    fn wait_until_ready(&self) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !self.greets() {
            assert!(Instant::now() < deadline, "sshd did not start");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn greets(&self) -> bool {
        let Ok(mut stream) = TcpStream::connect(("127.0.0.1", self.port)) else {
            return false;
        };
        let mut greeting = [0; 4];
        let patience = Some(Duration::from_secs(1));
        stream.set_read_timeout(patience).is_ok()
            && std::io::Read::read_exact(&mut stream, &mut greeting).is_ok()
            && &greeting == b"SSH-"
    }

    pub(super) fn client_key(&self) -> PathBuf {
        self.keys.path().join("client")
    }

    pub(super) fn session(&self) -> Session {
        Session::new(
            Protocol::Sftp,
            HostName::new("127.0.0.1").expect("loopback"),
            Port::new(self.port).expect("port"),
            Some(UserName::new(USER).expect("user")),
        )
    }

    /// Run `work` with an agent that holds only the client key.
    pub(super) fn with_agent(&self, work: impl FnOnce()) {
        let _lock = crate::test_support::env_lock();
        let socket = self.keys.path().join("agent");
        let mut agent = Command::new("ssh-agent")
            .args(["-D", "-a"])
            .arg(&socket)
            .stdout(Stdio::null())
            .spawn()
            .expect("ssh-agent");
        let deadline = Instant::now() + Duration::from_secs(5);
        while !socket.exists() {
            assert!(Instant::now() < deadline, "ssh-agent did not start");
            std::thread::sleep(Duration::from_millis(10));
        }
        let added = Command::new("ssh-add")
            .arg("-q")
            .arg(self.client_key())
            .env("SSH_AUTH_SOCK", &socket)
            .status()
            .expect("ssh-add");
        assert!(added.success(), "ssh-add failed");
        let previous = std::env::var_os("SSH_AUTH_SOCK");
        std::env::set_var("SSH_AUTH_SOCK", &socket);
        work();
        match previous {
            Some(value) => std::env::set_var("SSH_AUTH_SOCK", value),
            None => std::env::remove_var("SSH_AUTH_SOCK"),
        }
        drop(agent.kill());
        drop(agent.wait());
    }

    pub(super) fn freeze(&self) {
        docker(&["pause", &self.id], b"");
    }

    pub(super) fn thaw(&self) {
        docker(&["unpause", &self.id], b"");
    }
}

impl Drop for Container {
    fn drop(&mut self) {
        // A failed test may leave it frozen, and `rm -f` ends that too.
        let remove = Command::new("docker").args(["rm", "-f", &self.id]).output();
        drop(remove);
    }
}
