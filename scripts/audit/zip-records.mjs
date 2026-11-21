// Prints the number of files in a zip archive (scripts/update-advisories.sh: the default shell, where the refresh
// runs, has no tool that lists a zip); scripts/audit/zip-count.mjs counts them.
// Usage: node zip-records.mjs <archive.zip>

import { readFileSync } from "node:fs";
import { countFiles } from "./zip-count.mjs";

try {
  process.stdout.write(`${countFiles(readFileSync(process.argv[2] ?? ""))}\n`);
} catch (error) {
  process.stderr.write(`zip-records.mjs: ${error instanceof Error ? error.message : error}\n`);
  process.exitCode = 1;
}
