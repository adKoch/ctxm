// Every driver the check knows, in the order of the summary. A new driver is one file here and one line below
// (wiki/pages/web-ui/checks/browser-drivers/extending.md).

import { addresses } from "./addresses.mjs";
import { clashWarning } from "./clash-warning.mjs";
import { hostileNames } from "./hostile-names.mjs";
import { keyboard } from "./keyboard.mjs";
import { look } from "./look.mjs";
import { mergeConflicts } from "./merge-conflicts.mjs";
import { mergeInsertion } from "./merge-insertion.mjs";
import { templateVersions } from "./template-versions.mjs";

/**
 * @typedef {object} Driver
 * @property {string} name what `scripts/browser-check.sh <name>` runs, and the name of its log
 * @property {boolean} inDefaultRun whether a run without names includes it
 * @property {((root: import("../fixtures/root.mjs").Root) => void)[]} fixtures applied in order to a fresh root
 * @property {(environment: NodeJS.ProcessEnv) => unknown} [refuseSettings] throws a Refusal for a setting of the host's
 *   environment the driver cannot run with; called before anything starts
 * @property {(visit: import("../lib/visit.mjs").Visit) => Promise<void>} drive fails by `visit.report.expect` or
 *   by throwing
 */

/** @type {Driver[]} */
export const DRIVERS = [
  mergeConflicts,
  hostileNames,
  templateVersions,
  clashWarning,
  addresses,
  look,
  keyboard,
  mergeInsertion,
];
