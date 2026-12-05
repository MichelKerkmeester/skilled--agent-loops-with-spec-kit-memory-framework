---
title: "Goal: Block shell commands that print a process environment, so an agent can never put an API key in a transcript"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "block env dump commands goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "cli-external-orchestration/dispatch-surface-maintenance/005-block-env-dump-commands"
    last_updated_at: "2026-12-05T11:37:29Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "[SESSION-ID]"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Block shell commands that print a process environment, so an agent can never put an API key in a transcript

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE
<!-- FILL: Write one sentence: what the packet is for, not how. GOOD: Keep only the newest n archives on request. WEAK: Improve the script. -->

**Objective:** Keep an API key out of any agent transcript by refusing every shell command that prints a process environment.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The rule lives in the dispatch engine's `evaluateDispatch`, so every runtime's Bash preflight enforces it, and not in the dotenv guard, whose folder refuses an agent's edits. |
| D2 | `printenv` is refused with a name too, because no rule on the name can tell a safe variable from a secret one. |
| D3 | The `LLMGATEWAY_` pass-through in `executor-audit.ts` stays as it is, because a machine on an exported key and DeepSeek Harness still need it. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA
<!-- FILL: Write one command-checkable criterion per line. GOOD: `--keep 3` leaves 3 archives in `logs/archive` and exits 0. WEAK: The work is done. -->

- [x] `node --test .skilled/hooks/cli-dispatch/lib/process-env-dump.test.mjs` prints `pass 7` and `fail 0`.
- [x] The vitest run over `.skilled/hooks/cli-dispatch` prints `Tests  417 passed (417)`.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/cli-external-orchestration/dispatch-surface-maintenance/005-block-env-dump-commands --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG
<!-- FILL: Record each step with its command output. Keep this table current. GOOD: T001 Done. `ls logs/archive | wc -l` printed 3. WEAK: Progress is good. -->

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| The rule, the engine wiring and the Pi call | Done | `node --test .skilled/hooks/cli-dispatch/lib/process-env-dump.test.mjs` printed `pass 7` |
| The 27 instruction docs and the allowed-matrix additions | Done | `node --test .skilled/hooks/cli-dispatch/lib/process-env-dump.test.mjs` printed `pass 7`, and the bash and zsh proof printed every wanted verdict |
| The Pi login checks accept a `!command` apiKey | Done | The temp HOME proof printed the wanted verdict for all five shapes in `bash` and `zsh -f` across the six scripts, and the `!touch` sentinel stayed absent |
| The cli-pi docs and the executor-audit comment | Done | `rg -c "security add-generic-password -U -s llmgateway-api-key -w" .pi/custom-providers.md` printed 1 |

### Deviations and findings

| Item | Note |
|------|------|
| The rule was first written inside the dotenv guard, the better home | The guard refuses an agent's edits to its own folder, so the rule was moved to the dispatch engine and the guard's two files were restored to their committed text. |
| `.pi/custom-providers.md` is outside the cli-pi folder | It is the setup doc the cli-pi skill points at, and it still said the key is `${LLMGATEWAY_API_KEY}`, so it was updated with the cli-pi reference. |
<!-- /ANCHOR:log -->
