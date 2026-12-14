#!/usr/bin/env node
// Reads a release tag and its CHANGELOG.md section for scripts/release.sh (docs/release.md).
//   version <tag>               prints "<version> <base_version> <prerelease:yes|no>"
//   notes <changelog> <version> prints the body of the "## <version>" section
//   latest <tag> [tags...]      prints "yes" if <tag> is the highest non-prerelease SemVer tag
// Exits 1 with an `error: ...` line on stderr when the tag, changelog, or section is unusable.

import { readFileSync } from "node:fs";

const TAG_PATTERN = /^v(\d+\.\d+\.\d+)(-rc\.(\d+))?$/;
const HEADING_PATTERN = /^## \[?(\d+\.\d+\.\d+)\]?(?:\s+-\s+\d{4}-\d{2}-\d{2})?\s*$/;
const LINK_REFERENCE_PATTERN = /^\[[^\]]+\]:\s/;

class ReleaseError extends Error {}

/**
 * Parses a release tag `v<major>.<minor>.<patch>[-rc.<n>]`.
 * @param {string} tag
 * @returns {{ version: string, baseVersion: string, prerelease: boolean }}
 */
function parseTag(tag) {
  const match = TAG_PATTERN.exec(tag);
  if (!match) {
    throw new ReleaseError(`tag '${tag}' is not a release tag such as v0.9.0 or v0.9.0-rc.1`);
  }
  return { version: tag.slice(1), baseVersion: match[1], prerelease: match[2] !== undefined };
}

/**
 * Extracts the body of the `## <version>` section from CHANGELOG.md text.
 * @param {string} changelog
 * @param {string} version
 * @returns {string}
 */
function extractNotes(changelog, version) {
  const lines = changelog.split(/\r?\n/);
  const start = lines.findIndex((line) => headingVersion(line) === version);
  if (start === -1) {
    throw new ReleaseError(`CHANGELOG.md has no section '## ${version}'`);
  }
  const rest = lines.slice(start + 1);
  const offset = rest.findIndex(endsSection);
  const body = (offset === -1 ? rest : rest.slice(0, offset)).join("\n").replace(/^\n+|\n+$/g, "");
  if (body.trim() === "") {
    throw new ReleaseError(`the CHANGELOG.md section '${version}' is empty`);
  }
  return `${body}\n`;
}

/**
 * Reports whether `tag` is a non-prerelease tag with no higher non-prerelease tag in `tags`.
 * @param {string} tag
 * @param {string[]} tags
 * @returns {boolean}
 */
function isLatest(tag, tags) {
  const parsed = parseTag(tag);
  if (parsed.prerelease) {
    return false;
  }
  const target = semverTuple(parsed.baseVersion);
  return tags.every((other) => {
    const match = TAG_PATTERN.exec(other);
    if (!match || match[2] !== undefined) {
      return true;
    }
    return compareTuples(target, semverTuple(match[1])) >= 0;
  });
}

/** @param {string} line @returns {string | null} */
function headingVersion(line) {
  const match = HEADING_PATTERN.exec(line.trimEnd());
  return match ? match[1] : null;
}

/** @param {string} line @returns {boolean} */
function endsSection(line) {
  return line.startsWith("## ") || LINK_REFERENCE_PATTERN.test(line);
}

/** @param {string} version @returns {[number, number, number]} */
function semverTuple(version) {
  const [major, minor, patch] = version.split(".").map(Number);
  return [major, minor, patch];
}

/** @param {[number, number, number]} a @param {[number, number, number]} b @returns {number} */
function compareTuples(a, b) {
  for (let i = 0; i < 3; i += 1) {
    if (a[i] !== b[i]) {
      return a[i] - b[i];
    }
  }
  return 0;
}

/** @param {string[]} args @returns {number} */
function run(args) {
  const [command, ...rest] = args;
  if (command === "version" && rest.length === 1) {
    const { version, baseVersion, prerelease } = parseTag(rest[0]);
    process.stdout.write(`${version} ${baseVersion} ${prerelease ? "yes" : "no"}\n`);
    return 0;
  }
  if (command === "notes" && rest.length === 2) {
    process.stdout.write(extractNotes(readFileSync(rest[0], "utf8"), rest[1]));
    return 0;
  }
  if (command === "latest" && rest.length >= 1) {
    process.stdout.write(`${isLatest(rest[0], rest.slice(1)) ? "yes" : "no"}\n`);
    return 0;
  }
  process.stderr.write(
    "error: usage: release-notes.mjs <version <tag> | notes <changelog> <version> | latest <tag> [tags...]>\n",
  );
  return 2;
}

try {
  process.exitCode = run(process.argv.slice(2));
} catch (error) {
  const message = error instanceof Error ? error.message : String(error);
  process.stderr.write(`error: ${message}\n`);
  process.exitCode = 1;
}
