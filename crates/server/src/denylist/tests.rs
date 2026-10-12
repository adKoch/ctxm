use super::is_denied;

#[test]
fn secrets_are_denied_by_their_last_segment_in_any_case() {
    let denied = [
        ".env",
        "app/.env",
        ".env.local",
        "certs/server.KEY",
        "tls.pem",
        "store.p12",
        "store.PFX",
        ".ssh/id_rsa",
        "id_ed25519",
        "keys/ID_ECDSA",
        "id_dsa",
    ];
    for path in denied {
        assert!(is_denied(path), "{path}");
    }
}

#[test]
fn ordinary_files_and_lookalikes_are_not_denied() {
    let allowed = [
        "CLAUDE.md",
        ".envrc",
        "env",
        ".env/notes.md",
        "keys.md",
        "id_rsa.pub",
        "pem/readme",
    ];
    for path in allowed {
        assert!(!is_denied(path), "{path}");
    }
}
