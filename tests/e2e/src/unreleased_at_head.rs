//! The fixture templates of most tests are committed and never released. Since `apply` and
//! `draft add` use a template only at a release or a commit (REQ-010 D7), the shared sandbox
//! runs such a template with `--commit` at the library's head: the template at the current
//! commit, as those tests meant before pins. A template with a release, a name with a version, a
//! name the library lacks and a command that already names a commit are left as they are.

use ctxm_core::library::{LibraryStore, Releases, TemplateName};

use crate::library_repo::LibraryRepo;

/// `arguments`, with `--commit <head>` added when they apply or draft one unreleased template.
pub fn pinned_at_head(library: &LibraryRepo, arguments: &[&str]) -> Vec<String> {
    let mut pinned: Vec<String> = arguments.iter().map(ToString::to_string).collect();
    let named = template_named(arguments);
    if named.is_some_and(|template| is_unreleased(library, template)) {
        pinned.extend(["--commit".to_string(), library.head()]);
    }
    pinned
}

/// The template `apply <template>` or `draft add <template>` names, unless a commit or a version
/// is named already.
fn template_named<'a>(arguments: &[&'a str]) -> Option<&'a str> {
    if arguments.contains(&"--commit") {
        return None;
    }
    let mut words = arguments
        .iter()
        .copied()
        .filter(|word| *word != "--porcelain");
    let template = match (words.next()?, words.next()) {
        ("apply", next) => next,
        ("draft", Some("add")) => words.next(),
        _ => None,
    };
    template.filter(|name| !name.starts_with('-') && !name.contains('@'))
}

/// Whether the library holds the template and no release of it.
fn is_unreleased(library: &LibraryRepo, template: &str) -> bool {
    let store = library.open();
    let held = store
        .read_template(template)
        .is_ok_and(|text| text.is_some());
    let Ok(name) = TemplateName::parse(template) else {
        return false;
    };
    let released = Releases::of_template(&store, &name).is_ok_and(|r| r.latest().is_some());
    held && !released
}
