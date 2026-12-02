'use strict';

// Loaded with --require before any runtime module, so a guide example reaches no
// real scheduler, no real keychain and no network. The runtime is TypeScript
// loaded as ESM, so every patch is followed by syncBuiltinESMExports: without it
// the runtime's named imports keep the unpatched functions.

const childProcess = require('node:child_process');
const { EventEmitter } = require('node:events');
const fs = require('node:fs');
const net = require('node:net');
const { syncBuiltinESMExports } = require('node:module');
const os = require('node:os');
const path = require('node:path');
const { PassThrough } = require('node:stream');

const HOME = process.env.BOTS_GUIDE_HOME;
if (!HOME) throw new Error('host-fakes needs BOTS_GUIDE_HOME');
const STATE = path.join(HOME, 'launchctl-state.json');

// ── The fake scheduler ──────────────────────────────────────────────

function readState() {
  try {
    const parsed = JSON.parse(fs.readFileSync(STATE, 'utf8'));
    const pick = (value) => (value !== null && typeof value === 'object' ? value : {});
    return { disabled: pick(parsed.disabled), loaded: pick(parsed.loaded) };
  } catch {
    return { disabled: {}, loaded: {} };
  }
}

function writeState(state) {
  fs.mkdirSync(path.dirname(STATE), { recursive: true });
  fs.writeFileSync(STATE, `${JSON.stringify(state, null, 2)}\n`);
}

/** The label part of a `gui/<uid>/<label>` service target, or '' for a bare domain. */
function labelOf(target) {
  const parts = String(target ?? '').split('/');
  return parts.length > 2 ? parts.slice(2).join('/') : '';
}

/** The text the real launchctl prints for a label the domain does not hold. */
function notFound(target) {
  const parts = String(target ?? '').split('/');
  return { status: 113, stdout: '', stderr: `Could not find service "${parts.slice(2).join('/')}" in domain for user ${parts[0] ?? 'gui'}: ${parts[1] ?? '0'}` };
}

function answer(args) {
  const [verb = '', target = '', plistPath = ''] = args;
  const state = readState();
  switch (verb) {
    case 'print-disabled': {
      const rows = Object.entries(state.disabled).map(([name, off]) => `\t"${name}" => ${off === true ? 'disabled' : 'enabled'}`);
      return { status: 0, stdout: `disabled services = {\n${rows.join('\n')}\n}\n`, stderr: '' };
    }
    case 'disable':
    case 'enable':
      state.disabled[labelOf(target)] = verb === 'disable';
      writeState(state);
      return { status: 0, stdout: '', stderr: '' };
    case 'bootstrap': {
      const name = path.basename(plistPath).replace(/\.plist$/, '');
      // A disabled label is refused by the real scheduler, and the installer reads that refusal as the hold.
      if (state.disabled[name] === true) {
        return { status: 5, stdout: '', stderr: 'Bootstrap failed: 5: Input/output error\nTry re-running the command as root for richer errors.\n' };
      }
      state.loaded[name] = plistPath;
      writeState(state);
      return { status: 0, stdout: '', stderr: '' };
    }
    case 'bootout': {
      const name = labelOf(target);
      if (state.loaded[name] === undefined) return { status: 3, stdout: '', stderr: 'No such process' };
      delete state.loaded[name];
      writeState(state);
      return { status: 0, stdout: '', stderr: '' };
    }
    case 'print': {
      const name = labelOf(target);
      if (state.loaded[name] === undefined) return notFound(target);
      // The reader takes only top-level fields, so the block stays one level deep.
      const stdout = [`${target} = {`, '\tactive count = 0', `\tpath = ${state.loaded[name]}`, '\ttype = LaunchAgent', '\tstate = not running', '\truns = 0', '\tlast exit code = (never exited)', '}', ''].join('\n');
      return { status: 0, stdout, stderr: '' };
    }
    case 'list': {
      const rows = Object.keys(state.loaded).map((name) => `-\t0\t${name}\n`);
      return { status: 0, stdout: `PID\tStatus\tLabel\n${rows.join('')}`, stderr: '' };
    }
    case 'kickstart':
      return state.loaded[labelOf(target)] === undefined ? notFound(target) : { status: 0, stdout: '', stderr: '' };
    default:
      return { status: 64, stdout: '', stderr: `unknown verb ${verb}` };
  }
}

