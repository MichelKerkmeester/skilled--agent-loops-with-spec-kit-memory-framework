#!/usr/bin/env node
'use strict';
// ───────────────────────────────────────────────────────────────────
// MODULE: bots-ui Release Manifest
// ───────────────────────────────────────────────────────────────────
//
// The terminal screen is a Rust binary, and a host without cargo could not
// build it. The release workflow builds the macOS binaries and writes one
// manifest beside them: the version, the payload contract the binaries speak
// and a SHA-256 per target. `bots ui --download` reads the same manifest
// through this file and installs a binary only when three checks pass.
//
// - The contract check keeps out a release built for another payload contract.
// - The SHA-256 check catches a corrupted download or one asset swapped on its
//   own. It cannot catch a compromised release: the manifest comes from the
//   same release, so whoever can replace the binary can replace the manifest.
// - The build attestation, checked with `gh attestation verify` against this
//   repository, its release workflow and the main branch, is what ties the
//   bytes to a build that workflow ran from main, so a copy of the workflow
//   dispatched from another branch does not pass. A binary it does not verify is never installed or made
//   executable, and a missing gh is a refusal, not a skip.
//
// The workflow checks each asset with the same verify call before it
// publishes. This file needs nothing but Node and gh, because the ui verb
// never loads the runtime.
//
// Usage:
//   node bots-ui-release.cjs manifest --version <v> --contract <n> --commit <sha> --out <dir> <target>=<file>...
//   node bots-ui-release.cjs verify --manifest <file> --asset <file> --target <target> --contract <n>

const { spawnSync } = require('node:child_process');
const crypto = require('node:crypto');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

// ───────────────────────────────────────────────────────────────────
// 1. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/** The manifest's file name in every release. */
const MANIFEST_NAME = 'bots-ui-manifest.json';

/** The manifest shape this file reads and writes. */
const MANIFEST_SCHEMA = 1;

/** The machines a release carries a binary for, by Node's platform and arch. */
const TARGETS = {
  'darwin arm64': 'aarch64-apple-darwin',
  'darwin x64': 'x86_64-apple-darwin',
};

const SHA256_PATTERN = /^[0-9a-f]{64}$/;
const TARGET_PATTERN = /^[a-z0-9_]+-[a-z0-9_]+-[a-z0-9_]+$/;

// ───────────────────────────────────────────────────────────────────
// 2. MANIFEST
// ───────────────────────────────────────────────────────────────────

/** The release target of one machine, or null when no release carries a binary for it. */
function releaseTarget(platform, arch) {
  return TARGETS[`${platform} ${arch}`] || null;
}

/** The asset file name of one target. */
function assetName(target) {
  return `bots-ui-${target}`;
}

function sha256(bytes) {
  return crypto.createHash('sha256').update(bytes).digest('hex');
}

/**
 * The manifest of one release: each target's file, size and SHA-256 beside the version,
 * the payload contract and the commit the binaries were built from.
 */
function buildManifest(input) {
  const assets = {};
  for (const file of input.files) {
    const bytes = fs.readFileSync(file.path);
    assets[file.target] = { file: assetName(file.target), size: bytes.length, sha256: sha256(bytes) };
  }
  return { schema: MANIFEST_SCHEMA, name: 'bots-ui', version: input.version, contract: input.contract, commit: input.commit, assets };
}

function refuse(reason, detail) {
  return { ok: false, reason, detail };
}

/**
 * Check one downloaded asset against the manifest: a valid SHA-256 for the target must be
 * present, the bytes must hash to it and the release must speak the CLI's contract.
 */
function verifyAsset(input) {
  const manifest = input.manifest;
  if (manifest === null || typeof manifest !== 'object' || manifest.schema !== MANIFEST_SCHEMA || manifest.name !== 'bots-ui' || !Number.isInteger(manifest.contract) || manifest.assets === null || typeof manifest.assets !== 'object') {
    return refuse('ui-manifest-invalid', 'the manifest is not a bots-ui release manifest');
  }
  if (manifest.contract !== input.contract) {
    return refuse('ui-contract-mismatch', `the release speaks contract ${manifest.contract}, this CLI speaks contract ${input.contract}`);
  }
  const entry = Object.prototype.hasOwnProperty.call(manifest.assets, input.target) ? manifest.assets[input.target] : undefined;
  if (entry === undefined) return refuse('ui-release-target-missing', `the release carries no binary for ${input.target}`);
  if (entry === null || typeof entry !== 'object' || typeof entry.sha256 !== 'string' || !SHA256_PATTERN.test(entry.sha256)) {
    return refuse('ui-manifest-invalid', `the manifest holds no valid SHA-256 for ${input.target}`);
  }
  const actual = sha256(input.bytes);
  if (actual !== entry.sha256) return refuse('ui-checksum-mismatch', `${input.target} hashes to ${actual}, the manifest says ${entry.sha256}`);
  return { ok: true, value: { sha256: actual, version: String(manifest.version) } };
}

