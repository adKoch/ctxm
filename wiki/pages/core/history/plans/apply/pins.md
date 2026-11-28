---
covers: [crates/core/src/apply/pin.rs, crates/core/src/apply/pinned.rs, crates/core/src/draft/pins.rs, crates/core/src/draft/apply.rs, crates/core/src/draft/start.rs, crates/core/src/library/tests/pinned_templates_support.rs, crates/core/src/apply/tests/pinned.rs, crates/core/src/draft/tests/pinned.rs, crates/core/src/draft/tests/pinned_storage.rs]
reviewed: 2026-11-28
---
# Applying and drafting at a pin

Which pin a template is applied or drafted at, and how a draft holds it (behaviour `pin-template-to-commit`; `README.md`, `../../ctxm-folder/draft.md`).

- **Rule (REQ-010 A1.3):** a template is applied at its latest version unless a version is named.
- **Rule (REQ-010 A1.4):** a template may be applied at a library commit instead.
- **Rule (REQ-010 D7):** a template never released is refused with `ApplyError::NeverReleased`, whose words name `ctxm template release` and `--commit <id>`; a named commit is accepted.
- **Rule (REQ-010 D8):** a draft holds a pin per template, and previewing and applying plan each template at its own.

## Choosing the pin (`apply/pin.rs`)
`choose_pin(library, template, &UpdateTo)` gives the `TemplatePin`: `Latest` is the first release (none: `NeverReleased`), `Version(v)` its release (none: `Library(UnknownVersion)`), `Commit(text)` the full id `open_commit` resolves (`UnknownCommit`, `Commit` for an ambiguous one). The update chooses with the same `version_pin` and `commit_pin`, so the two cannot disagree; only a latest of none differs (`../update/pins.md`: a commit pin there).

## Applying (`apply/pinned.rs`)
`plan_applying_to(library, project, &PinnedApply { request, to })` chooses the pin, then plans as `plan_applying` does: a first template through `plan_apply_at`, reading it at the pin (`update::listed_at`); an added one through `plan_added_pinned`, which keeps the other templates at the pins they have (`Recording::Update` with those pins) and first checks each version pin against its release (`PinError`, `ApplyError::Pin`). `request.commit` is only the commit the store is opened at. `plan_applying` and `plan_apply` still pin to that commit; the CLI moves to `plan_applying_to`.

## The draft's pins
`Draft.pins` maps a template name to its `TemplatePin`; `templates` stays a list of names. A caller adds a template with `choose_pin` and inserts the result, so the refusal of a never-released template is the same as apply's.
- **Plan (`draft/apply.rs`):** `drafting` gives each template its pin, checks the version pins and records them (`Drafting.pins`); a template without a pin is recorded at the request's commit, as before pins. A moved or deleted release is `PreviewError::Plan(ApplyError::Pin)`.
- **Library changed:** `changed_templates` lists the templates without a pin when the request's commit is not the draft's; `library_changed()` is true only then. A pinned template never changes.
- **Start:** `start_draft` keeps every pin the project holds, commit pins too: applying a draft never moves a template, only `ctxm update` does. A draft moves one by setting its pin (`draft add` at a newer pin).
- **Store:** `draft.toml` keeps format 1 with one `[pins.<template>]` table (`version` only for a version pin, then `commit`), checked as a lock's pin is (`pin_problem`: `InvalidPin`). A pin of a template the draft lacks is not stored, and a table of one is `PinWithoutTemplate` on read. A ctxm of before pins refuses the table as an unknown key.

## Tests
`apply/tests/pinned.rs`, `draft/tests/pinned.rs` (plans at pins, changed templates, a moved release, start) and `pinned_storage.rs` (the stored form and its refusals), over `library/tests/pinned_templates_support.rs`: `coding` released at 2.0 and 2.1-a with unreleased work after, `nix` at 1.0, `lone` never.
