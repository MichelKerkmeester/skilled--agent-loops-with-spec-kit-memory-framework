// ───────────────────────────────────────────────────────────────────
// MODULE: Host Tool Table and Brew Plan
// ───────────────────────────────────────────────────────────────────
//
// Setup may install a host tool only through brew and only after a typed
// yes, so the plan is data the caller shows before it runs anything. The
// lookup reads the PATH folders directly and never spawns a shell, so a
// missing tool or a stale PATH folder changes only what the operator is
// told. When brew is absent the plan is one line the operator runs by hand,
// because setup has no other package manager to fall back on and a piped
// installer would run outside the yes the operator gave.

import { accessSync, constants, statSync } from 'node:fs';
import { delimiter, isAbsolute, join } from 'node:path';

// ───────────────────────────────────────────────────────────────────
// 1. TYPES & CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** A host tool setup can need: its command name, its brew formula and the page that documents it. */
export interface HostTool {
  name: 'signal-cli' | 'cloudflared' | 'cargo';
  formula: string;
  page: string;
}

/**
 * The host tools a channel or the screen build needs, keyed by their command name.
 *
 * The screen's row is keyed by cargo, the command a build runs, while brew
 * installs it from the rust formula.
 *
 * Frozen so a step reading the table cannot add or replace a row, because
 * the formula and page it names are what a step prints to the operator.
 */
export const HOST_TOOLS: Readonly<Record<'signal-cli' | 'cloudflared' | 'cargo', HostTool>> = Object.freeze({
  'signal-cli': { name: 'signal-cli', formula: 'signal-cli', page: 'https://formulae.brew.sh/formula/signal-cli' },
  cloudflared: { name: 'cloudflared', formula: 'cloudflared', page: 'https://formulae.brew.sh/formula/cloudflared' },
  cargo: { name: 'cargo', formula: 'rust', page: 'https://formulae.brew.sh/formula/rust' },
});

/**
 * What a step shows for one tool: the argv a run would execute, or the line
 * the operator runs instead. Never a shell string, so no plan can carry a
 * pipe or a redirect into the command an operator approved.
 */
export type ToolPlan =
  /** brew is on PATH: the exact argv, and the same command as one line for the prompt. */
  | { kind: 'install'; argv: string[]; command: string }
  /** brew is absent: what the operator does by hand, in one line. */
  | { kind: 'manual'; line: string };

// ───────────────────────────────────────────────────────────────────
// 2. PATH LOOKUP
// ───────────────────────────────────────────────────────────────────

/** Whether a path is an executable regular file. A folder, a broken link or a mode without execute is not one. */
function isExecutableFile(path: string): boolean {
  try {
    accessSync(path, constants.X_OK);
    return statSync(path).isFile();
  } catch {
    return false;
  }
}

/**
 * The absolute path of an executable file named `name` in the first PATH
 * folder that holds one, or null. Pure file reads, no spawn.
 *
 * An unset or empty PATH is null rather than a search of the working
 * directory. Relative folders are skipped for the same reason: a file inside
 * the checkout could otherwise stand in for a host tool.
 */
export function findOnPath(name: string, env: NodeJS.ProcessEnv): string | null {
  const path = env.PATH ?? '';
  if (path === '') return null;
  for (const folder of path.split(delimiter)) {
    if (folder === '' || !isAbsolute(folder)) continue;
    const candidate = join(folder, name);
    if (isExecutableFile(candidate)) return candidate;
  }
  return null;
}

// ───────────────────────────────────────────────────────────────────
// 3. PLANS
// ───────────────────────────────────────────────────────────────────

/**
 * How to get `tool` onto this machine, decided only by whether brew is on
 * PATH.
 *
 * The operator's typed yes covers the argv this returns, so the plan is
 * built before anything runs and the run executes the same plan it showed.
 */
export function installPlan(tool: HostTool, env: NodeJS.ProcessEnv): ToolPlan {
  const brew = findOnPath('brew', env);
  if (brew === null) return { kind: 'manual', line: `install ${tool.name} from ${tool.page}, then run this again` };
  return { kind: 'install', argv: [brew, 'install', tool.formula], command: `brew install ${tool.formula}` };
}

/**
 * What removing a tool setup installed does, decided by the same brew lookup
 * as `installPlan` so a machine that installed a tool can also remove it.
 *
 * A tool a package manager setup did not install reads as a manual line,
 * because removing it another way would take away a binary setup never placed.
 */
export function uninstallPlan(tool: HostTool, env: NodeJS.ProcessEnv): ToolPlan {
  const brew = findOnPath('brew', env);
  if (brew === null) return { kind: 'manual', line: `uninstall ${tool.name} with your package manager` };
  return { kind: 'install', argv: [brew, 'uninstall', tool.formula], command: `brew uninstall ${tool.formula}` };
}
