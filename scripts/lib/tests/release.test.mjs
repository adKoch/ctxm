// Argument validation tests for scripts/release.sh in a scratch copy (no nix build or git tag access occurs).
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { copyScripts, scriptEnvironment } from "./scratch.mjs";

const INSIDE_DEVSHELL = { CTXM_DEVSHELL: "1" };

/** @param {string} root @param {string[]} args */
function runRelease(root, args) {
  const done = spawnSync(join(root, "scripts", "release.sh"), args, {
    env: scriptEnvironment(root, INSIDE_DEVSHELL),
    encoding: "utf8",
  });
  return { status: done.status, stdout: done.stdout, stderr: done.stderr };
}

// catches: --publish with --skip-checks publishes a release without running scripts/check.sh at the tag.
test("refuses --publish combined with --skip-checks before touching anything", () => {
  const root = copyScripts("release-publish-skip");
  const result = runRelease(root, ["v0.9.0", "--publish", "--skip-checks"]);
  assert.deepEqual(result, {
    status: 1,
    stdout: "",
    stderr: "error: --publish needs the checks; drop --skip-checks\n",
  });
  assert.equal(existsSync(join(root, ".cache", "release")), false);
});

// catches: a missing tag argument silently continues or runs with an empty tag string.
test("refuses a missing tag with usage on stderr", () => {
  const root = copyScripts("release-missing-tag");
  const result = runRelease(root, []);
  assert.equal(result.status, 1);
  assert.equal(result.stdout, "");
  assert.match(result.stderr, /^error: usage: scripts\/release\.sh /);
});

// catches: an unknown flag or misspelled option is silently ignored or taken as a tag.
test("refuses unknown flags and extra positional arguments with usage on stderr", () => {
  const root = copyScripts("release-unknown-flag");
  for (const args of [
    ["v0.9.0", "--bogus"],
    ["--unknown"],
    ["v0.9.0", "v0.9.1"],
    ["v0.9.0", "--out"],
    ["v0.9.0", "--publish-from"],
  ]) {
    const result = runRelease(root, args);
    assert.equal(result.status, 1, `expected exit 1 for ${args.join(" ")}`);
    assert.equal(result.stdout, "");
    assert.match(result.stderr, /^error: usage: scripts\/release\.sh /);
  }
});

// catches: --publish-from is mixed with --publish or prepare-only flags, causing ambiguous release behavior.
test("refuses combining --publish-from with --publish or prepare-only flags", () => {
  const root = copyScripts("release-publish-from-conflicts");
  assert.deepEqual(runRelease(root, ["v0.9.0", "--publish", "--publish-from", "dist"]), {
    status: 1,
    stdout: "",
    stderr: "error: choose either --publish or --publish-from, not both\n",
  });
  for (const flag of [["--skip-checks"], ["--with-source"], ["--out", "other"]]) {
    assert.deepEqual(runRelease(root, ["v0.9.0", "--publish-from", "dist", ...flag]), {
      status: 1,
      stdout: "",
      stderr: "error: --publish-from publishes an existing folder; drop --skip-checks, --with-source and --out\n",
    });
  }
});
