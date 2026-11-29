// The stub's own names and content: Labels made as the core makes them, and the hostile cases the contract's examples
// lack (RLO, ZWSP, NBSP, NUL, markup).

import type { ErrorBody, Label } from "../src/lib/api/types.ts";

const ESCAPED_AS_WORD: Record<string, string> = {
  "\0": "\\0",
  "\\": "\\\\",
  '"': '\\"',
  "\n": "\\n",
  "\t": "\\t",
  "\r": "\\r",
};
const ESCAPED_AS_CODE = /[\p{Cc}\p{Cf}\p{Cn}\p{Co}\p{Cs}\p{Zl}\p{Zp}\p{Grapheme_Extend}]|(?! )\p{Zs}/u;

/** The core's `escaped` (Rust `escape_debug`), as far as the stub's names need it. */
export function shownOf(raw: string): string {
  return Array.from(raw, (character) => {
    const word = ESCAPED_AS_WORD[character];
    if (word !== undefined) {
      return word;
    }
    return ESCAPED_AS_CODE.test(character) ? `\\u{${(character.codePointAt(0) ?? 0).toString(16)}}` : character;
  }).join("");
}

export function label(raw: string): Label {
  return { raw, shown: shownOf(raw) };
}

/** Template names the stub adds to the contract's examples. */
export const HOSTILE = {
  rlo: `invoice${String.fromCodePoint(0x202e)}exe.md`,
  zwsp: `zero${String.fromCodePoint(0x200b)}width`,
  markup: '<img src=x onerror="alert(1)">',
} as const;

/** The content of the stub's plain fragments: an RLO, a ZWSP, an NBSP and a NUL, besides ordinary text. */
export const HOSTILE_CONTENT = [
  "# Rules",
  `an RLO ${String.fromCodePoint(0x202e)} here, a ZWSP ${String.fromCodePoint(0x200b)} here`,
  `an NBSP ${String.fromCodePoint(0xa0)} and a NUL ${String.fromCodePoint(0)}`,
  "",
].join("\n");

/** The contract's denylist (docs/api/README.md, Denylist): the last path segment, case ignored. */
const DENYLISTED = /(^|\/)(\.env(\..*)?|[^/]*\.(key|pem|p12|pfx)|id_rsa|id_dsa|id_ecdsa|id_ed25519)$/i;

export function isDenylisted(path: string): boolean {
  return DENYLISTED.test(path);
}

export interface StubResponse {
  status: number;
  body: unknown;
}

/** An error the examples do not hold, in the contract's `Error` shape. */
export function refusal(status: number, word: string, message: string): StubResponse {
  const body: ErrorBody = { error: word, message, cli: { code: 1, meaning: "error" } };
  return { status, body };
}

export function templateNotFound(raw: string): StubResponse {
  return refusal(404, "template-not-found", `template \`${shownOf(raw)}\` does not exist`);
}

/** `shownOf`, cut with `...` where it would print more than `length` characters; an escape is kept whole or left out. */
export function shownWithin(raw: string, length: number): string {
  let shown = "";
  let printed = 0;
  for (const character of raw) {
    const next = shownOf(character);
    printed += Array.from(next).length;
    if (printed > length) {
      return `${shown}...`;
    }
    shown += next;
  }
  return shown;
}
