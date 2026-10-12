// The contract stub as Connect middleware for Vite's dev server (vite.config.ts): `npm run dev`, then open
// http://localhost:5173/#token=<any 64 hex digits> for a manual check in a browser (docs/web-ui.md).

import type { IncomingMessage, ServerResponse } from "node:http";
import { ContractStub } from "./contract.ts";

export function contractStubMiddleware() {
  const stub = new ContractStub();
  return (request: IncomingMessage, response: ServerResponse) => {
    const chunks: Buffer[] = [];
    request.on("data", (chunk: Buffer) => chunks.push(chunk));
    request.on("end", () => {
      const answer = stub.answer({
        method: request.method ?? "GET",
        // Connect strips the mount path; put it back.
        url: `/api/v1${request.url ?? ""}`,
        authorization: request.headers.authorization ?? null,
        contentType: request.headers["content-type"] ?? null,
        body: chunks.length === 0 ? null : Buffer.concat(chunks).toString("utf8"),
      });
      response.statusCode = answer.status;
      response.setHeader("Content-Type", "application/json");
      response.setHeader("Cache-Control", "no-store");
      response.end(JSON.stringify(answer.body));
    });
  };
}
