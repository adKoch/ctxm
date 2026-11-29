// The stub refuses a query an operation's contract entry does not accept as the server does, on every operation the
// contract lists: `400 bad-request` in one line and the server's words, an unknown field's name quoted, escaped and
// cut and its value never shown; a field given twice, a value outside its `enum`, or a required one left out is
// refused too.

import { describe, expect, it } from "vitest";
import { ContractStub, shownOf } from "../stub/contract.ts";
import { TOKEN } from "./helpers.ts";

const stub = new ContractStub();

/** Every operation of the contract with a query that holds exactly its required fields. */
const OPERATIONS = stub.examples.operations().map((operation) => {
  const required = operation.parameters.filter((parameter) => parameter.required);
  const query = required.map((parameter) => `${parameter.name}=${parameter.values?.[0] ?? "x"}`);
  return { ...operation, required: required.map((parameter) => parameter.name), query };
});

/** A field as a query sends it, and its name decoded: markup, a quote, a backtick and an escape character. */
const HOSTILE_FIELD = { query: "ev%3Cb%3E%22il%60%1B=kept-out", name: 'ev<b>"il`\u001b' };

interface Refusal {
  url: string;
  status: number;
  body: { error: string; message: string };
}

/** The stub's answer to `method` at the contract's `path` with the query `fields`, its body sent as `contentType`. */
function refusalOf(method: string, path: string, fields: string[], contentType = "application/json"): Refusal {
  const url = `/api/v1${path}${fields.length === 0 ? "" : `?${fields.join("&")}`}`;
  const body = method === "POST" ? "{}" : null;
  const answer = stub.answer({ method, url, authorization: `Bearer ${TOKEN}`, contentType, body });
  return { url: `${method} ${url}`, status: answer.status, body: answer.body as Refusal["body"] };
}

describe("a query the contract does not accept", () => {
  // catches: the stub answering an operation the server refuses for an undeclared query field, or in other words than the server's, so a screen that sends one passes against the stub and fails on the server.
  it("is refused on every operation, an unknown field named quoted and escaped, in the server's words", () => {
    const words = `unknown query parameter "${shownOf(HOSTILE_FIELD.name)}"`;
    for (const { method, path, query } of OPERATIONS) {
      const refused = refusalOf(method, path, [...query, HOSTILE_FIELD.query]);

      expect(refused, refused.url).toMatchObject({ status: 400, body: { error: "bad-request", message: words } });
      expect(refused.body.message).not.toContain("kept-out");
    }
  });

  // catches: the stub answering an unknown field otherwise than the contract's own example does, in its message, its word or its `cli`, or echoing a name of any length.
  it("names an unknown field as the contract's example does and cuts a long name", () => {
    for (const { id, method, path, query } of OPERATIONS) {
      const refused = refusalOf(method, path, [...query, "evil=1"]);

      expect(refused.body, refused.url).toEqual(stub.examples.of(id, "400", "undeclaredParameter"));
    }
    const { method, path, query } = OPERATIONS[0] ?? { method: "", path: "", query: [] };
    const long = refusalOf(method, path, [...query, `${"n".repeat(10_000)}=1`]);
    expect(long.body.message).toBe(`unknown query parameter "${"n".repeat(40)}..."`);
  });

  // catches: the stub answering a declared field given twice, which the server refuses.
  it("is refused when a declared field is given twice, in the server's words", () => {
    for (const { method, path, query } of OPERATIONS.filter((operation) => operation.query.length > 0)) {
      const refused = refusalOf(method, path, [...query, query[0] ?? ""]);

      expect(refused, refused.url).toMatchObject({ status: 400, body: { error: "bad-request" } });
      expect(refused.body.message).toBe("a query parameter is given twice");
    }
  });

  // catches: the stub answering an operation without a field its contract entry requires, or naming another, which the server refuses naming that field.
  it("is refused when a required field is left out, naming it, in the server's words", () => {
    for (const { method, path, required, query } of OPERATIONS) {
      for (const [index, name] of required.entries()) {
        const refused = refusalOf(
          method,
          path,
          query.filter((_, at) => at !== index),
        );

        expect(refused, refused.url).toMatchObject({ status: 400, body: { error: "bad-request" } });
        expect(refused.body.message).toBe(`missing query parameter "${name}"`);
      }
    }
  });

  // catches: the stub wording a `save` other than `new` or `edit` otherwise than the server and the contract's `unreadableValue`, or showing the value.
  it("is refused when a value is outside its enum, as the contract's example says and without the value", () => {
    const example = stub.examples.of("checkTemplate", "400", "unreadableValue");
    for (const save of ["copy", "", "NEW"]) {
      const refused = refusalOf("POST", "/templates/check", [`save=${save}`]);

      expect(refused, refused.url).toMatchObject({ status: 400, body: example });
      expect(refused.body).toEqual(example);
    }
    expect(JSON.stringify(example)).not.toMatch(/copy|NEW/);
  });

  // catches: a query refusal answered to a body that is not JSON, or a type that only starts like JSON taken as JSON, where the server's guard answers 415 before any query is read.
  it("is not read when the body is not JSON: that is a 415 first, as the guard answers it", () => {
    for (const contentType of ["application/x-www-form-urlencoded", "application/jsonp", "text/plain"]) {
      const refused = refusalOf("POST", "/templates/compose", ["evil=1"], contentType);

      expect(refused.status, contentType).toBe(415);
    }
  });
});
