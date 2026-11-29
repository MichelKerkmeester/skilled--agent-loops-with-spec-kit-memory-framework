// Older checkouts and daemons still use the pre-rename advisor service id and socket
// directory. The bridge accepts both ids, and a client can prefer a socket an older
// daemon already bound so it never starts a second daemon beside a live one.

import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';

const requireCjs = createRequire(import.meta.url);
const HERE = dirname(fileURLToPath(import.meta.url));
const bridge = requireCjs(join(HERE, 'lib', 'launcher-ipc-bridge.cjs'));

const CURRENT_SERVICE_ID = 'system-skilled-advisor';
const LEGACY_SERVICE_ID = 'system-skill-advisor';
const CURRENT_DEFAULT_SOCKET_DIR = '/tmp/system-skilled-advisor';
const LEGACY_DEFAULT_SOCKET_DIR = '/tmp/system-skill-advisor';
const SOCKET_FILE_NAME = 'daemon-ipc.sock';
const LEGACY_LAUNCHER_LEASE_FILE_NAME = '.system-skill-advisor-launcher.json';

describe('legacy advisor names in the launcher IPC bridge', () => {
  let root: string;
  let dbDir: string;
  let currentSocketDir: string;
  let legacySocketDir: string;

  beforeEach(() => {
    // Short names keep every socket path inside the sun_path limit, so the bridge
    // resolves the injected directories instead of relocating them under /tmp.
    root = mkdtempSync(join(tmpdir(), 'adv-'));
    dbDir = join(root, 'db');
    currentSocketDir = join(root, 'cur');
    legacySocketDir = join(root, 'leg');
    for (const dir of [dbDir, currentSocketDir, legacySocketDir]) {
      mkdirSync(dir, { recursive: true });
    }
  });

  afterEach(() => {
    rmSync(root, { recursive: true, force: true });
  });

  // Both directories are injected so no test reads or writes the real socket directories.
  function injectedOptions(extra: Record<string, unknown> = {}) {
    return {
      dbDir,
      defaultSocketDir: currentSocketDir,
      legacySocketDir,
      env: { SPECKIT_IPC_SOCKET_DIR: currentSocketDir },
      ...extra,
    };
  }

  it('resolves one socket path for both service ids', () => {
    const env = { SPECKIT_IPC_SOCKET_DIR: CURRENT_DEFAULT_SOCKET_DIR };

    const current = bridge.getIpcSocketPath(CURRENT_SERVICE_ID, { dbDir, env });
    const legacy = bridge.getIpcSocketPath(LEGACY_SERVICE_ID, { dbDir, env });

    expect(legacy).toBe(current);
    expect(current.startsWith(`${CURRENT_DEFAULT_SOCKET_DIR}/`)).toBe(true);
  });

  it('prefers the legacy socket when only it exists', () => {
    writeFileSync(join(legacySocketDir, SOCKET_FILE_NAME), '');

    const socketPath = bridge.getIpcSocketPath(
      CURRENT_SERVICE_ID,
      injectedOptions({ preferExisting: true, legacyOwnerAlive: () => true }),
    );

    expect(socketPath).toBe(join(legacySocketDir, SOCKET_FILE_NAME));
  });

  it('keeps the current socket when both exist', () => {
    writeFileSync(join(currentSocketDir, SOCKET_FILE_NAME), '');
    writeFileSync(join(legacySocketDir, SOCKET_FILE_NAME), '');

    const socketPath = bridge.getIpcSocketPath(CURRENT_SERVICE_ID, injectedOptions({ preferExisting: true }));

    expect(socketPath).toBe(join(currentSocketDir, SOCKET_FILE_NAME));
  });

  it('keeps the current socket when neither exists', () => {
    const socketPath = bridge.getIpcSocketPath(CURRENT_SERVICE_ID, injectedOptions({ preferExisting: true }));

    expect(socketPath).toBe(join(currentSocketDir, SOCKET_FILE_NAME));
  });

  it('ignores the legacy socket unless the caller asks for it', () => {
    writeFileSync(join(legacySocketDir, SOCKET_FILE_NAME), '');

    const socketPath = bridge.getIpcSocketPath(CURRENT_SERVICE_ID, injectedOptions());

    expect(socketPath).toBe(join(currentSocketDir, SOCKET_FILE_NAME));
  });

  // The old daemon scoped its socket by the old default database directory, so a probe
  // scoped by the new one hashes a path no old daemon ever hashed and never finds it.
  it('scopes the legacy probe by the old default database directory', () => {
    const repoRoot = join(HERE, '..', '..');
    const legacyDbDir = join(repoRoot, '.skilled', 'skills', 'system-skill-advisor', 'runtime', 'database');
    const scope = createHash('sha256').update(legacyDbDir).digest('hex').slice(0, 12);
    const expected = join(LEGACY_DEFAULT_SOCKET_DIR, scope, SOCKET_FILE_NAME);

    const socketPath = bridge.getIpcSocketPath(CURRENT_SERVICE_ID, {
      env: {},
      preferExisting: true,
      legacyOwnerAlive: () => true,
      socketExists: (candidate: string) => candidate === expected,
    });

    expect(socketPath).toBe(expected);
  });

  it('ignores a legacy socket whose owner is gone', () => {
    const repoRoot = join(HERE, '..', '..');
    const legacyDbDir = join(repoRoot, '.skilled', 'skills', 'system-skill-advisor', 'runtime', 'database');
    const scope = createHash('sha256').update(legacyDbDir).digest('hex').slice(0, 12);
    const expected = join(LEGACY_DEFAULT_SOCKET_DIR, scope, SOCKET_FILE_NAME);

    const socketPath = bridge.getIpcSocketPath(CURRENT_SERVICE_ID, {
      env: {},
      preferExisting: true,
      legacyOwnerAlive: () => false,
      socketExists: (candidate: string) => candidate === expected,
    });

    expect(socketPath.startsWith(`${CURRENT_DEFAULT_SOCKET_DIR}/`)).toBe(true);
  });

  it('reports a legacy owner alive only while its lease names a live process', () => {
    const leaseDir = mkdtempSync(join(tmpdir(), 'adv-lease-'));
    try {
      expect(bridge.legacyOwnerAlive(leaseDir)).toBe(false);

      writeFileSync(join(leaseDir, LEGACY_LAUNCHER_LEASE_FILE_NAME), JSON.stringify({ pid: process.pid }));
      expect(bridge.legacyOwnerAlive(leaseDir)).toBe(true);

      writeFileSync(join(leaseDir, LEGACY_LAUNCHER_LEASE_FILE_NAME), JSON.stringify({ pid: 2147483646 }));
      expect(bridge.legacyOwnerAlive(leaseDir)).toBe(false);
    } finally {
      rmSync(leaseDir, { recursive: true, force: true });
    }
  });
});
