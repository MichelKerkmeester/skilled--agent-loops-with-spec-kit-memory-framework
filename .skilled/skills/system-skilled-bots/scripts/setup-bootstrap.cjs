// ───────────────────────────────────────────────────────────────────
// MODULE: Setup Bootstrap
// ───────────────────────────────────────────────────────────────────
//
// Every other verb needs tsx before it can load, and node_modules is not
// committed, so the first command an operator runs must start in plain
// CommonJS. This module is that start: it reads the runtime's Node range,
// finds npm on PATH and checks that tsx resolves from both runtime roots,
// then names the exact npm commands before it runs them. It requires no
// package, so it runs on a checkout whose node_modules folders are missing.
//
// The CLI requires this file and hands it its own streams, its own confirm
// function and the skilled tree path, so nothing here reads a terminal or
// decides what a yes means.

'use strict';

const { spawnSync } = require('node:child_process');
const { accessSync, constants, readFileSync, realpathSync, statSync } = require('node:fs');
const path = require('node:path');

// ───────────────────────────────────────────────────────────────────
// 1. CONSTANTS
// ───────────────────────────────────────────────────────────────────

// The install order, because the bots runtime imports deep-loop modules, so
// deep-loop has to be there first.
const RUNTIME_PATHS = Object.freeze([
  path.join('.skilled', 'skills', 'system-deep-loop', 'runtime'),
  path.join('.skilled', 'skills', 'system-skilled-bots', 'runtime'),
]);

// The one manifest that states the Node range, read from the tree rather than
// repeated here so the check cannot drift from the runtime it guards.
const ENGINES_SOURCE = path.join('.skilled', 'skills', 'system-skilled-bots', 'runtime', 'package.json');

// The request the CLI resolves at load, so this stage tests the same one.
const TSX_REQUEST = 'tsx/esm/api';

// The exit codes the CLI maps onto its own, kept here so a caller reads a name
// rather than a number.
const EXIT = Object.freeze({ failed: 1, needsTty: 4, waiting: 5 });

// ───────────────────────────────────────────────────────────────────
// 2. VERSIONS
// ───────────────────────────────────────────────────────────────────

/**
 * Read a version as three numbers.
 *
 * @param {string} text - A version with or without a leading v
 * @returns {number[]|null} The three numbers, or null when the text is not one
 */
function parseVersion(text) {
  if (typeof text !== 'string') return null;
  const match = /^v?(\d+)\.(\d+)\.(\d+)$/.exec(text);
  if (match === null) return null;
  return [Number(match[1]), Number(match[2]), Number(match[3])];
}

/**
 * Order two parsed versions.
 *
 * @param {number[]} left - The first version
 * @param {number[]} right - The second version
 * @returns {number} -1, 0 or 1 as left sorts before, with or after right
 */
function compareVersions(left, right) {
  for (let index = 0; index < 3; index += 1) {
    if (left[index] !== right[index]) return left[index] < right[index] ? -1 : 1;
  }
  return 0;
}

/**
 * Whether a version falls inside a range the runtime's engines field may hold.
 *
 * Only the three forms the runtime uses are read, so a range this reader does
 * not understand answers null and is reported to the operator instead of
 * failing a machine that would have worked.
 *
 * @param {string} range - Alternatives joined by ||
 * @param {string} version - The Node version to test
 * @returns {boolean|null} True when an alternative holds, false when none does, null when either side does not parse
 */
function satisfiesRange(range, version) {
  const target = parseVersion(version);
  if (target === null || typeof range !== 'string') return null;

  const tests = [];
  for (const alternative of range.split('||').map((part) => part.trim())) {
    if (alternative.startsWith('^')) {
      const floor = parseVersion(alternative.slice(1));
      if (floor === null) return null;
      const ceiling = [floor[0] + 1, 0, 0];
      tests.push((candidate) => compareVersions(candidate, floor) >= 0 && compareVersions(candidate, ceiling) < 0);
      continue;
    }
    if (alternative.startsWith('>=')) {
      const floor = parseVersion(alternative.slice(2));
      if (floor === null) return null;
      tests.push((candidate) => compareVersions(candidate, floor) >= 0);
      continue;
    }
    const exact = parseVersion(alternative);
    if (exact === null) return null;
    tests.push((candidate) => compareVersions(candidate, exact) === 0);
  }

  return tests.some((test) => test(target));
}

