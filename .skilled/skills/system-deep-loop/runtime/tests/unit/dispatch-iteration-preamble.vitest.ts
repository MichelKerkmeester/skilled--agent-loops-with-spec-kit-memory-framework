// ───────────────────────────────────────────────────────────────────
// MODULE: Single-Executor Child Preamble
// ───────────────────────────────────────────────────────────────────

// A single-executor iteration child is the same non-interactive worker a fan-out
// lineage is, so it needs the same opening: Gate 3 is pre-resolved and nobody is
// at a prompt. Without it a cli-codex iteration stopped at the documentation
// question, wrote nothing and exited 0.

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

import { afterEach, describe, expect, it } from 'vitest';

const requireCjs = createRequire(import.meta.url);
const SCRIPTS = resolve(__dirname, '../../scripts');
const REPO_ROOT = resolve(__dirname, '..', '..', '..', '..', '..', '..');

const dispatcher = requireCjs(join(SCRIPTS, 'dispatch-iteration.cjs')) as {
  buildContext: (values: Record<string, string>) => Record<string, unknown>;
  readPrompt: (context: Record<string, unknown>) => string;
};

const GATE_LINE = 'GATE 3 IS PRE-RESOLVED. DO NOT ASK THE DOCUMENTATION-SCOPE QUESTION.';

const dirs: string[] = [];
afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

describe('single-executor child preamble', () => {
  it('opens every iteration prompt with the pre-resolved Gate 3 lines, then the prompt itself', () => {
    const root = mkdtempSync(join(tmpdir(), 'dispatch-preamble-'));
    dirs.push(root);
    writeFileSync(join(root, 'prompt.md'), 'ITERATION PROMPT BODY\n');
    const artifactDir = join(root, 'review');

    for (const loopType of ['research', 'review']) {
      const prompt = dispatcher.readPrompt(dispatcher.buildContext({
        executor: 'cli-codex',
        loopType,
        repoRoot: REPO_ROOT,
        promptFile: join(root, 'prompt.md'),
        stateLog: join(root, 'state.jsonl'),
        packetDir: join(root, 'packet'),
        artifactDir,
        model: 'm',
        reasoningEffort: 'null',
        serviceTier: 'null',
        sandboxMode: 'null',
        iteration: '1',
        generation: '1',
        sessionId: 's',
        timeoutSeconds: '60',
      }));

      expect(prompt.startsWith(GATE_LINE)).toBe(true);
      expect(prompt).toContain('AI_SESSION_CHILD=1');
      expect(prompt).toContain(`Your write authority is already bound to ${artifactDir}.`);
      expect(prompt).toContain('Never end a turn with a question');
      expect(prompt.indexOf('ITERATION PROMPT BODY')).toBeGreaterThan(prompt.indexOf(GATE_LINE));
    }
  });

  it('uses the same Gate 3 wording as the fan-out lineage prompt', () => {
    const fanout = readFileSync(join(SCRIPTS, 'fanout-run.cjs'), 'utf8');
    expect(fanout).toContain(GATE_LINE);
    expect(fanout).toContain('You are a non-interactive dispatched worker: AI_SESSION_CHILD=1 is set, which AGENTS.md defines as the autonomous child-dispatch exemption. Nobody is at a prompt, so no answer can reach you.');
    const dispatch = readFileSync(join(SCRIPTS, 'dispatch-iteration.cjs'), 'utf8');
    expect(dispatch).toContain('You are a non-interactive dispatched worker: AI_SESSION_CHILD=1 is set, which AGENTS.md defines as the autonomous child-dispatch exemption. Nobody is at a prompt, so no answer can reach you.');
  });
});
