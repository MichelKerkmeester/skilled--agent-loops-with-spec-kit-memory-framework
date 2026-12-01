#!/usr/bin/env node
// Performance measurement harness.
//
// Runs one case from cases.json a fixed number of times and appends one JSON
// line per metric, then renders a median table from those lines.
//
// Every run holds the suite lock, because a full suite running beside a
// measurement moves the numbers the measurement is trying to record. Every run
// also works in its own temp state root, so no measurement can read or write
// the state of the bots installed on this machine.

import { spawn, spawnSync } from 'node:child_process';
import { appendFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { loadavg, tmpdir, userInfo } from 'node:os';
import { basename, dirname, join, resolve, sep } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

// ── Section 1: paths and placeholders ───────────────────────────────────────
// Every path is derived from the harness folder or from git, so the harness
// keeps working from any checkout of this repository.

const HARNESS = dirname(fileURLToPath(import.meta.url));

function gitText(args) {
  const result = spawnSync('git', args, { encoding: 'utf8' });
  if (result.status !== 0) {
    refuse(`git ${args.join(' ')} failed: ${(result.stderr || '').trim()}`);
  }
  return result.stdout.trim();
}

const WT = gitText(['-C', HARNESS, 'rev-parse', '--show-toplevel']);
const HEAD = gitText(['-C', WT, 'rev-parse', '--short=11', 'HEAD']);
const RUNTIME = join(WT, '.skilled', 'skills', 'system-skilled-bots', 'runtime');
const BOTS = join(WT, '.skilled', 'bin', 'bots.cjs');
const LOCK = '/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh';
const SCREEN_BIN = join(WT, '.skilled', 'crates', 'bots-tui', 'target', 'release', 'bots-ui');
const SCREEN_FIXTURE = join(WT, '.skilled', 'crates', 'bots-tui', 'tests', 'fixtures', 'bots');
const STUB_DIR = join(RUNTIME, 'tests', 'fixtures', 'stub-executor');
const FIXTURES = join(RUNTIME, 'tests', 'fixtures', 'channels');
const NODE_BIN = dirname(process.execPath);
const ACCOUNT_HOME = userInfo().homedir;
const PTY = join(HARNESS, 'pty-open.py');

function placeholderValues(ctx) {
  return {
    node: process.execPath,
    nodeBin: NODE_BIN,
    bots: BOTS,
    wt: WT,
    checkout: ctx.paths.checkout,
    tree: ctx.paths.tree,
    out: ctx.paths.out,
    port: ctx.port,
    fixtures: FIXTURES,
    listenerCode: LISTENER_CODE,
    pty: PTY,
    screenBin: SCREEN_BIN,
    screenRepo: ctx.paths.screenRepo,
    screenTree: ctx.paths.screenTree,
  };
}

function fillPlaceholders(token, values) {
  return token.replace(/\{([A-Za-z]+)\}/g, (whole, name) => {
    const value = values[name];
    return value === undefined ? whole : String(value);
  });
}

function caseArgv(ctx) {
  const values = placeholderValues(ctx);
  return ctx.case.argv.map((token) => fillPlaceholders(token, values));
}

// The printable command is what the report shows, so it names the tool a
// reader would type rather than the absolute path this machine happens to use.
const DISPLAY_SWAPS = [
  ['{nodeBin}/npm', 'npm'],
  ['{nodeBin}/npx', 'npx'],
  ['{node}', 'node'],
  ['{bots}', '.skilled/bin/bots.cjs'],
  ['{listenerCode}', '<listener program>'],
  ['{pty}', 'pty-open.py'],
  ['{screenBin}', 'bots-ui'],
  ['{wt}/', ''],
];

function printableCommand(kase) {
  return kase.argv
    .map((token) => DISPLAY_SWAPS.reduce((text, [from, to]) => text.split(from).join(to), token))
    .join(' ');
}

// ── Section 2: the command line ─────────────────────────────────────────────
// A refusal exits 2 before any child runs, so a bad invocation never takes the
// suite lock and never touches a temp root.

const USAGE = [
  'usage: node measure.mjs --case <id> --runs <n> [--out <dir>] [--name <name>] [--soak-seconds <s>]',
  'usage: node measure.mjs --report [--out <dir>] [--name <name>]',
];

function usage(message) {
  process.stderr.write(`usage: ${message}\n`);
  for (const line of USAGE) process.stderr.write(`${line}\n`);
  process.exit(2);
}

function refuse(message) {
  process.stderr.write(`refused: ${message}\n`);
  process.exit(2);
}

function soakSeconds(raw) {
  if (raw === null) return 300;
  const value = Number(raw);
  if (!Number.isInteger(value) || value < 20) refuse('--soak-seconds must be at least 20');
  return value;
}

function parseArgs(argv) {
  const opts = { caseId: null, runs: null, out: null, name: null, soakSeconds: null, report: false };
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (arg === '--report') {
      opts.report = true;
      continue;
    }
    if (arg !== '--case' && arg !== '--runs' && arg !== '--out' && arg !== '--name' && arg !== '--soak-seconds') {
      usage(`unknown option ${arg}`);
    }
    const value = argv[index + 1];
    if (value === undefined || value.startsWith('--')) usage(`${arg} needs a value`);
    index += 1;
    if (arg === '--case') opts.caseId = value;
    else if (arg === '--runs') opts.runs = value;
    else if (arg === '--out') opts.out = value;
    else if (arg === '--name') opts.name = value;
    else opts.soakSeconds = value;
  }
  opts.out = opts.out === null ? resolve(HARNESS, '..') : resolve(opts.out);
  opts.name = opts.name === null ? 'baseline' : opts.name;
  opts.soakSeconds = soakSeconds(opts.soakSeconds);
  if (opts.report) return opts;
  if (opts.caseId === null) usage('--case is required unless --report is given');
  if (opts.runs === null) usage('--runs is required with --case');
  const runs = Number(opts.runs);
  if (!Number.isInteger(runs) || runs < 3) refuse(`--runs ${opts.runs} is below the three-run floor of 3`);
  opts.runs = runs;
  return opts;
}

function readCases() {
  return JSON.parse(readFileSync(join(HARNESS, 'cases.json'), 'utf8'));
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  mkdirSync(opts.out, { recursive: true });
  installSignals();
  if (opts.report) {
    renderReport(opts);
    return;
  }
  const kase = readCases().find((entry) => entry.id === opts.caseId);
  if (kase === undefined) usage(`unknown case ${opts.caseId}`);
  preflight(kase);
  process.exitCode = await runCase(kase, opts);
}

// ── Section 3: the run loop ─────────────────────────────────────────────────
// One attempt at a time, never two, because two runs of the same case would
// contend for the same lock and for the same machine.

const CURRENT = { root: null, holder: null, result: null };

function makePaths(root) {
  const paths = {
    root,
    home: join(root, 'home'),
    xdg: join(root, 'xdg'),
    stateRoot: join(root, 'state', 'system-skilled-bots'),
    tmp: join(root, 'tmp'),
    out: join(root, 'out'),
    checkout: join(root, 'checkout'),
    tree: join(root, 'tree'),
    screenRepo: join(root, 'screen', 'repo'),
    screenTree: join(root, 'screen', 'tree'),
  };
  mkdirSync(paths.home, { recursive: true });
  mkdirSync(paths.xdg, { recursive: true });
  mkdirSync(paths.stateRoot, { recursive: true, mode: 0o700 });
  mkdirSync(paths.tmp, { recursive: true });
  mkdirSync(paths.out, { recursive: true });
  mkdirSync(paths.checkout, { recursive: true });
  mkdirSync(paths.tree, { recursive: true });
  mkdirSync(paths.screenRepo, { recursive: true });
  mkdirSync(paths.screenTree, { recursive: true });
  return paths;
}