// ───────────────────────────────────────────────────────────────────
// 3. PATH LOOKUP
// ───────────────────────────────────────────────────────────────────

/**
 * Whether a path is an executable regular file. A folder, a broken link or a
 * mode without execute is not one.
 *
 * @param {string} candidate - The path to test
 * @returns {boolean} True when the path can be executed as a file
 */
function isExecutableFile(candidate) {
  try {
    accessSync(candidate, constants.X_OK);
    return statSync(candidate).isFile();
  } catch {
    return false;
  }
}

/**
 * The absolute path of an executable file named `name` in the first PATH
 * folder that holds one, or null.
 *
 * The rule is restated from the runtime's host-tools module, which is
 * TypeScript this stage cannot load. An unset or empty PATH is null rather
 * than a search of the working directory, and relative folders are skipped
 * for the same reason: a file inside the checkout could otherwise stand in
 * for a host tool.
 *
 * @param {string} name - The command name to look for
 * @param {object} env - The environment whose PATH is searched
 * @returns {string|null} The path found, or null
 */
function findOnPath(name, env) {
  const search = env !== null && typeof env === 'object' && typeof env.PATH === 'string' ? env.PATH : '';
  if (search === '') return null;
  for (const folder of search.split(path.delimiter)) {
    if (folder === '' || !path.isAbsolute(folder)) continue;
    const candidate = path.join(folder, name);
    if (isExecutableFile(candidate)) return candidate;
  }
  return null;
}

// ───────────────────────────────────────────────────────────────────
// 4. REPORT
// ───────────────────────────────────────────────────────────────────

/**
 * A folder's real path, or its resolved path when it cannot be read.
 *
 * A tree that does not exist yet still has to be named in the consent lines,
 * so the fallback keeps the report printable instead of throwing.
 *
 * @param {string} target - The folder to resolve
 * @returns {string} The real path, or the resolved one
 */
function realPathOrResolved(target) {
  try {
    return realpathSync(target);
  } catch {
    return path.resolve(target);
  }
}

/**
 * The Node range the runtime's manifest states.
 *
 * A manifest that is missing, unreadable or without an engines.node string
 * answers a null range, which the check reports as a failed step rather than
 * as a version outside a range nobody read.
 *
 * @param {string} tree - The skilled tree's real path
 * @returns {{range: string|null, source: string}} The range and the file it came from
 */
function readNodeRange(tree) {
  const source = path.join(tree, ENGINES_SOURCE);
  try {
    const manifest = JSON.parse(readFileSync(source, 'utf8'));
    const engines = manifest !== null && typeof manifest === 'object' ? manifest.engines : null;
    const range = engines !== null && typeof engines === 'object' && typeof engines.node === 'string' ? engines.node : null;
    return { range, source };
  } catch {
    return { range: null, source };
  }
}

/**
 * Everything stage one knows before it asks anything.
 *
 * The tsx probe swallows its error on purpose: the resolve failure text names
 * a module path, and a line the operator reads should say what is missing
 * rather than quote a loader's message.
 *
 * @param {object} options - The tree, the checkout, the environment and the two seams a test fakes
 * @param {string} options.skilledTree - The skilled tree, linked or vendored
 * @param {string} options.checkoutRoot - The repository the operator ran the command in
 * @param {object} options.env - The environment whose PATH is searched
 * @param {string} [options.nodeVersion] - The Node version to test
 * @param {Function} [options.resolve] - The resolver the tsx probe calls
 * @returns {object} The report every later step reads
 */
function bootstrapReport({ skilledTree, checkoutRoot, env, nodeVersion = process.version, resolve = require.resolve }) {
  const tree = realPathOrResolved(skilledTree);
  const repo = realPathOrResolved(checkoutRoot);
  const fromRepo = path.relative(repo, tree);
  const outsideRepo = fromRepo.startsWith('..') || path.isAbsolute(fromRepo);

  const { range, source } = readNodeRange(tree);
  const node = {
    ok: range === null ? null : satisfiesRange(range, nodeVersion),
    version: nodeVersion,
    range,
    source,
  };

  const npm = findOnPath('npm', env);

  const roots = RUNTIME_PATHS.map((rel) => {
    const root = path.join(tree, rel);
    let tsx = true;
    try {
      resolve(TSX_REQUEST, { paths: [root] });
    } catch {
      tsx = false;
    }
    return { root, tsx };
  });

  const commands = roots.map((root) => `npm ci --prefix ${root.root}`);
  const ready = node.ok === true && npm !== null && roots.every((root) => root.tsx);

  return { tree, outsideRepo, node, npm, roots, commands, ready };
}

