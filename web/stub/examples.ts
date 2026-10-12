// The examples in docs/api/openapi.yaml, read at start so the stub answers what the contract shows.

import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parse } from "yaml";

// Not `new URL(path, import.meta.url)`: Vite rewrites that form into a served asset URL.
export const CONTRACT_PATH = resolve(dirname(fileURLToPath(import.meta.url)), "../../docs/api/openapi.yaml");

type Node = Record<string, unknown>;

/** The contract's examples, by operation and status: `examples.of("getTemplate", "200", "linking")`. */
export class ContractExamples {
  readonly #document: Node;

  constructor(text = readFileSync(CONTRACT_PATH, "utf8")) {
    this.#document = parse(text) as Node;
  }

  /** A copy of the example's value; throws when the contract has no such example. */
  of(operationId: string, status: string, example: string): unknown {
    const content = this.#response(operationId, status).content as Record<string, Node> | undefined;
    const examples = content?.["application/json"]?.examples as Record<string, { value: unknown }> | undefined;
    const found = examples?.[example];
    if (found === undefined) {
      throw new Error(`no example ${example} for ${operationId} ${status}`);
    }
    return structuredClone(found.value);
  }

  #operation(operationId: string): Node {
    const paths = this.#document.paths as Record<string, Record<string, Node>>;
    const found = Object.values(paths)
      .flatMap((item) => Object.values(item))
      .find((operation) => operation.operationId === operationId);
    if (found === undefined) {
      throw new Error(`no operation ${operationId} in the contract`);
    }
    return found;
  }

  /** The response, following a `$ref` to `components/responses`. */
  #response(operationId: string, status: string): Node {
    const responses = this.#operation(operationId).responses as Record<string, Node>;
    const response = responses[status];
    const ref = response?.$ref;
    const components = this.#document.components as Record<string, Record<string, Node>>;
    const resolved =
      typeof ref === "string" ? components.responses?.[ref.replace("#/components/responses/", "")] : response;
    if (resolved === undefined) {
      throw new Error(`no response ${status} for ${operationId}`);
    }
    return resolved;
  }
}
