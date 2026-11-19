---
id: REQ-009
title: Several templates per project, and a viewable draft before applying
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-11-18 — "Approve")
release: 0.7
---

# REQ-009: Several templates per project, and a viewable draft before applying

Source: the owner on 2026-11-18, while planning to move their projects onto agent templates:
- "actually why can't we join multiple templates in a project?"
- "yes draft it, afterwards we will have to cleanup templates and migrate to dedicated projects with some. We should
  probably also have a way that we run ctxm to draft the setup and make it viewable and afterwards we could run apply
  or something to actually make it into the project. Does it make sense?"
- Earlier the same day, on a links-only template per project: "We could also make another tools and add them easier
  that way".

## 1. Problem
1. **One template per project.** A second, different template is refused (Leader decision in 0.1, v0.1-plan;
   kept for 0.5 by REQ-005 §2.2: "Keep joining for now [...] revisit after real use"). Real use came: a game project
   needs `godot-game-dev`, and later a `python` template for its check scripts. Today that means a links-only
   template in the library for each project, and a library commit for every tool a project adds.
2. **No way to see the result before applying.** `ctxm apply --dry-run` lists the files and their merge types; the
   web UI's *Preview flattened* lists the entries. Neither shows the files as they will read after merging, with
   which template each part comes from. During template work the Leader applied stacks to scratch folders by hand to
   read the joined files.
3. **No place for a project's own parts.** Project-specific text (the project section of `CLAUDE.md`, a project
   rule file) either sits in a managed file, where agents may not edit it, or needs a template of its own.

## 2. Decisions [DECIDED, owner, 2026-11-18: §2.3–2.5 as stated, the rest as recommended]
1. **Order of several templates:** a project's templates are flattened as if one links-only template linked them in
   the order they were added, with today's rules (ADR-003): a template reached twice is included once; the same
   entry is applied once. *(Recommended.)* Not proposed: an explicit priority per template.
2. **Taking one template out:** `ctxm unapply <template>` re-flattens the remaining templates and writes the
   difference like an update: files only that template wrote get their originals back, files shared with another
   template keep the other's parts, local edits are kept where they merge cleanly. *(Recommended.)*
3. **Where a draft lives [DECIDED, owner, 2026-11-18]:** in the project's `.ctxm/` folder ("it should be stored in
   .ctxm"). Not chosen: ctxm's user data.