// ───────────────────────────────────────────────────────────────────
// 5. CONSENT
// ───────────────────────────────────────────────────────────────────

/**
 * What the operator reads before a yes.
 *
 * The tree is named because a linked tree installs outside the checkout, and
 * the install-script line is there because npm runs a package's own scripts
 * while it installs, which a yes has to cover.
 *
 * @param {object} report - A report from bootstrapReport
 * @returns {string[]} The lines, in the order they print
 */
function consentLines(report) {
  const lines = [`bots: setup installs the runtime dependencies in ${report.tree}`];
  if (report.outsideRepo) lines.push(`bots: ${report.tree} is outside this repository, because .skilled links to it`);
  lines.push("bots: npm runs each package's install scripts while it installs");
  return lines;
}

// ───────────────────────────────────────────────────────────────────
// 6. CHECK DOCUMENT
// ───────────────────────────────────────────────────────────────────

/**
 * The node step of a check document.
 *
 * A null ok means the range was never read, so the detail names the file
 * instead of a range, because there is no range to quote.
 *
 * @param {object} node - The node field of a report
 * @returns {object} The step
 */
function nodeStep(node) {
  if (node.ok === true) return { id: 'node', state: 'done', by: 'found', detail: `node ${node.version}` };
  if (node.ok === false) return { id: 'node', state: 'failed', by: null, detail: `node ${node.version} is outside ${node.range}` };
  return { id: 'node', state: 'failed', by: null, detail: `cannot read engines.node from ${node.source}` };
}

/**
 * The npm step of a check document.
 *
 * @param {string|null} npm - The npm path a report found
 * @returns {object} The step
 */
function npmStep(npm) {
  if (npm !== null) return { id: 'npm', state: 'done', by: 'found', detail: null };
  return { id: 'npm', state: 'missing', by: null, detail: 'npm is not on PATH' };
}

/**
 * The deps step of a check document.
 *
 * The detail carries both commands, so an operator who reads only the check
 * still sees the whole install rather than the first half of it.
 *
 * @param {object} report - A report from bootstrapReport
 * @returns {object} The step
 */
function depsStep(report) {
  if (report.roots.every((root) => root.tsx)) return { id: 'deps', state: 'done', by: 'found', detail: null };
  return { id: 'deps', state: 'missing', by: null, detail: `missing deps: ${report.commands.join(' then ')}` };
}

/**
 * The document `setup --check` prints and the doctor route reads.
 *
 * @param {object} report - A report from bootstrapReport
 * @returns {{version: number, scope: string, steps: object[], next: string|null}} The document
 */
function checkDocument(report) {
  const steps = [nodeStep(report.node), npmStep(report.npm), depsStep(report)];
  const next = steps.every((step) => step.state === 'done') ? null : 'bots setup';
  return { version: 1, scope: 'first-run', steps, next };
}

/**
 * The same document as one line per step, for a terminal.
 *
 * @param {object} report - A report from bootstrapReport
 * @returns {string[]} One line per step
 */
function checkLines(report) {
  return checkDocument(report).steps.map((step) => (
    step.detail === null ? `${step.id} ${step.state}` : `${step.id} ${step.state}: ${step.detail}`
  ));
}

/**
 * One step of a document by id.
 *
 * @param {object} document - A document from checkDocument
 * @param {string} id - The step id to read
 * @returns {object} The step
 */
function stepOf(document, id) {
  return document.steps.find((step) => step.id === id);
}

// ───────────────────────────────────────────────────────────────────
// 7. INSTALL
// ───────────────────────────────────────────────────────────────────

/**
 * Install both runtime dependency roots after a yes.
 *
 * The first failure returns at once, so a broken deep-loop install never
 * reaches the bots root and leaves half a tree behind a message that says
 * both succeeded.
 *
 * @param {object} options - The report, the confirm function, the runner and the line writer
 * @param {object} options.report - A report from bootstrapReport
 * @param {Function} options.confirm - Asked with the exact commands, answers true only for a yes
 * @param {Function} options.run - Runs one argv and answers { status }
 * @param {Function} options.out - Writes one consent line
 * @returns {Promise<{kind: string, detail?: string}>} done, waiting or failed
 */
