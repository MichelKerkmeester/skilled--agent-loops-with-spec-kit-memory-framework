// Older checkouts and daemons still use the pre-rename advisor service id and socket
// directory. The bridge accepts both ids, and a client can prefer a socket an older
// daemon already bound so it never starts a second daemon beside a live one.

import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';

const requireCjs = createRequire(import.meta.url);
const HERE = dirname(fileURLToPath(import.meta.url));
const bridge = requireCjs(join(HERE, 'lib', 'launcher-ipc-bridge.cjs'));

const CURRENT_SERVICE_ID = 'system-skilled-advisor';
const LEGACY_SERVICE_ID = 'system-skill-advisor';
const CURRENT_DEFAULT_SOCKET_DIR = '/tmp/system-skilled-advisor';
const SOCKET_FILE_NAME = 'daemon-ipc.sock';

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

    const socketPath = bridge.getIpcSocketPath(CURRENT_SERVICE_ID, injectedOptions({ preferExisting: true }));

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
});
