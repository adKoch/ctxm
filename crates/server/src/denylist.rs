//! Paths whose content never goes to or comes from the server (`docs/api/README.md`, Denylist):
//! secrets a project may hold. The file is still listed; only its content is withheld.

/// Whether the path's last segment is `.env`, `.env.*`, `*.key`, `*.pem`, `*.p12`, `*.pfx` or an
/// SSH private key name, ignoring case.
pub fn is_denied(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();
    let secret_extension = [".key", ".pem", ".p12", ".pfx"]
        .iter()
        .any(|extension| name.ends_with(extension));
    let ssh_key = ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"].contains(&name.as_str());
    name == ".env" || name.starts_with(".env.") || secret_extension || ssh_key
}

#[cfg(test)]
mod tests;
