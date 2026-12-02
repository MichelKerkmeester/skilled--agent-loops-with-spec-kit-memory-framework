// ───────────────────────────────────────────────────────────────────
// MODULE: Setup Bootstrap Tests
// ───────────────────────────────────────────────────────────────────
//
// Stage one of `bots setup` is the only command that runs before tsx exists,
// so every case drives it in this process with a fake Node version, a fake
// resolver and a fake runner. No case runs npm, reads a keyboard or touches a
// real tree: the fixture tree and the fake npm live in temp folders, and the
// answer rule is the CLI's own confirmChange rather than a copy of it.

import { chmodSync, mkdirSync, realpathSync, symlinkSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, relative } from 'node:path';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { BOTS_CLI } from './runner-support.js';
import { cleanupTemp, tempDir } from './support.js';

// ───────────────────────────────────────────────────────────────────
// 1. THE MODULE UNDER TEST
// ───────────────────────────────────────────────────────────────────

/** A stream the stage prints on, collected into a string by the caller. */
interface Renderer {
  write(text: string): void;
}

/** What the stage asks the terminal, so a case answers the typed yes from a string. */
interface StageIo {
  stdout: Renderer;
  stderr: Renderer;
  confirm(commands: string[]): boolean | Promise<boolean>;
}

/** The three seams a case fakes, so no case reads this machine's Node, resolver or npm. */
interface Seams {
  nodeVersion?: string;
  resolve?: (request: string, options: { paths: string[] }) => string;
  run?: (argv: string[]) => { status: number | null };
}

/** One stageOne call. */
interface StageOptions {
  mode: 'setup' | 'check' | 'remove';
  json: boolean;
  tty: boolean;
  skilledTree: string;
  checkoutRoot: string;
  env: NodeJS.ProcessEnv;
  io: StageIo;
  seams?: Seams;
}

/** What stage one answered: whether stage two may load, and the exit code when it may not. */
interface StageResult {
  proceed: boolean;
  exit?: number;
}

/** One step of a check document. */
interface CheckStep {
  id: string;
  state: string;
  by: string | null;
  detail: string | null;
}

/** The document `setup --check --json` prints. */
interface CheckDocument {
  version: number;
  scope: string;
  steps: CheckStep[];
  next: string | null;
}

/** The report every later step reads. */
interface Report {
  tree: string;
  outsideRepo: boolean;
  node: { ok: boolean | null; version: string; range: string | null; source: string };
  npm: string | null;
  roots: Array<{ root: string; tsx: boolean }>;
  commands: string[];
  ready: boolean;
}

/** What bootstrapReport is told, with the two seams a case fakes. */
interface ReportOptions {
  skilledTree: string;
  checkoutRoot: string;
  env: NodeJS.ProcessEnv;
  nodeVersion?: string;
  resolve?: (request: string, options: { paths: string[] }) => string;
}

/** The stage-one surface this suite drives. */
interface Bootstrap {
  stageOne(options: StageOptions): Promise<StageResult>;
  bootstrapReport(options: ReportOptions): Report;
  consentLines(report: Report): string[];
  satisfiesRange(range: string, version: string): boolean | null;
  findOnPath(name: string, env: NodeJS.ProcessEnv): string | null;
}

/** The CLI's own answer rule, so a case proves the yes a setup run waits for is the shipped one. */
interface Cli {
  confirmChange(commands: string[], io: { stdout: Renderer; stderr: Renderer; readLine(): string }): boolean;
}

const BOOTSTRAP = join(import.meta.dirname, '..', '..', 'scripts', 'setup-bootstrap.cjs');

const { stageOne, bootstrapReport, consentLines, satisfiesRange, findOnPath } = createRequire(import.meta.url)(BOOTSTRAP) as Bootstrap;
const { confirmChange } = createRequire(import.meta.url)(BOTS_CLI) as Cli;

/** The Node range the fixture manifest states, the same one the runtime ships. */
const NODE_RANGE = '^22.23.4 || ^24.22.1 || >=26.12.1';

/** A Node version inside the range, so a case that is not about the version passes that step. */
const GOOD_NODE = 'v26.13.0';

/** The line every setup run without a tty ends with. */
const NEEDS_TTY_LINE = 'bots: setup-needs-tty: nothing changed';

/** A stream that keeps nothing, for the consent lines a case does not read. */
const SINK: Renderer = { write: (): void => {} };

afterEach(cleanupTemp);

// ───────────────────────────────────────────────────────────────────
// 2. FIXTURES
// ───────────────────────────────────────────────────────────────────

/**
 * A temp skilled tree holding the manifest the range is read from and both
 * runtime roots, so the report names real folders without a real checkout.
 */
