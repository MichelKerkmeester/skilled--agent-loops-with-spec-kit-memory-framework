// ───────────────────────────────────────────────────────────────────
// MODULE: Hub Routing Tests
// ───────────────────────────────────────────────────────────────────
//
// The run mode's keyword is a prefix of the status mode's plural phrase, so a
// substring match once sent "bots runs" to the run mode. These cases score
// both phrases through the hub's compiled router and its built snapshot.

import { createRequire } from 'node:module';
import { describe, expect, it } from 'vitest';

const require = createRequire(import.meta.url);
const HUB = '../../../../bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots';
const { loadSnapshot } = require(`${HUB}/harness/build-artifacts.cjs`);
const { evaluateRoute } = require(`${HUB}/lib/router.cjs`);

function packetFor(prompt: string): string | undefined {
  const decision = evaluateRoute(loadSnapshot().snapshot, { prompt }).decision;
  return decision.route?.targets?.[0]?.destinationId?.packetId;
}

describe('bots hub routing', () => {
  it('sends the plural bots runs to the status mode', () => {
    expect(packetFor('bots runs')).toBe('skilled-bot-status');
  });

  it('sends bots run with a bot name to the run mode', () => {
    expect(packetFor('bots run my-bot')).toBe('skilled-bot-execution');
  });
});