// ── The blocked programs ────────────────────────────────────────────

const BLOCKED = new Set(['brew', 'security', 'osascript', 'cloudflared']);

/** Whether a path sits under the temp root, where the world's own stubs live. */
function inWorld(file) {
  const resolved = path.resolve(String(file));
  const root = path.resolve(os.tmpdir());
  return resolved === root || resolved.startsWith(`${root}${path.sep}`);
}

/** A program the world provides is not the host's, so the world's own stub still runs. */
function isBlocked(file) {
  return BLOCKED.has(path.basename(String(file))) && !inWorld(file);
}

function blocked(name) {
  return { status: 127, stdout: '', stderr: `${name}: blocked by the guide world\n` };
}

/** A child process stand-in that reports one result and starts nothing. */
function fakeChild(result) {
  const child = new EventEmitter();
  child.pid = 0;
  child.killed = false;
  child.kill = () => true;
  child.stdin = new PassThrough();
  child.stdout = new PassThrough();
  child.stderr = new PassThrough();
  process.nextTick(() => {    if (result.stdout !== '') child.stdout.write(result.stdout);
    if (result.stderr !== '') child.stderr.write(result.stderr);
    child.stdout.end();
    child.stderr.end();
    child.emit('exit', result.status, null);
    child.emit('close', result.status, null);
  });
  return child;
}

const originalSpawnSync = childProcess.spawnSync;
childProcess.spawnSync = function guideSpawnSync(file, args, options) {
  const name = path.basename(String(file));
  const result = name === 'launchctl' ? answer(Array.isArray(args) ? args.map(String) : []) : isBlocked(file) ? blocked(name) : null;
  if (result === null) return originalSpawnSync.call(this, file, args, options);
  return { pid: 0, output: [null, result.stdout, result.stderr], stdout: result.stdout, stderr: result.stderr, status: result.status, signal: null };
};

const originalSpawn = childProcess.spawn;
childProcess.spawn = function guideSpawn(file, args, options) {
  const name = path.basename(String(file));
  if (name === 'launchctl') return fakeChild(answer(Array.isArray(args) ? args.map(String) : []));
  if (isBlocked(file)) return fakeChild(blocked(name));
  return originalSpawn.call(this, file, args, options);
};

// ── The account home ────────────────────────────────────────────────

// The installer takes the LaunchAgents folder from the user database, not from
// HOME, so a job file would land in the real home without this.
const originalUserInfo = os.userInfo;
os.userInfo = function guideUserInfo(options) {
  return { ...originalUserInfo.call(this, options), homedir: HOME };
};

// ── The network ─────────────────────────────────────────────────────

const LOOPBACK = new Set(['127.0.0.1', 'localhost', '::1', '::ffff:127.0.0.1']);

function blockedHost(host) {
  return host !== undefined && host !== null && host !== '' && !LOOPBACK.has(String(host).replace(/^\[/, '').replace(/\]$/, '').toLowerCase());
}

const originalFetch = globalThis.fetch;
if (typeof originalFetch === 'function') {
  globalThis.fetch = function guideFetch(input, init) {
    let host = '';
    try {
      host = new URL(typeof input === 'string' ? input : input instanceof URL ? input.href : String(input?.url ?? input)).hostname;
    } catch {
      host = '';
    }
    if (blockedHost(host)) return Promise.reject(new Error('network blocked by the guide world'));
    return originalFetch.call(this, input, init);
  };
}

// net.connect and http.request both reach the socket through this method, so one
// patch covers every outbound connection. net.connect hands it its whole
// normalized argument array, so the options object can sit one level down. A
// string argument is a unix socket path, which never leaves this machine.
const originalConnect = net.Socket.prototype.connect;
net.Socket.prototype.connect = function guideConnect(...args) {
  const first = Array.isArray(args[0]) ? args[0][0] : args[0];
  const host = typeof first === 'object' && first !== null ? first.host : typeof first === 'number' ? args[1] : undefined;
  if (typeof first !== 'string' && blockedHost(host)) {
    process.nextTick(() => this.destroy(new Error('network blocked by the guide world')));
    return this;
  }
  return originalConnect.apply(this, args);
};

syncBuiltinESMExports();