// ───────────────────────────────────────────────────────────────────
// 3. DOWNLOAD
// ───────────────────────────────────────────────────────────────────

/** A read that ended somewhere other than https, which would let the manifest arrive in clear text. */
class InsecureRedirect extends Error {}

/** Read one release file from an https base or from a folder on disk, which a mirror or a test uses. */
async function readRelease(base, name, fetchImpl) {
  if (/^https:\/\//.test(base)) {
    const requested = `${base.replace(/\/+$/, '')}/${name}`;
    const response = await (fetchImpl || fetch)(requested, { redirect: 'follow' });
    // fetch follows a redirect from https to http without a word, so the address it ended on is checked.
    const landed = typeof response.url === 'string' && response.url !== '' ? response.url : requested;
    if (new URL(landed).protocol !== 'https:') throw new InsecureRedirect(`${name} was redirected to ${landed}, which is not https`);
    if (!response.ok) throw new Error(`${name}: HTTP ${response.status}`);
    return Buffer.from(await response.arrayBuffer());
  }
  if (/^[a-z]+:/i.test(base)) throw new Error(`only an https address or a folder is read, got ${base}`);
  return fs.readFileSync(path.join(base, name));
}

function message(error) {
  return error instanceof Error ? error.message : String(error);
}

function readFailure(what, error) {
  if (error instanceof InsecureRedirect) return refuse('ui-download-insecure', error.message);
  return refuse('ui-download-failed', `${what} did not read: ${message(error)}`);
}

/** gh fetches the attestation and the signing trust root over the network, so a stalled call is cut off. */
const ATTESTATION_TIMEOUT_MS = 60_000;

/**
 * The attestation check `bots ui --download` makes: gh attestation verify on the file, scoped to
 * the repository, signed by its release workflow and built from the given ref. A missing gh
 * refuses as unavailable, a gh that does not answer in time as a timeout and a failed verify as
 * failed; none has a way around it.
 */
function ghAttestationVerifier(input) {
  return (file) => {
    const args = ['attestation', 'verify', file, '--repo', input.repo, '--signer-workflow', input.signerWorkflow, '--source-ref', input.sourceRef];
    const run = spawnSync(input.gh || 'gh', args, { encoding: 'utf8', timeout: input.timeoutMs || ATTESTATION_TIMEOUT_MS, killSignal: 'SIGKILL' });
    if (run.error && run.error.code === 'ETIMEDOUT') {
      return refuse('ui-attestation-timeout', `gh attestation verify did not answer within ${Math.round((input.timeoutMs || ATTESTATION_TIMEOUT_MS) / 1000)} seconds, so the build attestation was not checked`);
    }
    if (run.error) {
      if (run.error.code === 'ENOENT') return refuse('ui-attestation-unavailable', 'gh is not on PATH, so the build attestation cannot be checked; install the GitHub CLI and sign in with gh auth login');
      return refuse('ui-attestation-unavailable', `gh did not run: ${message(run.error)}`);
    }
    if (run.status !== 0) {
      const said = `${run.stderr || ''}${run.stdout || ''}`.trim().split('\n').filter(Boolean).pop() || `exit ${run.status}`;
      return refuse('ui-attestation-failed', `gh attestation verify did not verify the binary against ${input.signerWorkflow}: ${said}`);
    }
    return { ok: true };
  };
}

function removeQuietly(target) {
  try {
    fs.rmSync(target, { recursive: true, force: true });
  } catch {
    // Best effort: the refusal already names the failure.
  }
}

/**
 * Download the manifest and this target's binary, check the contract and the SHA-256, check the
 * build attestation on a private copy that is not executable and not at dest, and only then
 * install the binary at dest. The bytes land under a temp name beside dest and are renamed once
 * every check passed, so a refusal leaves dest as it was and a disk error leaves no staged file.
 */
