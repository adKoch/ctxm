# The `ctxm` command line

`ctxm --help` and `ctxm <command> --help` describe every command; this page holds what `--help` cannot: the exit
codes, the library location, and the `--porcelain` format. Keep them in agreement (an end-to-end test compares the
exit codes).

## Commands now
| Command | Does |
|---|---|
| `ctxm apply <template>[@<version>] [-p <preset>]... [--commit <id>] [--var <name>=<value>]... [--dry-run \| --yes <identifier>]` | shows what applying the template instance (its latest version, `<version>`, or pinned to the library commit `<id>`, with optional `-p`/`--preset` or quoted `<template>(p1,p2)[@<version>]` shorthand) to the project changes, asks, then writes the files and `.ctxm/` all or nothing; on a project with templates, adds it to them (below) |
| `ctxm apply [--var <name>=<value>]... [--dry-run \| --yes <identifier>]` | with no template, applies the project's draft (`ctxm draft`): without `--var` it writes exactly what `ctxm draft show` showed; a `--var` value joins the draft's values for this apply and is not saved to the draft. Reviewed and asked as an apply (below) |
| `ctxm templates` | lists the library's templates, sorted |
| `ctxm show <template>[@<version>] [-p <preset>]... [--var <name>=<value>]...` | prints the template (as of `<version>` when named) flattened entries in apply order, with target (format-2 targets rendered with defaults, presets and `--var` values, or marked `(unrendered)` when a variable is unfilled), merge type and source, then its versions, latest first (or `unreleased`) |
| `ctxm status` | names the applied templates with their commits, in the order they were added (a version pin as `coding@2.1-b`, a commit pin as the bare name beside its commit), then the version warnings (below), and lists each managed file (in a project with several templates, or with its own layer, followed by the templates it belongs to and `the project's own` last, as in `CLAUDE.md (game-code, nix, the project's own)`) as `conflicted` (an update left a conflict that `ctxm resolve` has not marked done; shown whatever is on disk), `unchanged`, `modified`, `missing` (deleted locally) or `unreadable` (a symlink, which ctxm never follows, or a folder; the reason follows); exits 2 while a file is conflicted, else 0; exits 1 when a version's release moved or is gone |
| `ctxm resolve <file>` | marks a conflicted file done once you fixed it: `<file>` is the path as `status` lists it. Refused (exit 1, nothing written) while the file still holds a conflict marker ctxm wrote (a `<<<<<<< ours` line, or a line ending with `\|\|\|\|\|\|\| original` or `>>>>>>> theirs`, as at the end of a file without a final newline; the error names the line), for a file that is not conflicted or not managed, and for one that cannot be read (a symlink). A conflicted file that is missing can be resolved. Only `.ctxm/ctxm.lock` changes; exits 2 while other conflicts are left, else 0 |
| `ctxm diff [--local \| --incoming] [<file>]` | prints a unified diff from what ctxm wrote (`a/<path>`) to what is on disk (`b/<path>`, or `/dev/null` for a deleted file), for every changed managed file or only `<file>` (a path relative to the project); nothing for unchanged files. `--local` is the default. `--incoming` prints what `ctxm update` would change on disk instead (below) |
| `ctxm diff --original <file>` | prints the file's stored original, as it was before the first apply (`a/<path>`), against the file on disk (`b/<path>`, or `/dev/null` when deleted): what `ctxm unapply --take-original <file>` gives back. A file ctxm created has no original (exit 1). Only the content is compared, not the executable flag |
| `ctxm unapply [<file> \| --template <name> [-p <preset>]...] [--take-original] [--dry-run \| --yes <identifier>]` | takes the project's templates out (or only `<file>`, or only the template instance `<name>` of several, selecting presets with `-p`/`--preset` or quoted `<name>(p1,p2)`), giving the original files back with your edits kept where they merge cleanly; reviewed and asked as an apply (below) |
| `ctxm update [<template>[@<version>] [-p <preset>]... [--commit <id>]] [--var <name>=<value>]... [--dry-run \| --yes <identifier>]` | brings the library into the project, keeping local edits: every template instance to its latest version, or only the named instance (to its latest, to `<version>`, or pinned to the library commit `<id>`, selecting presets with `-p`/`--preset` or quoted `<name>(p1,p2)[@<version>]`); reviewed and asked as an apply (below) |
| `ctxm update --all <template> [--var <name>=<value>]... [--dry-run]` | updates every project on this machine that uses the template, one after the other, each reviewed and asked; stops at the first one left with conflicts (below) |
| `ctxm template new <name> [--description <text>]` | creates a local template with no files yet, as one library commit (below) |
| `ctxm template add <name> <file> --target <path> --merge-type <type> [--render] [--as <path>]` | adds a file to a local template, its content read from `<file>`, as one library commit; marks it when it can run code (below) |
| `ctxm template add <name> <folder> [--merge-type <type>] [--render]` | adds every file of `<folder>` to a local template, each targeted at its path in the folder with its format's merge type, as one library commit; marks what can run code (below) |
| `ctxm template release <name> <version> [--dry-run \| --yes <identifier>]` | shows what changed in a local template since its latest version (every file for a first release), asks, then commits its released `template.toml` and tags that commit `<name>@<version>`; a version it has is refused, and a tag never moves (below) |
| `ctxm draft add <template>[@<version>] [-p <preset>]... [--commit <id>]`, `draft remove <template> [-p <preset>]...` | adds a template instance (with optional `-p`/`--preset` or quoted `<name>(p1,p2)[@<version>]`), pinned to its latest version, `<version>` or the library commit `<id>`, at the end of the project's draft, or takes one out; starts the draft from the project's setup when there is none. Writes only `.ctxm/draft/` (below) |
| `ctxm draft add-file <file> --target <path> [--merge-type <type>] [--render]`, `draft remove-file <path>` | adds a file of the project's own to the draft, its content read from `<file>`, or takes one out (below) |
| `ctxm draft set-var <name>=<value> [--template <name> [-p <preset>]...]`, `draft remove-var <name> [--template <name> [-p <preset>]...]` | sets a value for a template variable on the draft (project-wide by default, or scoped to one template instance with `--template` and optional `-p`/`--preset`), or takes it out; starts the draft from the project's setup when there is none (below) |
| `ctxm draft show [<file> \| --out <dir>]` | lists every file applying the draft would write, or shows `<file>` with each line marked by where it comes from, or writes the result into `<dir>`; writes nothing in the project (below) |
| `ctxm draft drop` | throws the draft away; the project and its applied setup stay as they are |
| `ctxm library init` | creates the library: a git repository with `local/templates/`, `local/fragments/` and one commit; refuses, changing nothing, if the location is not an empty or missing folder |
| `ctxm library status` | lists what the library says about its versions, one line per finding, templates in name order (below); exits 0 whenever the library was read, whatever it lists; reads only |
| `ctxm config library [<path>]` | stores the library path in `~/.config/ctxm/config.toml`, keeping every other key and comment, and replaces the file all or nothing where its content lives; without a path prints the stored one (below) |
| `ctxm serve [--port <n>]` | starts the local web UI and its API on `127.0.0.1` only (port 7400 by default, `0` picks a free one) and prints its address with this start's token, `http://127.0.0.1:<port>/#token=<64 hex digits>`; runs until stopped (Ctrl-C). Opens no browser (below) |
| `ctxm version` | prints the version, exactly as `ctxm --version` (and `-V`) does; needs no library, config or project, takes no arguments and writes nothing |

Global options: `-C <dir>` (act as if started in `<dir>`, like `git -C`), `--porcelain`.

`status` and `diff` act on the project in the current directory (or `-C <dir>`) and only read: they write nothing,
`.ctxm/` included. A folder without `.ctxm/ctxm.lock` is not managed by ctxm: both (and `resolve`) say so and exit 1. A lock that
cannot be read or a `rendered` copy missing from `.ctxm/` is an error that names it; nothing is guessed. Every command
that reads the lock refuses one whose template pin is no commit id (a branch, a tag, `HEAD~1`, fewer than 4 or more
than 40 hex digits) or holds a version outside the grammar, naming the template, and writes nothing. Only the content
counts as a change, not the executable bit. `diff` exits 1 after printing the other files' diffs when a managed file
cannot be read, and prints `Binary files ... differ` for content that is not UTF-8.

A commit pin the library cannot open (a commit it does not hold, a tag object's id among them, or digits several
commits start with) is refused where it is read: one asked for with `--commit` (`apply`, `update`, `draft add`), and
one the project recorded wherever a plan reads the project at it: `apply` adding a template, `update <other>` while
this template keeps its pin, `draft show`, `apply` of the draft, and `unapply --template` (the first template left).
A pin that moves (`update` of that template, or of every template) is not opened at its old commit. The refusal is
exit 1 with nothing written, on one line that starts `` template `<name>`: `` and shows the commit escaped and, past
64 printed characters, cut with `...`. A commit asked for with `--commit` gets the advice to name a commit by its id,
or to use more digits; one the project recorded (in its lock or its draft) gets `the project pins the template to
the commit ...` and the advice to restore that commit from a copy of the library, or to write the pin with more
digits. `status` is not refused: it lists the files and leaves the version warnings out with a note (`ctxm status`:
version warnings, below).

