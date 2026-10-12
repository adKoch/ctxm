//! A change that clears the executable bit (`FileChange::restore_plain`, an unapply giving back
//! a plain original; TSK-040, ADR-016) makes the file plain; every other write keeps the bit.
//! Run under umask 022, 002 and 077 (see the probes page).

use ctxm_core::history::{FileChange, ProjectFiles};

use super::project::{plan, write, TestProject};

fn restore_plain(path: &str, text: &str) -> FileChange {
    FileChange::restore_plain(path, text.as_bytes().to_vec())
}

fn project_with_script(mode: u32) -> TestProject {
    let project = TestProject::new();
    project.put("run.sh", "templated");
    project.set_mode("run.sh", mode);
    project
}

#[test]
fn a_change_that_clears_the_bit_leaves_the_file_plain_with_its_other_bits() {
    for (before, after) in [
        (0o755, 0o644),
        (0o750, 0o640),
        (0o700, 0o600),
        (0o711, 0o600),
    ] {
        let project = project_with_script(before);

        project
            .adapter()
            .write_all(&plan(vec![restore_plain("run.sh", "original")]))
            .expect("written");

        assert_eq!(project.mode("run.sh"), after, "from {before:o}");
        assert_eq!(project.text("run.sh"), "original");
    }
}

#[test]
fn the_port_reads_back_a_cleared_file_as_plain() {
    let project = project_with_script(0o755);
    let mut adapter = project.adapter();

    adapter
        .write_all(&plan(vec![restore_plain("run.sh", "original")]))
        .expect("written");

    assert!(!adapter.read("run.sh").unwrap().unwrap().executable);
}

#[test]
fn a_plain_write_keeps_an_existing_bit() {
    let project = project_with_script(0o755);

    project
        .adapter()
        .write_all(&plan(vec![write("run.sh", "new")]))
        .expect("written");

    assert_eq!(project.mode("run.sh"), 0o755);
}

#[test]
fn clearing_a_new_file_gives_it_the_bits_of_a_plain_file() {
    let project = TestProject::new();
    let changes = vec![restore_plain("restored.md", "r"), write("plain.md", "p")];

    project
        .adapter()
        .write_all(&plan(changes))
        .expect("written");

    assert_eq!(project.mode("restored.md"), project.mode("plain.md"));
}

#[test]
fn a_rollback_gives_a_cleared_bit_back() {
    let project = project_with_script(0o751);
    project.put("locked/l.md", "l");
    project.set_mode("locked", 0o555);
    let before = project.snapshot();
    let changes = vec![
        restore_plain("run.sh", "original"),
        write("locked/new.md", "L"),
    ];

    project.adapter().write_all(&plan(changes)).unwrap_err();

    assert_eq!(project.snapshot(), before);
    project.set_mode("locked", 0o755);
}
