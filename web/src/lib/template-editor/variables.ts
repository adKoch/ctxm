// A template's variables as the editor holds them (REQ-004 §3.2): names and default values, which a file with
// `render` fills in. A name the core would refuse (`crates/core/src/library/variables.rs`, its words) or one given
// twice is found here, so a save refused for it sends nothing and the field says why.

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

/** Why `variable`'s name is refused among `variables`, or null. */
export function problemOf(variable: DraftVariable, variables: readonly DraftVariable[]): string | null {
  if (!IDENTIFIER.test(variable.name)) {
    return "a variable name is letters, digits and `_`, not starting with a digit";
  }
  if (RESERVED.includes(variable.name)) {
    return "the name is reserved for a built-in";
  }
  const first = variables.find((each) => each.name === variable.name);
  return first !== undefined && first.id !== variable.id ? "the name is given twice" : null;
}

/** The first refused variable with its reason, as a save refusal shows it; null when all are fine. */
export function firstProblem(variables: readonly DraftVariable[]): string | null {
  for (const [index, variable] of variables.entries()) {
    const problem = problemOf(variable, variables);
    if (problem !== null) {
      return `variable ${index + 1} (\`${variable.name}\`): ${problem}; nothing was written`;
    }
  }
  return null;
}
