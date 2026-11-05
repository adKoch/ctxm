// A template's variables as the editor holds them (REQ-004 §3.2): names and default values, which a file with
// `render` fills in. A name the core would refuse (`crates/core/src/library/variables.rs`, its words) or one given
// twice is found here, so a save refused for it sends nothing and the field says why. A refusal names the variable
// escaped, so a hostile name cannot hide or reorder its line (REQ-004 §4).

import { typedText } from "../visible";

/** A variable of the draft; `id` keeps its row while names change. */
export interface DraftVariable {
  id: number;
  name: string;
  value: string;
}

let lastId = 0;

/** A variable of the draft, new or as read. */
export function draftVariable(name = "", value = ""): DraftVariable {
  lastId += 1;
  return { id: lastId, name, value };
}

/** Names the core keeps for its built-ins (`RESERVED_NAMES`). */
const RESERVED = ["project", "true", "false", "none", "True", "False", "None", "not"];

const IDENTIFIER = /^[A-Za-z_][A-Za-z0-9_]*$/;

/** Why `variable`'s name is refused among `variables`, naming it escaped, or null. */
export function problemOf(variable: DraftVariable, variables: readonly DraftVariable[]): string | null {
  const reason = reasonOf(variable, variables);
  const name = quoted(variable.name);
  return reason === null || name === null ? reason : `${name}: ${reason}`;
}

/** The first refused variable with its reason, as a save refusal shows it; null when all are fine. */
export function firstProblem(variables: readonly DraftVariable[]): string | null {
  for (const [index, variable] of variables.entries()) {
    const reason = reasonOf(variable, variables);
    if (reason !== null) {
      const name = quoted(variable.name);
      const which = name === null ? `variable ${index + 1}` : `variable ${index + 1} (${name})`;
      return `${which}: ${reason}; nothing was written`;
    }
  }
  return null;
}

/** Why `variable`'s name is refused among `variables`, without the name, or null. */
function reasonOf(variable: DraftVariable, variables: readonly DraftVariable[]): string | null {
  const problem = nameProblem(variable.name);
  if (problem !== null) {
    return problem;
  }
  const first = variables.find((each) => each.name === variable.name);
  return first !== undefined && first.id !== variable.id ? "the name is given twice" : null;
}

/** Why the core refuses `name` (its rule, its words), or null; a name given twice is not looked for. */
export function nameProblem(name: string): string | null {
  if (!IDENTIFIER.test(name)) {
    return "a variable name is letters, digits and `_`, not starting with a digit";
  }
  return RESERVED.includes(name) ? "the name is reserved for a built-in" : null;
}

/**
 * The name in backticks with its hidden characters as `\u{X}`, as `Shown` shows a typed name: a right-to-left
 * override or a zero-width space can neither hide nor reorder the line. Null for a blank name.
 */
function quoted(name: string): string | null {
  return name === "" ? null : `\`${typedText(name)}\``;
}
