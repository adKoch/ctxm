# The `ctxm` command line

`ctxm --help` and `ctxm <command> --help` describe every command; this page holds what `--help` cannot: the exit
codes, the library location, and the `--porcelain` format. Keep them in agreement (an end-to-end test compares the
exit codes).

## Commands now
| Command | Does |
|---|---|
| `ctxm templates` | lists the library's templates, sorted |
| `ctxm show <template>` | prints the template's flattened entries in apply order, with target, merge type and source |
| `ctxm status` | names the applied templates with their commits and lists each managed file as `unchanged`, `modified`, `missing` (deleted locally) or `unreadable` (a symlink, which ctxm never follows, or a folder; the reason follows) |
| `ctxm diff [--local] [<file>]` | prints a unified diff from what ctxm wrote (`a/<path>`) to what is on disk (`b/<path>`, or `/dev/null` for a deleted file), for every changed managed file or only `<file>` (a path relative to the project); nothing for unchanged files. `--local` is the default; `--incoming` (what an update would bring) comes with `ctxm update` and is refused until then |
| `ctxm library init` | creates the library: a git repository with `local/templates/`, `local/fragments/` and one commit; refuses, changing nothing, if the location is not an empty or missing folder |
| `ctxm config library [<path>]` | stores the library path in `~/.config/ctxm/config.toml`; without a path prints the stored one |

Global options: `-C <dir>` (act as if started in `<dir>`, like `git -C`), `--porcelain`.

`status` and `diff` act on the project in the current directory (or `-C <dir>`) and only read: they write nothing,
`.ctxm/` included. A folder without `.ctxm/ctxm.lock` is not managed by ctxm: both say so and exit 1. A lock that
cannot be read or a `rendered` copy missing from `.ctxm/` is an error that names it; nothing is guessed. Only the content
counts as a change, not the executable bit. `diff` exits 1 after printing the other files' diffs when a managed file
cannot be read, and prints `Binary files ... differ` for content that is not UTF-8.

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

## Exit codes
```
0  success
1  error (also a command line that could not be understood)
2  finished, but conflicts are left to resolve
3  aborted by the user
```

## `--porcelain` format
Stable, line-based, for scripts and the web UI. One record per line; fields are separated by a single tab; the first
field names the kind of record; every field is escaped as above, so a field never contains a tab or a line break.
Later commands add kinds of record; the fields of an existing kind do not change. Anything that is not a record
line (notes, prompts) goes to stderr.

| Record | Fields | Printed by |
|---|---|---|
| `library` | `library`, origin (`environment`, `config` or `default`), path | every command that opens the library, first; also `config library` without a path (origin `config`, the stored path) |
| `template` | `template`, name | `templates` (one per template, sorted); `show` (its first record) |
| `entry` | `entry`, fragment, target, merge type (`default` when the template names none), `rendered` or `plain`, source template | `show`, one per flattened entry, in apply order |
| `variable` | `variable`, name, value | `show`, one per variable, sorted by name |
| `applied` | `applied`, template name, source, commit | `status`, one per applied template, sorted by name, first |
| `file` | `file`, path, state (`unchanged`, `modified`, `missing` or `unreadable`), template | `status`, one per managed file, sorted by path |

`diff` prints the same unified diff with and without `--porcelain`.

Example (`ctxm --porcelain show rust`):
```
library	environment	/home/me/library
template	rust
entry	claude/CLAUDE.md	CLAUDE.md	markdown-merge	rendered	claude-base
entry	rust/CLAUDE.md	CLAUDE.md	markdown-merge	plain	rust
variable	lang	rust
```