The examples below come from one session with ctxm 0.8.0: a library at `/home/me/library` with the templates `coding`
and `python`, and a project in `/home/me/game`. They follow the session in the order of this page; where a step on
the library came before or in between, the example says so. To keep them short, commit ids and plan identifiers are cut
(`4f7cf1d…`), the `library: ...` note that every command opening the library prints first on stderr is left out (the
`ctxm config library` example shows it), an answer typed at a question is shown after it, and `...` marks lines, or
the end of a line, left out.

### `ctxm apply`
Applies a template instance from the library's `local/` section, to the project in the
current directory (or `-C <dir>`). `-p`/`--preset` selects one or more presets (comma-separated or repeated; later
wins), or pass quoted `<template>(p1,p2)[@<version>]` shorthand (combining both, empty lists, or duplicates is refused).
Multiple instances of the same template with distinct preset combinations (order is significant) can be applied to one
project; their canonical label is `<template>(p1,p2)` in status, reviews and porcelain (plain `<template>` without
presets). `--var name=value` sets a variable (repeat it; a later one wins), scoped to that instance when a template is
named.
The template is applied at its latest version; `<template>@<version>` applies that version and `--commit <id>` pins it to
that library commit (4 to 40 hex digits, never a branch, a tag or a revision; the lock records the full id). A template
never released is applied only with `--commit`; without it, a version the template has no release of, a commit the
library lacks or one the template is not in, a version with `--commit`, `--commit` without a
template and a name the library refuses (a path, an absolute path) are refused with exit 1 and nothing
written. A name is read with a version only when what follows its last `@` is a version. A commit pin of an unreleased template goes through the same review and question.
1. **Review**, on stdout: `apply template <name> (commit <c>, source local)` (`<name>@<version>` for a template
   pinned to a version, `<c>` then its release's commit), then one line per target file: `create`, `modify`, `unchanged` (managed from now on as it is) or `skip` (every fragment was skipped, the file
   is left alone and not managed), the path and the merge type, `EXECUTABLE` for a file written executable. Under each
   created or modified file that can run code (executable, a script, `.envrc`, `.mcp.json`, `.claude/settings.json`
   or `settings.local.json`, anything in `.git`) a `!! CAN RUN CODE: <reasons>` line; under a file with a skipped
   fragment a `warning:` line. When no file would be managed it says so: the template is still recorded. Then how
   many changes can run code, and `plan <identifier>`.
2. **Question**, on stderr: `Apply? [y/N/d=show diff]`, answered on stdin. `y` (or `yes`) writes; `d` prints the
   diff (as `ctxm diff`: from the file now, `a/<path>` or `/dev/null`, to what will be written, `b/<path>`) and asks
   again; Enter, `n`, any other answer and the end of the input write nothing and exit 3. If the project changed
   while the question waited, nothing is written (exit 1).
3. **Write**: the files, then `.ctxm/` (the lock with the template, its commit and the values, the copies), all or
   nothing; `Applied template <name> at commit <c>: <n> managed files.` (`<name>@<version>` for a version pin).
   Then the project's absolute path is added to the registry under the template (below), so
   `ctxm update --all` reaches it. A registry that cannot be read refuses the apply before the
   question, with nothing written; so does a missing home directory (no `HOME` and no absolute
   `XDG_DATA_HOME`: the error says to set one). A registry that cannot be saved after the write is exit 1:
   the `Applied template ...` line (or `applied` record) is printed first, then the error says the project was not
   registered.

`--dry-run` prints the review and writes nothing. `--yes <identifier>` writes without asking only when the plan is
the one that identifier names; if anything changed since the dry run (the library's commit, a project file, a value)
it is refused with exit 1 and nothing is written; the refusal shows the identifier escaped and, past 64 printed
characters (an escape counts as the characters it prints), cut with `...`. A project where the template is
already applied is refused with a pointer to `ctxm update`; a variable name the core refuses (not an identifier, or
reserved) is named. All refusals exit 1 and write nothing.

Applying version 1.0 of `coding` to an empty project:
```
$ ctxm apply coding@1.0
apply template coding@1.0 (commit 4f7cf1d…, source local)
create     CLAUDE.md (markdown-merge)
create     rustfmt.toml (toml-merge)
No change can run code.
plan 1015de34…
Apply? [y/N/d=show diff] y
Applied template coding@1.0 at commit 4f7cf1d…: 2 managed files.
```

**Adding a template.** On a project that has templates, `ctxm apply <template>` adds the template at the end of
the project's list, and the templates the project has keep the pins they have: they are joined in the order they were
added, and each file is merged with the project's version as by `ctxm update` (below), so your edits and the other
templates' parts of a shared file stay. The review's second line names them all: `templates <a>, <b>, all at commit
<c>: each file is merged with the project's version` when every template is a commit pin at that commit, else
`templates <a>, <b>, each at its pin (<a>@<version>, <b> (commit <c>)): ...` (`templates <a>, <b>, then the
project's own, ...` when the project has its own layer, which stays on top); the files have the update's words
(`drop`, `keep`), and a file left conflicted has `CONFLICT` with a line naming every such file. After the write,
`Applied template <name> at commit <c>: <n> managed files.` (`<name>@<version>` for a version pin), then the
conflicted files with a pointer to `ctxm resolve`; **exit code 2** when any is left. The project is
registered under the added template.

Adding `python`, never released, to that project. Without `--commit` it is refused (exit 1); the error goes on to say
to name a library commit with `--commit <id>`. With a commit it is pinned there, and `coding` keeps its version:
```
$ ctxm apply python
error: template `python` was never released; release it with `ctxm template release` or name a library commit ...

$ ctxm apply python --commit 62eddc65 --dry-run
apply template python (commit 62eddc6…, source local)
templates coding, python, each at its pin (coding@1.0, python (commit 62eddc6…)): each file is merged with ...
modify     CLAUDE.md (markdown-merge)
unchanged  rustfmt.toml (toml-merge)
No change can run code.
plan a987ee46…
Dry run: nothing was written. To write exactly this plan, run the same command with `--yes a987ee46…` instead ...
```

**Applying the draft.** `ctxm apply` with no template name applies the project's draft (`ctxm draft`, below): its
templates in its order, each planned at its pin (`draft add`, below; a template without a pin, from a draft made
before pins, at the library's current commit), its values and the project's own files on top, planned as `ctxm
draft show` previews it: without `--var` the files written are byte for byte the ones it showed. `--var
name=value` joins the draft's values for this apply, a later one winning and a `--var` beating the draft's value;
the plan, its identifier and the lock hold them, the files and the identifier then differ from the preview's, and
`apply` never writes `draft.toml`. The review: `apply the draft (commit <c>, source local)` when every template is a
commit pin at the library's current commit `<c>`, else `apply the draft (<a>@<version>, <b> (commit <c>), source
local)`; then `template <a>` or `templates <a>, <b>`, followed by `, then the project's own` when the draft has own
files, and the pins as when adding a template: `, all at commit <c>: each file is merged with the project's
version`, or `, each at its pin (<a>@<version>, <b> (commit <c>)): ...`; `values: <name>=<value>, ...` when the
draft or `--var` gives values (quoted as `ctxm draft` prints them, below); `The library changed since the draft was
made at commit <old>: planned at commit <c>.` when the library moved since and a template follows it
(has no pin); then the files, marks, conflicts, count and `plan <identifier>` as when adding a template (a
file a dropped template or own file leaves behind has the line `kept as it is; no longer managed`, as in
`ctxm draft show`). The question, `--dry-run` and `--yes <identifier>` are
an apply's; without `--var` the identifier is the one `draft show --porcelain` prints in its `draft` record. A
`--yes` identifier whose plan changed since it was shown (the library, a project file, the draft or a `--var` value
moved) is refused with exit 1 and nothing written, saying `the plan changed since ...`; when the library moved since
the draft was made, it names the commit it is planned at now: for a template that follows the library `(the library
moved since the draft was made: it is planned at commit <c> now)`, and when every template is pinned `(the library
has a new commit since the draft was made, now <c>: every template of the draft is pinned, so it reads nothing new,
but a plan's identifier holds the commit it is planned at)`; with `--var` it names the values it is planned with
(`It is planned with the `--var` values <name>=<value>, ...: run `ctxm apply --dry-run` again with the same `--var`
...`). After the write the draft is gone, `.ctxm/own.toml` and `.ctxm/own/` hold the project's own files (the lock
marks the files they write with `.`), and it prints `Applied the draft at commit <c>: templates <a>, <b>, then the
project's own; <n> managed files.` (`at <a>@<version>, <b> (commit <c>)` in place of `at commit <c>` as in the
review's heading), then the conflicted files as above (**exit code 2** when any is left). The project is
registered under each of its templates and leaves the registry of a template the draft took out. Refused with exit 1, nothing written: no draft
(name a template, or make a draft with `ctxm draft add <template>`), a draft without templates, a `--var` name
that is not an identifier or is reserved (`` `--var <name>` is refused: ...``).

In between, `coding` was updated to 2.0, and `python` was released as 1.0 (linking `coding@1.0`) and updated to it,
then released as 1.1 (linking `coding@2.0`). With `coding@2.0` and `python@1.0` applied, a draft that sets
`test_command=cargo nextest run`, applied with a `--var` for this apply only (the clash warning is explained under
`ctxm status`, below):
```
$ ctxm draft set-var test_command="cargo nextest run"
...

$ ctxm apply --var test_command="cargo test" --dry-run
apply the draft (coding@2.0, python@1.0, source local)
templates coding, python, each at its pin (coding@2.0, python@1.0): each file is merged with the project's version
values: test_command=cargo test
warning: `coding@2.0` and `coding@1.0` both write 2 entries; `coding@1.0`, linked later, is used; ...
...
modify     CLAUDE.md (markdown-merge)
unchanged  rustfmt.toml (toml-merge)
unchanged  docs/review.md (replace)
No change can run code.
plan b6c4cecd…
...
```

### `ctxm update`
Updates the templates applied to the project in the current directory (or `-C <dir>`). Without a template name every
template moves to its latest version, a template never released to the library's current commit. `ctxm update <template>` moves only that template instance, to its latest; `<template>@<version>` to that version
(an older one is a **downgrade**); `<template> --commit <id>` pins it to that library commit (4 to 40 hex digits,
never a branch, a tag or a revision; the lock records the full id). Select a preset instance with `-p`/`--preset` or
quoted `<template>(p1,p2)[@<version>]`; a bare template name targets the plain instance if applied, otherwise refuses
listing the applied preset instances and `-p`/`--preset`. With a template named, `--var name=value` scopes to that
instance; without one it updates project-wide values. The others keep their pins. A name is read with a version only when what
follows its last `@` is a version. A version with `--commit`, a version the template has no release of, a commit the
library lacks, a template not applied, `--commit` without a template, and a template with `--all` are refused with
exit 1; nothing is written. Each managed file is merged three ways: what ctxm wrote
last time is the base, the file on disk is yours, the new render is the template's. Your edits stay; the template's
changes arrive; where both changed the same lines the file gets both sides between `<<<<<<< ours`, `||||||| original`,
`=======` and `>>>>>>> theirs`. `--var name=value` overrides a value the project recorded, and is kept for later
updates.
1. **Review**, on stdout, as an apply's: `update template <name> (commit <old> -> <new>, source local)` (with
   several, `update templates <a>, <b> (...)`; with one template named, only that one), then, when a template moves
   between versions or commits that the heading does not say, one line each: `  template <name>: <name>@<version>
   -> <name>@<version>`, a commit pin written `<name> (commit <c>)`, ending `!! DOWNGRADE` when the version is older
   (porcelain: `mark <name> downgrade` after `plan`). Then one line per file with the apply's words and marks, and
   also `drop` (the template no longer has the file and you never edited it: removed when ctxm created it, restored
   to how it was otherwise) or `keep` (the template no longer has it but you edited or deleted it: left as it is),
   each with a line saying so. A file the update leaves conflicted has `CONFLICT` after its merge type, and a line
   names every such file. Then how many changes can run code, and `plan <identifier>`.
