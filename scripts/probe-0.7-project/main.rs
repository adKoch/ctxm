//! Puts `legacy_sandbox::locked_by_0_7()` on disk for `scripts/probe-0.7-project.sh`: the fixture
//! builds its home and its library in the temporary folder (`TMPDIR`) and removes them when it is
//! dropped, so it is forgotten instead. Prints the home, then the library, a line each, and
//! writes the user's `coding.md` from before 0.7 to the path given.

use std::{env, fs, mem};

use ctxm_e2e::legacy_sandbox::{locked_by_0_7, OWN_CODING_MD};

fn main() {
    let own_file = env::args()
        .nth(1)
        .expect("the path to write the user's coding.md to");
    fs::write(own_file, OWN_CODING_MD).expect("written");
    let kept = locked_by_0_7();
    println!("{}", kept.home().display());
    println!("{}", kept.library.path().display());
    mem::forget(kept);
}