async function installDeps({ report, confirm, run, out }) {
  if (report.npm === null) return { kind: 'failed', detail: 'npm is not on PATH' };

  for (const line of consentLines(report)) out(line);

  if (!(await confirm(report.commands))) return { kind: 'waiting', detail: 'setup-waiting' };

  for (const root of report.roots) {
    const result = run([report.npm, 'ci', '--prefix', root.root]);
    if (result.status !== 0) return { kind: 'failed', detail: `npm ci --prefix ${root.root} exited ${String(result.status)}` };
  }

  return { kind: 'done' };
}

// ───────────────────────────────────────────────────────────────────
// 8. STAGE ONE
// ───────────────────────────────────────────────────────────────────

/**
 * Run stage one and say whether stage two may load.
 *
 * A ready report returns before anything is written, so a machine that is
 * already set up sees no line and no prompt. Every other path writes only to
 * the streams it was handed, which is what lets a test drive it with no
 * terminal and no host.
 *
 * @param {object} options - The mode, the flags, the tree, the checkout, the environment, the streams and the seams
 * @param {string} options.mode - setup, check or remove
 * @param {boolean} options.json - Whether a check prints the document as JSON
 * @param {boolean} options.tty - Whether a terminal can answer a prompt
 * @param {string} options.skilledTree - The skilled tree, linked or vendored
 * @param {string} options.checkoutRoot - The repository the operator ran the command in
 * @param {object} options.env - The environment whose PATH is searched
 * @param {object} options.io - The stdout and stderr streams and the confirm function
 * @param {object} [options.seams] - The node version, resolver and runner a test fakes
 * @returns {Promise<{proceed: boolean, exit?: number}>} Whether stage two runs, and the exit code when it does not
 */
async function stageOne({ mode, json, tty, skilledTree, checkoutRoot, env, io, seams = {} }) {
  const buildReport = () => bootstrapReport({
    skilledTree,
    checkoutRoot,
    env,
    nodeVersion: seams.nodeVersion ?? process.version,
    resolve: seams.resolve ?? require.resolve,
  });

  const report = buildReport();
  if (report.ready) return { proceed: true };

  const document = checkDocument(report);

  if (mode === 'check') {
    if (json) {
      io.stdout.write(`${JSON.stringify(document)}\n`);
    } else {
      for (const line of checkLines(report)) io.stdout.write(`${line}\n`);
    }
    return { proceed: false, exit: EXIT.failed };
  }

  if (report.node.ok !== true) {
    io.stderr.write(`bots: setup-step-failed: node: ${stepOf(document, 'node').detail}\n`);
    return { proceed: false, exit: EXIT.failed };
  }

  if (report.npm === null) {
    io.stderr.write('bots: setup-step-failed: npm: npm is not on PATH\n');
    return { proceed: false, exit: EXIT.failed };
  }

  if (mode === 'remove') {
    io.stderr.write(`bots: setup-step-failed: deps: ${stepOf(document, 'deps').detail}\n`);
    return { proceed: false, exit: EXIT.failed };
  }

  if (!tty) {
    for (const command of report.commands) io.stdout.write(`  ${command}\n`);
    io.stderr.write('bots: setup-needs-tty: nothing changed\n');
    return { proceed: false, exit: EXIT.needsTty };
  }

  const run = seams.run ?? ((argv) => {
    const result = spawnSync(argv[0], argv.slice(1), { stdio: 'inherit', env });
    return { status: result.status };
  });

  const outcome = await installDeps({
    report,
    confirm: io.confirm,
    run,
    out: (line) => io.stdout.write(`${line}\n`),
  });

  if (outcome.kind === 'failed') {
    io.stderr.write(`bots: setup-step-failed: deps: ${outcome.detail}\n`);
    return { proceed: false, exit: EXIT.failed };
  }

  if (outcome.kind === 'waiting') {
    io.stderr.write(`bots: setup-waiting: deps: ${outcome.detail}\n`);
    return { proceed: false, exit: EXIT.waiting };
  }

  if (buildReport().ready) return { proceed: true };

  io.stderr.write('bots: setup-step-failed: deps: tsx still does not resolve after npm ci\n');
  return { proceed: false, exit: EXIT.failed };
}

module.exports = {
  RUNTIME_PATHS,
  ENGINES_SOURCE,
  parseVersion,
  satisfiesRange,
  findOnPath,
  bootstrapReport,
  consentLines,
  checkDocument,
  checkLines,
  installDeps,
  stageOne,
};
