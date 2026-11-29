// The stub follows the server where its guard and its query check read the contract: an `enum` behind a `$ref`, a
// word the stub has no checks for, and a body that is not JSON on any method and path.

import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { ContractStub } from "../stub/contract.ts";
import { CONTRACT_PATH, ContractExamples } from "../stub/examples.ts";
import { TOKEN } from "./helpers.ts";

const INLINE_ENUM = "            type: string\n            enum: [new, edit]";
const SCHEMAS = "\n  schemas:\n";

/** The contract with the `save` words behind a `$ref` to a schema of its own, holding `words`. */
function stubWithSaveWords(words: string): ContractStub {
  const text = readFileSync(CONTRACT_PATH, "utf8");
  const behindRef = replacedOnce(text, INLINE_ENUM, "            $ref: '#/components/schemas/SaveWord'");
  const schema = `${SCHEMAS}    SaveWord:\n      type: string\n      enum: [${words}]\n`;
  return new ContractStub(new ContractExamples(replacedOnce(behindRef, SCHEMAS, schema)));
}

/** `text` with its one `from` replaced; throws when the contract has no single `from`, so no test runs unpatched. */
function replacedOnce(text: string, from: string, to: string): string {
  if (text.split(from).length !== 2) {
    throw new Error(`the contract has no single ${JSON.stringify(from)}`);
  }
  return text.replace(from, to);
}

/** A new template's save at the library's commit: a body every check for `new` takes. */
function draftOf(stub: ContractStub): string {
  const content = { encoding: "utf-8", text: "a" };
  const file = { kind: "written", path: "a.md", content, executable: false, target: "a.md", render: false };
  return JSON.stringify({ name: "fresh", readAt: stub.library.commit, variables: [], entries: [file] });
}

function check(stub: ContractStub, save: string, body = "{}"): { status: number; body: unknown } {
  const url = `/api/v1/templates/check?save=${save}`;
  const request = { method: "POST", url, authorization: `Bearer ${TOKEN}`, contentType: "application/json", body };
  return stub.answer(request);
}

describe("the stub's query check", () => {
  // catches: the stub reading only an inline enum, so a parameter whose enum sits behind a $ref takes any value.
  it("refuses a word outside an enum that sits behind a $ref", () => {
    const stub = stubWithSaveWords("new, edit");

    const unreadable = stub.examples.of("checkTemplate", "400", "unreadableValue");

    expect(check(stub, "copy")).toEqual({ status: 400, body: unreadable });
    expect(check(stub, "new").body).not.toEqual(unreadable);
  });

  // catches: the stub taking a save word it has no checks for as `new`, so a new contract word is answered as built.
  it("refuses a word the contract names and the stub has no checks for", () => {
    const stub = stubWithSaveWords("new, edit, third");
    const draft = draftOf(stub);

    expect(check(stub, "new", draft).status).toBe(200);
    expect(check(stub, "third", draft)).toMatchObject({ status: 400, body: { error: "bad-request" } });
  });
});

describe("the stub's guard", () => {
  // catches: the 415 for a body that is not JSON answering only a POST on a known operation, not any method and path.
  it("answers 415 to a body that is not JSON on a GET and on a path that is no operation", () => {
    const stub = new ContractStub();
    const unsupported = { status: 415, body: stub.examples.of("createTemplate", "415", "form") };
    for (const [method, url] of [
      ["GET", "/api/v1/templates"],
      ["DELETE", "/api/v1/nothing-here"],
      ["POST", "/api/v1/nothing-here"],
    ] as const) {
      const request = { method, url, authorization: `Bearer ${TOKEN}`, contentType: "text/plain", body: "x" };

      expect(stub.answer(request), `${method} ${url}`).toEqual(unsupported);
    }
  });

  // catches: the stub's guard answering 415 to an empty body, which the server's guard takes as no body at all.
  it("lets an empty body with a type that is not JSON through, as no body", () => {
    const request = { method: "GET", url: "/api/v1/templates", authorization: `Bearer ${TOKEN}` };

    expect(new ContractStub().answer({ ...request, contentType: "text/plain", body: "" }).status).toBe(200);
  });
});