function newContext(kase, paths, attemptNo) {
  return {
    case: kase,
    paths,
    env: null,
    port: undefined,
    result: null,
    child: null,
    streams: null,
    spawnedAt: null,
    metrics: {},
    extras: {},
    failure: null,
    attempt: attemptNo,
    command: printableCommand(kase),
    load: 0,
    loaded: false,
    lockWaitMs: 0,
    hostBefore: { ui: [], listen: [] },
    hostAfter: { ui: [], listen: [] },
    at: new Date().toISOString(),
  };
}

async function runCase(kase, opts) {
  const limit = opts.runs + 2;
  let good = 0;
  let attemptNo = 0;
  while (good < opts.runs && attemptNo < limit) {
    attemptNo += 1;
    if (await attempt(kase, opts, attemptNo)) good += 1;
  }
  process.stderr.write(`${kase.id}: ${good} of ${opts.runs} good runs in ${attemptNo} attempts\n`);
  return good === opts.runs ? 0 : 1;
}

async function attempt(kase, opts, attemptNo) {
  const root = mkdtempSync(join(tmpdir(), 'perf-019-'));
  const paths = makePaths(root);
  const ctx = newContext(kase, paths, attemptNo);
  CURRENT.root = root;
  try {
    ctx.env = buildEnv(kase.env, paths);
    assertTempEnv(ctx.env);
    await SETUPS[kase.setup](ctx);
    if (ctx.failure === null) {
      await waitForLoad();
      CURRENT.holder = await takeLock(ctx);
      ctx.load = loadavg()[0];
      ctx.loaded = ctx.load > 8.0;
      ctx.hostBefore = hostSnapshot();
      await KINDS[kase.kind](ctx, opts);
      ctx.hostAfter = hostSnapshot();
      await releaseLock();
      if (ctx.failure === null) await resolveCheck(kase.check)(ctx, opts);
      if (ctx.failure === null) {
        const missing = kase.metrics.find((metric) => !Number.isFinite(ctx.metrics[metric.name]));
        if (missing !== undefined) ctx.failure = `no-metric-${missing.name}`;
      }
    }
  } catch (error) {
    ctx.failure = `error: ${error.message}`;
  } finally {
    await releaseLock();
    writeLines(ctx, opts);
    rmSync(root, { recursive: true, force: true });
    CURRENT.root = null;
    CURRENT.result = null;
  }
  return ctx.failure === null;
}

// ── Section 3.1: child environments ─────────────────────────────────────────
// Only the variables a child needs are copied, so a developer's own shell
// settings cannot change what a measurement resolves.

function buildEnv(kind, paths) {
  const base = {
    HOME: paths.home,
    XDG_STATE_HOME: paths.xdg,
    SKILLED_BOTS_STATE_ROOT: paths.stateRoot,
    TMPDIR: paths.tmp,
    LANG: 'en_US.UTF-8',
  };
  if (kind === 'runtime') {
    return {
      PATH: [STUB_DIR, NODE_BIN, '/usr/bin', '/bin'].join(':'),
      ...base,
      GIT_CONFIG_NOSYSTEM: '1',
    };
  }
  if (kind === 'screen') {
    return {
      PATH: [NODE_BIN, '/usr/bin', '/bin'].join(':'),
      ...base,
      TERM: 'xterm-256color',
    };
  }
  if (kind === 'suite') {
    return {
      PATH: [NODE_BIN, join(ACCOUNT_HOME, '.cargo', 'bin'), '/usr/bin', '/bin', '/usr/sbin', '/sbin'].join(':'),
      ...base,
      GIT_CONFIG_NOSYSTEM: '1',
      NO_COLOR: '1',
      CARGO_HOME: join(ACCOUNT_HOME, '.cargo'),
      RUSTUP_HOME: join(ACCOUNT_HOME, '.rustup'),
    };
  }
  usage(`unknown env ${kind}`);
}

// ── Section 3.2: the refusal check ──────────────────────────────────────────
// A child whose HOME or state root points at the real machine could write the
// real bots state, so the harness refuses before it spawns anything.

function assertTempEnv(env) {
  const prefix = tmpdir() + sep;
  for (const name of ['HOME', 'XDG_STATE_HOME', 'SKILLED_BOTS_STATE_ROOT']) {
    const value = env[name];
    if (typeof value !== 'string' || !value.startsWith(prefix)) {
      refuse(`${name} points outside the temp folder: ${value}`);
    }
  }
}

// ── Section 3.3: the suite lock ─────────────────────────────────────────────
// The lock script frees the lock from its exit trap, so the holder is a child
// whose stdin the harness closes rather than a pid the harness kills.

async function takeLock(ctx) {
  const started = Date.now();
  const holder = spawn('bash', [LOCK, process.cwd(), 'sh', '-c', 'echo locked; exec cat >/dev/null'], {
    stdio: ['pipe', 'pipe', 'inherit'],
  });
  const grace = setTimeout(() => {
    process.stderr.write('waiting for the suite lock\n');
  }, 500);
  try {
    await new Promise((done, fail) => {
      let seen = '';
      holder.stdout.setEncoding('utf8');
      holder.stdout.on('data', (chunk) => {
        seen += chunk;
        if (seen.includes('locked')) done();
      });
      holder.once('error', fail);
      holder.once('exit', (code) => fail(new Error(`the suite lock holder exited with ${code}`)));
    });
  } finally {
    clearTimeout(grace);
  }
  ctx.lockWaitMs = Date.now() - started;
  return holder;
}

async function releaseLock() {
  const holder = CURRENT.holder;
  if (holder === null) return;
  CURRENT.holder = null;
  if (holder.exitCode !== null || holder.signalCode !== null) return;
  const exited = new Promise((done) => holder.once('exit', done));
  holder.stdin.end();
  await exited;
}

async function waitForLoad() {
  let waited = 0;
  let load = loadavg()[0];
  while (load > 8.0 && waited < 600) {
    process.stderr.write(`load ${load.toFixed(2)} is above 8.0, waiting 60 s\n`);
    await sleep(60000);
    waited += 60;
    load = loadavg()[0];
  }
}

// ── Section 4: the one-shot runner ──────────────────────────────────────────
// The child runs detached so its pid is its process group id, which is the
// only group the harness is ever allowed to inspect or kill.

function cwdFor(name, paths) {
  if (name === 'checkout') return paths.checkout;
  if (name === 'runtime') return RUNTIME;
  if (name === 'wt') return WT;
  if (name === 'out') return paths.out;
  usage(`unknown cwd ${name}`);
}

function round(value, digits) {
  const factor = 10 ** digits;
  return Math.round(value * factor) / factor;
}

function collect(stream, cap) {
  const state = { text: '', dropped: false };
  stream.setEncoding('utf8');
  stream.on('data', (chunk) => {
    if (state.text.length >= cap) {
      state.dropped = true;
      return;
    }
    state.text += chunk.slice(0, cap - state.text.length);
  });
  return state;
}

function readRusage(file) {
  let text;
  try {
    text = readFileSync(file, 'utf8');
  } catch {
    return null;
  }
  const cpu = text.match(/([\d.]+)\s+real\s+([\d.]+)\s+user\s+([\d.]+)\s+sys/);
  const rss = text.match(/(\d+)\s+maximum resident set size/);
  if (cpu === null || rss === null) return null;
  return { user: Number(cpu[2]), sys: Number(cpu[3]), rssBytes: Number(rss[1]) };
}

