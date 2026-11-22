# The dependency audit's advisory data, in the form each tool reads offline, with the day the lock records for it.
# The only file handed the advisory inputs, and only nix/named-shells.nix is handed its result (the audit shell), so
# `nix develop` and the product never fetch them (scripts/check-default-shell.sh).
{
  lib,
  advisories-rustsec,
  advisories-github,
}:
let
  # The day (UTC, YYYY-MM-DD) the lock records for an advisory input's commit, the date the audit prints. The
  # locked hash does not cover it: only the content is checked.
  pinnedDay = input: lib.concatStringsSep "-" (builtins.match "(....)(..)(..).*" input.lastModifiedDate);

  # osv-scanner's offline database for npm, in the layout its `--local-db-path` reads (osv-scanner/npm/all.zip):
  # every advisory of advisories-github that names an npm package, unchanged. The build fails when a `.json` is
  # not a plain-named regular file, is not JSON or does not hold exactly one object (naming the file, or with jq's
  # message), when a selected file is not zipped (`-MM`; a repeated name too), and when none is selected. It cannot
  # tell an npm advisory whose fields moved from an advisory of another ecosystem: such a record is left out
  # without a sign. Text from the source is printed only after the name allowlist, or with others shown as `?`.
  # zip only builds it, and jq builds it here (owner, ctxm/discussions/2026-11-20-migration-and-0-8.md); jq is a
  # tool of the default shell too (nix/default-shell.nix).
  npmAdvisories =
    pkgs:
    pkgs.runCommand "npm-advisories"
      {
        nativeBuildInputs = [
          pkgs.jq
          pkgs.zip
        ];
      }
      ''
        cd ${advisories-github}/advisories
        odd=$(find . -name '*.json' \( ! -type f -o ! -regex '\./[A-Za-z0-9._/-]*' \) -print -quit)
        [ -z "$odd" ] || { printf 'not a plain advisory file: %s\n' \
          "$(printf '%s' "$odd" | LC_ALL=C tr -c 'A-Za-z0-9._/-' '?')" >&2; exit 1; }
        find . -name '*.json' | LC_ALL=C sort > "$TMPDIR/files"
        xargs jq -r 'if type != "object" then error("\(input_filename): not an advisory record")
          else "\(any(.affected[]?; .package.ecosystem == "npm")) \(input_filename)" end' \
          < "$TMPDIR/files" > "$TMPDIR/classified" 2> "$TMPDIR/jq-errors" || true
        # jq can exit 0 after an error in an earlier file, so any message of its fails the build.
        [ ! -s "$TMPDIR/jq-errors" ] || { printf '%s\n' \
          "$(head -n 1 "$TMPDIR/jq-errors" | LC_ALL=C tr -c 'A-Za-z0-9._/:(), \n-' '?')" >&2; exit 1; }
        # One line per value, in the files' order: the names must be the file list itself, one line each.
        cut -d ' ' -f 2- "$TMPDIR/classified" > "$TMPDIR/names"
        cmp -s "$TMPDIR/names" "$TMPDIR/files" || { printf '%s holds no JSON value, or more than one\n' \
          "$(diff "$TMPDIR/files" "$TMPDIR/names" | sed -n 's/^[<>] //p' | head -n 1 || true)" >&2; exit 1; }
        sed -n 's/^true //p' "$TMPDIR/classified" > "$TMPDIR/selected"
        [ -s "$TMPDIR/selected" ] || { echo "no npm advisory in ${advisories-github}" >&2; exit 1; }
        mkdir -p "$out/osv-scanner/npm"
        zip -q -X -j -MM "$out/osv-scanner/npm/all.zip" -@ < "$TMPDIR/selected"
      '';
in
# For one system's package set: each reader's data and its day.
pkgs: {
  # Read by cargo-audit (`--db`, `--no-fetch`): the RustSec tree as it is.
  rustsec = {
    tree = advisories-rustsec;
    day = pinnedDay advisories-rustsec;
  };
  # Read by osv-scanner (`--local-db-path`).
  npm = {
    database = npmAdvisories pkgs;
    day = pinnedDay advisories-github;
  };
}
