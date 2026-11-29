// The stub follows the server where its guard and its query check read the contract: an `enum` behind a `$ref`, a word
// the stub has no checks for, and a body that is not JSON on any method and path.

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
  const behindRef = text
    .replace(INLINE_ENUM, "            $ref: '#/components/schemas/SaveWord'")
    .replace(SCHEMAS, `${SCHEMAS}    SaveWord:\n      type: string\n      enum: [${words}]\n`);
  return new ContractStub(new ContractExamples(behindRef));
}

function check(stub: ContractStub, save: string): { status: number; body: unknown } {
  const url = `/api/v1/templates/check?save=${save}`;
  const request = {
    method: "POST",
    url,
    authorization: `Bearer ${TOKEN}`,
    contentType: "application/json",
    body: "{}",
  };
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

  // catches: the stub taking a save word it has no checks for as `new`, so a word added to the contract is answered as if it were built.
  it("refuses a word the contract names and the stub has no checks for", () => {
    const refused = check(stubWithSaveWords("new, edit, third"), "third");

    expect(refused).toMatchObject({ status: 400, body: { error: "bad-request" } });
  });
});

describe("the stub's guard", () => {
  // catches: the 415 for a body that is not JSON answering only a POST on a known operation, where the guard answers any method on any path.
  it("answers 415 to a body that is not JSON on a GET and on a path that is no operation", () => {
    const stub = new ContractStub();
    for (const [method, url] of [
      ["GET", "/api/v1/templates"],
      ["DELETE", "/api/v1/nothing-here"],
      ["POST", "/api/v1/nothing-here"],
    ] as const) {
      const request = { method, url, authorization: `Bearer ${TOKEN}`, contentType: "text/plain", body: "x" };

      expect(stub.answer(request), `${method} ${url}`).toMatchObject({ status: 415 });
    }
  });
});
