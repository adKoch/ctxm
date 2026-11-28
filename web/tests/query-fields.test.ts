// The stub refuses a query field an operation's contract entry does not declare as the server does: on every
// operation, `400 bad-request`, the field's name escaped and its value not shown.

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

describe("a query field the contract does not declare", () => {
  // catches: the stub answering an operation the server refuses for an undeclared query field, so a screen that sends one passes against the stub and fails on the server.
  it("is refused on every operation as a bad request naming the field escaped", () => {
    const stub = new ContractStub();
    for (const [method, target] of OPERATIONS) {
      const joint = target.includes("?") ? "&" : "?";
      const url = `/api/v1${target}${joint}${HOSTILE_FIELD.query}`;
      const answer = stub.answer({ method, url, authorization: `Bearer ${TOKEN}`, contentType: null, body: null });
      const { error, message } = answer.body as { error: string; message: string };

      expect([url, answer.status, error]).toEqual([url, 400, "bad-request"]);
      expect(message).toContain(shownOf(HOSTILE_FIELD.name));
      expect(message).not.toContain("kept-out");
    }
  });
});