2. **Question**, the apply's, with the same answers, diff and exit code 3.
3. **Write**, all or nothing: `Updated template <name> to commit <c>: <n> managed files.` (`Updated templates <a>,
   <b> ...`), then the conflicted files with a pointer to `ctxm resolve`. **Exit code 2** when any file is left
   conflicted (new or not resolved yet).

In the same project, moving `python` alone to its latest version, while `coding` stays at 2.0:
```
$ ctxm update python --dry-run
update template python (commit 5df6bf1… -> 5e5a1e9…, source local)
  template python: python@1.0 -> python@1.1
modify     CLAUDE.md (markdown-merge)
unchanged  rustfmt.toml (toml-merge)
unchanged  docs/review.md (replace)
No change can run code.
plan b1ffd2f5…
Dry run: nothing was written. To write exactly this plan, run the same command with `--yes b1ffd2f5…` instead ...
```

Moving `coding` back to an older version is marked, and the file only 2.0 has is dropped:
```
$ ctxm update coding@1.0 --dry-run
update template coding (commit e9f6599… -> 4f7cf1d…, source local)
  template coding: coding@2.0 -> coding@1.0  !! DOWNGRADE
unchanged  CLAUDE.md (markdown-merge)
unchanged  rustfmt.toml (toml-merge)
drop       docs/review.md (replace)
           no longer in the template: removed (ctxm created it)
No change can run code.
plan b86a50f0…
...
```

With nothing new (the same commit and values, no file to change) it prints `Template <name> is up to date at commit
<c>: nothing was written.` (`Templates <a>, <b> are up to date ...`) and does not ask. A project applied by ctxm 0.7
that has a rendered own part is not up to date once: the update writes the templates' defaults into its lock
(`ctxm unapply` needs them), with every file `unchanged`. `--dry-run` and `--yes
<identifier>` work as for `apply`. A folder without `.ctxm/ctxm.lock`, a history that names no template, and a
template the library no longer has are refused with exit 1; nothing is written.

`ctxm diff --incoming [<file>]` makes the same plan and prints its diff, the one `d` shows: from each file now
(`a/<path>`, or `/dev/null` when it does not exist) to after the update (`b/<path>`, or `/dev/null` when removed),
conflict markers included. `<file>` is a managed file or a target of the template. It writes nothing, exits 0, and
refuses what `update` refuses.

### `ctxm unapply`
Takes the templates applied to the project in the current directory (or `-C <dir>`) out of it, all of them in one
plan, from `.ctxm/` alone: no library is opened. Each managed file is merged three ways to give the original back:
what ctxm wrote last is the base, the file on disk is yours, the stored original is the target. Your edits where no
template wrote stay; a Markdown file has the templates' sections taken out one by one. `ctxm unapply <file>` does
this for one managed file only: the others stay managed and the project stays registered, until the template's last
managed file is given back (by any request): then the template leaves the project as with `ctxm unapply`.
1. **Review**, on stdout, as an apply's: `unapply template <name> (commit <c>, source local)` (with several,
   `unapply templates <a>, <b> (...)`: they share one commit; or `unapply <file> (template <name>, ...)`), then one
   line per file: `restore` (written back to the original, with your edits; it
   gets the original's executable flag unless you changed the flag after the apply), `remove` (ctxm created it and
   you never edited it), `unchanged` (already as the unapply leaves it) or `keep`, with the merge type and
   `EXECUTABLE` for a file left executable, `EXECUTABLE BIT REMOVED` for a restore that clears the bit (also with
   `--take-original`). A restored file that can run code is marked `!! CAN RUN CODE`. A kept
   file has a line saying why: `kept as it is: your edits conflict with removing the template's part` or `...: you
   deleted the file` (its original stays in `.ctxm/` and the file stays managed), or `...: the template created the
   file and you edited it` (no longer managed). Then how many changes can run code, and `plan <identifier>`.
