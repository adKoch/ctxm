// Writes THIRD-PARTY-NOTICES to stdout (scripts/notices.sh, docs/packaging.md): every third-party component the
// release binary holds, each with its license text and copyright notice. Fails, writing nothing, when a component's
// license text cannot be found.
// Usage: node render.mjs <cargo-about JSON>. Reads CTXM_MUSL_COPYRIGHT and CTXM_WEB_NODE_MODULES (the dev shell's)
// and web/package-lock.json.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const WEB_LOCK = join(HERE, "../../web/package-lock.json");
const RULE = "=".repeat(78);
const LICENSE_FILE = /^(licen[cs]e|copying)(\.md|\.txt|-mit)?$/i;

const about = JSON.parse(readFileSync(process.argv[2] ?? "", "utf8"));
/** @type {[string, string][]} */
const sections = [
  ["libgit2 and the components bundled with it", libgit2Notice()],
  ["zlib", zlibNotice()],
  ["musl libc", readFileSync(required("CTXM_MUSL_COPYRIGHT"), "utf8")],
  ["The Rust standard library", template("rust-std.txt")],
  ["Rust crates", crateNotices()],
  ["Web UI packages (npm)", npmNotices()],
];
process.stdout.write(template("header.txt") + sections.map(numbered).join(""));

/** @param {[string, string]} section @param {number} index */
function numbered([title, body], index) {
  return `\n${RULE}\n${index + 1}. ${title}\n${RULE}\n\n${body.trimEnd()}\n`;
}

/** @param {string} name @param {Record<string, string>} [values] */
function template(name, values = {}) {
  const text = readFileSync(join(HERE, name), "utf8");
  return text.replace(/\{(\w+)\}/g, (whole, key) => values[key] ?? whole);
}

/** @param {string} variable */
function required(variable) {
  const value = process.env[variable];
  if (!value) {
    throw new Error(`${variable} is unset; run inside the dev shell (nix develop)`);
  }
  return value;
}

// --- Bundled C code, found in the crates that compile it ---

function libgit2Notice() {
  const crate = crateNamed("libgit2-sys");
  const intro = template("libgit2.txt", { version: crate.version.split("+")[1] ?? "", crate: crate.version });
  const folder = join(crateFolder(crate), "libgit2");
  const copying = readFileSync(join(folder, "COPYING"), "utf8");
  const authors = readFileSync(join(folder, "AUTHORS"), "utf8");
  return `${intro}${copying.trimEnd()}\n\nlibgit2's AUTHORS file:\n\n${authors}`;
}

function zlibNotice() {
  const folder = join(crateFolder(crateNamed("libz-sys")), "src/zlib");
  const version = /#define ZLIB_VERSION "([^"]+)"/.exec(readFileSync(join(folder, "zlib.h"), "utf8"))?.[1];
  const intro = `zlib ${version} (https://zlib.net) is compiled into ctxm from the libz-sys crate.\n\n`;
  return intro + readFileSync(join(folder, "LICENSE"), "utf8");
}

/** @param {string} name */
function crateNamed(name) {
  const crate = about.crates.find((/** @type {any} */ entry) => entry.package.name === name)?.package;
  if (!crate) {
    throw new Error(`the crate ${name} is not among the binary's dependencies`);
  }
  return crate;
}

/** @param {{manifest_path: string}} crate */
function crateFolder(crate) {
  return dirname(crate.manifest_path);
}

// --- Rust crates: cargo-about's list, then each distinct license text with the crates it covers ---

function crateNotices() {
  const crates = about.crates.map((/** @type {any} */ entry) => crateLine(entry.package));
  const texts = about.licenses.map(licenseText);
  const intro =
    `${crates.length} crates, each with its license expression and its authors as its metadata names them.\n` +
    "Where a crate offers a choice of licenses, the text below is the one ctxm uses.\n\n";
  return `${intro}${crates.join("\n")}\n\n${texts.join("\n")}`;
}

/** @param {any} crate */
function crateLine(crate) {
  const authors = crate.authors.length > 0 ? crate.authors.join(", ") : `the ${crate.name} authors`;
  const home = crate.repository ? ` (${crate.repository})` : "";
  return `  ${crate.name} ${crate.version}: ${crate.license}; copyright ${authors}${home}`;
}

/** @param {any} license @param {number} index */
function licenseText(license, index) {
  const users = license.used_by.map((/** @type {any} */ use) => `${use.crate.name} ${use.crate.version}`);
  const heading = `---- License text ${index + 1}: ${license.name}, used by: ${users.join(", ")} ----`;
  return `${heading}\n\n${license.text.trimEnd()}\n`;
}

// --- Web UI: every package the lock does not mark as a development dependency ---

function npmNotices() {
  const lock = JSON.parse(readFileSync(WEB_LOCK, "utf8"));
  const shipped = Object.entries(lock.packages).filter(([path, entry]) => path !== "" && !entry.dev);
  const intro =
    `${shipped.length} packages: every dependency of the web UI that is not a development tool, whether the\n` +
    "built page bundles it or only the build uses it.\n\n";
  return intro + shipped.map(([path, entry]) => npmNotice(path, entry)).join("\n");
}

/** @param {string} path @param {{version: string, license: string}} entry */
function npmNotice(path, entry) {
  const folder = join(required("CTXM_WEB_NODE_MODULES"), path.replace(/^node_modules\//, ""));
  const name = path.replace(/^.*node_modules\//, "");
  const heading = `---- ${name} ${entry.version}: ${entry.license} ----`;
  return `${heading}\n\n${npmLicenseText(folder, entry).trimEnd()}\n`;
}

/** @param {string} folder @param {{license: string}} entry */
function npmLicenseText(folder, entry) {
  const file = existsSync(folder)
    ? readdirSync(folder)
        .sort()
        .find((name) => LICENSE_FILE.test(name))
    : undefined;
  if (file) {
    return readFileSync(join(folder, file), "utf8");
  }
  return missingNpmLicense(folder, entry);
}

// A package without a license file: MIT has one standard text to fill with its author; anything else fails.
/** @param {string} folder @param {{license: string}} entry */
function missingNpmLicense(folder, entry) {
  const manifest = JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
  const author = typeof manifest.author === "string" ? manifest.author : manifest.author?.name;
  if (entry.license !== "MIT" || !author) {
    throw new Error(`${folder}: no license file, and no MIT license with an author to fill in`);
  }
  return template("mit.txt", { copyright: author });
}