function fixtureTree(): string {
  const tree = tempDir('bots-tree-');
  const runtime = join(tree, '.skilled', 'skills', 'system-skilled-bots', 'runtime');
  mkdirSync(runtime, { recursive: true });
  writeFileSync(join(runtime, 'package.json'), JSON.stringify({ engines: { node: NODE_RANGE } }));
  mkdirSync(join(tree, '.skilled', 'skills', 'system-deep-loop', 'runtime'), { recursive: true });
  return tree;
}

/**
 * A temp PATH folder holding an executable npm.
 *
 * The lookup only asks whether the file can be executed, so the stub is never
 * run and the case that reaches an install hands its own runner in.
 */
function binWithNpm(): string {
  const bin = tempDir('bots-bin-');
  writeFileSync(join(bin, 'npm'), '#!/bin/sh\nexit 0\n');
  chmodSync(join(bin, 'npm'), 0o755);
  return bin;
}

/** A resolver that fails the way a missing tsx does, so the deps step reads missing. */
function missing(): never {
  throw new Error("Cannot find module 'tsx/esm/api'");
}

/** The two streams a stage run prints on, kept as arrays so a case reads them joined. */
function streams(): { out: string[]; err: string[]; io: { stdout: Renderer; stderr: Renderer } } {
  const out: string[] = [];
  const err: string[] = [];
  return {
    out,
    err,
    io: {
      stdout: { write: (text: string): void => { out.push(text); } },
      stderr: { write: (text: string): void => { err.push(text); } },
    },
  };
}

// ───────────────────────────────────────────────────────────────────
// 3. THE CHECK FORM
// ───────────────────────────────────────────────────────────────────