2. **Question**, the apply's, with the same answers, diff (`d`) and exit code 3; `--dry-run` and `--yes
   <identifier>` work as for `apply` (a changed project file refuses the identifier).
3. **Write**, all or nothing. Every unapply, of the template or of one file, also removes the folders the apply (or
   an update) created for the files it gives back, once no managed file is left in them and they are empty; a
   folder you had, or put a file of your own into, stays (a history written before ctxm recorded folders, lock
   version 3 or older, leaves every folder). When the templates leave the history (no file of them is left
   managed), `Unapplied template <name>: nothing of ctxm is left in the project.` (`Unapplied templates <a>, <b>:
   ...`): the lock, the stored copies, the project's own layer and the `.ctxm/` folder are gone, and the project
   is taken out of the registry. The project's own parts (applied from a draft) stay in their files as plain text:
   a file they write is given back to its original with the own part on it, a file only they write stays as it
   is. A rendered own part stays as it was last rendered: a variable only a template's default fills keeps that
   default (the lock keeps the templates' defaults for such a project, in `[defaults]`), under the project's own
   values. Otherwise `Unapplied <n> files; template <name> still manages <m> files.`, naming the templates a kept
   file still lists (`templates <a>, <b> still manage ...`); the project leaves the registry under the others. A
   file kept with its
   original is named (`<n> file kept with the original in .ctxm/: <files>.`) with how to finish it: `ctxm diff
   --original <file>` shows the original; `ctxm unapply --take-original <file>` takes it back as it was, or settle
   the file and run `ctxm unapply <file>`. Either finishes the template when it was its last file. Kept files do not
   change the exit code (0).

`ctxm unapply --take-original <file>` gives one file back exactly as its original was before the first apply,
content and executable flag (unknown for a history written before ctxm recorded the flag: the file keeps its own),
discarding your edits to it; reviewed and asked as above, then the file leaves the history (and the template with
it when it was the last managed file).

**Taking one template out.** `ctxm unapply --template <name> [-p <preset>]...` (or quoted `<name>(p1,p2)`) takes only
that template instance out of a project with several; the others stay. A bare template name targets the plain instance
if applied, otherwise refuses listing the applied preset instances and `-p`/`--preset`. The project stays registered
under the bare template name while another instance of that template remains applied, and leaves the registry once its
last instance is removed. The library is opened at the commit the others are pinned to (not its current one), and
they are joined again without it, as an update joins them: a file only that template wrote gets its original back
(`restore`, `remove`, `unchanged` or `keep`, as above; a file you edited so its original cannot come back, or
deleted, is kept as you left it and is no longer managed: its line says `kept as it is; no longer managed`, and the
template's part in it stays as plain text; a kept file the template that stays dropped and you edited or
deleted is held, still managed, and its line gives `update`'s note, `no longer in the template: kept as it is
(edited or deleted here)`), a file another template also writes keeps that template's parts and your edits
(`modify`, or `CONFLICT` where your edits touch the part taken out, as an update leaves it). The review starts with
`unapply template <name> (commit <c>, source local), keeping template <other>`; the question, `--dry-run` and
`--yes <identifier>` are as above. After the write, `Unapplied template <name>: the project no longer uses it;
<n> managed files left.`, then the conflicted files with a pointer to `ctxm resolve`; **exit code 2** when any is
left. The template always leaves the lock, so a later update never writes its parts again. The project leaves the
registry under that template. On the project's only template, `--template` is the same as `ctxm unapply`.
`ctxm unapply <file>` gives the file back as above whichever templates write it; a template left without a managed
file leaves the project.

Refused with exit 1, nothing written: a folder without `.ctxm/ctxm.lock`, a history that names no template, a
template the project does not have (`--template`), a file the history does not list, a file an update left
conflicted (resolve it first: the error names `ctxm resolve <file>`), `--take-original` for a file ctxm created (it
has no original) or without a file, and, when a template would leave the history, a registry that cannot be read or
found (as for `apply`), and, for `--template`, a template left pinned to a version whose release names another
commit now, or none (the error names the template, the version and the commits, and says to put the tag back). So is
taking every template out of a project applied by ctxm 0.7 whose own part reads a template's default: its lock
keeps no defaults, the error is the render's (`undefined value`, naming the own part at `.ctxm/own/<file>`), names
the variables, and says to run `ctxm update` first, which records them (the update shows every file `unchanged` and
writes the lock), then unapply again. The update needs the project's templates in the library, so the error also
says to bring back any template the library no longer holds (`ctxm status` names each template and its commit), or
to point ctxm at the library that holds it: `ctxm config library <path>`, or `CTXM_LIBRARY`, which wins while it is
set. Taking out with `--template` the template whose default a part reads, while others stay, is refused too: the
error names the variables nothing fills once it is out, says to set them on a draft first (`ctxm draft set-var
<name>=<value>`, then `ctxm apply`), and gives the default each had, read at the pin the project records for the
template, which keeps the text as rendered. A registry that cannot be saved after the write is exit 1: the summary
(or `unapplied` record) is printed first, then the error says the project is still listed.

### `ctxm update --all <template>`
Runs `ctxm update` in every project the registry lists under `<template>`, in path order, as `ctxm -C <project>
update` would: the same review (after a `project <path>` heading), question, write and messages, `--var` and
`--dry-run` included. Before each update it checks the project:
- a folder that no longer exists is flagged `missing` and skipped; one without `.ctxm/ctxm.lock` is flagged
  `not-managed`, and one whose history names another template (or none) `not-using`. Flags are not errors. A
  project with several templates, this one among them, is reached once and updated with all its templates
  together, as `ctxm update` in it would (`update templates <a>, <b> (...)`), whichever of them `--all` names.
- a project inside a git working tree with uncommitted changes under it (tracked files changed, or untracked files
  git could not give back) gets `warning: this project has uncommitted changes in git ...` after its review, before
  its question. Untracked files inside a `.ctxm/` folder do not count: committing `.ctxm/` is your choice.

Each project is asked on its own; an answer other than `y` leaves that project alone and goes on to the next. The
run **stops** at the first project left with conflicts (as `ctxm update` would exit 2 there, also when nothing new
came but old conflicts are not resolved) or failing with an error (printed as `error: ...`); the projects after it
are not touched. A dry run never stops. Last comes a summary, one line per registered project: `updated`,
`up-to-date`, `reviewed` (dry run), `declined`, `conflicts`, `missing`, `not-managed`, `not-using`, `failed` or
`not-done` (not reached). Exit code: 1 after a failure, 2 when stopped at conflicts, 3 when a project was declined,
else 0. A template no project is registered for prints that there is nothing to update.

Refused with exit 1, nothing written: a template the library does not have, `--all` with `--yes` (a plan
identifier names one project's plan), and a registry that cannot be read.

The **registry** is `~/.local/share/ctxm/registry.toml` (`XDG_DATA_HOME` replaces `~/.local/share`): the user's data
on this machine, outside the library, so it is never committed, shared or synced. It holds only absolute project
paths per template name, no history; `ctxm apply` adds to it, `ctxm unapply` takes a project out once its template
leaves the project's history. A project with several templates is listed under each of them; taking one template
out (`ctxm unapply --template <name>`) removes it from that template's list only. It is replaced whole on each change (written beside it, then renamed), so it is never
left half written. A registry ctxm cannot read (another format version, an unknown key, a relative path, not TOML)
is an error naming the file; fix or remove it. Without `HOME` and an absolute `XDG_DATA_HOME`, `apply`, `unapply`
(when the template leaves the project) and `update --all` cannot find it and say to set one of the two
(`CTXM_LIBRARY` does not help here).

### `ctxm template new` and `ctxm template add`
Write a template in ctxm, in the library's `local/` section. Each command is one commit on the library's checked-out
branch, made from the library as it was when the command started.
- `template new <name> [--description <text>]` creates `local/templates/<name>/template.toml` with the description
  (Markdown), if given, and no entries: `Created template <name> at commit <c>.` Without a description the file is
  empty, and the template is still created.
- `template add <name> <file> --target <path> --merge-type <type> [--render] [--as <path>]` appends one entry to
  the template; its other entries, description and variables stay as they are. The content is `<file>` (relative
  to the current directory, or `-C <dir>`), the only file ctxm reads; it is stored at
  `local/fragments/<name>/<path>`, where `<path>` is `--as` or the file's name, executable when `<file>` is.
  `--target` is where an apply writes it in a project, `--merge-type` how it merges, one its target's format
  offers (any target: `replace`, `skip-if-exists`; plain text: `append`, `prepend`, `append-unique`; Markdown:
  `markdown-merge`, `markdown-replace`; TOML: `toml-merge`, `toml-override`; JSON (`.json`): `json-merge`,
  `json-override`), `--render` fills the template's variables in. The output names the entry:
  `add        <target> (<merge type>[, rendered][, EXECUTABLE]) from <fragment>`, under it a
  `!! CAN RUN CODE: <reasons>` line when the file can run code (the reasons of an apply's review: executable, a
  script, `.envrc`, `.mcp.json`, `.claude/settings.json`, anything in `.git`), then
  `Changed template <name> at commit <c>.`
- `template add <name> <folder> [--merge-type <type>] [--render]` appends one entry per file of `<folder>`, at any
  depth, in the order of their paths, in one commit. Each file is stored at `local/fragments/<name>/<path>` and
  targeted at `<path>`, its path in the folder (`kit/.claude/settings.json` gives `.claude/settings.json`). A
  Markdown, TOML or JSON file gets its format's merge type (`markdown-merge`, `toml-merge`, `json-merge`); any other
  file gets `--merge-type`, `replace` if not given. `--render` applies to every file; `--target` and `--as` are
  refused, as they place one file. The output has an `add` line (and its marks) per file, then one
  `Changed template ...` line.

The session began with the library: `coding` was made with `template new`, then `template add` for each of its
two files (the second left out):
```
$ ctxm template new coding --description "Coding conventions"
Created template coding at commit c6bdc15….

$ ctxm template add coding kit/CLAUDE.md --target CLAUDE.md --merge-type markdown-merge --render
add        CLAUDE.md (markdown-merge, rendered) from coding/CLAUDE.md
Changed template coding at commit c1e4964….
...
```

The command line has no command for a template's variables or its links. You write them in its `template.toml` and
commit it in the library, or use the web UI (`ctxm serve`): its template editor sets variables, and Compose writes a
link for each source it follows (`web-ui.md`). Here a variable was then added by hand. `[variables]` holds each
variable with its default, and a fragment added with `--render` reads it as `{{ <name> }}`:
```
$ cat ~/library/local/templates/coding/template.toml
[template]
description = "Coding conventions"

[variables]
test_command = "make test"

[[entry]]
fragment = "coding/CLAUDE.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
render = true

[[entry]]
fragment = "coding/rustfmt.toml"
target = "rustfmt.toml"
merge-type = "toml-merge"

$ cat ~/library/local/fragments/coding/CLAUDE.md
## Coding
Run `{{ test_command }}` before every commit.
```

A link is an entry that holds `link` alone, naming a template, with or without a version; its entries are joined in
at that place. Any other key beside `link` (`fragment`, `target`, `merge-type`, `render`) is refused: the template
cannot be read (`` a `link` entry takes no other key ``). `python` links `coding@1.0`, then adds a file of its own:
```
$ cat ~/library/local/templates/python/template.toml
[[entry]]
link = "coding@1.0"

