// The stub refuses a query field an operation's contract entry does not declare as the server does: on every
// operation, `400 bad-request` in the server's words, the field's name escaped and its value not shown; a declared
// field given twice is refused too.

import { describe, expect, it } from "vitest";
import { ContractStub, shownOf } from "../stub/contract.ts";
import { TOKEN } from "./helpers.ts";

const GAME = encodeURIComponent("/home/me/game");

/** Every operation of the contract, with the query fields it declares. */
const OPERATIONS: [string, string][] = [
  ["GET", "/library"],
  ["GET", "/templates"],
  ["GET", "/templates/detail?name=rust"],
  ["GET", "/templates/preview?name=rust"],
  ["GET", "/templates/versions?name=rust"],
  ["GET", "/fragments?path=rust%2FCLAUDE.md"],
  ["GET", "/templates/edit?name=rust"],
  ["POST", "/templates/compose"],
  ["POST", "/templates/description"],
  ["POST", "/templates/new"],
  ["POST", "/templates/edit"],
  ["POST", "/templates/check?save=new"],
  ["GET", "/projects"],
  ["GET", `/projects/status?project=${GAME}`],
  ["GET", `/projects/diff?project=${GAME}`],
  ["GET", `/projects/incoming?project=${GAME}`],
  ["GET", `/projects/draft?project=${GAME}`],
  ["GET", `/projects/conflict?project=${GAME}&file=CLAUDE.md`],
  ["POST", "/projects/resolution/plan"],
  ["POST", "/projects/resolution"],
];

/** A field as a query sends it, and its name decoded: markup, a quote and an escape character. */
const HOSTILE_FIELD = { query: "ev%3Cb%3E%22il%1B=kept-out", name: 'ev<b>"il\u001b' };

/** The stub's answer to `method` at `target` with `field` added to its query: status, word and message. */
function refusalOf(method: string, target: string, field: string): [string, number, string, string] {
  const url = `/api/v1${target}${target.includes("?") ? "&" : "?"}${field}`;
  const answer = new ContractStub().answer({
    method,
    url,
    authorization: `Bearer ${TOKEN}`,
    contentType: null,
    body: null,
  });
  const { error, message } = answer.body as { error: string; message: string };
  return [url, answer.status, error, message];
}

describe("a query field the contract does not declare", () => {
  // catches: the stub answering an operation the server refuses for an undeclared query field, or in other words than the server's, so a screen that sends one passes against the stub and fails on the server.
  it("is refused on every operation as a bad request naming the field escaped, in the server's words", () => {
    const words = `unknown query parameter \`${shownOf(HOSTILE_FIELD.name)}\``;
    for (const [method, target] of OPERATIONS) {
      const [url, ...refused] = refusalOf(method, target, HOSTILE_FIELD.query);

      expect([url, ...refused]).toEqual([url, 400, "bad-request", words]);
      expect(refused[2]).not.toContain("kept-out");
    }
  });

  // catches: the stub answering a declared field given twice, which the server refuses.
  it("is refused when a declared field is given twice, in the server's words", () => {
    for (const [method, target] of OPERATIONS.filter(([, target]) => target.includes("?"))) {
      const first = target.split("?")[1]?.split("&")[0] ?? "";
      const [url, ...refused] = refusalOf(method, target, first);

      expect([url, ...refused]).toEqual([url, 400, "bad-request", "a query parameter is given twice"]);
    }
  });
});
