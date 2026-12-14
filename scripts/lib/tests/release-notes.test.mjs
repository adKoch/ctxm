// Tests for scripts/lib/release-notes.mjs: tag parsing, CHANGELOG.md section extraction, and SemVer latest checks.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { makeScratchDir, REPO_ROOT } from "./scratch.mjs";

const RELEASE_NOTES = join(REPO_ROOT, "scripts", "lib", "release-notes.mjs");

/** @param {string[]} args */
function runNotes(args) {
  const done = spawnSync(process.execPath, [RELEASE_NOTES, ...args], { encoding: "utf8" });
  return { status: done.status, stdout: done.stdout, stderr: done.stderr };
}

// catches: a stable or release-candidate tag is parsed into the wrong version, base version, or prerelease flag.
test("version parses stable and rc tags into version, base version, and prerelease flag", () => {
  assert.deepEqual(runNotes(["version", "v0.9.0"]), { status: 0, stdout: "0.9.0 0.9.0 no\n", stderr: "" });
  assert.deepEqual(runNotes(["version", "v0.9.0-rc.2"]), { status: 0, stdout: "0.9.0-rc.2 0.9.0 yes\n", stderr: "" });
});

// catches: a malformed tag passes version validation and produces broken archive names or GitHub release metadata.
test("version rejects invalid tags with exit 1 and an error line", () => {
  for (const bad of ["0.9.0", "v0.9", "v0.9.0-alpha.1", "v0.9.0-rc.", "v0.9.0-rc.x", ""]) {
    const result = runNotes(["version", bad]);
    assert.equal(result.status, 1, `expected exit 1 for ${JSON.stringify(bad)}`);
    assert.equal(result.stdout, "");
    assert.match(result.stderr, /^error: tag /);
  }
});

// catches: notes extraction includes adjacent sections, trailing link references, or fails to trim surrounding blanks.
test("notes extracts only the requested section body from CHANGELOG.md", () => {
  const dir = makeScratchDir("release-notes");
  const changelog = join(dir, "CHANGELOG.md");
  writeFileSync(
    changelog,
    [
      "# Changelog",
      "",
      "## 0.9.0",
      "",
      "- Added presets.",
      "- Added releases.",
      "",
      "## 0.8.1",
      "",
      "- Previous release.",
      "",
      "[0.8.1]: https://example.invalid/0.8.1",
      "",
    ].join("\n"),
  );
  assert.deepEqual(runNotes(["notes", changelog, "0.9.0"]), {
    status: 0,
    stdout: "- Added presets.\n- Added releases.\n",
    stderr: "",
  });
  assert.deepEqual(runNotes(["notes", changelog, "0.8.1"]), {
    status: 0,
    stdout: "- Previous release.\n",
    stderr: "",
  });
});

// catches: a missing or empty CHANGELOG.md section publishes a GitHub release with empty release notes.
test("notes fails cleanly when the section is missing, empty, or the file does not exist", () => {
  const dir = makeScratchDir("release-notes-missing");
  const changelog = join(dir, "CHANGELOG.md");
  writeFileSync(changelog, "# Changelog\n\n## 0.9.0\n\n## 0.8.0\n\n- Old.\n");

  const empty = runNotes(["notes", changelog, "0.9.0"]);
  assert.equal(empty.status, 1);
  assert.match(empty.stderr, /section '0\.9\.0' is empty/);

  const missing = runNotes(["notes", changelog, "0.7.0"]);
  assert.equal(missing.status, 1);
  assert.match(missing.stderr, /no section '## 0\.7\.0'/);

  const noFile = runNotes(["notes", join(dir, "missing.md"), "0.9.0"]);
  assert.equal(noFile.status, 1);
  assert.match(noFile.stderr, /^error: /);
});

// catches: the root CHANGELOG.md lacks a valid 0.9.0 section that scripts/release.sh can read.
test("notes reads the 0.9.0 section from the repository root CHANGELOG.md", () => {
  const result = runNotes(["notes", join(REPO_ROOT, "CHANGELOG.md"), "0.9.0"]);
  assert.equal(result.status, 0);
  assert.equal(result.stderr, "");
  assert.match(result.stdout, /presets/i);
});

// catches: an older tag, an RC candidate, or lexicographic SemVer comparison steals GitHub's latest release flag.
test("latest returns yes only for the highest non-prerelease SemVer tag", () => {
  assert.deepEqual(runNotes(["latest", "v0.9.0", "v0.8.1", "v0.9.0", "v0.10.0-rc.1"]), {
    status: 0,
    stdout: "yes\n",
    stderr: "",
  });
  assert.deepEqual(runNotes(["latest", "v0.9.0", "v0.8.1", "v0.9.0", "v0.10.0"]), {
    status: 0,
    stdout: "no\n",
    stderr: "",
  });
  assert.deepEqual(runNotes(["latest", "v0.10.0", "v0.9.0", "v0.10.0"]), {
    status: 0,
    stdout: "yes\n",
    stderr: "",
  });
  assert.deepEqual(runNotes(["latest", "v0.9.0-rc.1", "v0.8.1", "v0.9.0-rc.1"]), {
    status: 0,
    stdout: "no\n",
    stderr: "",
  });
  assert.deepEqual(runNotes(["latest", "v0.9.0"]), {
    status: 0,
    stdout: "yes\n",
    stderr: "",
  });
});
