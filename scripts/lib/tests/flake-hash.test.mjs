// The hash a named shell carries, as the scripts make it (print_flake_hash, scripts/lib/common.sh), against the rule
// nix/named-shells.nix follows: the sha256 of flake.nix, flake.lock and every `*.nix` name readDir lists in nix/,
// dotfiles too, sorted by bytes; joined, then hashed. A case adds nix/ files to a scratch copy and makes the hash
// both ways.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { copyScripts, flakeHashOf } from "./scratch.mjs";

// A UTF-8 locale whose collation ignores the hyphen, so `default-shell.nix` sorts after `default.nix` in it and
// before it in byte order.
const UTF8_LOCALE = { LC_ALL: "en_US.UTF-8" };

/**
 * Makes a scratch copy whose nix/ also holds the given files, each with its name as content.
 * @param {...string} names
 */
function copyWithNixFiles(...names) {
  const root = copyScripts("flake-hash");
  for (const name of names) writeFileSync(join(root, "nix", name), `# ${name}\n`);
  return root;
}

/**
 * The hash by the rule Nix follows, made without the scripts.
 * @param {string} root
 */
function hashAsNixMakesIt(root) {
  const nixNames = readdirSync(join(root, "nix"))
    .filter((name) => name.endsWith(".nix"))
    .sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
  const files = ["flake.nix", "flake.lock", ...nixNames.map((name) => join("nix", name))];
  const joined = files.map((file) => sha256(readFileSync(join(root, file)))).join("");
  return sha256(joined);
}

/** @param {string | Buffer} content */
function sha256(content) {
  return createHash("sha256").update(content).digest("hex");
}

/**
 * True when the locale is reachable here and orders the two names otherwise than bytes do.
 * @param {string} root
 */
function localeReordersNames(root) {
  const listed = execFileSync("bash", ["-c", 'cd "$1" && echo default*.nix', "_", join(root, "nix")], {
    encoding: "utf8",
    env: { ...process.env, ...UTF8_LOCALE },
  });
  return listed.trim() === "default.nix default-shell.nix";
}

// catches: the glob sorts nix/ by the caller's locale, so a shell built from the files now is taken for a stale one
// and every named-shell script is refused.
test("the nix/ files are hashed in byte order under a UTF-8 locale", (context) => {
  const root = copyWithNixFiles("default.nix", "default-shell.nix");
  if (!localeReordersNames(root)) return context.skip(`${UTF8_LOCALE.LC_ALL} is not reachable here`);
  assert.equal(flakeHashOf(root, UTF8_LOCALE), hashAsNixMakesIt(root));
});

// catches: a tracked nix/ dotfile is hashed by Nix and not by the scripts, so every named-shell script is refused.
test("a nix/ file whose name starts with a dot is hashed as Nix hashes it", () => {
  const root = copyWithNixFiles(".hidden.nix");
  assert.equal(flakeHashOf(root), hashAsNixMakesIt(root));
});
