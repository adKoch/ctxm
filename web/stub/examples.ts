// The examples in docs/api/openapi.yaml, read at start so the stub answers what the contract shows.

import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parse } from "yaml";

// Not `new URL(path, import.meta.url)`: Vite rewrites that form into a served asset URL.
export const CONTRACT_PATH = resolve(dirname(fileURLToPath(import.meta.url)), "../../docs/api/openapi.yaml");

type Node = Record<string, unknown>;

/** A query parameter an operation declares, whether the contract requires it, and its `enum` when it has one. */
export interface QueryParameter {
  name: string;
  required: boolean;
  values?: string[];
}

/** An operation of the contract, by its id, method and path, with the query it declares. */
export interface ContractOperation {
  id: string;
  method: string;
  path: string;
  parameters: QueryParameter[];
}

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

  /** The `pattern` of a schema in `components/schemas`: `examples.pattern("Version")`; throws when it has none. */
  pattern(schema: string): RegExp {
    const components = this.#document.components as Record<string, Record<string, Node>>;
    const pattern = components.schemas?.[schema]?.pattern;
    if (typeof pattern !== "string") {
      throw new Error(`no pattern for the schema ${schema}`);
    }
    return new RegExp(pattern);
  }

  /** The query parameters the operation at `method` and `path` (`/templates/detail`) declares; undefined for no such operation. */
  queryParameters(method: string, path: string): QueryParameter[] | undefined {
    const operation = this.#operationAt(method, path);
    if (operation === undefined) {
      return undefined;
    }
    const parameters = (operation.parameters ?? []) as Node[];
    return parameters
      .map((parameter) => this.#resolvedParameter(parameter))
      .filter((parameter) => parameter.in === "query")
      .map((parameter) => queryParameter(parameter, this.#schemas()));
  }

  /** Every operation of the contract: its id, its method, its path (`/templates/compose`) and its declared query. */
  operations(): ContractOperation[] {
    const paths = this.#document.paths as Record<string, Record<string, Node>>;
    return Object.entries(paths).flatMap(([path, methods]) =>
      Object.entries(methods).map(([method, operation]) => {
        const verb = method.toUpperCase();
        const id = String(operation.operationId);
        return { id, method: verb, path, parameters: this.queryParameters(verb, path) ?? [] };
      }),
    );
  }

  /** The operation id at `method` and `path` (`/templates/compose`); undefined for no such operation. */
  operationAt(method: string, path: string): string | undefined {
    const id = this.#operationAt(method, path)?.operationId;
    return typeof id === "string" ? id : undefined;
  }

  #operationAt(method: string, path: string): Node | undefined {
    const paths = this.#document.paths as Record<string, Record<string, Node>>;
    return paths[path]?.[method.toLowerCase()];
  }

  #schemas(): Record<string, Node> {
    const components = this.#document.components as Record<string, Record<string, Node>>;
    return components.schemas ?? {};
  }

  /** The parameter, following a `$ref` to `components/parameters`. */
  #resolvedParameter(parameter: Node): Node {
    const ref = parameter.$ref;
    const components = this.#document.components as Record<string, Record<string, Node>>;
    const resolved =
      typeof ref === "string" ? components.parameters?.[ref.replace("#/components/parameters/", "")] : parameter;
    if (resolved === undefined) {
      throw new Error(`no parameter ${String(ref)} in the contract`);
    }
    return resolved;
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

/** A resolved parameter as the stub reads it; `values` only for a schema with an `enum`, inline or behind a `$ref`. */
function queryParameter(parameter: Node, schemas: Record<string, Node>): QueryParameter {
  const name = String(parameter.name);
  const required = parameter.required === true;
  const values = schemaOf(parameter.schema as Node | undefined, schemas)?.enum;
  return Array.isArray(values) ? { name, required, values: values.map(String) } : { name, required };
}

/** The schema, following a `$ref` to `components/schemas`; throws for a `$ref` to no schema. */
function schemaOf(schema: Node | undefined, schemas: Record<string, Node>): Node | undefined {
  const ref = schema?.$ref;
  const resolved = typeof ref === "string" ? schemas[ref.replace("#/components/schemas/", "")] : schema;
  if (typeof ref === "string" && resolved === undefined) {
    throw new Error(`no schema ${ref} in the contract`);
  }
  return resolved;
}

// The stub's Markdown files, which the contract's examples lack (REQ-003 §4): one with every block a preview
// renders, and a hostile one. Hidden characters are made with `String.fromCodePoint`, never typed into this file.

/** Headings, nested lists, a code block, a table with aligned columns, links and a blockquote. */
export const MARKDOWN_FILE = [
  "# Rules for the project",
  "",
  "Some *emphasis*, **strong** text, `inline code` and a [link](https://example.com/docs).",
  "",
  "## Lists",
  "",
  "- first",
  "  - nested",
  "    1. deeper",
  "- second",
  "",
  "```sh",
  "cargo test --workspace",
  "```",
  "",
  "| Name | Count | Note |",
  "|:-----|------:|:----:|",
  "| a | 1 | centred |",
  "",
  "> A quote.",
  "",
].join("\n");

/** Raw HTML, a script tag, `javascript:` and `data:` links, outside images and hidden characters. */
export const HOSTILE_MARKDOWN = [
  "# Hostile",
  "",
  "<script>window.ctxmRan = true</script>",
  "",
  '<img src="https://example.com/x.png" onerror="window.ctxmRan = true">',
  "",
  'Inline <b style="color: red" onclick="window.ctxmRan = true">bold</b> markup.',
  "",
  "[run](javascript:window.ctxmRan=true) [data](data:text/html;base64,PHNjcmlwdD48L3NjcmlwdD4=) <javascript:void(0)>",
  "",
  "![outside image](https://example.com/track.png) ![data image](data:image/png;base64,iVBORw0KGgo=)",
  "",
  `an RLO ${String.fromCodePoint(0x202e)} here, a ZWSP ${String.fromCodePoint(0x200b)} here`,
  "",
].join("\n");
