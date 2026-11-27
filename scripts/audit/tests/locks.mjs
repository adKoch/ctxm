// The two small locks the audit's tests scan in a scratch copy, in the forms the stand-in tools read.

/** A Cargo.lock pinning libz-sys 1.1.29 (RUSTSEC-2026-0544) or the fixed 1.1.30. @param {boolean} vulnerable */
export function cargoLock(vulnerable) {
  const packages = [
    ["ctxm", "0.8.0"],
    ["libz-sys", vulnerable ? "1.1.29" : "1.1.30"],
    ["tokio", "1.53.2"],
  ];
  const blocks = packages.map(([name, version]) => `\n[[package]]\nname = "${name}"\nversion = "${version}"\n`);
  return `version = 4\n${blocks.join("")}`;
}

/** A package-lock.json pinning happy-dom 21.0.1 (GHSA-834v-8h66-3h79) or 21.0.2. @param {boolean} vulnerable */
export function npmLock(vulnerable) {
  const packages = {
    "": { name: "web", version: "0.8.0" },
    "node_modules/happy-dom": { version: vulnerable ? "21.0.1" : "21.0.2", dev: true },
    "node_modules/svelte": { version: "5.0.0" },
  };
  return JSON.stringify({ name: "web", version: "0.8.0", lockfileVersion: 3, packages }, null, 2);
}
