# The `ctxm` command line

`ctxm --help` and `ctxm <command> --help` describe every command; this page holds what `--help` cannot: the exit
codes, the library location, and the `--porcelain` format. Keep them in agreement (an end-to-end test compares the
exit codes).

## Commands now
| Command | Does |
|---|---|
| `ctxm templates` | lists the library's templates, sorted |
| `ctxm show <template>` | prints the template's flattened entries in apply order, with target, merge type and source |
| `ctxm library init` | creates the library: a git repository with `local/templates/`, `local/fragments/` and one commit; refuses, changing nothing, if the location is not an empty or missing folder |
| `ctxm config library [<path>]` | stores the library path in `~/.config/ctxm/config.toml`; without a path prints the stored one |

Global options: `-C <dir>` (act as if started in `<dir>`, like `git -C`), `--porcelain`.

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
- Text that comes from a template (names, paths, variable values) is always escaped. Porcelain fields use exactly
  these sequences: `\t` (tab), `\r`, `\n`, `\0` (NUL), `\\` (backslash), `\"` (double quote), `\'` (single quote) and
  `\u{X}` (X in hexadecimal, no leading zeros) for every character Rust's `char::escape_debug` does not print as it
  is (non-printing characters, spaces other than the plain space U+0020 such as U+00A0 and U+3000, combining marks,
  private-use and unassigned characters) and for the invisible characters it would print (zero-width and
  direction-changing characters, line and paragraph separators, the byte-order mark). Everything else is printed as
  it is. The human `show` preview uses the same escapes except that `'` stays `'`.
- Errors go to stderr as `error: <message>`.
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

Example (`ctxm --porcelain show rust`):
```
library	environment	/home/me/library
template	rust
entry	claude/CLAUDE.md	CLAUDE.md	markdown-merge	rendered	claude-base
entry	rust/CLAUDE.md	CLAUDE.md	markdown-merge	plain	rust
variable	lang	rust
```