[[entry]]
fragment = "python/CLAUDE.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
```

Refused with exit 1 and the library unchanged: a name that is taken (`new`) or malformed, a template that is not in
`local/` (`add`), a file that is missing or cannot be read, a file without `--target` or `--merge-type`, a target or
fragment path the path rules refuse (inside `.git`, outside the project), an unknown merge type or one the target's
format cannot use (`append` on a Markdown file, which `apply` would refuse), a fragment path the template already has
(even with the same content) or one inside a folder an entry of the template uses (another entry would change; for
a file, give another `--as`), a library that changed since the command read it, and a library file the commit would
change that has uncommitted changes (they are kept). A folder is refused as a whole when any of its files is, naming
the file; so is a folder with no files, or one holding a symbolic link (ctxm never follows one; the folder you name
may itself be one) or anything that is neither a file nor a folder.

### `ctxm template release`
Releases a local template at the version you name: `x.y` or `x.y.z`, with an optional suffix of letters, digits, `-`
and `.` (`ctxm template release coding 2.1-b`). A release is one commit on the library's checked-out branch and, on
it, the annotated tag `<name>@<version>`, which carries the release time; a version is never released twice and a tag
never moves.
1. **Review**, on stdout: `release template <name> at <version> (since <name>@<latest>)`, or
   `(first release: every file)`, then one line per file of the template the release changes since its latest
   version: `create`, `modify` or `remove`, then `template.toml` or `fragment <path>` (relative to
   `local/fragments/`), with `(EXECUTABLE)` for a file released executable (a removed one: executable at the latest
   version) and `(EXECUTABLE BIT REMOVED)` for one released without the mark the latest version has. Under a
   created or modified file that can run code where an apply would write it, a `!! CAN RUN CODE: <reasons>` line
   with the reasons of an apply's review (executable, a script starting with `#!`, `.envrc`, `.mcp.json`, Claude
   Code's settings, anything in `.git`): a fragment file for every entry that lands it (a folder fragment's files each
   at their own path below the target), and `template.toml` for every entry it adds or changes, so an unchanged
   fragment retargeted at `.envrc` is marked there. A linked template's files are not shown: each linked template has
   versions of its own. Then how many changes can run code, and `plan <identifier>`.
2. **Question**, on stderr: `Release <name>@<version>? [y/N/d=show diff]`, answered on stdin. `y` (or `yes`)
   releases; `d` prints the diff from the latest version (`a/<path>`, or `/dev/null` for a created file) to the
   release (`b/<path>`, or `/dev/null` for a removed file), each file's `!! CAN RUN CODE` line above its diff, and
   asks again; Enter, `n`, any other answer and the end of
   the input release nothing and exit 3. After a `y` the release is planned again: if a version was tagged meanwhile,
   nothing is written (exit 1).