4. **How a draft is viewed [DECIDED, owner, 2026-11-18]:** all three, so an agent can preview as well as the owner
   ("It should work also with cli so that an agent is able to preview. This is in addition to the web-ui you
   mentioned with the out additionally"):
   - the CLI prints a resulting file, and the list of files, with each part marked by where it comes from, in plain
     text and in `--porcelain` lines for scripts;
   - the web UI shows each resulting file with every line marked the same way, and its difference to the project's
     current file;
   - `--out <dir>` writes the resulting files to a folder for an editor.
5. **The project's own layer [DECIDED, owner, 2026-11-18]:** "we should also be able to add our stuff on top of the
   preview as it might require to have things that are this project specific". A draft holds the project's own
   files and sections besides its templates; they apply last, on top of every template, and show in the preview
   like a template's parts, marked as the project's own.
6. **From draft to project:** `ctxm apply` with no template name applies the draft, with the same plan, review of
   code-running files and `--dry-run` / `--yes <identifier>` as today. `ctxm apply <template>` keeps working: it adds
   the template and applies in one step. *(Recommended.)*

## 2a. Leader's proposals [APPROVED, owner, 2026-11-18]
1. Commands, following ADR-014: `ctxm draft add <template>`, `ctxm draft remove <template>`, `ctxm draft show
   [--out <dir>]`, `ctxm draft drop`. A draft starts from the project's applied templates, so adding to a managed
   project and starting a new one work the same way.
2. A draft records the templates, the variables and the library commit. When the library changed since, `show` and
   `apply` use the current commit and say so; `apply` shows the new plan and asks again.
3. A draft writes nothing outside `.ctxm/` until `apply`.
4. `ctxm status` and the web UI's project page list every applied template; `ctxm update` updates them all;
   `ctxm update <template>` only that one.
5. The registry lists the project under each of its templates, so `ctxm update --all` reaches it once per template
   change.
6. The lock keeps the list of templates and the history records, per file part, which template wrote it, so
   unapply (§2.2) can tell shared parts apart.
7. The project's own layer (§2.5) is added like a template's file: `ctxm draft add-file <file> --target <path>
   [--merge-type <type>] [--render]`, `ctxm draft remove-file <target>`. Its fragments are stored in `.ctxm/` and
   committed with the project; after apply they stay there as the project's layer.
8. The own layer is managed: after apply, its parts count as written by ctxm (`unchanged` in `ctxm status`), an
   update of a template keeps them on top, and unapplying every template leaves only them. Changing a project's own
   part later goes through a draft again (start, change, preview, apply), so agents never edit managed files.
9. With the own layer a project needs no links-only template in the library for its specifics (e.g. the project
   section of `CLAUDE.md`, a project rule file).

## 3. Constraints [APPROVED, owner, 2026-11-18]
- Existing projects with one template keep working with no migration step; their lock is read as a list of one.
- No change to the `template.toml` format.
- The draft view uses the same rendering and merging as apply: what the draft shows is byte for byte what apply
  writes for the same library commit.
- The data-safety rules of apply hold for every template (review of code-running files, refusals, rollback).

## 4. Acceptance [APPROVED, owner, 2026-11-18]
```gherkin
Scenario: A second template joins a project
  Given a project with godot-game-dev applied
  When the owner applies python, which also links coding
  Then the project lists godot-game-dev and python, coding's files are written once, and python's rule file is added

Scenario: Taking one template out keeps the other's parts
  Given a project with godot-game-dev and python applied, both adding a section to CLAUDE.md
  When the owner unapplies python
  Then python's files get their originals back, and CLAUDE.md keeps godot-game-dev's sections and the owner's edits

Scenario: Draft a setup and read it before applying
  Given an empty project folder
  When the owner drafts game-code and nix and opens the draft
  Then every resulting file is shown with each line marked by the template it comes from
  And nothing outside .ctxm/ was written

Scenario: The project's own parts sit on top
  Given a draft with game-code, and an own CLAUDE.md fragment with a "Project" section
  When the owner previews CLAUDE.md
  Then it shows game-code's sections and the Project section last, marked as the project's own

Scenario: An agent previews from the CLI
  Given a drafted project
  When an agent runs ctxm draft show CLAUDE.md --porcelain
  Then each part of the resulting file is printed with the template, or the project's own layer, it comes from

Scenario: Applying the draft writes what was shown
  Given a drafted project
  When the owner runs ctxm apply and confirms the plan
  Then the written files equal the draft's files, and the draft is gone

Scenario: The library changed after drafting
  Given a draft made at one library commit, and a later commit changing one of its templates
  When the owner applies the draft
  Then the plan says the library changed, shows the current result, and asks again
```

## 5. Out of scope
- Cleaning up the agent templates (project templates such as `ctxm-dev`, `godot-game-dev` becoming drafts or staying)
  and moving the owner's projects onto them: the owner's next step after this requirement, in their own projects.
- A project template that a draft can be saved as (a draft turned into a library template): later, if needed.
- Drafts shared between machines or users (the hosted server).

## 6. Amendment 1 [owner, 2026-11-18, answers to the Leader's milestone-1 questions]
1. **Updating one template alone (§2a.4): open.** The owner: "Wouldn't that call for versioning? We could have our
   templates have a history with versioning being just a simple increment like 6. When we would introduce changes it
   would make it into an unversioned snapshot which we would have to make into a version manually. We would probably
   need some library status command to print status and warning that some templates have unversioned changes."
   Until this is settled, `ctxm update` moves every template together (as built).
2. **A held file of a template taken out [DECIDED]:** "a" — the template always leaves the project; a file only it
   wrote that the owner edited or deleted stays as the owner left it and is no longer managed; the template's parts
   never come back on a later update. Replaces 0.6's "a held file keeps its template listed" for taking one template
   out of several.
3. **Conflicts at a section boundary: open.** The owner: "Don't we have application order? I would imagine that we
   could have in our template/project an order to apply changes. This would mean that manual edit was one of the
   sections and it would just reset compilation".
4. **`ctxm unapply --template <name>` [DECIDED]:** "ok".
- 2026-11-18: §6.1 settled by REQ-010 (approved for 0.8): until then `ctxm update` moves every template together.
- 2026-11-18: §6.3 settled [DECIDED, owner]: "3" — neither a capture step nor a merge change in 0.7; a direct edit
  at a section boundary stays a reported conflict the owner resolves by hand. The project's own layer remains the
  way to keep project text that rebuilds cleanly.
- 2026-11-18: §6.2 extended to drafts [DECIDED, owner]: "It should come off a draft list" — a template a draft drops
  also always leaves the project when the draft is applied; a file only it wrote that the owner edited or deleted
  stays as the owner left it and is no longer managed (same rule as `ctxm unapply --template`).
- 2026-11-19: known limit kept for 0.7 [DECIDED, owner, "Keep for 0.7"]: unapplying every template stops safely
  (nothing written) when a rendered own part uses a template's default value the project never set; the RC record
  names it, and 0.8 (REQ-010, versions) fixes it.
