// ───────────────────────────────────────────────────────────────────
// MODULE: Prebuilt Screen Release Tests
// ───────────────────────────────────────────────────────────────────
//
// The release step writes a manifest of SHA-256 checksums and the payload
// contract beside the macOS binaries, and `bots ui --download` installs a
// binary only when the manifest holds a valid checksum for this machine's
// target, the bytes match it and the contract matches the CLI's. Every case
// runs against a release folder on disk, so nothing here reaches a network.

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { chmodSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { PAYLOAD_CONTRACT } from '../lib/contract.js';
import { BOTS_CLI } from './runner-support.js';
import { cleanupTemp, tempDir } from './support.js';

afterEach(cleanupTemp);

const RELEASE_SCRIPT = resolve(import.meta.dirname, '..', '..', 'scripts', 'bots-ui-release.cjs');

interface Release {
  MANIFEST_NAME: string;
  releaseTarget(platform: string, arch: string): string | null;
  assetName(target: string): string;
  buildManifest(input: { version: string; contract: number; commit: string; files: Array<{ target: string; path: string }> }): Record<string, unknown>;
  verifyAsset(input: { manifest: unknown; target: string; bytes: Buffer; contract: number }): { ok: true; value: { sha256: string; version: string } } | { ok: false; reason: string; detail?: string };
  downloadAndVerify(input: { base: string; target: string; contract: number; dest: string; attest?: Attest; fetch?: unknown }): Promise<{ ok: true; value: { sha256: string; version: string; path: string } } | { ok: false; reason: string; detail?: string }>;
  ghAttestationVerifier(input: { repo: string; signerWorkflow: string; sourceRef: string; gh?: string; timeoutMs?: number }): Attest;
}

type Attest = (file: string) => { ok: true } | { ok: false; reason: string; detail?: string };

/** A stand-in for gh attestation verify that passes, since no test may reach GitHub. */
const attestOk: Attest = () => ({ ok: true });

const release = createRequire(import.meta.url)(RELEASE_SCRIPT) as Release;
const { uiDownloadOffer } = createRequire(import.meta.url)(BOTS_CLI) as {
  uiDownloadOffer(io: Record<string, unknown>): Promise<number>;
};

const TARGET = 'aarch64-apple-darwin';

/** A release folder holding one stand-in binary and the manifest the release step writes for it. */
function releaseFolder(contract = PAYLOAD_CONTRACT): { dir: string; bytes: Buffer } {
  const dir = tempDir('bots-ui-release-');
  const bytes = Buffer.from('#!/bin/sh\necho "bots-ui 0.1.0 contract 1"\n');
  const asset = join(dir, release.assetName(TARGET));
  writeFileSync(asset, bytes);
  const manifest = release.buildManifest({ version: '0.1.0', contract, commit: 'abc1234', files: [{ target: TARGET, path: asset }] });
  writeFileSync(join(dir, release.MANIFEST_NAME), `${JSON.stringify(manifest, null, 2)}\n`);
  return { dir, bytes };
}

describe('the release manifest', () => {
  it('names each target with its file, size and SHA-256 beside the contract', () => {
    const { dir, bytes } = releaseFolder();
    const manifest = JSON.parse(readFileSync(join(dir, release.MANIFEST_NAME), 'utf8'));
    expect(manifest).toEqual({
      schema: 1,
      name: 'bots-ui',
      version: '0.1.0',
      contract: PAYLOAD_CONTRACT,
      commit: 'abc1234',
      assets: { [TARGET]: { file: 'bots-ui-aarch64-apple-darwin', size: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') } },
    });
  });

  it('maps the two macOS machines to their targets and anything else to none', () => {
    expect(release.releaseTarget('darwin', 'arm64')).toBe('aarch64-apple-darwin');
    expect(release.releaseTarget('darwin', 'x64')).toBe('x86_64-apple-darwin');
    expect(release.releaseTarget('linux', 'x64')).toBeNull();
  });

  it('passes matching bytes and refuses a changed byte, a missing target, a bad checksum and another contract', () => {
    const { dir, bytes } = releaseFolder();
    const manifest = JSON.parse(readFileSync(join(dir, release.MANIFEST_NAME), 'utf8'));
    expect(release.verifyAsset({ manifest, target: TARGET, bytes, contract: PAYLOAD_CONTRACT })).toMatchObject({ ok: true, value: { version: '0.1.0' } });
    const tampered = Buffer.from(bytes);
    tampered[0] = 0x21;
    expect(release.verifyAsset({ manifest, target: TARGET, bytes: tampered, contract: PAYLOAD_CONTRACT })).toMatchObject({ ok: false, reason: 'ui-checksum-mismatch' });
    expect(release.verifyAsset({ manifest, target: 'x86_64-apple-darwin', bytes, contract: PAYLOAD_CONTRACT })).toMatchObject({ ok: false, reason: 'ui-release-target-missing' });
    const blank = { ...manifest, assets: { [TARGET]: { ...manifest.assets[TARGET], sha256: 'not-a-checksum' } } };
    expect(release.verifyAsset({ manifest: blank, target: TARGET, bytes, contract: PAYLOAD_CONTRACT })).toMatchObject({ ok: false, reason: 'ui-manifest-invalid' });
    expect(release.verifyAsset({ manifest, target: TARGET, bytes, contract: PAYLOAD_CONTRACT + 1 })).toMatchObject({ ok: false, reason: 'ui-contract-mismatch' });
  });

  it('downloads from a release folder, verifies and installs an executable binary, and writes nothing on a refusal', async () => {
    const { dir } = releaseFolder();
    const dest = join(tempDir('bots-ui-dest-'), 'target', 'release', 'bots-ui');
    const done = await release.downloadAndVerify({ attest: attestOk, base: dir, target: TARGET, contract: PAYLOAD_CONTRACT, dest });
    expect(done).toMatchObject({ ok: true, value: { version: '0.1.0', path: dest } });
    expect(statSync(dest).mode & 0o111).not.toBe(0);

    const tamperedDir = releaseFolder().dir;
    writeFileSync(join(tamperedDir, release.assetName(TARGET)), 'swapped bytes');
    const refusedDest = join(tempDir('bots-ui-dest-'), 'bots-ui');
    expect(await release.downloadAndVerify({ base: tamperedDir, target: TARGET, contract: PAYLOAD_CONTRACT, dest: refusedDest })).toMatchObject({ ok: false, reason: 'ui-checksum-mismatch' });
    expect(existsSync(refusedDest)).toBe(false);
  });

  it('runs as the release step: manifest writes the file and verify exits 0 on a match and 4 on a mismatch', () => {
    const dir = tempDir('bots-ui-step-');
    const asset = join(dir, release.assetName(TARGET));
    writeFileSync(asset, 'binary bytes');
    const made = spawnSync(process.execPath, [RELEASE_SCRIPT, 'manifest', '--version', '0.1.0', '--contract', String(PAYLOAD_CONTRACT), '--commit', 'abc1234', '--out', dir, `${TARGET}=${asset}`], { encoding: 'utf8' });
    expect(made.status).toBe(0);
    const manifestPath = join(dir, release.MANIFEST_NAME);
    expect(existsSync(manifestPath)).toBe(true);
    const verify = (file: string) => spawnSync(process.execPath, [RELEASE_SCRIPT, 'verify', '--manifest', manifestPath, '--asset', file, '--target', TARGET, '--contract', String(PAYLOAD_CONTRACT)], { encoding: 'utf8' });
    const good = verify(asset);
    expect(good.status).toBe(0);
    expect(good.stdout).toMatch(/^verified bots-ui 0\.1\.0 aarch64-apple-darwin sha256 [0-9a-f]{64}\n$/);
    const other = join(dir, 'other');
    writeFileSync(other, 'other bytes');
    const bad = verify(other);
    expect(bad.status).toBe(4);
    expect(bad.stderr).toMatch(/^ui-checksum-mismatch: /);
  });
});

const REPO = 'acme/skilled';
const SIGNER = 'acme/skilled/.github/workflows/bots-ui-release.yml';
const REF = 'refs/heads/main';

/** A stand-in gh that records its arguments and exits with the given status. */
function fakeGh(status: number, sleepSeconds = 0): { gh: string; log: string } {
  const dir = tempDir('bots-fake-gh-');
  const log = join(dir, 'calls.txt');
  const gh = join(dir, 'gh');
  writeFileSync(gh, `#!/bin/sh\nprintf '%s\\n' "$*" >> "${log}"\nsleep ${sleepSeconds}\n[ ${status} -eq 0 ] || echo "no attestation matched" >&2\nexit ${status}\n`);
  chmodSync(gh, 0o755);
  return { gh, log };
}

describe('the build attestation check', () => {
  it('asks gh attestation verify with the repo and the release workflow, and passes only on its exit 0', () => {
    const file = join(tempDir('bots-attest-'), 'bots-ui');
    writeFileSync(file, 'binary');
    const passing = fakeGh(0);
    expect(release.ghAttestationVerifier({ repo: REPO, signerWorkflow: SIGNER, sourceRef: REF, gh: passing.gh })(file)).toEqual({ ok: true });
    expect(readFileSync(passing.log, 'utf8')).toBe(`attestation verify ${file} --repo ${REPO} --signer-workflow ${SIGNER} --source-ref ${REF}\n`);
    const failing = fakeGh(1);
    expect(release.ghAttestationVerifier({ repo: REPO, signerWorkflow: SIGNER, sourceRef: REF, gh: failing.gh })(file)).toMatchObject({ ok: false, reason: 'ui-attestation-failed', detail: expect.stringContaining('no attestation matched') });
    expect(release.ghAttestationVerifier({ repo: REPO, signerWorkflow: SIGNER, sourceRef: REF, gh: join(tempDir('bots-no-gh-'), 'gh') })(file)).toMatchObject({ ok: false, reason: 'ui-attestation-unavailable' });
  });

  it('refuses a gh that does not answer in time, installs nothing and leaves no private copy', async () => {
    const { dir } = releaseFolder();
    const dest = join(tempDir('bots-ui-dest-'), 'bots-ui');
    const slow = fakeGh(0, 5);
    const copies = () => readdirSync(tmpdir()).filter((name) => name.startsWith('bots-ui-verify-')).length;
    const before = copies();
    const started = Date.now();
    const done = await release.downloadAndVerify({ base: dir, target: TARGET, contract: PAYLOAD_CONTRACT, dest, attest: release.ghAttestationVerifier({ repo: REPO, signerWorkflow: SIGNER, sourceRef: REF, gh: slow.gh, timeoutMs: 300 }) });
    expect(done).toMatchObject({ ok: false, reason: 'ui-attestation-timeout' });
    expect(Date.now() - started).toBeLessThan(4000);
    expect(existsSync(dest)).toBe(false);
    expect(copies()).toBe(before);
  });

  it('verifies a staged copy that is neither the installed path nor executable, before anything is installed', async () => {
    const { dir, bytes } = releaseFolder();
    const dest = join(tempDir('bots-ui-dest-'), 'bots-ui');
    let seen: { path: string; mode: number; bytes: string; destExists: boolean } | null = null;
    const done = await release.downloadAndVerify({
      base: dir, target: TARGET, contract: PAYLOAD_CONTRACT, dest,
      attest: (file) => {
        seen = { path: file, mode: statSync(file).mode & 0o777, bytes: readFileSync(file, 'utf8'), destExists: existsSync(dest) };
        return { ok: true };
      },
    });
    expect(done.ok).toBe(true);
    expect(seen).not.toBeNull();
    expect(seen!.path).not.toBe(dest);
    expect(seen!.mode & 0o111).toBe(0);
    expect(seen!.bytes).toBe(bytes.toString());
    expect(seen!.destExists).toBe(false);
    expect(existsSync(seen!.path)).toBe(false);
  });

  it('installs nothing when the attestation fails or no verifier is given, and has no way around it', async () => {
    const { dir } = releaseFolder();
    const dest = join(tempDir('bots-ui-dest-'), 'bots-ui');
    let staged = '';
    const failed = await release.downloadAndVerify({ base: dir, target: TARGET, contract: PAYLOAD_CONTRACT, dest, attest: (file) => { staged = file; return { ok: false, reason: 'ui-attestation-failed', detail: 'no attestation matched' }; } });
    expect(failed).toMatchObject({ ok: false, reason: 'ui-attestation-failed' });
    expect(existsSync(dest)).toBe(false);
    expect(existsSync(staged)).toBe(false);
    expect(await release.downloadAndVerify({ base: dir, target: TARGET, contract: PAYLOAD_CONTRACT, dest })).toMatchObject({ ok: false, reason: 'ui-attestation-unavailable' });
    expect(existsSync(dest)).toBe(false);
  });
});

describe('download failures', () => {
  it('refuses a disk error with ui-install-failed and leaves no staged file', async () => {
    const { dir } = releaseFolder();
    const locked = tempDir('bots-ui-locked-');
    chmodSync(locked, 0o500);
    try {
      const done = await release.downloadAndVerify({ attest: attestOk, base: dir, target: TARGET, contract: PAYLOAD_CONTRACT, dest: join(locked, 'bots-ui') });
      expect(done).toMatchObject({ ok: false, reason: 'ui-install-failed' });
    } finally {
      chmodSync(locked, 0o700);
    }
    expect(readdirSync(locked)).toEqual([]);
    // A rename onto a folder that holds a file fails after the staged copy is written.
    const parent = tempDir('bots-ui-busy-');
    mkdirSync(join(parent, 'bots-ui'));
    writeFileSync(join(parent, 'bots-ui', 'keep'), 'x');
    const renamed = await release.downloadAndVerify({ attest: attestOk, base: dir, target: TARGET, contract: PAYLOAD_CONTRACT, dest: join(parent, 'bots-ui') });
    expect(renamed).toMatchObject({ ok: false, reason: 'ui-install-failed' });
    expect(readdirSync(parent)).toEqual(['bots-ui']);
  });

  it('refuses a release whose download was redirected away from https', async () => {
    const { dir, bytes } = releaseFolder();
    const files: Record<string, Buffer> = { 'bots-ui-manifest.json': readFileSync(join(dir, 'bots-ui-manifest.json')), [`bots-ui-${TARGET}`]: bytes };
    const fetched = (finalUrl: (name: string) => string) => async (url: string) => {
      const name = url.slice(url.lastIndexOf('/') + 1);
      const body = files[name] as Buffer;
      return { ok: true, status: 200, url: finalUrl(name), arrayBuffer: async () => body.buffer.slice(body.byteOffset, body.byteOffset + body.byteLength) };
    };
    const dest = join(tempDir('bots-ui-dest-'), 'bots-ui');
    const insecure = await release.downloadAndVerify({ attest: attestOk, base: 'https://example.invalid/rel', target: TARGET, contract: PAYLOAD_CONTRACT, dest, fetch: fetched((name) => `http://mirror.invalid/${name}`) });
    expect(insecure).toMatchObject({ ok: false, reason: 'ui-download-insecure' });
    expect(existsSync(dest)).toBe(false);
    const secure = await release.downloadAndVerify({ attest: attestOk, base: 'https://example.invalid/rel', target: TARGET, contract: PAYLOAD_CONTRACT, dest, fetch: fetched((name) => `https://objects.example.invalid/${name}`) });
    expect(secure.ok).toBe(true);
  });
});

describe('bots ui --download', () => {
  function io(extra: Record<string, unknown>) {
    const out: string[] = [];
    const err: string[] = [];
    return {
      out,
      err,
      io: {
        env: {},
        tty: true,
        platform: 'darwin',
        arch: 'arm64',
        contract: PAYLOAD_CONTRACT,
        attest: attestOk,
        stdout: { write: (text: string) => out.push(text) },
        stderr: { write: (text: string) => err.push(text) },
        ...extra,
      },
    };
  }

  it('asks one typed yes naming the download, the check and the place, then installs the verified binary', async () => {
    const { dir } = releaseFolder();
    const bin = join(tempDir('bots-ui-crate-'), 'target', 'release', 'bots-ui');
    const run = io({ bin, base: dir, readLine: () => 'yes' });
    expect(await uiDownloadOffer(run.io)).toBe(0);
    expect(run.out.join('')).toContain(`download ${dir}/bots-ui-manifest.json and ${dir}/bots-ui-aarch64-apple-darwin`);
    expect(run.out.join('')).toContain(`check its SHA-256 against the manifest and its contract against ${PAYLOAD_CONTRACT}`);
    expect(run.out.join('')).toContain('check its build attestation with gh attestation verify');
    expect(run.out.join('')).toContain('--source-ref refs/heads/main');
    expect(run.out.join('')).toMatch(/bots: bots-ui 0\.1\.0 \(contract 1, aarch64-apple-darwin\) verified sha256 [0-9a-f]{64}, installed at /);
    expect(existsSync(bin)).toBe(true);
  });

  it('downloads nothing on a no, without a terminal, inside a bot run or on a machine with no release', async () => {
    const { dir } = releaseFolder();
    const bin = join(tempDir('bots-ui-crate-'), 'bots-ui');
    const declined = io({ bin, base: dir, readLine: () => 'no' });
    expect(await uiDownloadOffer(declined.io)).toBe(4);
    expect(declined.err.join('')).toContain('bots: ui-download-declined');
    const noTty = io({ bin, base: dir, tty: false, readLine: () => 'yes' });
    expect(await uiDownloadOffer(noTty.io)).toBe(4);
    expect(noTty.err.join('')).toContain('bots: ui-download-needs-terminal');
    const child = io({ bin, base: dir, env: { SKILLED_BOT_RUN_ID: 'r1' }, readLine: () => 'yes' });
    expect(await uiDownloadOffer(child.io)).toBe(4);
    const linux = io({ bin, base: dir, platform: 'linux', arch: 'x64', readLine: () => 'yes' });
    expect(await uiDownloadOffer(linux.io)).toBe(4);
    expect(linux.err.join('')).toContain('bots: ui-release-target-missing');
    expect(existsSync(bin)).toBe(false);
  });

  it('refuses with ui-attestation-unavailable when gh is missing, and installs nothing', async () => {
    const { dir } = releaseFolder();
    const bin = join(tempDir('bots-ui-crate-'), 'bots-ui');
    const run = io({ bin, base: dir, attest: undefined, gh: join(tempDir('bots-no-gh-'), 'gh'), readLine: () => 'yes' });
    expect(await uiDownloadOffer(run.io)).toBe(4);
    expect(run.err.join('')).toContain('bots: ui-attestation-unavailable');
    expect(existsSync(bin)).toBe(false);
  });

  it('refuses a release built for another contract and keeps the old binary', async () => {
    const { dir } = releaseFolder(PAYLOAD_CONTRACT + 1);
    const crate = tempDir('bots-ui-crate-');
    mkdirSync(join(crate, 'release'), { recursive: true });
    const bin = join(crate, 'release', 'bots-ui');
    writeFileSync(bin, 'old binary');
    const run = io({ bin, base: dir, readLine: () => 'yes' });
    expect(await uiDownloadOffer(run.io)).toBe(4);
    expect(run.err.join('')).toContain('bots: ui-contract-mismatch');
    expect(readFileSync(bin, 'utf8')).toBe('old binary');
  });
});