describe('FS-02 missing deps reports both npm ci commands', () => {
  it('check names missing deps and both commands and never the module error', async () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const deepLoop = join(tree, '.skilled', 'skills', 'system-deep-loop', 'runtime');
    const bots = join(tree, '.skilled', 'skills', 'system-skilled-bots', 'runtime');
    const s = streams();
    const result = await stageOne({
      mode: 'check',
      json: false,
      tty: false,
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      io: { ...s.io, confirm: () => false },
      seams: { nodeVersion: GOOD_NODE, resolve: missing },
    });
    expect(result).toEqual({ proceed: false, exit: 1 });
    const printed = s.out.join('');
    expect(printed).toContain('missing deps');
    expect(printed).toContain(`npm ci --prefix ${deepLoop}`);
    expect(printed).toContain(`npm ci --prefix ${bots}`);
    // The resolve failure names a module path, so a line the operator reads must not quote it.
    expect(printed).not.toContain('Cannot find module');
    expect(s.err.join('')).not.toContain('Cannot find module');
  });

  it('check --json is one document whose deps step is missing', async () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const s = streams();
    await stageOne({
      mode: 'check',
      json: true,
      tty: false,
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      io: { ...s.io, confirm: () => false },
      seams: { nodeVersion: GOOD_NODE, resolve: missing },
    });
    const document = JSON.parse(s.out.join('')) as CheckDocument;
    expect(document.version).toBe(1);
    expect(document.scope).toBe('first-run');
    expect(document.steps.map((step) => step.id)).toEqual(['node', 'npm', 'deps']);
    expect(document.steps.find((step) => step.id === 'deps')?.state).toBe('missing');
    expect(document.next).toBe('bots setup');
  });

  it('a ready tree proceeds and prints nothing', async () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const s = streams();
    const result = await stageOne({
      mode: 'check',
      json: false,
      tty: false,
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      io: { ...s.io, confirm: () => false },
      seams: { nodeVersion: GOOD_NODE, resolve: () => '/x' },
    });
    expect(result).toEqual({ proceed: true });
    expect(s.out).toEqual([]);
    expect(s.err).toEqual([]);
  });

  it('a node outside the engines range fails the node step', async () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const s = streams();
    await stageOne({
      mode: 'check',
      json: true,
      tty: false,
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      io: { ...s.io, confirm: () => false },
      seams: { nodeVersion: 'v23.0.0', resolve: missing },
    });
    const document = JSON.parse(s.out.join('')) as CheckDocument;
    const node = document.steps.find((step) => step.id === 'node');
    expect(node?.state).toBe('failed');
    expect(node?.detail).toContain(NODE_RANGE);
  });

  it('the range reader answers only what it understands', () => {
    const table: Array<[string, boolean]> = [
      ['v22.23.4', true],
      ['v22.23.3', false],
      ['v23.0.0', false],
      ['v24.22.1', true],
      ['v26.12.1', true],
      ['v27.0.0', true],
    ];
    for (const [version, expected] of table) {
      expect(satisfiesRange(NODE_RANGE, version), version).toBe(expected);
    }
    // A form the reader does not understand answers null, so the check reports it instead of failing the machine.
    expect(satisfiesRange('~1.2.3', 'v1.2.3')).toBeNull();
  });

  it('setup with no tty prints both commands, exits 4 and runs nothing', async () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const deepLoop = join(tree, '.skilled', 'skills', 'system-deep-loop', 'runtime');
    const bots = join(tree, '.skilled', 'skills', 'system-skilled-bots', 'runtime');
    const s = streams();
    const run = vi.fn(() => ({ status: 0 }));
    const result = await stageOne({
      mode: 'setup',
      json: false,
      tty: false,
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      io: { ...s.io, confirm: () => true },
      seams: { nodeVersion: GOOD_NODE, resolve: missing, run },
    });
    expect(result).toEqual({ proceed: false, exit: 4 });
    expect(run).not.toHaveBeenCalled();
    const printed = s.out.join('');
    expect(printed).toContain(`npm ci --prefix ${deepLoop}`);
    expect(printed).toContain(`npm ci --prefix ${bots}`);
    expect(s.err.join('')).toContain(NEEDS_TTY_LINE);
  });

  it('setup mode refuses a node outside the engines range before any npm call', async () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const s = streams();
    const run = vi.fn(() => ({ status: 0 }));
    const confirm = vi.fn(() => true);
    const result = await stageOne({
      mode: 'setup',
      json: false,
      tty: true,
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      io: { ...s.io, confirm },
      seams: { nodeVersion: '1.0.0', resolve: missing, run },
    });
    expect(result).toEqual({ proceed: false, exit: 1 });
    expect(s.err.join('')).toContain('bots: setup-step-failed: node');
    // A version outside the range fails before the install, so no prompt and no npm run may happen.
    expect(run).not.toHaveBeenCalled();
    expect(confirm).not.toHaveBeenCalled();
  });

  it('remove mode with missing deps fails the deps step and runs nothing', async () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const s = streams();
    const run = vi.fn(() => ({ status: 0 }));
    const result = await stageOne({
      mode: 'remove',
      json: false,
      tty: true,
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      io: { ...s.io, confirm: () => true },
      seams: { nodeVersion: GOOD_NODE, resolve: missing, run },
    });
    expect(result).toEqual({ proceed: false, exit: 1 });
    expect(s.err.join('')).toContain('bots: setup-step-failed: deps');
    // Remove reverses what setup did, so a tree without deps has nothing to undo and must not install.
    expect(run).not.toHaveBeenCalled();
  });

  it('ready needs tsx in both runtime roots', () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const deepLoop = join(tree, '.skilled', 'skills', 'system-deep-loop', 'runtime');
    const bots = join(tree, '.skilled', 'skills', 'system-skilled-bots', 'runtime');
    const onlyBots = bootstrapReport({
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      nodeVersion: GOOD_NODE,
      resolve: (_request, options) => {
        if (options.paths[0].endsWith(bots)) return '/x';
        return missing();
      },
    });
    expect(onlyBots.ready).toBe(false);
    expect(onlyBots.roots[0].tsx).toBe(false);
    expect(onlyBots.roots[1].tsx).toBe(true);
    // The mirror case, because the bots runtime imports deep-loop modules and one root alone is not enough.
    const onlyDeepLoop = bootstrapReport({
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      nodeVersion: GOOD_NODE,
      resolve: (_request, options) => {
        if (options.paths[0].endsWith(deepLoop)) return '/x';
        return missing();
      },
    });
    expect(onlyDeepLoop.ready).toBe(false);
  });

  it('relative PATH folders are skipped', () => {
    const bin = binWithNpm();
    // A relative folder could name a file inside the checkout, so the lookup refuses it.
    expect(findOnPath('npm', { PATH: relative(process.cwd(), bin) })).toBeNull();
    expect(findOnPath('npm', { PATH: bin })).toBe(join(bin, 'npm'));
  });
});

// ───────────────────────────────────────────────────────────────────
// 4. THE ONE TYPED YES
// ───────────────────────────────────────────────────────────────────

