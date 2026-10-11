use super::*;

#[test]
fn a_terminal_gets_colour() {
    let style = Style::for_stream(true, false, false);
    assert_eq!(style.red("x"), "\u{1b}[31mx\u{1b}[0m");
}

#[test]
fn a_pipe_gets_no_colour() {
    assert_eq!(Style::for_stream(false, false, false).bold("x"), "x");
}

#[test]
fn no_color_switches_colour_off_on_a_terminal() {
    assert_eq!(Style::for_stream(true, true, false).bold("x"), "x");
}

#[test]
fn porcelain_switches_colour_off_on_a_terminal() {
    assert_eq!(Style::for_stream(true, false, true).bold("x"), "x");
}
