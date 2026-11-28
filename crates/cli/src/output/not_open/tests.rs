use super::*;

// catches: a shell's `>/dev/null` (write-only, with `O_LARGEFILE` and the like set) read as
// anything but write-only, and so refused as a stdout that was not open.
#[test]
fn the_access_mode_is_the_low_bits_of_the_octal_flags() {
    let redirected = "pos:\t0\nflags:\t0100001\nmnt_id:\t25\n";
    let reopened = "pos:\t0\nflags:\t0100002\nmnt_id:\t25\n";
    assert_eq!(access_mode_of(redirected), Some(WRITE_ONLY));
    assert_eq!(access_mode_of(reopened), Some(0o2));
}

// catches: fdinfo without a readable `flags:` line given an access mode (write-only above all), so
// a stdout that was not open passes as a shell redirect.
#[test]
fn fdinfo_without_readable_flags_has_no_access_mode() {
    assert_eq!(access_mode_of("pos:\t0\n"), None);
    assert_eq!(access_mode_of("flags:\tnot octal\n"), None);
}
