//! The library and projects the preview scenarios share: `game-code` and `nix` each add a
//! section to CLAUDE.md and a rule file of their own.

use crate::library::{
    AllReleases, Library, LibraryAtCommit, OpenCommitError, Release, ReleaseStore, StoreError,
};
use std::collections::BTreeMap;

use crate::apply::{ApplyRequest, Applying, LineMark};
use crate::draft::{
    plan_draft, preview_draft, Draft, DraftPlan, DraftPreview, PreviewFile, PreviewRequest,
};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{FileChange, ProjectFiles, WritePlan};
use crate::library::tests::apply_at_commit::plan_applying_in_any_commit;
use crate::library::tests::memory_store::MemoryStore;
use crate::rendering::ProjectBuiltins;

pub(super) const C1: &str = "c1c1";
pub(super) const C2: &str = "c2c2";

/// The library at `C1`.
pub(super) fn library() -> MemoryStore {
    library_with_game_section(b"# Game code\n\nUse ECS.\n")
}

/// The library at `C2`: game-code's section changed.
pub(super) fn library_moved_on() -> MemoryStore {
    library_with_game_section(b"# Game code\n\nUse ECS and tests.\n")
}

fn library_with_game_section(section: &[u8]) -> MemoryStore {
    let game_code = format!(
        "{}{}",
        section_entry("game.md"),
        rule("game-rule.md", "game")
    );
    let nix = format!("{}{}", section_entry("nix.md"), rule("nix-rule.md", "nix"));
    MemoryStore::default()
        .with_template("game-code", &game_code)
        .with_template("nix", &nix)
        .with_fragment_bytes("game.md", section)
        .with_fragment_bytes("nix.md", b"# Nix\n\nUse the flake.\n")
        .with_fragment_bytes("game-rule.md", b"Game rule.\n")
        .with_fragment_bytes("nix-rule.md", b"Nix rule.\n")
}

fn section_entry(fragment: &str) -> String {
    format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"CLAUDE.md\"\nmerge-type = \"markdown-merge\"\n")
}

fn rule(fragment: &str, name: &str) -> String {
    format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \".claude/rules/{name}.md\"\n")
}

pub(super) fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

/// `template` applied (first or added) at `C1` and written, as `ctxm apply` does today.
pub(super) fn applied(project: &mut MemoryProject, template: &str) {
    match plan_template(project, template) {
        Applying::First(plan) => project.write_all(plan.write_plan()).unwrap(),
        Applying::Added(plan) => project.write_all(plan.write_plan()).unwrap(),
    }
}

pub(super) fn plan_template(project: &MemoryProject, template: &str) -> Applying {
    let (project_builtins, no_values) = (builtins(), BTreeMap::new());
    let request = ApplyRequest {
        template,
        source: "local",
        commit: C1,
        values: &no_values,
        project: &project_builtins,
    };
    plan_applying_in_any_commit(&library(), project, &request).unwrap()
}

/// The owner's CLAUDE.md with game-code applied onto it, then a line added by the owner.
pub(super) fn game_code_edited_by_owner() -> MemoryProject {
    let mut project = MemoryProject::default().with_file("CLAUDE.md", "# Mine\n\nMy notes.\n");
    applied(&mut project, "game-code");
    let edited = project.text("CLAUDE.md").unwrap() + "\nOwner's last word.\n";
    let change = FileChange::write("CLAUDE.md", edited.into_bytes(), false);
    let edit = WritePlan::new(vec![change]).unwrap();
    project.write_all(&edit).unwrap();
    project
}

/// The preview of `draft` on the library at `commit`, `C1` or `C2`.
pub(super) fn preview_at(project: &MemoryProject, draft: &Draft, commit: &str) -> DraftPreview {
    let project_builtins = builtins();
    let request = request_at(draft, commit, &project_builtins);
    preview_draft(at(&library_at(commit)), project, &request).unwrap()
}

/// The plan of applying `draft` on the library at `commit`, `C1` or `C2`.
pub(super) fn planned_at(project: &MemoryProject, draft: &Draft, commit: &str) -> DraftPlan {
    let project_builtins = builtins();
    let request = request_at(draft, commit, &project_builtins);
    plan_draft(at(&library_at(commit)), project, &request).unwrap()
}

pub(super) fn library_at(commit: &str) -> MemoryStore {
    match commit {
        C1 => library(),
        C2 => library_moved_on(),
        other => panic!("no library at commit {other}"),
    }
}

fn request_at<'a>(
    draft: &'a Draft,
    commit: &'a str,
    project: &'a ProjectBuiltins,
) -> PreviewRequest<'a> {
    PreviewRequest {
        draft,
        source: "local",
        commit,
        project,
    }
}

pub(super) fn previewed<'a>(preview: &'a DraftPreview, path: &str) -> &'a PreviewFile {
    let found = preview.file(path);
    found.unwrap_or_else(|| panic!("no previewed file {path}"))
}

/// The mark of the line of `file` that reads `line`.
pub(super) fn mark_of<'a>(file: &'a PreviewFile, line: &str) -> &'a LineMark {
    let content = String::from_utf8(file.file.content.clone().unwrap()).unwrap();
    let index = content.lines().position(|text| text == line);
    let index = index.unwrap_or_else(|| panic!("no line `{line}` in {}", file.file.path));
    &file.marks[index]
}

pub(super) fn layer(source: &str) -> LineMark {
    LineMark::Layer(source.to_string())
}

/// The library's past: it holds the commits `C1` and `C2`, as a real library does, and no release.
pub(super) struct Past;

impl ReleaseStore for Past {
    fn list_releases(&self, _template: &str) -> Result<Vec<Release>, StoreError> {
        Ok(Vec::new())
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        Ok(AllReleases::default())
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        let found = [C1, C2].into_iter().find(|known| *known == commit);
        Ok(found.map(|known| LibraryAtCommit {
            commit: known.to_string(),
            library: Box::new(library_at(known)),
        }))
    }
}

/// The library at `commit` with its past.
fn at(store: &MemoryStore) -> Library<'_> {
    Library {
        store,
        releases: &Past,
    }
}
