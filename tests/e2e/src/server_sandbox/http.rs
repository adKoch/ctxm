//! A plain HTTP/1.1 client over `TcpStream`: it sends exactly the headers a test gives, which a
//! client library would add to or tidy.

use std::io::{Read, Write};
use std::net::TcpStream;

pub struct Request {
    method: String,
    target: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    pub fn new(method: &str, target: &str) -> Self {
        Self {
            method: method.to_string(),
            target: target.to_string(),
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    /// Sets the header, replacing one of the same name.
    pub fn header(self, name: &str, value: &str) -> Self {
        let mut request = self.without(name);
        request.headers.push((name.to_string(), value.to_string()));
        request
    }

    pub fn without(mut self, name: &str) -> Self {
        self.headers
            .retain(|(set, _)| !set.eq_ignore_ascii_case(name));
        self
    }

    pub fn json(self, json: &str) -> Self {
        self.body("application/json", json.as_bytes())
    }

    pub fn body(mut self, content_type: &str, bytes: &[u8]) -> Self {
        self.body = bytes.to_vec();
        self.header("Content-Type", content_type)
    }

    /// Sends the request on a new connection and reads the whole reply.
    pub fn send(self, port: u16) -> Reply {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("the server listens");
        // A server may answer before reading the whole body and close: only the reply counts.
        let _ = stream.write_all(&self.head());
        let _ = stream.write_all(&self.body);
        let mut received = Vec::new();
        stream.read_to_end(&mut received).expect("a reply");
        Reply::parse(&received)
    }

    fn head(&self) -> Vec<u8> {
        let mut head = format!("{} {} HTTP/1.1\r\n", self.method, self.target);
        for (name, value) in &self.headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        if !self.body.is_empty() && !self.has("Content-Length") {
            head.push_str(&format!("Content-Length: {}\r\n", self.body.len()));
        }
        head.push_str("Connection: close\r\n\r\n");
        head.into_bytes()
    }

    fn has(&self, name: &str) -> bool {
        self.headers
            .iter()
            .any(|(set, _)| set.eq_ignore_ascii_case(name))
    }
}

pub struct Reply {
    pub status: u16,
    /// Names in lower case, in the order received.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Reply {
    fn parse(received: &[u8]) -> Self {
        let split = received
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("a complete head");
        let head = String::from_utf8_lossy(&received[..split]);
        let mut lines = head.split("\r\n");
        let status_line = lines.next().expect("a status line");
        let status = status_line.split(' ').nth(1).expect("a status");
        let headers = lines.filter_map(|line| line.split_once(':'));
        Self {
            status: status.parse().expect("a numeric status"),
            headers: headers
                .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_string()))
                .collect(),
            body: received[split + 4..].to_vec(),
        }
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        let found = self.headers.iter().find(|(set, _)| set == name);
        found.map(|(_, value)| value.as_str())
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// A query parameter's value, percent-encoded: every byte but the unreserved ones.
pub fn encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (byte as char).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}