3. **Release**: the template's `template.toml` as released, in which each link without a version names the latest
   version of the template it links (`link = "base"` becomes `link = "base@1.1"`, so the release stays on it; in the
   library's working tree too), committed as `Release <name>@<version>`, then the tag:
   `Released <name>@<version> at commit <c>.`

`--dry-run` prints the review and writes nothing. `--yes <identifier>` releases without asking only when the plan is
the one that identifier names; if anything changed since the dry run (a commit, a version tagged) it is refused with
exit 1 and nothing is written; the refusal shows the identifier escaped and, past 64 printed characters (an escape
counts as the characters it prints), cut with `...`.
The release reads the library's committed content only: an edit that is not committed is neither reviewed nor
released.

Before the applies above, `coding` was released twice. A first release lists every file:
```
$ ctxm template release coding 1.0
release template coding at 1.0 (first release: every file)
create     template.toml
create     fragment coding/CLAUDE.md
create     fragment coding/rustfmt.toml
No change can run code.
plan 1957768b…
Release coding@1.0? [y/N/d=show diff] y
Released coding@1.0 at commit 4f7cf1d….
```

A later one lists only what changed since the latest version; here `CLAUDE.md` was edited and `docs/review.md`
added:
```
$ ctxm template release coding 2.0
release template coding at 2.0 (since coding@1.0)
modify     template.toml
modify     fragment coding/CLAUDE.md
create     fragment coding/review.md
No change can run code.
plan 76bd2f1b…
Release coding@2.0? [y/N/d=show diff] y
Released coding@2.0 at commit e9f6599….
```

Refused with exit 1, one `error:` line and nothing written (no commit, no tag): a malformed version (`..`, `2.0/x`,
`@`, an empty one); a version the template has, or one that reads as it (equal numbers, a missing third counting as
0, the suffix equal but for case: `2.0.0` beside `2.0`); a template that has not changed since its latest version
(`there is nothing to release`); a template that is not in `local/`; a link without a version to a template never
released (release that one first, or link one of its versions); a library that changed since the command read it, or
in which the template's `template.toml` has uncommitted changes; a library with no branch checked out; and a name the
library cannot use for a release, because git's rules for a tag name refuse it (`my notes@1.0`) or it would sit beside
another tag (`group/inner@1.0` beside a tag `group`): the line names the release and why. If a release stops after it
began to write and cannot take that back, its `error:` line says what is left (a tag on a commit no branch holds, or
a `template.toml` that may hold the released text) and how to remove it, and the exit code is 1. A write that git
could not do (a full disk, an unreadable repository) names git's reason, says nothing was released and to run the
command again once that is fixed, and exits 1.

Releasing `coding` again right after 2.0, with nothing changed:
```
$ ctxm template release coding 2.1
error: `coding` has not changed since `coding@2.0`, so there is nothing to release; nothing was written
```

### `ctxm draft`
A draft is the setup the project is to have, made and read before anything is written: templates in the order they
are added (the order they are combined in, the last on top) and the project's own files on top of them. It lives in
`.ctxm/draft/` (`draft.toml`, and each own file's content under `own/`), so it can be committed; there is one per
project. The first step that changes it starts it from the project's applied templates, values and own files, or
empty in a new folder. Each step prints the draft: `Draft at library commit <c>:`, then `  templates: <names>`, then
`  pins: ...` when the draft pins a template, `  the project's own: <path> (<merge type or default>[, rendered])...`
when it has own files, and `  values: ...` when it has values, in that order.
- `draft add <template>[@<version>] [-p <preset>]... [--commit <id>]` (or quoted `<template>(p1,p2)[@<version>]`) puts
  a template instance the library has at the end, held at a pin as `apply` pins it (its latest version, `<version>`, or
  the library commit `<id>`; a template never released needs `--commit`); `draft show` and `apply` plan each instance at
  its pin. The printout's `  pins: <name>@<version>, <name> (commit <c>)` names the instances it pins, in the draft's
  order. `draft remove <template> [-p <preset>]...` takes it out with its pin (bare names refuse ambiguously when only
  preset instances are listed).
- `draft add-file <file> --target <path> [--merge-type <type>] [--render]` stores `<file>`'s content (relative to the
  current directory, or `-C <dir>`; the only file ctxm reads) as the project's own part of `<path>`; without
  `--merge-type` the format's default applies, as for a template entry. A target the draft already has gets the
  new content and settings. `draft remove-file <path>` takes it out.
- `draft set-var <name>=<value> [--template <name> [-p <preset>]...]` gives a variable a value on the draft, split at
  the first `=` (project-wide by default, or scoped to one instance when `--template` is given; a value already set is
  replaced, and instance values win over project-wide values, presets, and defaults). `draft remove-var <name>
  [--template <name> [-p <preset>]...]` takes it out, so the next layer applies again. `draft show` renders with the
  draft's values, the printout's `  values: <name>=<value>, ...` (and `  values (<instance>): ...` for scoped values)
  names them (by name; a value holding `, ` or `=`, an empty one, and one starting or ending with a space are quoted),
  and applying the draft keeps them in the lock. `--porcelain` adds a `draft-value` record per value (with the canonical
  instance label as a trailing field for instance-scoped values).
- `draft show` previews the draft with the planning an apply uses, each template at its pin (one without a pin at
  the library's current commit): the draft, a `The library changed since the draft was made: planned at commit <c>.`
  line when the commit moved and a template follows it, then
  `Applying it would write:` and one line per file, `  <change> <path>  (<sources>)` (`conflicted` after it when it
  would be), the change being one of `update`'s (`create`, `modify`, `unchanged`, `skip`, `drop`, `keep`) and the
  sources the templates of its lines, `the project's own`, and `already in the file`, in the order they first occur.
  A file a template or own file the draft drops leaves behind (you edited or deleted it) ends with `; kept as it is;
  no longer managed`: applying the draft leaves it as it is and the lock no longer names it.
- `draft show <file>` prints `<path>: <change>` (`, kept as it is; no longer managed` after it for a file left
  behind), then every line of the result as `  <source> | <text>`: the template that put it there, `the project's
  own`, or `already in the file`. The text is escaped as `diff` escapes file content (Output). A file that is not
  text, or absent after the apply, has no lines and says so on its first line.
- `draft show --out <dir>` writes every file present after the apply, with its content and executable flag, into
  `<dir>` (relative to the project), and nothing in the project: `Wrote <n> files of the draft's result to <dir>;
  the project is unchanged.` The files are written all or nothing; when writing them fails, the folder (and any
  missing folders above it) that `--out` created stays behind, empty.
- `draft drop` removes `.ctxm/draft/` (and `.ctxm/` when nothing else is in it).

The draft of the `apply --var` example above was dropped (`ctxm draft drop`), so `set-var` starts a new one from the
project's setup. Setting a value, seeing it rendered, and taking it out again (`coding`'s default is `make test`):
```
$ ctxm draft set-var test_command="cargo test"
Draft at library commit 5e5a1e9…:
  templates: coding, python
  pins: coding@2.0, python@1.0
  values: test_command=cargo test

$ ctxm draft show
Draft at library commit 5e5a1e9…:
...
Applying it would write:
  modify    CLAUDE.md  (coding, python)
  unchanged rustfmt.toml  (coding)
  unchanged docs/review.md  (coding)

$ ctxm draft show CLAUDE.md
CLAUDE.md: modify
  coding | ## Coding
  coding | Run `cargo test` before every commit.
  python |
  python | ## Python
  python | Format with black.

$ ctxm draft remove-var test_command
Draft at library commit 5e5a1e9…:
  templates: coding, python
  pins: coding@2.0, python@1.0
```

Refused with exit 1 and nothing written: a template the library does not have (named in the message), one already in
the draft (at any version), a template never released without `--commit`, a version the template has no release
of, a commit the library lacks or one the template is not in, a version with `--commit`, removing a template, own file
or value the draft does not hold, a value name that is not an identifier or is reserved, a `set-var`
argument with no `=`, an own target inside `.ctxm/` or one the path rules refuse, an unknown merge type, a
`<file>` that cannot be read; `show` and `drop` without a draft, `show` of a draft without templates (a project is never managed by its own files alone), `show <file>` of a file the draft does
not write; `--out` into the project (or a folder whose real path is in it), into a folder that is not empty or is a
file, or with `..` below its existing folders.

### `ctxm serve`
Starts the local server: the web UI (built into the binary) and the API it uses (`api/openapi.yaml`, prose in
`api/README.md`). The library is found once, at the start, as every command finds it (below; the note or the
`library` record says which); each request reads it at its current commit. The registry is read on each request,
and only the projects it lists are reachable. It listens on `127.0.0.1` only, and prints one line on stdout, the
address with a new random token in its fragment: `http://127.0.0.1:<port>/#token=<64 hex digits>`; open it in a
browser. With `--porcelain` that line is the `serving` record (address, port, token) after the `library` record. It
opens no browser itself, as a browser started with the address would show the token in the process list to
other local users. The server writes only what the UI's review asks for: a composed template (one library commit)
and a resolved conflict (the file and `.ctxm/ctxm.lock`); `apply`, `update` and `unapply` stay with the command line.
A binary built without `scripts/build.sh` holds no UI and says so on stderr; the API still answers. Refused with
exit 1: no library at the location (`ctxm library init` makes one), no home for the registry, or a port it cannot
listen on.

### `ctxm status`: version warnings
After the templates, one `warning:` line per fact, read at the pins the project records, never at the library as it
is now. The library is announced as by every command that opens it.
- `unreleased`: `` `draft` was never released; the project uses it at commit `<c>` ``;
- `newer-version`: `` `coding@2.0` is used, but the latest is `coding@3.0` `` (a commit pin names no version, so it
  gets none);
- `links-older`: `` `python` links `coding@2.0`, but the latest is `coding@3.0` `` (a link without a version follows
  its linker and is not warned);
- two pins of one template writing the same entry, one `warning:` line per pair of pins (the later layer wins), its
  entries indented under it: `` `coding@2.0` and `coding@3.0` both write 1 entry; `coding@3.0`, linked later, is
  used `` and, when a newer release removes it, that release.

The project now holds `coding@2.0` and `python@1.0`; `python@1.0` links `coding@1.0`, and `python@1.1` links
`coding@2.0`. The third warning is the clash; its line ends with the remedy, ``; `python@1.1` links `coding@2.0` only
and would remove the clash``:
```
$ ctxm status
template coding@2.0 (commit e9f6599…, source local)
template python@1.0 (commit 5df6bf1…, source local)
warning: `python@1.0` is used, but the latest is `python@1.1`
warning: `python` links `coding@1.0`, but the latest is `coding@2.0`
warning: `coding@2.0` and `coding@1.0` both write 2 entries; `coding@1.0`, linked later, is used; ...
    `coding/CLAUDE.md` to `CLAUDE.md`
    `coding/rustfmt.toml` to `rustfmt.toml`
unchanged  CLAUDE.md (coding, python)
unchanged  docs/review.md (coding)
unchanged  rustfmt.toml (coding, python)

$ ctxm --porcelain status
library	config	/home/me/library
applied	coding	local	e9f6599…	2.0
applied	python	local	5df6bf1…	1.0
version-warning	newer-version	python	1.0	1.1
version-warning	links-older	python	coding	1.0	2.0
clash	coding	version	2.0	version	1.0	python@1.1	coding@2.0	...
...
```

The `clash` record is cut after its releases; it goes on with a fragment and a target per shared entry
(`coding/CLAUDE.md`, `CLAUDE.md`, `coding/rustfmt.toml`, `rustfmt.toml`), as the `--porcelain` table says.

Earlier, while `python` was applied at a commit and not yet released, `status` warned
``warning: `python` was never released; the project uses it at commit `62eddc6…` ``.

Every review of a project's templates warns the same way, after its heading and before the file list, in
`--porcelain` as `clash` records (where they come among the records: the `clash` row below): `apply` of a first or an
added template or of the draft, `draft show` (its preview; with `--out`, after the summary; `draft show <file>`
prints only the file), `update` in every form (up to date too, and per project with `--all`) and `unapply --template`
of one of several. A plan whose clashes could not be read prints no warning and says
`note: version clashes left out: <why>` on stderr (with `--all`, `` left out in project "<path>": ``), the reason on
one line and cut after 300 characters; the review, the question and the exit code are as they were.

The same clash in a review, here an update with nothing new:
```
$ ctxm update coding --dry-run
Template coding is up to date at commit e9f6599…: nothing was written.
warning: `coding@2.0` and `coding@1.0` both write 2 entries; `coding@1.0`, linked later, is used; ...
    `coding/CLAUDE.md` to `CLAUDE.md`
    `coding/rustfmt.toml` to `rustfmt.toml`
```

A version pin whose release moved or is gone is refused (exit 1, one `error:` line naming the template and its tag,
nothing written). Whatever else the library's state, the files are listed and the exit code is as before, 2 only
while a file is conflicted; the warnings are left out:
- silently, with no library at its location;
- with `note: version facts left out: <why>` on stderr, when the location cannot be resolved (no home, a config file
  that cannot be read or that names a relative path) or the library cannot be opened or read at the pins (its
  releases cannot be listed, it no longer holds a pinned commit, a template is missing or invalid at its pin); the
  reason is on one line and cut after 300 characters.

With the tag `coding@2.0` moved to another commit, `status` is refused (exit 1):
```
$ ctxm status
error: template `coding` is pinned to version 2.0 at commit `e9f6599…`, but its release names commit `4f7cf1d…` ...
```

The line goes on: `` now: a released version never changes. Put the tag `coding@2.0` back on commit `e9f6599…` ``.
`update coding@2.0` was refused with the same line. Once the tag was back, `status` printed as before.

### `ctxm library status`
Prints one line per finding, templates in name order; for each template its release state first, then its links to
older versions. The words (also the second field of the `library-warning` record):
- `unreleased`: `` `draft` was never released ``;
- `unversioned`: `` `coding` has changes since `coding@2.1-b` `` (the record's change word `edited`), or with
  `: its links would be released at newer versions` when only its links without a version would change
  (`newer-links`);
- `links-older`: `` `team` links `coding@2.0`, but the latest is `coding@2.1-b` ``;
- `unreadable`: `` `broken` cannot be read: <why> `` for a template whose `template.toml` is invalid (or links a
  refused name); the status lists it and goes on with the others. `<why>` is the reason alone, the template not named
  again (`` `bad` cannot be read: entry 1 (link `../x`): link `../x` is refused: ... ``), escaped whole as one line: a
  backslash as `\\`, a line break as `\n`, a double quote as `\"`. The record's last field is the whole message, the
  template named in it (`` template `bad`, entry 1 ... ``).

A library with no finding prints `no warnings`. Exit 1 has one `error:` line, for a library that cannot be read
(none at the location, a store failure). It writes nothing.

After `coding` was edited again and `tools`, never released, was added linking `coding@1.0`:
```
$ ctxm library status
`coding` has changes since `coding@2.0`
`tools` was never released
`tools` links `coding@1.0`, but the latest is `coding@2.0`

$ ctxm --porcelain library status
library	config	/home/me/library
library-warning	unversioned	coding	2.0	edited
library-warning	unreleased	tools
library-warning	links-older	tools	coding	1.0	2.0
```

### `ctxm show`
`ctxm show <template>` lists the template's versions after its entries, the latest first by number and then by
release time, as `  2.1-b (commit <c>)`, or the word `unreleased`. `ctxm show <template>@<version>` shows the
template as it was released at that version; here 1.0, which has no `docs/review.md` yet. For a format-2 template,
`entry.target` expressions are rendered using the template's defaults, any presets passed with `-p`/`--preset`
(comma-separated or repeated; later wins) or quoted `<template>(p1,p2)[@<version>]` shorthand (combining both is
refused), and any `--var name=value` overrides (later wins). When a target still references an unfilled variable
(such as `project.name`), human output prints the raw expression followed by `(unrendered)` and `--porcelain` keeps
the raw expression in the existing `entry` target field rather than failing:
```
$ ctxm show coding
template coding
coding/CLAUDE.md -> CLAUDE.md (markdown-merge, rendered) from coding
coding/rustfmt.toml -> rustfmt.toml (toml-merge) from coding
coding/review.md -> docs/review.md (replace) from coding
variable test_command = "make test"
versions, latest first:
  2.0 (commit e9f6599…)
  1.0 (commit 4f7cf1d…)

$ ctxm show coding@1.0
template coding@1.0
coding/CLAUDE.md -> CLAUDE.md (markdown-merge, rendered) from coding
coding/rustfmt.toml -> rustfmt.toml (toml-merge) from coding
variable test_command = "make test"
versions, latest first:
  2.0 (commit e9f6599…)
  1.0 (commit 4f7cf1d…)
```

### `ctxm config library`
`ctxm config library <path>` stores `<path>` as the value of `library` in `~/.config/ctxm/config.toml`
(`XDG_CONFIG_HOME` replaces `~/.config`), keeping every other key and comment, also a comment after the value, and
the CRLF line ends of a file that uses only CRLF. A relative `<path>` is stored absolute, made so against the
current directory after `-C` applies (`ctxm -C sub config library ./lib` stores `<cwd>/sub/lib`; a `..` is kept as
written: `<cwd>/../lib`), unlike `CTXM_LIBRARY`, which is read before `-C`. It prints nothing. Without a path it prints the stored one (nothing
when none is stored; with `--porcelain`, the `library` record), the path every command then uses unless
`CTXM_LIBRARY` is set (Where the library is, below).
- The file is replaced all or nothing where its content lives: the new text is written to a new file beside it, then
  renamed over it, with the old file's permissions. Through a symbolic link, or a chain of up to 40 of them (as many
  as Linux follows), the file at the end is replaced and the links stay; a dangling link creates the file it points
  to. The file is read through the chain first, and the kernel counts every link on that path, a linked folder above
  the file (a linked `~/.config` or home) included, so such a path may be refused with fewer than 40 links in the
  chain (`cannot read ...: Too many levels of symbolic links`). A hard-linked file is replaced under this name only, so its other names keep the old content.
- Refused with exit 1, one `error:` line and nothing written: a file that exists and that this user cannot open for
  writing (read-only, or another user's without write permission for this user; another user's file this user may
  write, such as a group-writable one, is replaced, and the new file belongs to this user); a file in a folder this
  user cannot write, since the new text is written beside it first; a link into a missing folder, a loop of links,
  or a chain of more than 40; a file that is not TOML; a `library` that is a table; a path that is not UTF-8; something
  already at the path the new text is staged to (`<file>.<pid>.new`, a left-over of an interrupted run or put there),
  which is left as it was: `cannot write "<file>": something is already at its staged path "<file>.<pid>.new", which
  was left as it was; the config file is unchanged. Run the command again` (the next run stages under another name).

Storing the library's path (as at the session's start), printing it, and the note a command that opens the library
prints first on stderr:
```
$ ctxm config library ~/library

$ ctxm config library
"/home/me/library"

$ ctxm templates
library: "/home/me/library" (config)
coding
python
tools
```

