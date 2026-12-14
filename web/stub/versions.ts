// The stub's template versions (REQ-010 §2.7, A1.2): `rust` released as the contract's `several` example lists them,
// each version readable as a template and a preview, and every other template never released. Reads are refused in
// the server's order: a query parameter the read does not name, a `.git` name, a version outside the grammar, then a
// version the template has no release of.

import type { Flattened, Release, Template, TemplateVersions } from "../src/lib/api/types.ts";
import type { ContractExamples } from "./examples.ts";
import type { StubLibrary } from "./library.ts";
import { label, refusal, type StubResponse, shownOf, templateNotFound } from "./names.ts";
import { gitNameRefusal } from "./template-names.ts";

/** The template the contract's examples release. */
export const RELEASED = "rust";

/** What the core's grammar refuses beyond the contract's pattern (`Version::parse`). */
const MAX_LENGTH = 64;
const MAX_NUMBER = 4294967295;

/** Valid preset name (`[A-Za-z0-9_-]+`, matching core `check_preset_name`). */
const PRESET_NAME = /^[A-Za-z0-9_-]+$/;

/** How one operation reads a template now and at a release. */
interface Reads {
  now(name: string): Template | Flattened | undefined;
  at(release: Release): Template | Flattened;
  presetRefusal?: (name: string) => StubResponse | undefined;
}

export class StubVersions {
  readonly #examples: ContractExamples;
  readonly #library: StubLibrary;
  readonly #pattern: RegExp;
  readonly #released: TemplateVersions;

  constructor(examples: ContractExamples, library: StubLibrary) {
    this.#examples = examples;
    this.#library = library;
    this.#pattern = examples.pattern("Version");
    this.#released = examples.of("listTemplateVersions", "200", "several") as TemplateVersions;
  }

  /** `listTemplateVersions`: the latest first, empty for a template never released. */
  list(url: URL): StubResponse {
    const name = url.searchParams.get("name") ?? "";
    const refused = gitNameRefusal(name);
    if (refused !== undefined || name === RELEASED) {
      return refused ?? { status: 200, body: structuredClone(this.#released) };
    }
    const known = this.#library.template(name) !== undefined;
    return known ? { status: 200, body: { template: label(name), versions: [] } } : templateNotFound(name);
  }

  /** `getTemplate`; at a version, the contract's `atVersion` example as that release. */
  template(url: URL): StubResponse {
    return this.#read(url, {
      now: (name) => this.#library.template(name),
      at: (release) => ({
        ...(this.#examples.of("getTemplate", "200", "atVersion") as Template),
        description: label(`Rust projects (${release.version})`),
        ...readAt(release),
      }),
    });
  }

  /** `previewTemplate`; at a version, the contract's `atVersion` example as that release. */
  preview(url: URL): StubResponse {
    const rawPreset = url.searchParams.get("preset");
    const parsed = parsePresetList(rawPreset);
    return this.#read(url, {
      now: (name) => this.#library.preview(name, parsed ?? []),
      at: (release) => ({
        ...(this.#examples.of("previewTemplate", "200", "atVersion") as Flattened),
        presets: (parsed ?? []).map(label),
        ...readAt(release),
      }),
      presetRefusal: (name) => {
        if (parsed === undefined) {
          return { status: 400, body: this.#examples.of("previewTemplate", "400", "unreadableValue") };
        }
        const missing = parsed.length === 0 ? undefined : this.#library.unknownPreset(name, parsed);
        return missing === undefined
          ? undefined
          : refusal(422, "library-error", `preset \`${shownOf(missing)}\` does not exist`);
      },
    });
  }

  #read(url: URL, reads: Reads): StubResponse {
    const name = url.searchParams.get("name") ?? "";
    const version = url.searchParams.get("version");
    const refused = gitNameRefusal(name) ?? this.#versionRefusal(version);
    if (refused !== undefined) {
      return refused;
    }
    if (version === null) {
      const presetRefused = reads.presetRefusal?.(name);
      if (presetRefused !== undefined) {
        return presetRefused;
      }
      const found = reads.now(name);
      return found === undefined ? templateNotFound(name) : { status: 200, body: found };
    }
    const release = this.#release(name, version);
    if (release === undefined) {
      return versionNotFound(name, version);
    }
    return reads.presetRefusal?.(name) ?? { status: 200, body: reads.at(release) };
  }

  #release(name: string, version: string): Release | undefined {
    const releases = name === RELEASED ? this.#released.versions : [];
    return releases.find((release) => release.version === version);
  }

  #versionRefusal(version: string | null): StubResponse | undefined {
    if (version === null || isVersion(version, this.#pattern)) {
      return undefined;
    }
    const shown = shownOf(version.slice(0, MAX_LENGTH));
    const rule = "a version is two or three numbers, `x.y` or `x.y.z`, then an optional `-suffix`";
    return refusal(400, "invalid-version", `version \`${shown}\` is refused: ${rule}`);
  }
}

/** The contract's pattern, and the core's limits it cannot say. */
function isVersion(text: string, pattern: RegExp): boolean {
  const [numbers = ""] = text.split("-");
  const fits = numbers.split(".").every((number) => Number(number) <= MAX_NUMBER);
  return pattern.test(text) && text.length <= MAX_LENGTH && fits && !text.toLowerCase().endsWith(".lock");
}

/** What an answer at a release says of where it was read. */
function readAt(release: Release): { commit: string; version: string } {
  return { commit: release.commit, version: release.version };
}

/** Parses `preset=`: null -> []; malformed, empty or duplicate -> undefined. */
function parsePresetList(raw: string | null): string[] | undefined {
  if (raw === null) {
    return [];
  }
  if (raw === "") {
    return undefined;
  }
  const names = raw.split(",");
  if (names.some((name) => !PRESET_NAME.test(name))) {
    return undefined;
  }
  return new Set(names).size === names.length ? names : undefined;
}

function versionNotFound(name: string, version: string): StubResponse {
  const shown = shownOf(name);
  return refusal(
    404,
    "version-not-found",
    `\`${shown}@${version}\` is no release of \`${shown}\`; name a version it has`,
  );
}
