//! `ctxm show <template>@<version>` (REQ-010 A1.3; network-security rules 3, 13): the template as
//! of a release, and the names and versions it refuses. A show only reads: neither a success nor
//! a refusal writes anything in the home or the library.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Output;

use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of, Sandbox};
use ctxm_e2e::library_repo::{manifest_path, LibraryRepo};
use ctxm_e2e::released_templates::coding_released;

type Snapshots = (BTreeMap<PathBuf, Vec<u8>>, BTreeMap<PathBuf, Vec<u8>>);

/// `coding` released as 2.0 writing `coding.md`, then changed to write `other.md`.
fn coding_changed_after_2_0() -> (Sandbox, LibraryRepo) {
    let (library, _) = coding_released();
    library.write(
        &manifest_path("coding"),
        b"[[entry]]\nfragment = \"coding/notes.md\"\ntarget = \"other.md\"\n",
    );
    library.commit_all("coding after 2.0");
    (Sandbox::with_empty_home(), library)
}

fn run_in(sandbox: &Sandbox, library: &LibraryRepo, arguments: &[&str]) -> Output {
    sandbox.run_with(arguments, &[("CTXM_LIBRARY", library.path())])
}

/// Every file of the home and of the library, which sits outside it.
fn snapshots(sandbox: &Sandbox, library: &LibraryRepo) -> Snapshots {
    (snapshot_of(sandbox.home()), snapshot_of(library.path()))
}

/// catches: `show coding@2.0` shows the library as it is now, drops the version, or writes.
#[test]
fn show_with_a_version_prints_the_template_as_of_that_version() {
    let (sandbox, library) = coding_changed_after_2_0();
    let before = snapshots(&sandbox, &library);

    let at_2_0 = stdout_of(&run_in(&sandbox, &library, &["show", "coding@2.0"]));
    let now = stdout_of(&run_in(&sandbox, &library, &["show", "coding"]));

    assert!(at_2_0.contains("coding/notes.md -> coding.md"), "{at_2_0}");
    assert!(now.contains("coding/notes.md -> other.md"), "{now}");
    assert!(at_2_0.contains("coding@2.0"), "{at_2_0}");
    assert_eq!(snapshots(&sandbox, &library), before, "a show wrote");
}

/// catches: a version, a path or a malformed version part is shown, or something is written.
#[test]
fn show_refuses_a_bad_version_or_name_and_writes_nothing() {
    let (sandbox, library) = coding_changed_after_2_0();
    let before = snapshots(&sandbox, &library);
    let refusals = [
        ("coding@9.9", "9.9"),
        ("coding@2.0@x", "template `coding@2.0@x` does not exist"),
        ("../coding@2.0", "the path leaves its folder through `..`"),
        ("/etc/passwd@2.0", "the path is absolute"),
    ];
    for (name, reason) in refusals {
        let output = run_in(&sandbox, &library, &["show", name]);
        let message = stderr_of(&output);
        assert_eq!(exit_code(&output), 1, "{name}");
        assert!(message.contains(reason), "{name}: {message}");
        assert!(stdout_of(&output).is_empty(), "{name}");
    }
    assert_eq!(snapshots(&sandbox, &library), before);
}