async function runOneShot(ctx) {
  if (ctx.case.check === 'pty-done') return runScreenOneShot(ctx);
  const argv = caseArgv(ctx);
  const cwd = cwdFor(ctx.case.cwd, ctx.paths);
  const timeFile = join(ctx.paths.out, 'time.txt');
  const started = process.hrtime.bigint();
  ctx.at = new Date().toISOString();
  const child = spawn('/usr/bin/time', ['-l', '-o', timeFile, ...argv], {
    cwd,
    env: ctx.env,
    detached: true,
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  const pid = child.pid === undefined ? null : child.pid;
  const result = {
    pid,
    pgid: pid,
    exit: null,
    signal: null,
    stdout: '',
    stderr: '',
    wallMs: 0,
    leftover: [],
    forcedKill: false,
  };
  ctx.result = result;
  CURRENT.result = result;
  const out = collect(child.stdout, 64 * 1024 * 1024);
  const err = collect(child.stderr, 64 * 1024 * 1024);
  try {
    const exited = new Promise((done, fail) => {
      child.once('exit', (code, signal) => done({ code, signal }));
      child.once('error', fail);
    });
    const closed = new Promise((done) => child.once('close', done));
    const { code, signal } = await exited;
    result.wallMs = Number(process.hrtime.bigint() - started) / 1e6;
    result.exit = code;
    result.signal = signal;
    await closed;
    result.stdout = out.text;
    result.stderr = err.text;
    if (ctx.failure === null) {
      const usage = readRusage(timeFile);
      if (usage === null) {
        ctx.failure = 'no-rusage';
      } else {
        ctx.metrics.wall = round(result.wallMs, 1);
        ctx.metrics['max-rss'] = round(usage.rssBytes / 1048576, 1);
        ctx.metrics.cpu = round((usage.user + usage.sys) * 1000, 0);
      }
    }
  } finally {
    await checkGroup(ctx);
  }
}

// ── Section 5: ending a run and checking the group ──────────────────────────
// A leftover process would keep spending the machine after the measurement
// ends, so a run that leaves one is a failed run, not a slow one.

async function checkGroup(ctx) {
  const result = ctx.result;
  if (result === null || result.pgid === null) return;
  const leftover = [];
  const stuck = await pollGroup(result.pgid, 2000);
  if (stuck.length > 0) {
    for (const pid of stuck) {
      killPid(pid);
      leftover.push(pid);
    }
    ctx.failure = 'leftover';
    const again = await pollGroup(result.pgid, 0);
    for (const pid of again) {
      killPid(pid);
      leftover.push(pid);
    }
  }
  result.leftover = leftover;
}

async function pollGroup(pgid, budgetMs) {
  const deadline = Date.now() + budgetMs;
  for (;;) {
    const pids = groupPids(pgid);
    if (pids.length === 0) return [];
    if (Date.now() >= deadline) return pids;
    await sleep(100);
  }
}

function parsePids(text) {
  return text
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '')
    .map(Number)
    .filter((pid) => Number.isInteger(pid) && pid > 0);
}

function groupPids(pgid) {
  const result = spawnSync('pgrep', ['-g', String(pgid)], { encoding: 'utf8' });
  if (result.status !== 0) return [];
  return parsePids(result.stdout);
}

function killPid(pid) {
  try {
    process.kill(pid, 'SIGKILL');
  } catch (error) {
    if (error.code !== 'ESRCH') throw error;
  }
}

// ── Section 5.2: ending a soak ──────────────────────────────────────────────
// A soak child is asked to stop before it is forced, so the record says whether
// the job shut down on its own or had to be killed.

function exitPromise(child) {
  if (child.exitCode !== null || child.signalCode !== null) return Promise.resolve();
  return new Promise((done) => child.once('exit', done));
}

async function endSoak(ctx) {
  const result = ctx.result;
  const child = ctx.child;
  if (result === null || child === null) return;
  if (result.pid !== null && child.exitCode === null && child.signalCode === null) {
    try {
      process.kill(result.pid, 'SIGTERM');
    } catch (error) {
      if (error.code !== 'ESRCH') throw error;
    }
    let timer = null;
    const timeout = new Promise((done) => {
      timer = setTimeout(() => done('timeout'), 2000);
    });
    const outcome = await Promise.race([exitPromise(child).then(() => 'exited'), timeout]);
    clearTimeout(timer);
    if (outcome === 'timeout') {
      try {
        process.kill(-result.pgid, 'SIGKILL');
      } catch (error) {
        if (error.code !== 'ESRCH') throw error;
      }
      result.forcedKill = true;
      await exitPromise(child);
    }
  }
  if (ctx.streams !== null) {
    result.stdout = ctx.streams.out.text;
    result.stderr = ctx.streams.err.text;
  }
  await checkGroup(ctx);
}

// ── Section 5.3: host snapshots ─────────────────────────────────────────────
// The snapshots record what else was running on the machine. They are records
// only, and no pid from a snapshot is ever killed.

function pgrepPids(args) {
  const result = spawnSync('pgrep', args, { encoding: 'utf8' });
  if (result.status !== 0) return [];
  return parsePids(result.stdout);
}

function hostSnapshot() {
  return {
    ui: pgrepPids(['-x', 'bots-ui']),
    listen: pgrepPids(['-f', 'bots[.]cjs.*(intake|channel) listen']),
  };
}

// ── Section 5.4: kill rules ─────────────────────────────────────────────────
// Every kill targets the run's own pid, the negative of the run's own group,
// or a literal pid that pgrep printed for that group. Nothing else, ever.

// ── Section 6: JSON lines ───────────────────────────────────────────────────
// One line per metric keeps the file appendable, so a later run adds to the
// record instead of rewriting it.

function writeLines(ctx, opts) {
  const file = join(opts.out, opts.name + '.jsonl');
  const base = {
    case: ctx.case.id,
    surface: ctx.case.surface,
    command: ctx.command,
    head: HEAD,
    load: ctx.load,
    loaded: ctx.loaded,
    stateRoot: ctx.paths.stateRoot,
    at: ctx.at,
    attempt: ctx.attempt,
    exit: ctx.result === null ? null : ctx.result.exit,
    signal: ctx.result === null ? null : ctx.result.signal,
    pid: ctx.result === null ? null : ctx.result.pid,
    pgid: ctx.result === null ? null : ctx.result.pgid,
    leftover: ctx.result === null ? [] : ctx.result.leftover,
    forcedKill: ctx.result === null ? false : ctx.result.forcedKill,
    lockWaitMs: ctx.lockWaitMs,
    hostBefore: ctx.hostBefore,
    hostAfter: ctx.hostAfter,
    ...ctx.extras,
  };
  if (ctx.failure !== null) {
    const line = {
      ...base,
      metric: 'failed-attempt',
      unit: 'count',
      value: 1,
      ok: false,
      failure: ctx.failure,
      stderrTail: ctx.result === null || ctx.result.stderr === '' ? null : ctx.result.stderr.slice(-2000),
    };
    appendFileSync(file, JSON.stringify(line) + '\n');
    return;
  }
  for (const metric of ctx.case.metrics) {
    const line = {
      ...base,
      metric: metric.name,
      unit: metric.unit,
      value: ctx.metrics[metric.name],
      ok: true,
      failure: null,
    };
    appendFileSync(file, JSON.stringify(line) + '\n');
  }
}

// ── Section 7: the report ───────────────────────────────────────────────────
// The report is the only thing a reader sees, so it carries the command, the
// commit and the load beside every number.

function median(values) {
  const sorted = [...values].sort((left, right) => left - right);
  const middle = Math.floor(sorted.length / 2);
  if (sorted.length % 2 === 1) return sorted[middle];
  return (sorted[middle - 1] + sorted[middle]) / 2;
}

function formatNumber(value) {
  return String(Math.round(value * 100) / 100);
}

function renderReport(opts) {
  const file = join(opts.out, opts.name + '.jsonl');
  let text;
  try {
    text = readFileSync(file, 'utf8');
  } catch {
    refuse(`no measurements at ${file}`);
  }
  const lines = text
    .split('\n')
    .filter((line) => line.trim() !== '')
    .map((line) => JSON.parse(line));
  const good = lines.filter((line) => line.ok === true);
  const rows = [];
  for (const kase of readCases()) {
    for (const metric of kase.metrics) {
      const group = good.filter((line) => line.case === kase.id && line.metric === metric.name);
      if (group.length === 0) continue;
      const newest = group[group.length - 1];
      const command = printableCommand(kase).replaceAll('|', '\\|');
      rows.push(
        `| ${kase.id} | ${kase.surface} | ${metric.name} | ${formatNumber(median(group.map((line) => line.value)))} | ${metric.unit} | ${group.length} | ${newest.head} | ${median(group.map((line) => line.load)).toFixed(2)} | \`${command}\` |`,
      );
    }
  }
  const title = opts.name === 'baseline' ? '# Baseline' : `# Report: ${opts.name}`;
  const intro =
    'One row per case and metric. Median is the median over the good runs of that case, Runs counts those runs, Head is the commit measured and Load is the median one-minute load when each run started. Every run held the suite lock and ran in its own temp state root.';
  const out = [
    title,
    '',
    intro,
    '',
    '| Case | Surface | Metric | Median | Unit | Runs | Head | Load | Command |',
    '|------|---------|--------|--------|------|------|------|------|---------|',
    ...rows,
  ];
  const suiteLines = good.filter((line) => line.case === 'npm-suite');
  const newestSuite = suiteLines[suiteLines.length - 1];
  if (newestSuite !== undefined && Array.isArray(newestSuite.slowest) && newestSuite.slowest.length > 0) {
    out.push(
      '',
      '## Ten slowest npm suite files',
      '',
      "Ranked by the summed duration of each file's tests in the newest good run. Span is the file's start to end time, which counts the time it waited to be collected.",
      '',
      '| File | Test time ms | Span ms |',
      '|------|--------------|---------|',
    );
    for (const entry of newestSuite.slowest) out.push(`| ${entry.file} | ${entry.testMs} | ${entry.spanMs} |`);
  }
  writeFileSync(join(opts.out, opts.name + '.md'), out.join('\n') + '\n');
}

// ── Section 8: setups ───────────────────────────────────────────────────────
// A setup builds the world a case measures in. It runs before the lock, so a
// slow fixture build never holds the lock other units are waiting for.

async function runStep(ctx, name, action) {
  if (ctx.failure !== null) return;
  try {
    await action();
  } catch (error) {
    ctx.failure = `setup-${name}`;
    process.stderr.write(`${ctx.case.id}: setup-${name} failed: ${error.message}\n`);
  }
}

async function setupNone() {}

async function setupWorld(ctx) {
  const { paths } = ctx;
  const gitEnv = { PATH: '/usr/bin:/bin', HOME: paths.home, GIT_CONFIG_NOSYSTEM: '1' };
  const git = (args) => {
    const result = spawnSync('git', args, { env: gitEnv, encoding: 'utf8' });
    if (result.status !== 0) throw new Error((result.stderr || '').trim());
  };
  await runStep(ctx, 'init-checkout', () => git(['-C', paths.checkout, 'init', '-q']));
  await runStep(ctx, 'fixture', () =>
    cpSync(join(RUNTIME, 'tests', 'fixtures', 'bots'), join(paths.checkout, 'bots'), { recursive: true }),
  );
  await runStep(ctx, 'config', () =>
    writeFileSync(join(paths.checkout, 'bots', 'config.json'), JSON.stringify({ identity: 'acme/tool', stateRoot: paths.stateRoot })),
  );
  await runStep(ctx, 'add', () =>
    git(['-C', paths.checkout, '-c', 'user.email=perf@example.invalid', '-c', 'user.name=perf', 'add', '-A']),
  );
  await runStep(ctx, 'commit', () =>
    git(['-C', paths.checkout, '-c', 'user.email=perf@example.invalid', '-c', 'user.name=perf', 'commit', '-q', '--no-verify', '-m', 'fixture']),
  );
  await runStep(ctx, 'init-tree', () => git(['-C', paths.tree, 'init', '-q']));
  await runStep(ctx, 'state', () => mkdirSync(join(paths.tree, '.skilled', 'skills', '.state'), { recursive: true }));
  await runStep(ctx, 'gitignore', () => writeFileSync(join(paths.tree, '.gitignore'), '.skilled/skills/.state/*/*\n'));
}

// Every bots call in a setup writes into the temp checkout and the temp tree,
// so a setup can never reach the state of the bots installed on this machine.
function botsCall(ctx, args, input) {
  const result = spawnSync(
    process.execPath,
    [BOTS, ...args, '--repo', ctx.paths.checkout, '--skilled-tree', ctx.paths.tree],
    { cwd: ctx.paths.checkout, env: ctx.env, encoding: 'utf8', input, timeout: 120000 },
  );
  if (result.status !== 0) throw new Error((result.stderr || '').trim());
  return result.stdout;
}

async function setupWorldSeed200(ctx) {
  await setupWorld(ctx);
  await runStep(ctx, 'seed', () => {
    ctx.extras.lastSeededRunId = seedWorld(ctx, 200);
    ctx.extras.seeded = 200;
  });
}

async function setupWorldQueue10(ctx) {
  await setupWorld(ctx);
  await runStep(ctx, 'approve-run', () => botsCall(ctx, ['run', 'manual-ok']));
  await runStep(ctx, 'enqueue', () => {
    for (let index = 1; index <= 10; index += 1) {
      botsCall(ctx, ['enqueue', 'manual-ok', '--source', 'harness', '--key', `k${String(index).padStart(2, '0')}`]);
    }
  });
}

// The value is piped in and stored in the temp state root, so a soak reads a
// real stored secret without the harness ever reaching the host's own store.
async function setupWorldIntakeSecret(ctx) {
  await setupWorld(ctx);
  await runStep(ctx, 'secret', () =>
    botsCall(ctx, ['secret', 'set', 'clickup-webhook', '--store', 'file'], 'perf-intake-secret-value\n'),
  );
}

async function setupWorldTelegramSecret(ctx) {
  await setupWorld(ctx);
  await runStep(ctx, 'secret', () =>
    botsCall(ctx, ['secret', 'set', 'telegram', '--store', 'file'], '123456:perf-telegram-token\n'),
  );
}

// The screen cases measure a release binary, so a missing one fails the attempt
// before the lock instead of refusing the whole run.
function requireScreen(ctx) {
  if (existsSync(SCREEN_BIN)) return true;
  ctx.failure = 'screen-not-built';
  return false;
}

async function setupScreenFixture(ctx) {
  if (!requireScreen(ctx)) return;
  await runStep(ctx, 'shim', () => writeShim(ctx, null));
  await runStep(ctx, 'repo', () => mkdirSync(ctx.paths.screenRepo, { recursive: true }));
  await runStep(ctx, 'bin', () => mkdirSync(join(ctx.paths.screenTree, '.skilled', 'bin'), { recursive: true }));
}

async function setupScreenInbox5000(ctx) {
  if (!requireScreen(ctx)) return;
  const inbox = join(ctx.paths.out, 'inbox-5000.json');
  await runStep(ctx, 'inbox', () => writeFileSync(inbox, JSON.stringify(inboxPayload())));
  await runStep(ctx, 'shim', () => writeShim(ctx, inbox));
  await runStep(ctx, 'repo', () => mkdirSync(ctx.paths.screenRepo, { recursive: true }));
  await runStep(ctx, 'bin', () => mkdirSync(join(ctx.paths.screenTree, '.skilled', 'bin'), { recursive: true }));
}

// ── Section 9: checks and extras ────────────────────────────────────────────
// A check reads the child's result and either passes or names the failure. It
// also fills the extras the JSON lines carry.

function checkExit0(ctx) {
  if (ctx.result === null || ctx.result.exit !== 0) {
    ctx.failure = `exit-${ctx.result === null ? 'null' : ctx.result.exit}`;
  }
}

// The status report is kept beside the measurements, so a reader can check the
// index path and the rows the run actually saw without re-running the case.
function checkStatusIndex(ctx, opts) {
  let report = null;
  if (ctx.result !== null && ctx.result.exit === 0) {
    try {
      report = JSON.parse(ctx.result.stdout);
    } catch {
      report = null;
    }
  }
  const indexPath = report === null || typeof report !== 'object' ? undefined : report.indexPath;
  if (typeof indexPath !== 'string' || !indexPath.startsWith(ctx.paths.stateRoot)) {
    ctx.failure = 'index-outside-state-root';
    return;
  }
  ctx.extras.seeded = 200;
  ctx.extras.lastSeededRunId = ctx.extras.lastSeededRunId ?? null;
  ctx.extras.indexPath = indexPath;
  writeFileSync(join(opts.out, opts.name + '-cli-status-json.json'), ctx.result.stdout);
}

function checkRunCompleted(ctx) {
  if (ctx.result === null || ctx.result.exit !== 0 || !ctx.result.stdout.includes(' completed')) {
    ctx.failure = 'run-not-completed';
  }
}

// The count is recorded even when it is wrong, so a short drain names how many
// requests it did run instead of only that it fell short.
function checkDrained10(ctx) {
  const lines =
    ctx.result === null ? [] : ctx.result.stdout.split('\n').filter((line) => /^rq-[0-9a-f]+ ran$/.test(line));
  ctx.extras.drained = lines.length;
  if (ctx.result === null || ctx.result.exit !== 0 || lines.length !== 10) {
    ctx.failure = `drained-${lines.length}`;
  }
}

// A soak is only worth sampling once the job says it is up, so the check waits
// for the ready text and the sampler starts from that moment.
function seenText(ctx) {
  if (ctx.streams !== null) return ctx.streams.out.text + ctx.streams.err.text;
  if (ctx.result === null) return '';
  return ctx.result.stdout + ctx.result.stderr;
}

function makeReadyCheck(text) {
  return async (ctx) => {
    const deadline = (ctx.spawnedAt === null ? Date.now() : ctx.spawnedAt) + 30000;
    for (;;) {
      if (ctx.failure !== null) return;
      if (seenText(ctx).includes(text)) return;
      if (Date.now() >= deadline) {
        ctx.failure = 'not-ready';
        return;
      }
      await sleep(100);
    }
  };
}

// The screen soak is only worth sampling once the screen has drawn, so the ready
// line is the gate and its time is the metric.
function checkPtyReady(ctx) {
  if (!Number.isFinite(ctx.metrics.ready)) ctx.failure = 'not-ready';
}

// The helper's done line is the only place the screen's own reason and exit
// status appear, so a run without a clean one is a failed run.
function checkPtyDone(ctx) {
  const done = ctx.ptyDone;
  const code = ctx.result === null ? null : ctx.result.exit;
  if (done === null || done === undefined) {
    ctx.failure = `pty-exit-${code}`;
    return;
  }
  if (done.reason !== null || code !== 0) {
    ctx.failure = `pty-${done.reason === null ? `exit-${code}` : done.reason}`;
  }
}

// ── Section 10: soak runs ───────────────────────────────────────────────────
// A soak measures a long-lived job, so the harness starts it, waits for it to
// say it is up, samples it on a fixed cadence and then ends it itself.

async function freePort() {
  for (;;) {
    const port = await new Promise((done, fail) => {
      const server = createServer();
      server.once('error', fail);
      server.listen(0, '127.0.0.1', () => {
        const address = server.address();
        server.close(() => done(address.port));
      });
    });
    if (port > 1024 && port !== 47800 && port !== 8080 && port !== 8787) return port;
  }
}

function parseCpuTime(text) {
  const parts = text.split(':').map(Number);
  if (parts.length === 3) return (parts[0] * 3600 + parts[1] * 60 + parts[2]) * 1000;
  if (parts.length === 2) return (parts[0] * 60 + parts[1]) * 1000;
  return Number(text) * 1000;
}

function readSample(pid) {
  const result = spawnSync('ps', ['-o', 'rss=,%cpu=,time=', '-p', String(pid)], { encoding: 'utf8' });
  if (result.status !== 0) return null;
  const fields = result.stdout.trim().split(/\s+/);
  if (fields.length < 3) return null;
  const rssKb = Number(fields[0]);
  const cpuPct = Number(fields[1]);
  const cpuMs = parseCpuTime(fields[2]);
  if (!Number.isFinite(rssKb) || !Number.isFinite(cpuPct) || !Number.isFinite(cpuMs)) return null;
  return { rssMb: rssKb / 1024, cpuPct, cpuMs };
}

function rssSlope(samples) {
  const xs = samples.map((sample) => sample.seconds / 3600);
  const ys = samples.map((sample) => sample.rssMb);
  const meanX = xs.reduce((sum, value) => sum + value, 0) / xs.length;
  const meanY = ys.reduce((sum, value) => sum + value, 0) / ys.length;
  let top = 0;
  let bottom = 0;
  for (let index = 0; index < xs.length; index += 1) {
    top += (xs[index] - meanX) * (ys[index] - meanY);
    bottom += (xs[index] - meanX) ** 2;
  }
  return bottom === 0 ? 0 : top / bottom;
}

// The idle wakeup count is what separates a job that sleeps from one that
// polls, so it is read from the second top sample, which is the settled one.
function idleWakeups(pid) {
  const result = spawnSync('top', ['-l', '2', '-s', '5', '-pid', String(pid), '-stats', 'pid,cpu,idlew'], {
    encoding: 'utf8',
  });
  if (result.status !== 0) return null;
  let value = null;
  for (const line of result.stdout.split('\n')) {
    const fields = line.trim().split(/\s+/);
    if (fields[0] === String(pid) && fields.length >= 3) value = Number(fields[2]);
  }
  if (value === null || !Number.isFinite(value)) return null;
  return value / 5;
}

async function sampleSoak(ctx, opts, pid = ctx.result.pid) {
  const samples = [];
  const began = Date.now();
  for (let elapsed = 0; ; elapsed += 5) {
    const sample = readSample(pid);
    if (sample === null) {
      ctx.failure = 'exited-during-soak';
      return;
    }
    samples.push({ seconds: (Date.now() - began) / 1000, ...sample });
    if (elapsed >= opts.soakSeconds) break;
    await sleep(5000);
  }
  ctx.metrics['cpu-pct'] = round(median(samples.map((sample) => sample.cpuPct)), 2);
  ctx.metrics.rss = round(median(samples.map((sample) => sample.rssMb)), 1);
  ctx.metrics['rss-slope'] = round(rssSlope(samples), 2);
  ctx.metrics['cpu-time'] = round(samples[samples.length - 1].cpuMs - samples[0].cpuMs, 0);
  ctx.extras.soakSeconds = opts.soakSeconds;
  ctx.extras.samples = samples.length;
  const idle = idleWakeups(pid);
  if (idle !== null) ctx.metrics['idle-wakeups'] = round(idle, 2);
}

async function runSoak(ctx, opts) {
  if (ctx.case.check === 'pty-ready') return runScreenSoak(ctx, opts);
  ctx.port = await freePort();
  const argv = caseArgv(ctx);
  const cwd = cwdFor(ctx.case.cwd, ctx.paths);
  ctx.at = new Date().toISOString();
  ctx.spawnedAt = Date.now();
  const child = spawn(argv[0], argv.slice(1), {
    cwd,
    env: ctx.env,
    detached: true,
    stdio: ['pipe', 'pipe', 'pipe'],
  });
  const pid = child.pid === undefined ? null : child.pid;
  const result = {
    pid,
    pgid: pid,
    exit: null,
    signal: null,
    stdout: '',
    stderr: '',
    leftover: [],
    forcedKill: false,
  };
  ctx.result = result;
  ctx.child = child;
  CURRENT.result = result;
  ctx.streams = { out: collect(child.stdout, 64 * 1024 * 1024), err: collect(child.stderr, 64 * 1024 * 1024) };
  child.once('exit', (code, signal) => {
    result.exit = code;
    result.signal = signal;
  });
  child.once('error', (error) => {
    ctx.failure = `error: ${error.message}`;
  });
  try {
    await resolveCheck(ctx.case.check)(ctx, opts);
    if (ctx.failure === null) await sampleSoak(ctx, opts);
  } finally {
    await endSoak(ctx);
  }
}

// ── Section 11: screen cases ────────────────────────────────────────────────
// The screen draws into a terminal, so it is measured through a pty helper that
// reports the screen pid and the ready moment as JSON lines. The harness samples
// the screen itself and never the helper, and the helper kills and reaps the
// screen before it exits, so no run leaves a screen behind.

const PTY_READY_MS = 40000;
const PTY_EXIT_MS = 10000;

// The helper's stdout is a stream of JSON lines, so each line is parsed as it
// arrives and the newest event of each kind is kept.
function readPtyLines(stream, onEvent) {
  let rest = '';
  stream.setEncoding('utf8');
  stream.on('data', (chunk) => {
    rest += chunk;
    let index = rest.indexOf('\n');
    while (index !== -1) {
      const line = rest.slice(0, index).trim();
      rest = rest.slice(index + 1);
      if (line !== '') {
        let event = null;
        try {
          event = JSON.parse(line);
        } catch {
          event = null;
        }
        if (event !== null && typeof event === 'object') onEvent(event);
      }
      index = rest.indexOf('\n');
    }
  });
}

// The helper is spawned detached so its pid is its process group id, which is
// the only group the harness inspects or kills.
function spawnPty(ctx) {
  const argv = caseArgv(ctx);
  const cwd = cwdFor(ctx.case.cwd, ctx.paths);
  ctx.at = new Date().toISOString();
  ctx.spawnedAt = Date.now();
  const child = spawn(argv[0], argv.slice(1), {
    cwd,
    env: ctx.env,
    detached: true,
    stdio: ['pipe', 'pipe', 'pipe'],
  });
  const pid = child.pid === undefined ? null : child.pid;
  const result = {
    pid,
    pgid: pid,
    exit: null,
    signal: null,
    stdout: '',
    stderr: '',
    wallMs: 0,
    leftover: [],
    forcedKill: false,
  };
  ctx.result = result;
  ctx.child = child;
  CURRENT.result = result;
  ctx.streams = { out: collect(child.stdout, 64 * 1024 * 1024), err: collect(child.stderr, 64 * 1024 * 1024) };
  const pty = { started: null, ready: null, done: null, error: null };
  readPtyLines(child.stdout, (event) => {
    if (event.event === 'started') pty.started = event;
    else if (event.event === 'ready') pty.ready = event;
    else if (event.event === 'done') pty.done = event;
    else if (event.event === 'error') pty.error = event;
  });
  child.once('exit', (code, signal) => {
    result.exit = code;
    result.signal = signal;
  });
  child.once('error', (error) => {
    ctx.failure = `error: ${error.message}`;
  });
  const closed = new Promise((done) => child.once('close', done));
  return { child, closed, pty };
}

// A wait also ends when the helper reports an error or exits, so a helper that
// cannot start fails the attempt instead of burning the whole budget.
async function waitForPty(ctx, pty, field, deadline) {
  for (;;) {
    if (ctx.failure !== null) return null;
    if (pty[field] !== null) return pty[field];
    if (pty.error !== null) return null;
    if (ctx.result !== null && ctx.result.exit !== null) return null;
    if (Date.now() >= deadline) return null;
    await sleep(100);
  }
}

async function waitForExit(child, timeoutMs) {
  if (child.exitCode !== null || child.signalCode !== null) return true;
  let timer = null;
  const timeout = new Promise((done) => {
    timer = setTimeout(() => done(false), timeoutMs);
  });
  const outcome = await Promise.race([exitPromise(child).then(() => true), timeout]);
  clearTimeout(timer);
  return outcome;
}

// The soak samples the screen, not the helper, because the helper only pumps
// bytes and would report its own cost.
async function runScreenSoak(ctx, opts) {
  const { child, pty } = spawnPty(ctx);
  try {
    const deadline = Date.now() + PTY_READY_MS;
    const started = await waitForPty(ctx, pty, 'started', deadline);
    if (started === null) {
      if (ctx.failure === null) ctx.failure = 'not-ready';
      return;
    }
    ctx.extras.screenPid = started.pid;
    ctx.extras.ctty = started.ctty;
    const ready = await waitForPty(ctx, pty, 'ready', deadline);
    if (ready === null) {
      if (ctx.failure === null) ctx.failure = 'not-ready';
      return;
    }
    ctx.metrics.ready = ready.readyMs;
    await sampleSoak(ctx, opts, started.pid);
    if (ctx.failure !== null) return;
    child.stdin.end();
    const exited = await waitForExit(child, PTY_EXIT_MS);
    if (!exited) process.stderr.write(`${ctx.case.id}: the pty helper did not exit after its stdin closed\n`);
    if (pty.done !== null) {
      ctx.extras.maxRssBytes = pty.done.maxRssBytes;
      ctx.extras.cpuMs = pty.done.cpuMs;
      screenExtras(ctx, pty.done);
    }
  } finally {
    await endSoak(ctx);
  }
}

// A one-shot screen case ends when the helper exits, and the helper's done line
// carries the numbers the scenario measured.
async function runScreenOneShot(ctx) {
  ctx.ptyDone = null;
  const started = process.hrtime.bigint();
  const { child, closed, pty } = spawnPty(ctx);
  try {
    await Promise.race([exitPromise(child), closed]);
    ctx.result.wallMs = Number(process.hrtime.bigint() - started) / 1e6;
    await closed;
    ctx.result.stdout = ctx.streams.out.text;
    ctx.result.stderr = ctx.streams.err.text;
    ctx.ptyDone = pty.done;
    if (ctx.failure !== null) return;
    if (pty.started !== null) {
      ctx.extras.screenPid = pty.started.pid;
      ctx.extras.ctty = pty.started.ctty;
    }
    if (pty.done !== null) screenMetrics(ctx, pty.done);
  } finally {
    await checkGroup(ctx);
  }
}

// The screen's own numbers come from ps samples of the screen pid, because the
// wait4 rusage counts every short-lived node child the screen reaped, so the
// tree numbers keep that wider meaning.
function screenExtras(ctx, done) {
  ctx.extras.treeMaxRssMb = round(done.maxRssBytes / 1048576, 1);
  ctx.extras.treeCpuMs = done.cpuMs;
  ctx.extras.screenPeakRssMb = round(done.screenPeakRssBytes / 1048576, 1);
}

// Each screen case reports the numbers its scenario produced, so a case that
// names a metric the helper did not fill fails instead of writing a zero.
function screenMetrics(ctx, done) {
  screenExtras(ctx, done);
  if (ctx.case.id === 'ui-inbox-large') {
    ctx.metrics['first-frame'] = done.firstFrameMs;
    ctx.metrics['max-rss'] = round(done.screenPeakRssBytes / 1048576, 1);
    ctx.metrics.cpu = done.screenCpuMs;
    return;
  }
  if (ctx.case.id === 'ui-redraw') {
    ctx.metrics['cpu-per-key'] = done.cpuPerKeyMs;
    ctx.metrics['max-rss'] = round(done.screenPeakRssBytes / 1048576, 1);
    return;
  }
  if (ctx.case.id === 'ui-dead-tty') {
    ctx.metrics['exit-after-close'] = done.exited === true ? done.exitAfterS : afterSeconds(ctx);
    ctx.metrics.exited = done.exited === true ? 1 : 0;
    ctx.metrics['cpu-after-close'] = done.cpuAfterCloseMs;
    ctx.extras.sighup = done.sighup === true;
    ctx.extras.exitSignal = done.exitSignal;
    ctx.extras.ctty = done.ctty;
    return;
  }
  ctx.failure = `unknown-screen-case-${ctx.case.id}`;
}

// The dead terminal case reports the wait it was given when the screen never
// exits, so the row still says how long the harness waited.
function afterSeconds(ctx) {
  const argv = caseArgv(ctx);
  const index = argv.indexOf('--after');
  if (index === -1) return 30;
  const value = Number(argv[index + 1]);
  return Number.isFinite(value) ? value : 30;
}

// ── Section 11.1: the shim ──────────────────────────────────────────────────
// The screen calls the bots CLI inside its skilled tree, so the shim stands in
// for that CLI. It answers the inbox read from a fixture file and passes every
// other verb to the crate's own fake CLI.

function shimText(inboxPath, logPath) {
  return [
    "const { spawnSync } = require('node:child_process');",
    "const fs = require('node:fs');",
    'const args = process.argv.slice(2);',
    `const inbox = ${JSON.stringify(inboxPath)};`,
    "if (inbox !== null && args[0] === 'inbox') {",
    "  process.stdout.write(fs.readFileSync(inbox, 'utf8'));",
    '} else {',
    `  const r = spawnSync('bash', [${JSON.stringify(SCREEN_FIXTURE)}, '--fixture-log', ${JSON.stringify(logPath)}, '--fixture-scenario', 'ok', ...args], { stdio: 'inherit' });`,
    '  process.exitCode = r.status === null ? 1 : r.status;',
    '}',
    '',
  ].join('\n');
}

function writeShim(ctx, inboxPath) {
  const file = join(ctx.paths.screenTree, '.skilled', 'bin', 'bots.cjs');
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, shimText(inboxPath, join(ctx.paths.out, 'argv.log')));
}

