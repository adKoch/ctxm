//! What `ctxm draft` prints for people and, with `--porcelain`, for scripts: the draft after each
//! edit, the preview's list of files, and the drop. Every name and path is escaped; the
//! project's own layer is named "the project's own", never by the lock's `.`.

use std::collections::BTreeMap;

use ctxm_core::draft::{Draft, DraftPreview, OwnFragment, PreviewFile};
use ctxm_core::library::escaped;

use super::lines::{origins, Origin};
use crate::commands::clashes;
use crate::commands::named::pin_named;
use crate::commands::status::OWN;
use crate::error::CliError;
use crate::output::Output;
use crate::porcelain::{self, kept_unmanaged, KEPT_UNMANAGED};

/// A line that was in the file on disk already.
pub const EXISTING: &str = "already in the file";

/// The draft as stored after an edit.
pub fn draft(draft: &Draft, output: &Output) -> Result<(), CliError> {
    if output.is_porcelain() {
        return print(&porcelain::draft_setup(draft), output);
    }
    print(&setup(draft), output)
}

/// The draft's templates in their order, its own files and its values: the lines under a heading.
fn setup(draft: &Draft) -> Vec<String> {
    let mut lines = vec![format!(
        "Draft at library commit {}:",
        escaped(&draft.commit)
    )];
    lines.push(format!("  templates: {}", templates(draft)));
    lines.extend(pins_line(draft));
    if !draft.own.is_empty() {
        let own = draft.own.iter().map(own_file).collect::<Vec<_>>();
        lines.push(format!("  {OWN}: {}", own.join(", ")));
    }
    if !draft.values.is_empty() {
        lines.push(format!("  values: {}", values_shown(&draft.values)));
    }
    for instance in &draft.instances {
        if !instance.values.is_empty() {
            lines.push(format!(
                "  values ({}): {}",
                escaped(&instance.label()),
                values_shown(&instance.values)
            ));
        }
    }
    lines
}

/// `wiki_path=wiki, engine=godot`, by name: the values as every printout and review shows them.
/// A value is quoted when it would not read as one value otherwise (`value_shown`).
pub fn values_shown(values: &BTreeMap<String, String>) -> String {
    let pairs = values
        .iter()
        .map(|(name, value)| format!("{}={}", escaped(name), value_shown(value)));
    pairs.collect::<Vec<_>>().join(", ")
}

/// Quoted when it holds `, ` or `=` (it would read as a second pair), is empty, or starts or
/// ends with a space (the space would be lost on the eye).
fn value_shown(value: &str) -> String {
    let text = escaped(value);
    let reads_as_a_pair = text.contains(", ") || text.contains('=');
    let edge_is_a_space = text.starts_with(' ') || text.ends_with(' ');
    match text.is_empty() || reads_as_a_pair || edge_is_a_space {
        true => format!("\"{text}\""),
        false => text,
    }
}

fn templates(draft: &Draft) -> String {
    if draft.instances.is_empty() {
        return "none yet (add one with `ctxm draft add <template>`)".to_string();
    }
    let names = draft.instances.iter().map(|i| escaped(&i.label()));
    names.collect::<Vec<_>>().join(", ")
}

/// `  pins: coding@2.1-b, nix (commit <c>)`: the pin of each template the draft holds one for, in
/// the draft's order; none when no template is pinned.
fn pins_line(draft: &Draft) -> Option<String> {
    let pinned = draft.instances.iter().filter_map(|instance| {
        let pin = instance.pin.as_ref()?;
        Some(pin_named(&instance.label(), pin))
    });
    let pinned: Vec<String> = pinned.collect();
    (!pinned.is_empty()).then(|| format!("  pins: {}", pinned.join(", ")))
}

fn own_file(fragment: &OwnFragment) -> String {
    let merge_type = fragment.merge_type.map_or("default", |kind| kind.name());
    let rendering = if fragment.render { ", rendered" } else { "" };
    format!("{} ({merge_type}{rendering})", escaped(&fragment.target))
}

/// The preview: the draft, the clash warning, then every file applying it would write with where
/// its lines come from; in `--porcelain` the `clash` records come last, after every `draft-*`
/// record.
pub fn preview(preview: &DraftPreview, draft: &Draft, output: &Output) -> Result<(), CliError> {
    clashes::note_unread(&preview.clashes, output);
    if output.is_porcelain() {
        let mut lines = vec![porcelain::draft_preview(preview)];
        lines.extend(porcelain::draft_setup(draft));
        lines.extend(preview.files.iter().flat_map(file_records));
        lines.extend(porcelain::plan_clashes(&preview.clashes));
        return print(&lines, output);
    }
    let mut lines = setup(draft);
    lines.extend(library_changed(preview));
    lines.extend(clashes::lines(&preview.clashes));
    lines.push("Applying it would write:".to_string());
    lines.extend(preview.files.iter().map(file_line));
    print(&lines, output)
}

/// The `draft-file` record, its sources without the lines already in the file, and
/// `no-longer-managed` when the file is left behind.
pub fn file_records(file: &PreviewFile) -> Vec<String> {
    let found = origins(&file.marks);
    let sources = found.iter().filter(|origin| **origin != Origin::Existing);
    let sources: Vec<&str> = sources.map(|origin| origin.source()).collect();
    porcelain::draft_file(file, &sources)
}

/// REQ-009 §2a.2: a draft made at an older commit plans a template without a pin at the current
/// one, and says so; a template with a pin is planned at it.
fn library_changed(preview: &DraftPreview) -> Option<String> {
    preview.library_changed().then(|| {
        format!(
            "The library changed since the draft was made: planned at commit {}.",
            escaped(&preview.commit)
        )
    })
}

/// `  create     CLAUDE.md  (game-code, the project's own)`, `conflicted` when it would be, and
/// `kept as it is; no longer managed` for a file a dropped template or own part leaves behind.
fn file_line(file: &PreviewFile) -> String {
    let updated = &file.file;
    let conflicted = if updated.conflicted {
        " conflicted"
    } else {
        ""
    };
    let path = escaped(&updated.path);
    let change = updated.change.name();
    let line = format!("  {change:<9} {path}{}{conflicted}", sources(file));
    match left_behind(file) {
        Some(words) => format!("{line}; {words}"),
        None => line,
    }
}

/// `kept as it is; no longer managed` when the draft leaves the file behind (TSK-171).
pub fn left_behind(file: &PreviewFile) -> Option<&'static str> {
    kept_unmanaged(&file.file, file.managed).then_some(KEPT_UNMANAGED)
}

/// `  (game-code, the project's own)`; nothing for a file absent after.
fn sources(file: &PreviewFile) -> String {
    let named = origins(&file.marks).into_iter().map(named);
    let named = named.collect::<Vec<_>>();
    if named.is_empty() {
        return String::new();
    }
    format!("  ({})", named.join(", "))
}

/// An origin for people.
pub fn named(origin: Origin) -> String {
    match origin {
        Origin::Template(name) => escaped(name),
        Origin::Own => OWN.to_string(),
        Origin::Existing => EXISTING.to_string(),
    }
}

pub fn dropped(output: &Output) -> Result<(), CliError> {
    if output.is_porcelain() {
        return output.line(&porcelain::draft_dropped());
    }
    output.line("Dropped the draft; the project and its applied setup are as they were.")
}

pub fn print(lines: &[String], output: &Output) -> Result<(), CliError> {
    lines.iter().try_for_each(|line| output.line(line))
}