describe('FS-02 consent runs both npm ci calls only after yes', () => {
  it('yes runs exactly the two calls in order', async () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const deepLoop = join(tree, '.skilled', 'skills', 'system-deep-loop', 'runtime');
    const bots = join(tree, '.skilled', 'skills', 'system-skilled-bots', 'runtime');
    const s = streams();
    const calls: string[][] = [];
    let installed = false;
    const result = await stageOne({
      mode: 'setup',
      json: false,
      tty: true,
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      io: {
        ...s.io,
        confirm: (commands) => confirmChange(commands, { stdout: SINK, stderr: SINK, readLine: () => 'yes' }),
      },
      seams: {
        nodeVersion: GOOD_NODE,
        resolve: () => {
          if (!installed) throw new Error("Cannot find module 'tsx/esm/api'");
          return '/x';
        },
        run: (argv) => {
          calls.push(argv);
          installed = true;
          return { status: 0 };
        },
      },
    });
    expect(result).toEqual({ proceed: true });
    expect(calls).toEqual([
      [join(bin, 'npm'), 'ci', '--prefix', deepLoop],
      [join(bin, 'npm'), 'ci', '--prefix', bots],
    ]);
  });

  it.each(['no', '', 'y', 'YES', 'yes please'])('the answer %j runs nothing', async (answer) => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const s = streams();
    const run = vi.fn(() => ({ status: 0 }));
    const result = await stageOne({
      mode: 'setup',
      json: false,
      tty: true,
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      io: {
        ...s.io,
        confirm: (commands) => confirmChange(commands, { stdout: SINK, stderr: SINK, readLine: () => answer }),
      },
      seams: { nodeVersion: GOOD_NODE, resolve: missing, run },
    });
    expect(result).toEqual({ proceed: false, exit: 5 });
    expect(run).not.toHaveBeenCalled();
    expect(s.err.join('')).toContain('bots: setup-waiting: deps');
  });

  it('consent names the real path, says when it is outside the repo and says npm runs install scripts', () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const repo = tempDir('bots-repo-');
    symlinkSync(join(tree, '.skilled'), join(repo, '.skilled'));
    const linked = consentLines(bootstrapReport({
      skilledTree: tree,
      checkoutRoot: repo,
      env: { PATH: bin },
      nodeVersion: GOOD_NODE,
      resolve: missing,
    }));
    expect(linked.some((line) => line.includes(tree))).toBe(true);
    expect(linked.some((line) => line.includes('is outside this repository'))).toBe(true);
    expect(linked.some((line) => line.includes('install scripts'))).toBe(true);
    // A vendored tree installs inside the checkout, so the outside line would be a lie there.
    const inside = consentLines(bootstrapReport({
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      nodeVersion: GOOD_NODE,
      resolve: missing,
    }));
    expect(inside.some((line) => line.includes('is outside this repository'))).toBe(false);
  });

  it("consent names the tree's real path when it is reached through a link", () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const hop = tempDir('bots-hop-');
    symlinkSync(tree, join(hop, 'tree'));
    const repo = tempDir('bots-repo-');
    const lines = consentLines(bootstrapReport({
      skilledTree: join(hop, 'tree'),
      checkoutRoot: repo,
      env: { PATH: bin },
      nodeVersion: GOOD_NODE,
      resolve: missing,
    }));
    // The install runs in the real folder, so a line naming the link would send the operator somewhere else.
    expect(lines[0]).toContain(realpathSync(tree));
    expect(lines.some((line) => line.includes(join(hop, 'tree')))).toBe(false);
  });

  it('a failed first npm ci stops before the second', async () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const s = streams();
    const calls: string[][] = [];
    const result = await stageOne({
      mode: 'setup',
      json: false,
      tty: true,
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      io: {
        ...s.io,
        confirm: (commands) => confirmChange(commands, { stdout: SINK, stderr: SINK, readLine: () => 'yes' }),
      },
      seams: {
        nodeVersion: GOOD_NODE,
        resolve: missing,
        run: (argv) => {
          calls.push(argv);
          return { status: 1 };
        },
      },
    });
    expect(result).toEqual({ proceed: false, exit: 1 });
    expect(calls).toHaveLength(1);
    expect(s.err.join('')).toContain('bots: setup-step-failed: deps');
  });

  it('a run whose npm ci leaves tsx missing fails after the recheck', async () => {
    const tree = fixtureTree();
    const bin = binWithNpm();
    const s = streams();
    const run = vi.fn(() => ({ status: 0 }));
    const result = await stageOne({
      mode: 'setup',
      json: false,
      tty: true,
      skilledTree: tree,
      checkoutRoot: tree,
      env: { PATH: bin },
      io: {
        ...s.io,
        confirm: (commands) => confirmChange(commands, { stdout: SINK, stderr: SINK, readLine: () => 'yes' }),
      },
      seams: { nodeVersion: GOOD_NODE, resolve: missing, run },
    });
    expect(result).toEqual({ proceed: false, exit: 1 });
    expect(s.err.join('')).toContain('tsx still does not resolve after npm ci');
    // Both installs ran, so the failure names the recheck rather than a command that never ran.
    expect(run).toHaveBeenCalledTimes(2);
  });
});
