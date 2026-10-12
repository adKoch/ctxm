//! The start token and the page's style nonce: random bytes from the operating system, as hex.

use std::fmt::Write as _;

/// The token's size: 256 bits (`docs/api/README.md`, Security).
pub const TOKEN_BYTES: usize = 32;

/// A CSP nonce's size: 128 bits, new for every response of the page.
pub const NONCE_BYTES: usize = 16;

/// `size` random bytes as lowercase hex; `None` when the system has no randomness to give.
pub fn random_hex(size: usize) -> Option<String> {
    let mut bytes = vec![0; size];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    }))
}

/// Whether `given` is `secret`, in a time that does not depend on where they differ, so the
/// token cannot be guessed byte by byte from response times.
pub fn same_secret(given: &[u8], secret: &[u8]) -> bool {
    if given.len() != secret.len() {
        return false;
    }
    let difference = given
        .iter()
        .zip(secret)
        .fold(0, |difference, (a, b)| difference | (a ^ b));
    difference == 0
}

#[cfg(test)]
mod tests;