## Where the library is
First match wins, and the command says which one it used (a note on stderr, or the `library` record with
`--porcelain`):
1. the `CTXM_LIBRARY` environment variable (`environment`); a relative path is made absolute against the directory
   `ctxm` was started in, before `-C` applies, and the note shows the absolute path;
2. the path stored by `ctxm config library <path>` (`config`); an empty value counts as unset and a relative path in
   the file is an error naming the file;
3. `~/.local/share/ctxm/library` (`default`).

`XDG_DATA_HOME` replaces `~/.local/share` and `XDG_CONFIG_HOME` replaces `~/.config` when set to an absolute path.

## Output
- Colours appear only when the stream is a terminal. `NO_COLOR` (set, not empty) and `--porcelain` switch them off.
- Text that comes from a template (names, paths, variable values) is always escaped, in the `show` preview and in
  `--porcelain` output alike, by one function. The sequences are exactly: `\t` (tab), `\r`, `\n`, `\0` (NUL), `\\`
  (backslash), `\"` (double quote) and `\u{X}` (X in hexadecimal, no leading zeros) for every character Rust's
  `char::escape_debug` does not print as it is (non-printing characters, spaces other than the plain space U+0020
  such as U+00A0 and U+3000, combining marks, private-use and unassigned characters) and for the invisible
  characters it would print (zero-width and direction-changing characters, line and paragraph separators, the
  byte-order mark). The single quote `'` is not escaped. Everything else is printed as it is.
- File content in a `diff` is untrusted too: on each line every control character (tab and `\r` included) and every
  invisible character above is written `\u{X}`; quotes and backslashes stay as they are, and only a line break
  starts a new line, so an edit cannot hide characters or forge lines.
- Errors go to stderr as `error: <message>`. Paths and names in a message are escaped the same way, and so are
  the reasons git and the operating system give in library and project errors. A path that is not UTF-8 is shown
  lossily: each invalid byte sequence becomes U+FFFD, then the text is escaped (`lib\xff` prints as `"lib�"`), never
  as `\xFF`.
- A reader that closes the pipe (`ctxm templates | head`) ends the command quietly with exit code 1; any other
  failure to write stdout prints `error: cannot write the output: ...` and exits 1.
- A stdout that is not open when ctxm starts (descriptor 1 missing, as after `>&-`) is not a closed pipe: the
  runtime puts the null device, read-write, in its place, so output would vanish. `apply`, `update`, `unapply` and
  `template release` refuse such a run before they plan when it would ask the question or is a `--dry-run`: one
  `error: stdout is not open, ...` line, exit code 1, nothing written. A `--yes <id>` run is not refused: it asks
  nothing, and its dry run showed the review. A shell's `>/dev/null` (write-only) is the user's choice and is not
  refused; a parent that discards stdout read-write (Python's `subprocess.DEVNULL`, Node's `stdio: 'ignore'`,
  `daemon(3)`, `1<>/dev/null`) looks the same as a stdout that is not open, and is refused unless it passes
  `--yes` (`update --all` has none: it is always refused).

## Exit codes
```
0  success
1  error (also a command line that could not be understood)
2  finished, but conflicts are left to resolve
3  aborted by the user
```

A command line that could not be understood prints one `error:` line on stderr: what the parser found (its lines
before its usage and tips, joined into one, so a missing argument is named), escaped and cut after 300 printed
characters (an escape such as `\u{202e}` counts as the 8 characters it prints), then `` ; see `ctxm <command> --help` ``
naming the help of the last command the line reached before the word refused, a mistyped command or an option that
command does not take (`ctxm drfat show` and `ctxm --nope show x` point to `ctxm --help`, `ctxm draft --nope show`
to `ctxm draft --help`); nothing is written. The hint reads three words the parser refuses as it reads any other: the
word after an option that takes a value is that value, an option-like one too (`ctxm -C --nope show x` points to
`ctxm show --help`), a bare `-` is an option (`ctxm - show x` points to `ctxm show --help`), and so is a global
option given twice. After such a word the hint reads on to the next mistyped command or unknown option, `--help`
and `--version` being known options there too (`ctxm - --help show x` points to `ctxm show --help`), so it can name
a later command than the one the parser refused in. A command given without its subcommand and with nothing after its
name (`ctxm`, `ctxm draft`, `ctxm -C <dir> draft`) prints that command's help on stderr instead, with exit code 1; one followed by
a global option and no subcommand (`ctxm -C <dir>`, `ctxm --porcelain`, `ctxm draft --porcelain`, `ctxm template -C
<dir>`) gets the one-line refusal, which lists that command's subcommands and points to its help.

## `--porcelain` format
Stable, line-based, for scripts and the web UI. One record per line; fields are separated by a single tab; the first
field names the kind of record; every field is escaped as above, so a field never contains a tab or a line break.
Later commands add kinds of record; the fields of an existing kind do not change. Anything that is not a record
line (notes, prompts) goes to stderr.