async function downloadAndVerify(input) {
  if (!TARGET_PATTERN.test(input.target)) return refuse('ui-release-target-missing', `no release target named ${input.target}`);
  let manifest;
  let bytes;
  try {
    manifest = JSON.parse(String(await readRelease(input.base, MANIFEST_NAME, input.fetch)));
  } catch (error) {
    return readFailure('the manifest', error);
  }
  const shape = verifyAsset({ manifest, target: input.target, bytes: Buffer.alloc(0), contract: input.contract });
  if (!shape.ok && shape.reason !== 'ui-checksum-mismatch') return shape;
  try {
    bytes = await readRelease(input.base, assetName(input.target), input.fetch);
  } catch (error) {
    return readFailure('the binary', error);
  }
  const checked = verifyAsset({ manifest, target: input.target, bytes, contract: input.contract });
  if (!checked.ok) return checked;
  if (typeof input.attest !== 'function') return refuse('ui-attestation-unavailable', 'no attestation check was given, so nothing is installed');

  // gh verifies a file, so the bytes go to a private folder, owner-read only, never at dest.
  let privateDir;
  try {
    privateDir = fs.mkdtempSync(path.join(os.tmpdir(), 'bots-ui-verify-'));
    fs.writeFileSync(path.join(privateDir, assetName(input.target)), bytes, { mode: 0o600 });
  } catch (error) {
    if (privateDir) removeQuietly(privateDir);
    return refuse('ui-install-failed', `the binary could not be staged for its attestation check: ${message(error)}`);
  }
  let attested;
  try {
    attested = input.attest(path.join(privateDir, assetName(input.target)));
  } finally {
    removeQuietly(privateDir);
  }
  if (!attested || attested.ok !== true) return attested && attested.reason ? attested : refuse('ui-attestation-failed', 'the attestation check did not pass');

  const staged = `${input.dest}.download-${process.pid}`;
  try {
    fs.mkdirSync(path.dirname(input.dest), { recursive: true });
    fs.writeFileSync(staged, bytes, { mode: 0o755 });
    fs.chmodSync(staged, 0o755);
    fs.renameSync(staged, input.dest);
  } catch (error) {
    removeQuietly(staged);
    return refuse('ui-install-failed', `the verified binary could not be installed at ${input.dest}: ${message(error)}`);
  }
  return { ok: true, value: { ...checked.value, path: input.dest } };
}

// ───────────────────────────────────────────────────────────────────
// 4. CLI
// ───────────────────────────────────────────────────────────────────

function parseFlags(argv) {
  const flags = {};
  const rest = [];
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (arg.startsWith('--')) {
      flags[arg.slice(2)] = argv[index + 1];
      index += 1;
    } else {
      rest.push(arg);
    }
  }
  return { flags, rest };
}

function main(argv) {
  const [command, ...args] = argv;
  const { flags, rest } = parseFlags(args);
  if (command === 'manifest') {
    const contract = Number(flags.contract);
    if (!flags.version || !Number.isInteger(contract) || !flags.commit || !flags.out || rest.length === 0) {
      process.stderr.write('usage: manifest --version <v> --contract <n> --commit <sha> --out <dir> <target>=<file>...\n');
      return 2;
    }
    const files = rest.map((pair) => {
      const at = pair.indexOf('=');
      return { target: pair.slice(0, at), path: pair.slice(at + 1) };
    });
    const manifest = buildManifest({ version: flags.version, contract, commit: flags.commit, files });
    fs.writeFileSync(path.join(flags.out, MANIFEST_NAME), `${JSON.stringify(manifest, null, 2)}\n`);
    process.stdout.write(`wrote ${path.join(flags.out, MANIFEST_NAME)} for ${files.map((file) => file.target).join(', ')}\n`);
    return 0;
  }
  if (command === 'verify') {
    const contract = Number(flags.contract);
    if (!flags.manifest || !flags.asset || !flags.target || !Number.isInteger(contract)) {
      process.stderr.write('usage: verify --manifest <file> --asset <file> --target <target> --contract <n>\n');
      return 2;
    }
    const manifest = JSON.parse(fs.readFileSync(flags.manifest, 'utf8'));
    const checked = verifyAsset({ manifest, target: flags.target, bytes: fs.readFileSync(flags.asset), contract });
    if (!checked.ok) {
      process.stderr.write(`${checked.reason}: ${checked.detail}\n`);
      return 4;
    }
    process.stdout.write(`verified bots-ui ${checked.value.version} ${flags.target} sha256 ${checked.value.sha256}\n`);
    return 0;
  }
  process.stderr.write('usage: bots-ui-release.cjs manifest|verify ...\n');
  return 2;
}

module.exports = { MANIFEST_NAME, MANIFEST_SCHEMA, releaseTarget, assetName, buildManifest, verifyAsset, downloadAndVerify, ghAttestationVerifier };

if (require.main === module) process.exitCode = main(process.argv.slice(2));