// ── Section 11.2: the large inbox ───────────────────────────────────────────
// The large inbox is the payload the screen has to draw in one frame, so it is
// built here rather than checked in as a fixture file.

function inboxPayload() {
  const items = [];
  for (let index = 1; index <= 5000; index += 1) {
    const n = String(index).padStart(5, '0');
    items.push({
      id: '20261125T211204Z-' + index.toString(16).padStart(8, '0'),
      botId: 'hello',
      kind: null,
      question: 'perfq-' + n + ' waiting on a check',
      state: 'open',
      at: '2026-11-25T21:12:04.000Z',
      options: null,
      createdAt: '2026-11-25T21:12:04.000Z',
      expiresAt: '2026-11-26T21:12:04.000Z',
      answer: null,
    });
  }
  return { version: 1, items };
}

// ── Section 12: suite cases ─────────────────────────────────────────────────
// A suite case measures the cost of a whole test run, so the reporter's JSON
// file is the record of what the run did. A failing test is a result, not a
// failed attempt: the cost of the suite is what the case measures.

// A missing or unreadable report fails the attempt, because a suite whose
// numbers were never written cannot be reported as a cost.
function readVitestReport(ctx) {
  let report;
  try {
    report = JSON.parse(readFileSync(join(ctx.paths.out, 'vitest.json'), 'utf8'));
  } catch {
    return null;
  }
  if (report === null || typeof report !== 'object') return null;
  return report;
}

