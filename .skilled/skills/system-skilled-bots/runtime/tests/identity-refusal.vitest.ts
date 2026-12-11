// ───────────────────────────────────────────────────────────────────
// MODULE: Identity Refusal Tests
// ───────────────────────────────────────────────────────────────────
//
// Identity: a repository with no remote and no declared identity cannot
// enqueue, and writes nothing trying.

import { execFileSync } from 'node:child_process';

import { afterEach, describe, expect, it } from 'vitest';

import { botWorld, filesUnder, IDENTITY, runCli } from './runner-support.js';
import { entries, queueOf } from './queue-support.js';
import { cleanupTemp, writeConfig } from './support.js';

afterEach(cleanupTemp);

describe('identity refusal', () => {
  it('refuses an enqueue when the shell identity differs from the repository', () => {
    const world = botWorld();
    world.env.SKILLED_BOTS_IDENTITY = 'elsewhere/tool';
    const refused = runCli(world, ['enqueue', 'manual-ok', '--source', 'test', '--event-id', 'evt-mismatch']);
    expect(refused.status).toBe(4);
    expect(refused.stderr.trim()).toBe(
      'bots: identity-mismatch: SKILLED_BOTS_IDENTITY is elsewhere/tool but this repository is acme/tool; unset SKILLED_BOTS_IDENTITY, or set "identity" in bots/config.json',
    );
    expect(filesUnder(world.stateHome)).toEqual([]);
  }, 60_000);

  it('refuses a run when the shell identity differs from the repository', () => {
    const world = botWorld();
    world.env.SKILLED_BOTS_IDENTITY = 'elsewhere/tool';
    const refused = runCli(world, ['run', 'manual-ok']);
    expect(refused.status).toBe(4);
    expect(refused.stderr.trim()).toBe(
      'bots: identity-mismatch: SKILLED_BOTS_IDENTITY is elsewhere/tool but this repository is acme/tool; unset SKILLED_BOTS_IDENTITY, or set "identity" in bots/config.json',
    );
    expect(filesUnder(world.stateHome)).toEqual([]);
  }, 60_000);

  it('refuses a schedule install when the shell identity differs from the repository', () => {
    const world = botWorld();
    world.env.SKILLED_BOTS_IDENTITY = 'elsewhere/tool';
    const refused = runCli(world, ['schedule', 'install', 'manual-ok']);
    expect(refused.status).toBe(4);
    expect(refused.stderr.trim()).toBe(
      'bots: identity-mismatch: SKILLED_BOTS_IDENTITY is elsewhere/tool but this repository is acme/tool; unset SKILLED_BOTS_IDENTITY, or set "identity" in bots/config.json',
    );
    expect(filesUnder(world.stateHome)).toEqual([]);
  }, 60_000);

  it('uses the origin identity when the config has no identity', () => {
    const world = botWorld();
    writeConfig(world.checkoutRoot, {});
    execFileSync('git', ['-C', world.checkoutRoot, 'remote', 'add', 'origin', 'https://github.com/acme/tool.git'], {
      env: world.env,
      stdio: 'ignore',
    });
    world.env.SKILLED_BOTS_IDENTITY = 'elsewhere/tool';
    const refused = runCli(world, ['enqueue', 'manual-ok', '--source', 'test', '--event-id', 'evt-origin-mismatch']);
    expect(refused.status).toBe(4);
    expect(refused.stderr.trim()).toBe(
      'bots: identity-mismatch: SKILLED_BOTS_IDENTITY is elsewhere/tool but this repository is acme/tool; unset SKILLED_BOTS_IDENTITY, or set "identity" in bots/config.json',
    );
    expect(filesUnder(world.stateHome)).toEqual([]);
  }, 60_000);

  it('allows an enqueue when the shell identity matches the repository', () => {
    const world = botWorld();
    world.env.SKILLED_BOTS_IDENTITY = IDENTITY;
    const sent = runCli(world, ['enqueue', 'manual-ok', '--source', 'test', '--event-id', 'evt-matching']);
    expect(sent.status).toBe(0);
    expect(entries(queueOf(world).inbox)).toHaveLength(1);
  }, 60_000);

  it('refuses with no identity and writes nothing, then enqueues once identity is set', () => {
    const world = botWorld();
    // The world's checkout has no remote; dropping the declared identity leaves it with none.
    writeConfig(world.checkoutRoot, {});
    const refused = runCli(world, ['enqueue', 'manual-ok', '--source', 'test', '--event-id', 'evt-1']);
    expect(refused.status).toBe(4);
    expect(refused.stderr).toContain('identity-unknown');
    expect(refused.stderr).toContain('"identity"');
    expect(refused.stderr).toContain('bots/config.json');
    expect(refused.stderr).toContain('or add an origin remote');
    expect(filesUnder(world.stateHome)).toEqual([]);

    writeConfig(world.checkoutRoot, { identity: 'acme/tool' });
    const sent = runCli(world, ['enqueue', 'manual-ok', '--source', 'test', '--event-id', 'evt-1']);
    expect(sent.status).toBe(0);
    expect(entries(queueOf(world).inbox)).toHaveLength(1);
  }, 60_000);

  it('names the fix on every verb that resolves the bot context', () => {
    const world = botWorld();
    writeConfig(world.checkoutRoot, {});
    for (const args of [['inbox'], ['pause', 'manual-ok'], ['routines']]) {
      const refused = runCli(world, args);
      expect(refused.status, args.join(' ')).toBe(4);
      expect(refused.stderr, args.join(' ')).toContain('set "identity": "owner/name" in bots/config.json');
      expect(refused.stderr, args.join(' ')).toContain('or add an origin remote');
    }
  }, 60_000);
});
