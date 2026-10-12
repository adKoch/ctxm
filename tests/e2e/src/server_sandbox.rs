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
        let mut child = Command::new(binary())
            .args(["serve", "--port", "0"])
            .env_clear()
            .env("HOME", home)
            .env("CTXM_LIBRARY", library)
            .current_dir(home)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("ctxm serve starts");
        let address = first_line(&mut child);
        let (port, token) = parse_address(&address);
        Self { child, port, token }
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

fn first_line(child: &mut Child) -> String {
    let stdout = child.stdout.take().expect("piped stdout");
    let mut line = String::new();
    BufReader::new(stdout)
        .read_line(&mut line)
        .expect("the address line");
    line.trim_end().to_string()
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