function testFiles(report) {
  return Array.isArray(report.testResults) ? report.testResults : [];
}

// Every assertion of every file, in the order the reporter wrote them, so a
// caller can look one up by title or sum them all.
function assertionResults(report) {
  const results = [];
  for (const file of testFiles(report)) {
    for (const assertion of Array.isArray(file.assertionResults) ? file.assertionResults : []) {
      results.push(assertion);
    }
  }
  return results;
}

// The ten slowest files are what a reader acts on, so the list is ranked by the
// summed duration of each file's tests and cut to ten. A file's span starts when
// the run collects it rather than when its first test starts, so the span alone
// ranks nothing and is kept only as context.
function slowestFiles(report) {
  return testFiles(report)
    .map((file) => {
      const assertions = Array.isArray(file.assertionResults) ? file.assertionResults : [];
      const testMs = assertions.reduce((sum, assertion) => sum + (Number(assertion.duration) || 0), 0);
      return {
        file: basename(String(file.name)),
        testMs: round(testMs, 0),
        spanMs: round(Number(file.endTime) - Number(file.startTime), 0),
      };
    })
    .sort((left, right) => right.testMs - left.testMs)
    .slice(0, 10);
}

// The whole suite reports its own test time, its timeouts and its failures, so
// a reader can tell a slow suite from a suite that is waiting on a clock. The
// failed test names are kept because a count alone does not say which test broke.
function checkVitestSuite(ctx) {
  const report = readVitestReport(ctx);
  if (report === null || !(Number(report.numTotalTests) > 0)) {
    ctx.failure = 'no-vitest-report';
    return;
  }
  const assertions = assertionResults(report);
  const total = assertions.reduce((sum, assertion) => sum + (Number(assertion.duration) || 0), 0);
  ctx.metrics['test-sum'] = round(total / 1000, 2);
  let timeouts = 0;
  for (const assertion of assertions) {
    const messages = Array.isArray(assertion.failureMessages) ? assertion.failureMessages.join('\n') : '';
    if (/timed out/i.test(messages)) timeouts += 1;
  }
  for (const file of testFiles(report)) {
    if (typeof file.message === 'string' && /timed out/i.test(file.message)) timeouts += 1;
  }
  ctx.metrics.timeouts = timeouts;
  ctx.metrics.failed = Number(report.numFailedTests) || 0;
  ctx.extras.numTotalTests = report.numTotalTests;
  ctx.extras.failedTests = assertions
    .filter((assertion) => assertion.status === 'failed')
    .slice(0, 20)
    .map((assertion) => assertion.fullName);
  ctx.extras.slowest = slowestFiles(report);
}

