// ───────────────────────────────────────────────────────────────────
// MODULE: CLI JSON Refusal Tests
// ───────────────────────────────────────────────────────────────────
//
// A refusal under --json is one object on stderr and no prose line, so a
// script reads the reason the prose form names. The class comes from the
// runner's refusal taxonomy, and a reason the taxonomy does not hold has none.

import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

import { REFUSAL_CAUSES } from '../lib/runner.js';
import { botWorld, runCli } from './runner-support.js';
import { cleanupTemp } from './support.js';

afterEach(cleanupTemp);

/** The one object a refusal writes to stderr under --json. */
interface RefusalObject {
  version: number;
  reason: string;
  class: string | null;
  detail: string | null;
}

/** The reason a prose refusal names: the text between `bots: ` and the next colon. */
function proseReason(stderr: string): string {
  const first = stderr.split('\n')[0] ?? '';
  return first.slice('bots: '.length).split(':')[0] ?? '';
}

/** The object a refusal wrote, after checking stderr holds exactly one line. */
function refusalObject(stderr: string, where: string): RefusalObject {
  const lines = stderr.trim().split('\n');
  expect(lines, where).toHaveLength(1);
  return JSON.parse(lines[0] ?? '') as RefusalObject;
}

describe('IO-26 json refusal object', () => {
  it('names the reason and its class for a repository with no identity', () => {
    const world = botWorld();
    // An empty config declares no identity, and the temp checkout has no origin remote to fall back on.
    writeFileSync(join(world.checkoutRoot, 'bots', 'config.json'), '{}\n');

    for (const verb of ['routines', 'inbox']) {
      const prose = runCli(world, [verb]);
      const json = runCli(world, [verb, '--json']);
      const reason = proseReason(prose.stderr);

      expect(prose.status, verb).toBe(4);
      expect(json.status, verb).toBe(prose.status);
      expect(reason, verb).toBe('identity-unknown');
      expect(json.stdout, verb).toBe('');

      const object = refusalObject(json.stderr, verb);
      expect(object.reason, verb).toBe(reason);
      expect(object.class, verb).toBe(REFUSAL_CAUSES['identity-unknown'].class);
      expect(object.version, verb).toBe(1);
    }
  }, 60_000);

  it('gives a reason outside the taxonomy a null class', () => {
    const world = botWorld();
    // A config that does not parse is refused before any identity is resolved.
    writeFileSync(join(world.checkoutRoot, 'bots', 'config.json'), '{bad\n');

    const prose = runCli(world, ['status']);
    const json = runCli(world, ['status', '--json']);
    const reason = proseReason(prose.stderr);

    expect(json.status).toBe(prose.status);
    expect(prose.status).toBe(4);

    const object = refusalObject(json.stderr, 'status');
    expect(object.reason).toBe(reason);
    expect(Object.prototype.hasOwnProperty.call(REFUSAL_CAUSES, object.reason)).toBe(false);
    expect(object.class).toBeNull();
  }, 60_000);

  it('writes the object for activity', () => {
    const world = botWorld();
    // A config that does not parse is refused before the activity index is read.
    writeFileSync(join(world.checkoutRoot, 'bots', 'config.json'), '{bad\n');

    const prose = runCli(world, ['activity']);
    const json = runCli(world, ['activity', '--json']);
    const reason = proseReason(prose.stderr);

    expect(prose.status).toBe(4);
    expect(json.status).toBe(prose.status);
    expect(reason).toBe('config-invalid');
    expect(json.stdout).toBe('');

    const object = refusalObject(json.stderr, 'activity');
    expect(object.reason).toBe(reason);
    expect(object.class).toBeNull();
  }, 60_000);

  it('writes the object for channel list', () => {
    const world = botWorld();
    // An empty config declares no identity, and the temp checkout has no origin remote to fall back on.
    writeFileSync(join(world.checkoutRoot, 'bots', 'config.json'), '{}\n');

    const prose = runCli(world, ['channel', 'list']);
    const json = runCli(world, ['channel', 'list', '--json']);
    const reason = proseReason(prose.stderr);

    expect(prose.status).toBe(4);
    expect(json.status).toBe(prose.status);
    expect(reason).toBe('identity-unknown');
    expect(json.stdout).toBe('');

    const object = refusalObject(json.stderr, 'channel list');
    expect(object.reason).toBe(reason);
    expect(object.class).toBe(REFUSAL_CAUSES['identity-unknown'].class);
  }, 60_000);

  it('writes the object for a chat transcript', () => {
    const world = botWorld();

    const prose = runCli(world, ['chat', 'nobody', '--transcript']);
    const json = runCli(world, ['chat', 'nobody', '--transcript', '--json']);
    const reason = proseReason(prose.stderr);

    expect(prose.status).toBe(4);
    expect(json.status).toBe(prose.status);
    expect(reason).toBe('bot-unknown');
    expect(json.stdout).toBe('');

    const object = refusalObject(json.stderr, 'chat transcript');
    expect(object.reason).toBe(reason);
    expect(object.class).toBeNull();
  }, 60_000);
});
