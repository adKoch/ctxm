//! Test support for planning releases: `coding_changed_since_2_0()`, a library where `coding` was
//! released at 2.0 and changed since, and the helpers that plan and store a release on a
//! `MemoryLibrary` as an entry point would.

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use crate::library::{
    plan_release, Library, NewRelease, Release, ReleaseError, ReleasePlan, ReleasePlanError,
    ReleaseRequest, ReleaseStore, ReleaseWriter,
};

/// `coding` as released at 2.0: a file, an executable file, a directory, a file it dropped
/// since, and a link to `base@1.0`.
pub const CODING_AT_2_0: &str = "[template]\ndescription = \"Coding rules\"\n\n\
     [[entry]]\nfragment = \"coding/rule.md\"\ntarget = \"RULE.md\"\n\n\
     [[entry]]\nfragment = \"coding/hook.sh\"\ntarget = \"hooks/check.sh\"\n\n\
     [[entry]]\nfragment = \"coding/skill\"\ntarget = \"skills/coding\"\n\n\
     [[entry]]\nfragment = \"coding/old.md\"\ntarget = \"OLD.md\"\n\n\
     [[entry]]\nlink = \"base@1.0\"\n";

/// `coding` now: `old.md` dropped, `new.md` added, and `base` linked without a version.
pub const CODING_NOW: &str = "[template]\ndescription = \"Coding rules\"\n\n\
     [[entry]]\nfragment = \"coding/rule.md\"\ntarget = \"RULE.md\"\n\n\
     [[entry]]\nfragment = \"coding/hook.sh\"\ntarget = \"hooks/check.sh\"\n\n\
     [[entry]]\nfragment = \"coding/skill\"\ntarget = \"skills/coding\"\n\n\
     [[entry]]\nfragment = \"coding/new.md\"\ntarget = \"NEW.md\"\n\n\
     [[entry]]\nlink = \"base\" # the shared base\n";

const BASE: &str = "[[entry]]\nfragment = \"base/rule.md\"\ntarget = \"BASE.md\"\n";

/// `coding` and `base` released at commit 1 (2.0 and 1.0), `base` again at commit 2 (1.1), and
/// at commit 3, now: `coding/rule.md` edited, `coding/hook.sh` no longer executable,
/// `coding/skill/b.md` gone and `c.md` added, and `coding`'s `template.toml` is `CODING_NOW`.
pub fn coding_changed_since_2_0() -> MemoryLibrary {
    let base_edited = at_2_0().with_fragment_bytes("base/rule.md", b"Base 1.1.\n");
    MemoryLibrary::new(at_2_0())
        .with_release("coding", "2.0", 100)
        .with_release("base", "1.0", 100)
        .with_commit(base_edited)
        .with_release("base", "1.1", 200)
        .with_commit(content_now())
}

/// The content of `coding_changed_since_2_0()` at commit 1, where `coding` and `base` are first
/// released.
fn at_2_0() -> MemoryStore {
    MemoryStore::default()
        .with_template("coding", CODING_AT_2_0)
        .with_template("base", BASE)
        .with_fragment_bytes("base/rule.md", b"Base 1.0.\n")
        .with_fragment_bytes("coding/rule.md", b"Rule as released.\n")
        .with_fragment_bytes("coding/hook.sh", b"echo check\n")
        .with_executable("coding/hook.sh")
        .with_directory("coding/skill")
        .with_fragment_bytes("coding/skill/a.md", b"A.\n")
        .with_fragment_bytes("coding/skill/b.md", b"B.\n")
        .with_fragment_bytes("coding/old.md", b"Old.\n")
}

/// The content of `coding_changed_since_2_0()` now, at commit 3.
pub fn content_now() -> MemoryStore {
    MemoryStore::default()
        .with_template("coding", CODING_NOW)
        .with_template("base", BASE)
        .with_fragment_bytes("base/rule.md", b"Base 1.1.\n")
        .with_fragment_bytes("coding/rule.md", b"Rule edited.\n")
        .with_fragment_bytes("coding/hook.sh", b"echo check\n")
        .with_directory("coding/skill")
        .with_fragment_bytes("coding/skill/a.md", b"A.\n")
        .with_fragment_bytes("coding/skill/c.md", b"C.\n")
        .with_fragment_bytes("coding/old.md", b"Old.\n")
        .with_fragment_bytes("coding/new.md", b"New.\n")
}

/// Plans the release on the library as it is now, read at its commit.
pub fn plan_on(
    library: &MemoryLibrary,
    template: &str,
    version: &str,
) -> Result<ReleasePlan, ReleasePlanError> {
    let read_at = library.commit();
    let head = library.open_commit(&read_at).unwrap().expect("the head");
    let request = ReleaseRequest {
        template,
        version,
        read_at: &read_at,
    };
    let now = Library {
        store: head.library.as_ref(),
        releases: library,
    };
    plan_release(now, &request)
}

/// The refusal of a plan that must be refused, once it is checked that the library is as it
/// was.
pub fn refused_plan(library: &MemoryLibrary, template: &str, version: &str) -> ReleasePlanError {
    let before = library.history();
    let error = plan_on(library, template, version).expect_err("a refusal");
    assert_eq!(library.history(), before, "after: {error}");
    error
}

/// Plans the release and stores it, as a release the owner confirms.
pub fn release(library: &MemoryLibrary, template: &str, version: &str) -> Release {
    let plan = plan_on(library, template, version).unwrap_or_else(|error| panic!("{error}"));
    let stored = library.store_release(plan.release());
    stored.unwrap_or_else(|error| panic!("{error}"))
}

/// The error of a release that must be refused, once it is checked that the refusal left the
/// library as it was.
pub fn refused_leaving_history(library: &MemoryLibrary, release: &NewRelease) -> ReleaseError {
    let before = library.history();
    let error = library.store_release(release).expect_err("a refusal");
    assert_eq!(library.history(), before, "after: {error}");
    error
}