// The chain case is one named test, so its own duration is the number that
// matters and the reporter's status says whether it passed.
function checkVitestChain(ctx) {
  const report = readVitestReport(ctx);
  if (report === null) {
    ctx.failure = 'no-vitest-report';
    return;
  }
  const found = assertionResults(report).find(
    (assertion) => typeof assertion.title === 'string' && assertion.title.startsWith('lets two drains'),
  );
  if (found === undefined) {
    ctx.failure = 'no-two-drain-case';
    return;
  }
  ctx.metrics['case-duration'] = Number(found.duration);
  ctx.extras.caseStatus = found.status;
  ctx.extras.hookDurationMs = null;
  ctx.extras.hookNote = 'the Vitest JSON reporter carries no hook duration, and Vitest counts afterEach inside the case duration';
}

// ── The tables a later case extends ─────────────────────────────────────────
// Each entry takes one context object, so a new setup, check or kind is one
// entry keyed by name and nothing else changes.

function notBuilt(name) {
  const fn = () => refuse(`${name} is not built yet`);
  fn.notBuilt = name;
  return fn;
}

const SETUPS = {
  none: setupNone,
  world: setupWorld,
  'world-seed-200': setupWorldSeed200,
  'world-queue-10': setupWorldQueue10,
  'world-intake-secret': setupWorldIntakeSecret,
  'world-telegram-secret': setupWorldTelegramSecret,
  'screen-fixture': setupScreenFixture,
  'screen-inbox-5000': setupScreenInbox5000,
};

