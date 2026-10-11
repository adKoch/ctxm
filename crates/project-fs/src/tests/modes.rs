//! Executable bits are set where the plan says, whatever the umask; an existing file keeps its
//! own bits on a change of content. Run under umask 022, 002 and 077 (see the probes page).

use ctxm_core::history::{FileChange, ProjectFiles};

use super::project::{plan, write, TestProject};

fn script(path: &str, text: &str) -> FileChange {
    FileChange::write(path, text.as_bytes().to_vec(), true)
}

/// The bits the umask left on a plain file written in the same run.
fn with_execute_where_readable(mode: u32) -> u32 {
    mode | (mode & 0o444) >> 2
}

#[test]
fn a_script_is_executable_and_a_plain_file_is_not_at_any_umask() {
    let project = TestProject::new();

    let changes = vec![script("run.sh", "#!/bin/sh"), write("plain.md", "p")];
    project
        .adapter()
        .write_all(&plan(changes))
        .expect("written");

    assert_eq!(project.mode("plain.md") & 0o111, 0);
    assert_eq!(
        project.mode("run.sh"),
        with_execute_where_readable(project.mode("plain.md"))
    );
}

#[test]
fn the_port_reads_back_the_executable_flag() {
    let project = TestProject::new();
    let changes = vec![script("run.sh", "x"), write("plain.md", "p")];
    project
        .adapter()
        .write_all(&plan(changes))
        .expect("written");

    let adapter = project.adapter();

    assert!(adapter.read("run.sh").unwrap().unwrap().executable);
    assert!(!adapter.read("plain.md").unwrap().unwrap().executable);
}

#[test]
fn an_existing_executable_stays_executable_on_a_change_of_content() {
    let project = TestProject::new();
    project.put("run.sh", "old");
    project.set_mode("run.sh", 0o755);

    project
        .adapter()
        .write_all(&plan(vec![write("run.sh", "new")]))
        .expect("written");

    assert_eq!(project.text("run.sh"), "new");
    assert_eq!(project.mode("run.sh"), 0o755);
}

#[test]
fn an_existing_files_other_bits_are_kept() {
    let project = TestProject::new();
    project.put("secret.md", "old");
    project.set_mode("secret.md", 0o600);

    project
        .adapter()
        .write_all(&plan(vec![write("secret.md", "new")]))
        .expect("written");

    assert_eq!(project.mode("secret.md"), 0o600);
}

#[test]
fn making_a_plain_file_executable_adds_x_only_where_it_is_readable() {
    let project = TestProject::new();
    project.put("run.sh", "old");
    project.set_mode("run.sh", 0o640);

    project
        .adapter()
        .write_all(&plan(vec![script("run.sh", "new")]))
        .expect("written");

    assert_eq!(project.mode("run.sh"), 0o750);
}

#[test]
fn a_restored_file_has_its_old_bits_back() {
    let project = TestProject::new();
    project.put("run.sh", "old");
    project.set_mode("run.sh", 0o700);
    project.put("locked/l.md", "l");
    project.set_mode("locked", 0o555);

    let changes = vec![script("run.sh", "new"), write("locked/new.md", "L")];
    project.adapter().write_all(&plan(changes)).unwrap_err();
    project.set_mode("locked", 0o755);

    assert_eq!(project.mode("run.sh"), 0o700);
    assert_eq!(project.text("run.sh"), "old");
}
