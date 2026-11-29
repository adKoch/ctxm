---
covers: [crates/core/src/apply/pin.rs, crates/core/src/apply/pinned.rs, crates/core/src/update/added.rs, crates/core/src/draft/pins.rs, crates/core/src/draft/apply.rs, crates/core/src/draft/start.rs, crates/core/src/library/tests/pinned_templates_support.rs, crates/core/src/apply/tests/pinned*.rs, crates/core/src/draft/tests/pinned*.rs]
reviewed: 2026-11-29
---
# Applying and drafting at a pin

Which pin a template is applied or drafted at, and how a draft holds it (behaviour `pin-template-to-commit`;
`README.md`, `../../ctxm-folder/draft.md`).

- **Rule (REQ-010 A1.3):** a template is applied at its latest version unless a version is named.
- **Rule (REQ-010 A1.4):** a template may be applied at a library commit instead.
- **Rule (REQ-010 D7):** a template never released is refused with `ApplyError::NeverReleased`, whose words name
  `ctxm template release` and `--commit <id>`; a named commit is accepted.
- **Rule (REQ-010 D8):** a draft holds a pin per template, and previewing and applying plan each template at its own.

## Choosing the pin (`apply/pin.rs`)
`choose_pin(library, template, &UpdateTo)` gives the `TemplatePin`: `Latest` is the first release (none:
`NeverReleased`), `Version(v)` its release (none: `Library(UnknownVersion)`), `Commit(text)` the full id an asked
`CommitPin` resolves (`commit_pin(library, template, text)`; a commit it cannot open is
`ApplyError::Library(LibraryError::CommitPin)`, naming the template, `../../../library/versions/port/commit-pins.md`).
A name without releases that the library as it is now lacks too is `Library(UnknownTemplate)`, checked first, so a
typo is never advised to be released. The update chooses with the same `version_pin` and `commit_pin`; only a latest
of none differs (`../update/pins.md`: a commit pin there).

## Applying (`apply/pinned.rs`)
`plan_applying_to(library, project, &PinnedApply { request, to })` chooses the pin, then plans: a first template through
`plan_apply_at`, reading it at the pin (`update::listed_at`); an added one through `update::plan_added_at`
(`update/added.rs`), which keeps the other templates at the pins they have (`Recording::Update` with those pins) and
first checks each version pin against its release (`PinError`, `ApplyError::Pin`). `request.commit` is only the commit
the store is opened at.

## The draft's pins
`Draft.pins` maps a template name to its `TemplatePin`; `templates` stays a list of names. A caller adds a template with
`choose_pin` and inserts the result, so the refusal of a never-released template is the same as apply's.
- **Plan (`draft/apply.rs`):** `drafting` gives each template its pin, checks the version pins and records them
  (`Drafting.pins`); a template without a pin is recorded at the request's commit, as before pins. A moved or deleted
  release is `PreviewError::Plan(ApplyError::Pin)`.
- **Library changed:** `changed_templates` lists the templates without a pin when the request's commit is not the
  draft's; `library_changed()` is true only then. A pinned template never changes.
- **Start:** `start_draft` keeps every pin the project holds, commit pins too: applying a draft never moves a template,
  only `ctxm update` does. A draft moves one by setting its pin (`draft add` at a newer pin). `Draft.commit` is the
  commit the library was open at when the draft was started, never a template's pin.
- **Store:** one `[pins.<template>]` table per pin (`version` only for a version pin, then `commit`), read with the
  lock's `TemplatePin::from_stored` and checked as a lock's pin is (`pin_problem`: `InvalidPin`). `draft.toml` is format
  2 when it holds a pin and format 1 when not, so a ctxm of before pins reads one without pins and reports one with pins
  as a newer format; format 1 with pins is `NeedsVersion`. A pin of a template the draft does not list counts for
  nothing: it is not checked or stored (`Draft::listed_pins`), and a table of one is `PinWithoutTemplate` on read.

## Tests
`apply/tests/pinned.rs` (choosing), `pinned_refusals.rs` and `pinned_added.rs` (the others keep their pins; a moved
release refuses the add); `draft/tests/pinned.rs` (plans at pins, changed templates, a moved release),
`pinned_started.rs` and `pinned_storage.rs` (the stored form, its format versions and refusals), over
`library/tests/pinned_templates_support.rs`: `coding` released at 2.0 and 2.1-a with unreleased work after, `nix` at
1.0, `lone` never.