| Record | Fields | Printed by |
|---|---|---|
| `library` | `library`, origin (`environment`, `config` or `default`), path | every command that opens the library, first; also `config library` without a path (origin `config`, the stored path) |
| `template` | `template`, name | `templates` (one per template, sorted); `show` (its first record); for `show <name>@<version>` the name field holds the reference as written |
| `entry` | `entry`, fragment, target, merge type (`default` when the template names none), `rendered` or `plain`, source template | `show`, one per flattened entry, in apply order |
| `variable` | `variable`, name, value | `show`, one per variable, sorted by name |
| `applied` | `applied`, template name, source, commit, then the version for a version pin (absent for a commit pin) | `status`, one per applied template, in the order they were added, first (after the `library` record when there is a library at its location); `apply` and `update`, last, after writing (`update` and `apply` of the draft: one per template of the project, in their order; `update <template>`: only the template named) |
| `version-warning` | `version-warning`, word (`unreleased`, `newer-version` or `links-older`), template name, then by word: the commit; the version pinned, the latest version; the template linked, the version linked, its latest version | `status`, after the `applied` records, one per fact, in the order of the project's templates |
| `clash` | `clash`, template name, then for the replaced pin and for the used (later) pin its word (`version`, `commit` or `now`) and its version, commit or empty, then the release that removes the clash and the release it links, each as `<template>@<version>` (`python@1.1`, `coding@3.0`; both empty when none), then a fragment and a target per shared entry | `status`, after the `version-warning` records, one per pair of pins; every review of a project's templates (`apply` of a first or an added template or of the draft, `draft show` and `draft show --out`, `update` in every form, `unapply --template` of one of several), one per pair of pins, at a place fixed per review: after `plan` (and an update's downgrade `mark` records) and before the `change` records; after the `draft` and every `draft-*` record of the draft's apply, before its `change` records; after the `conflict` records that follow `up-to-date`; in `draft show`, last, after every `draft-file` and `no-longer-managed` record; in `draft show --out`, after `draft-out`; none in `draft show <file>` |
| `file` | `file`, path, state (`conflicted`, `unchanged`, `modified`, `missing` or `unreadable`), template (`.` for the project's own layer: last, after its templates, or alone for a file only it writes), then one trailing field per other template the file belongs to (none in a project with one template and no own layer) | `status`, one per managed file, sorted by path; its templates in the order they were added |
| `resolved` | `resolved`, path, number of files still conflicted | `resolve`, after writing |
| `plan` | `plan`, template name, source, commit (for `update`, the one it goes to; for `unapply`, the one the history records), plan identifier, number of changes that can run code | `apply` and `update`, first after `library` (`update` of several templates: the first one; `apply` adding a template: the one added); `unapply`, first (of several templates: the first one; `unapply --template` of one of several: after `library`, naming the template taken out); none for `apply` of the draft, whose `draft` record holds the identifier |
| `change` | `change`, path, change (`create`, `modify`, `unchanged` or `skip`; `update` also `drop` or `keep`; `unapply`: `restore`, `remove`, `unchanged` or `keep`), merge type (`none` for a skipped file), `executable` or `plain` (for `unapply`, the flag the file is left with, and `cleared` for a file a restore leaves plain that is executable now) | `apply` and `update`, one per file, in template order (`update`: dropped files last, by path); `unapply`, one per file, by path; `unapply --template` of one of several, as `update` (a file given back is `drop`, no `kept` record); `apply` of the draft, as `update`, after the `draft-own` records |
| `kept` | `kept`, path, reason (`conflict`: your edits conflict with taking the template's part out; `deleted`: you deleted a file that existed before; both keep the original in `.ctxm/`; `created-and-edited`: ctxm created it and you edited it) | `unapply`, right after the `change` of a file it leaves as it is |
| `unapplied` | `unapplied`, template name, source, commit, number of the template's files still managed, `removed` (the template left the history, and the registry) or `applied` | `unapply`, last, after writing (one per template taken out, in the project's order) |
| `conflict` | `conflict`, path | `update` (and `apply` adding a template or of the draft, `unapply --template` of one of several), right after the `change` of a file it leaves conflicted; after `up-to-date`, one per file still conflicted, in the order of the `change` records |
| `mark` | `mark`, path, reason (`executable`, `script`, `envrc`, `mcp-servers`, `claude-settings` or `git-folder`; `downgrade` with the template name in the path field) | `update` of a template moved to an older version, right after `plan` (one per such template); `apply`, `update` and `unapply`, after a created, modified (or, by `update` and `unapply`, restored) file's `change`, one per reason it can run code; `template add`, after each `added`, with the entry's target as path; `template release`, after a created or modified file's `release-file`, one per project path an entry lands it at (its target) and reason it can run code there |
| `added` | `added`, fragment (relative to `local/fragments/`), target, merge type, `rendered` or `plain`, `executable` or `plain` | `template add`, after `library`: one per entry it appended, in order, each followed by its `mark`s |
| `stored` | `stored`, template name, `created` or `changed`, commit | `template new` and `template add`, last: the library commit that holds the step |
| `release` | `release`, template name, version, the latest version before it (empty for a first release), plan identifier, number of changes that can run code | `template release`, first after `library` |
| `release-file` | `release-file`, `manifest` (the template's `template.toml`, path `template.toml`) or `fragment` (a fragment file, path relative to `local/fragments/`), path, change (`create`, `modify` or `remove`), `executable`, `plain` or `cleared` (released without the executable mark the latest version has; for a removed file, its mark at the latest version) | `template release`, after `release`, one per file the release changes: `template.toml` first, then the fragment files by path, each followed by its `mark`s (`template.toml`'s: those of every entry it adds or changes) |
| `released` | `released`, template name, version, commit | `template release`, last, after storing: the commit the release's tag marks |
| `library-warning` | `library-warning`, word (`unreleased`, `unversioned`, `links-older` or `unreadable`), template name, then by word: none; the latest version, then how the template differs from it (`edited`, or `newer-links` when only its links without a version would be released at newer versions); the template linked, the version linked, its latest version; why the template cannot be read (the error message, escaped once like every field) | `library status`, one per finding, in the order above |
| `version` | `version`, template name, version, commit, release time (seconds since the Unix epoch) | `show`, last, one per release of the template, the latest first (none for a template never released) |
| `warning` | `warning`, path, kind (`exists`: `skip-if-exists` met an existing file; `no-merge-type`: the file exists and no merge type is set; `existing-invalid-toml`, `existing-invalid-json`, `existing-not-utf8`, `fragment-invalid-toml`, `fragment-invalid-json` or `fragment-not-utf8`: that input could not be read) | `apply` and `update`, after the file's `change` (and `mark`s), one per skipped fragment; the review's `warning:` sentence is not in porcelain |
| `up-to-date` | `up-to-date`, template name, source, commit | `update`, after `library` (or the `project` record), when there is nothing to update, one per template of the project in their order (`update <template>`: only the template named); followed by the `conflict` records of files not resolved yet, then the `clash` records |
| `draft` | `draft`, commit the draft was made at, commit it is planned at (another one when the library changed), plan identifier | `draft show` without a file, and `apply` with no template (its review), first after `library` |
| `draft-template` | `draft-template`, template name | `draft add`, `remove`, `add-file`, `remove-file`, after `library`, one per template of the draft in its order; `draft show` without a file and `apply` with no template, after `draft` |
| `draft-pin` | `draft-pin`, template name, `version` or `commit`, the version (empty for a commit pin), the commit | `draft add`, `remove`, `add-file`, `remove-file`, `set-var`, `remove-var`, after the `draft-value` records, one per template of the draft that holds a pin, by name; `draft show` without a file and `apply` with no template, in the same place |
| `draft-own` | `draft-own`, target, merge type (`default` when none is set), `rendered` or `plain` | after the `draft-template` records, one per own file of the draft in the order added |
| `draft-value` | `draft-value`, name, value, then the canonical instance label for instance-scoped values (absent for project-wide values) | after the `draft-own` records, one per value of the draft, by name (`draft set-var`, `remove-var`; also in `draft show` and the review of applying the draft, where a value given with `--var` is one of them) |
| `draft-file` | `draft-file`, path, change (as `update`'s), `conflicted` or `clean`, then one trailing field per source of its lines in the order they first occur: a template name, or `.` for the project's own | `draft show` without a file, after the `draft-*` records of the setup, one per file in the plan's order (each with its `no-longer-managed` record), then the `clash` records; `draft show <file>`, first after `library` |
| `no-longer-managed` | `no-longer-managed`, path: a file the draft keeps as it is (`keep`) that the lock no longer names after applying it, left behind by a template or own file the draft drops | `draft show` (with or without a file), right after the file's `draft-file`; `apply` with no template, after the records of every file, one per such file in the plan's order |
| `draft-line` | `draft-line`, path, line number (from 1), source (a template name, `.` for the project's own, empty for a line already in the file), the line's text without its line break | `draft show <file>`, after `draft-file`, one per line; none for a file that is not text or absent after |
| `draft-out` | `draft-out`, folder, number of files written | `draft show --out`, after `library`, followed by the `clash` records |
| `draft-dropped` | `draft-dropped` | `draft drop` |
| `serving` | `serving`, address (`http://127.0.0.1:<port>/#token=<64 hex digits>`), port, token | `serve`, after `library`, once it listens; the API takes the token as `Authorization: Bearer <token>` |
| `project` | `project`, absolute path | `update --all`, first for each registered project: the records up to the next `project` or the `outcome`s are this project's (none for a skipped one) |
| `working-tree` | `working-tree`, project path, `uncommitted` (files under the project changed or untracked, not committed; untracked files in a `.ctxm/` aside) or `unknown` (git could not tell) | `update --all`, after the project's review, before its question |
| `outcome` | `outcome`, project path, `updated`, `up-to-date`, `reviewed`, `declined`, `conflicts`, `missing`, `not-managed`, `not-using`, `failed` or `not-done` | `update --all`, last, one per registered project in path order |

`diff` (also `--incoming` and `--original`) prints the same unified diff with and without `--porcelain`; so do
`apply`, `update`, `unapply` and `template release` when the answer is `d`. Their question goes to stderr with
`--porcelain` too.

Example (`ctxm --porcelain show rust`):
```
library	environment	/home/me/library
template	rust
entry	claude/CLAUDE.md	CLAUDE.md	markdown-merge	rendered	claude-base
entry	rust/CLAUDE.md	CLAUDE.md	markdown-merge	plain	rust
variable	lang	rust
```
