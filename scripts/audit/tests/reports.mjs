// Reports in the shapes cargo-audit and osv-scanner write, for the audit's tests; only the fields the readers use.

/**
 * A cargo-audit report (`cargo-audit audit --json`) with the given vulnerabilities and warnings, and settings that
 * hide nothing unless overridden.
 * @param {{ vulnerable?: object[], warnings?: Record<string, unknown>, settings?: object, packages?: unknown }} parts
 */
export function crateReport({ vulnerable = [], warnings = {}, settings = {}, packages = 123 } = {}) {
  return {
    database: {},
    lockfile: { "dependency-count": packages },
    settings: { target_arch: [], target_os: [], severity: null, ignore: [], ...settings },
    vulnerabilities: { found: vulnerable.length > 0, count: vulnerable.length, list: vulnerable },
    warnings,
  };
}

/** One entry of a cargo-audit report's vulnerability list or warnings. */
export function crateAdvisory(name = "libz-sys", version = "1.1.29", id = "RUSTSEC-2026-0544", title = "overflow") {
  return { advisory: { id, title }, package: { name, version } };
}

/**
 * An osv-scanner report (`osv-scanner scan source --format json`) of one lock with the given packages.
 * @param {object[]} packages
 */
export function npmReport(packages = []) {
  return { results: [{ source: { path: "package-lock.json", type: "lockfile" }, packages }] };
}

/**
 * One package of an osv-scanner report with its advisories.
 * @param {string} [name] @param {string} [version] @param {object[]} [advisories]
 */
export function npmPackage(name = "happy-dom", version = "21.0.1", advisories = [npmAdvisory()]) {
  return { package: { name, version, ecosystem: "npm" }, vulnerabilities: advisories };
}

/** One advisory of an osv-scanner package. */
export function npmAdvisory(id = "GHSA-834v-8h66-3h79", summary = "host code execution") {
  return { id, summary };
}

/** Every C0 and C1 control character, DEL and the bidirectional controls: none may reach a terminal raw. */
// biome-ignore lint/suspicious/noControlCharactersInRegex: the control characters are what the test looks for
export const RAW_CONTROL = /[\u0000-\u001f\u007f-\u009f\u200e\u200f\u202a-\u202e\u2066-\u2069\u2028\u2029]/u;
