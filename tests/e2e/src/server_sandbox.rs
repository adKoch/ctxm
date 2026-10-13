//! The sandbox of the `server*.rs` tests: `ctxm serve --port 0` started on an `ApplySandbox`'s
//! home and library, and plain HTTP/1.1 requests over a socket, so a test controls every header
//! (a foreign `Host`, a missing token) as a hostile page would. The process is stopped when the
//! value is dropped.

mod http;

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};

use crate::apply_sandbox::ApplySandbox;
use crate::cli_sandbox::binary;

pub use http::{encoded, Reply, Request};

pub struct Served {
    child: Child,
    pub port: u16,
    pub token: String,
}

impl Served {
    /// Starts the server with the sandbox's home (registry) and library (`CTXM_LIBRARY`).
    pub fn start(sandbox: &ApplySandbox) -> Self {
        Self::start_with(sandbox.home(), sandbox.library.path())
    }

    pub fn start_with(home: &Path, library: &Path) -> Self {
        let mut child = spawn(home, library, &["serve", "--port", "0"]);
        let address = first_lines(&mut child, 1).remove(0);
        let (port, token) = parse_address(&address);
        Self { child, port, token }
    }

    /// `ctxm --porcelain serve --port 0`, and the two records it prints before it answers: the
    /// `library` record, then the `serving` record.
    pub fn start_porcelain(sandbox: &ApplySandbox) -> (Self, Vec<String>) {
        let arguments = ["--porcelain", "serve", "--port", "0"];
        let mut child = spawn(sandbox.home(), sandbox.library.path(), &arguments);
        let records = first_lines(&mut child, 2);
        let address = records[1].split('\t').nth(1).unwrap_or_default();
        let (port, token) = parse_address(address);
        (Self { child, port, token }, records)
    }

    /// The printed address: `http://127.0.0.1:<port>/#token=<hex>`.
    pub fn address(&self) -> String {
        format!("http://127.0.0.1:{}/#token={}", self.port, self.token)
    }

    /// A request as the UI sends it: the server's own `Host` and the token.
    pub fn request(&self, method: &str, target: &str) -> Request {
        Request::new(method, target)
            .header("Host", &format!("127.0.0.1:{}", self.port))
            .header("Authorization", &format!("Bearer {}", self.token))
    }

    /// `GET /api/v1<operation>` as the UI sends it.
    pub fn get(&self, operation: &str) -> Reply {
        self.send(self.request("GET", &format!("/api/v1{operation}")))
    }

    /// `POST /api/v1<operation>` with a JSON body, as the UI sends it.
    pub fn post(&self, operation: &str, json: &str) -> Reply {
        let request = self.request("POST", &format!("/api/v1{operation}"));
        self.send(request.json(json))
    }

    pub fn send(&self, request: Request) -> Reply {
        request.send(self.port)
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn spawn(home: &Path, library: &Path, arguments: &[&str]) -> Child {
    Command::new(binary())
        .args(arguments)
        .env_clear()
        .env("HOME", home)
        .env("CTXM_LIBRARY", library)
        .current_dir(home)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("ctxm serve starts")
}

/// The first `count` lines on stdout, without their line breaks.
fn first_lines(child: &mut Child, count: usize) -> Vec<String> {
    let stdout = child.stdout.take().expect("piped stdout");
    let mut reader = BufReader::new(stdout);
    let mut read_one = || {
        let mut line = String::new();
        reader.read_line(&mut line).expect("a line before serving");
        line.trim_end().to_string()
    };
    (0..count).map(|_| read_one()).collect()
}

fn parse_address(address: &str) -> (u16, String) {
    let rest = address
        .strip_prefix("http://127.0.0.1:")
        .unwrap_or_else(|| panic!("an address on 127.0.0.1, got {address:?}"));
    let (port, token) = rest
        .split_once("/#token=")
        .expect("a token in the fragment");
    (port.parse().expect("a port"), token.to_string())
}
