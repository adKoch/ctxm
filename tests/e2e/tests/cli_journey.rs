//! Milestone 3 journeys across the commands (REQ-001 section 6): a user's own files go through
//! apply, edit, update (clean, then conflicting), update --all, resolve and unapply, and come back
//! as they were with their edits (P1: never lose the user's work).

use std::fs;

use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::unapply_sandbox::registry;
use ctxm_e2e::update_all_sandbox::Machine;
use ctxm_e2e::update_sandbox::{
    claude_md, committed_rust, next_claude_md, FIRST_RULES, FIRST_STYLE,
};

const OWN: &str = "# Mine\n\n## Notes\n\nmy notes\n";

#[test]
fn a_users_claude_md_survives_apply_edit_update_resolve_and_unapply() {
    let sandbox = committed_rust();
    sandbox.project_file("CLAUDE.md", OWN.as_bytes());

    // apply: merged by section after the user's own sections, executable script written
    let applied = sandbox.answering("y\n", &["apply", "rust"]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    let merged = sandbox.read("CLAUDE.md");
    assert!(merged.starts_with(OWN), "{merged}");
    assert!(merged.contains("## Rules") && merged.contains("## Style"));
    let status = sandbox.run(&["status"]);
    assert_eq!(exit_code(&status), 0);
    assert_eq!(stdout_of(&status).matches("unchanged").count(), 3);

    // the user edits their own part; the template changes another part: both arrive, exit 0
    sandbox.project_file(
        "CLAUDE.md",
        merged.replace("my notes", "my own notes").as_bytes(),
    );
    next_claude_md(&sandbox, "Be exact.", FIRST_STYLE);
    let updated = sandbox.answering("y\n", &["update"]);
    assert_eq!(exit_code(&updated), 0, "{}", stderr_of(&updated));
    let text = sandbox.read("CLAUDE.md");
    assert!(
        text.contains("my own notes") && text.contains("Be exact."),
        "{text}"
    );

    // a conflict: exit 2, status exit 2, unapply refused, resolve refused until markers go
    let edited = text.replace("Be exact.", "Be kind.");
    sandbox.project_file("CLAUDE.md", edited.as_bytes());
    next_claude_md(&sandbox, "Be strict.", FIRST_STYLE);
    let conflict = sandbox.answering("y\n", &["update"]);
    assert_eq!(exit_code(&conflict), 2, "{}", stderr_of(&conflict));
    assert_eq!(exit_code(&sandbox.run(&["status"])), 2);
    assert_eq!(exit_code(&sandbox.run(&["unapply", "--dry-run"])), 1);
    assert_eq!(exit_code(&sandbox.run(&["resolve", "CLAUDE.md"])), 1);
    let fixed = sandbox
        .read("CLAUDE.md")
        .lines()
        .filter(|line| {
            !["<<<<<<<", "|||||||", "=======", ">>>>>>>"]
                .iter()
                .any(|marker| line.starts_with(marker))
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    sandbox.project_file("CLAUDE.md", fixed.as_bytes());
    assert_eq!(exit_code(&sandbox.run(&["resolve", "CLAUDE.md"])), 0);
    assert_eq!(exit_code(&sandbox.run(&["status"])), 0);

    // unapply: nothing is written on n; the user's edit inside the template's part cannot be taken
    // out cleanly, so that file is kept as it is with its original stored, the rest goes
    let before = snapshot_of(sandbox.project());
    let declined = sandbox.answering("n\n", &["unapply"]);
    assert_eq!(exit_code(&declined), 3);
    assert_eq!(snapshot_of(sandbox.project()), before);
    let done = sandbox.answering("y\n", &["unapply"]);
    assert_eq!(exit_code(&done), 0, "{}", stderr_of(&done));
    assert_eq!(sandbox.read("CLAUDE.md"), fixed);
    assert!(!sandbox.project().join("check.sh").exists());
    let shown = sandbox.run(&["diff", "--original", "CLAUDE.md"]);
    assert_eq!(exit_code(&shown), 0, "{}", stderr_of(&shown));
    assert!(stdout_of(&shown).contains("--- a/CLAUDE.md"));
    // taking the original gives back the file as it was before the first apply, then ctxm is gone
    let taken = sandbox.answering("y\n", &["unapply", "--take-original", "CLAUDE.md"]);
    assert_eq!(exit_code(&taken), 0, "{}", stderr_of(&taken));
    assert_eq!(sandbox.read("CLAUDE.md"), OWN);
    assert!(!sandbox.project().join(".ctxm").exists());
    assert!(
        !registry(&sandbox).contains("project"),
        "{}",
        registry(&sandbox)
    );
}

#[test]
fn update_all_reaches_every_project_stops_at_a_conflict_and_a_resolved_one_lets_the_rest_go_on() {
    let machine = Machine::with_projects(&["a", "b", "c"]);
    let b_text = machine
        .read("b", "CLAUDE.md")
        .replace(FIRST_RULES, "Be kind.");
    machine.write("b", "CLAUDE.md", &b_text);
    next_claude_md(&machine.sandbox, "Be exact.", "Tiny.");

    let stopped = machine.update_all("y\ny\ny\n", &[]);
    assert_eq!(exit_code(&stopped), 2, "{}", stderr_of(&stopped));
    assert!(machine.read("a", "CLAUDE.md").contains("Be exact."));
    assert!(machine.read("c", "CLAUDE.md").contains(FIRST_RULES));
    assert_eq!(exit_code(&machine.in_project("b", "", &["status"])), 2);

    // b is settled by hand, then resolved; the next run brings c and finds a and b current
    machine.write("b", "CLAUDE.md", &claude_md("Be kind.", "Tiny."));
    let resolved = machine.in_project("b", "", &["resolve", "CLAUDE.md"]);
    assert_eq!(exit_code(&resolved), 0, "{}", stderr_of(&resolved));
    let again = machine.update_all("y\ny\ny\n", &[]);
    assert_eq!(exit_code(&again), 0, "{}", stderr_of(&again));
    assert!(machine.read("c", "CLAUDE.md").contains("Be exact."));
    assert_eq!(
        machine.read("b", "CLAUDE.md"),
        claude_md("Be kind.", "Tiny.")
    );

    // a full unapply takes only that project out of the registry
    let out = machine.in_project("c", "y\n", &["unapply"]);
    assert_eq!(exit_code(&out), 0, "{}", stderr_of(&out));
    assert!(!machine.project("c").join(".ctxm").exists());
    let registry = machine.registry();
    assert!(registry.contains(&machine.project("a").display().to_string()));
    assert!(!registry.contains(&machine.project("c").display().to_string()));
}

// DEFECT milestone 3: a full unapply leaves the empty folders the apply created for its files.
#[test]
#[ignore = "DEFECT M3: unapply leaves the empty folder an apply created (.claude/hooks)"]
fn a_full_unapply_leaves_no_empty_folder_the_apply_created() {
    let sandbox = ctxm_e2e::apply_sandbox::ApplySandbox::empty();
    sandbox.template(
        "nested",
        "[[entry]]\nfragment = \"n/a.sh\"\ntarget = \".claude/hooks/a.sh\"\n",
    );
    sandbox.fragment("n/a.sh", b"echo a\n");
    sandbox.commit();
    assert_eq!(
        exit_code(&sandbox.answering("y\n", &["apply", "nested"])),
        0
    );
    assert_eq!(exit_code(&sandbox.answering("y\n", &["unapply"])), 0);
    let left: Vec<_> = fs::read_dir(sandbox.project()).unwrap().collect();
    assert!(left.is_empty(), "left in the project: {left:?}");
}