const CHECKS = {
  'exit-0': checkExit0,
  'status-index': checkStatusIndex,
  'run-completed': checkRunCompleted,
  'drained-10': checkDrained10,
  'pty-ready': checkPtyReady,
  'pty-done': checkPtyDone,
  'vitest-suite': checkVitestSuite,
  'vitest-chain': checkVitestChain,
};

const KINDS = {
  oneshot: runOneShot,
  soak: runSoak,
};

function resolveCheck(name) {
  if (Object.hasOwn(CHECKS, name)) return CHECKS[name];
  if (name.startsWith('ready:')) return makeReadyCheck(name.slice('ready:'.length));
  return null;
}

function preflight(kase) {
  const setup = SETUPS[kase.setup];
  if (setup === undefined) usage(`unknown setup ${kase.setup}`);
  if (setup.notBuilt !== undefined) refuse(`${setup.notBuilt} is not built yet`);
  const kind = KINDS[kase.kind];
  if (kind === undefined) usage(`unknown kind ${kase.kind}`);
  if (kind.notBuilt !== undefined) refuse(`${kind.notBuilt} is not built yet`);
  const check = resolveCheck(kase.check);
  if (check === null) usage(`unknown check ${kase.check}`);
  if (check.notBuilt !== undefined) refuse(`${check.notBuilt} is not built yet`);
}

