use super::*;

#[test]
fn a_token_is_64_hex_digits_and_new_each_time() {
    let first = random_hex(TOKEN_BYTES).expect("randomness");
    let second = random_hex(TOKEN_BYTES).expect("randomness");
    assert_eq!(first.len(), 64);
    assert!(first.bytes().all(|byte| byte.is_ascii_hexdigit()));
    assert_ne!(first, second);
}

#[test]
fn only_the_same_bytes_are_the_same_secret() {
    assert!(same_secret(b"abc", b"abc"));
    assert!(!same_secret(b"abd", b"abc"));
    assert!(!same_secret(b"ab", b"abc"));
    assert!(!same_secret(b"", b"abc"));
}