// ── Section 13: the listener program ────────────────────────────────────────
// The listener runs as a child of the harness on a fake wire, so the soak
// measures the real long poll loop without opening a socket. The wire answers
// the two setup calls from the recorded fixtures and holds the poll for the
// timeout the listener asked for, the way the provider does.

const LISTENER_CODE = `const [bots, checkout, fixtures] = process.argv.slice(1);
const fs = require('node:fs');
const path = require('node:path');
const { runChannelVerb } = require(bots);
const read = (name) => fs.readFileSync(path.join(fixtures, name), 'utf8');
const reply = (text) => new Response(text, { status: 200, headers: { 'content-type': 'application/json' } });
const fetch = async (input, init = {}) => {
  const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
  const method = new URL(url).pathname.split('/').pop();
  if (method === 'deleteWebhook') return reply(read('telegram-delete-webhook.json'));
  if (method === 'getMe') return reply(read('telegram-get-me.json'));
  if (method === 'getUpdates') {
    const body = typeof init.body === 'string' ? JSON.parse(init.body) : {};
    const ms = (typeof body.timeout === 'number' ? body.timeout : 30) * 1000;
    await new Promise((resolve, reject) => {
      const timer = setTimeout(resolve, ms);
      if (init.signal) init.signal.addEventListener('abort', () => { clearTimeout(timer); reject(new Error('aborted')); }, { once: true });
    });
    return reply(read('telegram-get-updates-empty.json'));
  }
  throw new Error('the soak opens no network: ' + method);
};
runChannelVerb(['channel', 'listen', 'telegram', '--repo', checkout], {}, { env: process.env, fetch }).then((code) => { process.exitCode = code; });
`;

// ── Section 14: the seeder ──────────────────────────────────────────────────
// The seeder writes run records through the runtime's own test support, so the
// status index reads the same record shape a real run writes. It runs under
// tsx because that support is TypeScript, and it prints the last run id so the
// measurement can name the newest record it seeded.

const SEED_CODE = `import { pathToFileURL } from 'node:url';
const [stateRoot, checkout, count, runFolderRoot, supportPath] = process.argv.slice(1);
const { writeRecord } = await import(pathToFileURL(supportPath).href);
const bots = ['manual-ok', 'claude-ok', 'crash', 'slow'];
const base = Date.parse('2026-11-01T00:00:00Z');
let last = null;
for (let i = 0; i < Number(count); i += 1) {
  const runId = '20261101T000000Z-seed' + String(i).padStart(4, '0');
  writeRecord(stateRoot, { identity: 'acme/tool', botId: bots[i % bots.length], runId, dispatchedAt: new Date(base + i * 60000).toISOString(), repositoryPath: checkout, runFolder: runFolderRoot + '/' + runId });
  last = runId;
}
process.stdout.write(last + '\\n');
`;

function seedWorld(ctx, count) {
  const result = spawnSync(
    process.execPath,
    [
      '--import',
      'tsx',
      '--input-type=module',
      '-e',
      SEED_CODE,
      ctx.paths.stateRoot,
      ctx.paths.checkout,
      String(count),
      join(ctx.paths.root, 'runs'),
      join(RUNTIME, 'tests', 'status-support.ts'),
    ],
    { cwd: RUNTIME, env: ctx.env, encoding: 'utf8', timeout: 120000 },
  );
  if (result.status !== 0) throw new Error((result.stderr || '').trim());
  return result.stdout.trim();
}

// ── Section 15: signals ─────────────────────────────────────────────────────
// A killed harness must not leave its own child group running, so the handler
// kills that group and nothing else.

function installSignals() {
  const stop = () => {
    if (CURRENT.result !== null && CURRENT.result.pgid !== null) {
      try {
        process.kill(-CURRENT.result.pgid, 'SIGKILL');
      } catch (error) {
        if (error.code !== 'ESRCH') throw error;
      }
    }
    if (CURRENT.holder !== null) CURRENT.holder.stdin.end();
    if (CURRENT.root !== null) rmSync(CURRENT.root, { recursive: true, force: true });
    process.exit(130);
  };
  process.on('SIGINT', stop);
  process.on('SIGTERM', stop);
}

main().catch((error) => {
  process.stderr.write(`error: ${error.message}\n`);
  process.exit(1);
});
