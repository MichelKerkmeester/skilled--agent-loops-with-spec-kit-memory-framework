---
title: "Goal: Phase 25: vibe-3-2-1-repin"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "vibe 3 2 1 repin goal"
  - "packet goal"
  - "durable directive"
  - "completion criteria"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "cli-external-orchestration/runtime-lifecycle/004-cli-mistral-vibe-creation/025-vibe-3-2-1-repin"
    last_updated_at: "2026-12-05T13:30:00Z"
    last_updated_by: "claude-sonnet-5-5"
    recent_action: "Re-pinned to 3.2.1 and ran the live proof"
    next_safe_action: "Commit when the operator asks"
    blockers: []
    key_files:
      - ".skilled/skills/cli-external-orchestration/cli-mistral-vibe/SKILL.md"
      - ".skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.mjs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "vibe-repin-2026-12-05"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 25: vibe-3-2-1-repin

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Re-pin the cli-mistral-vibe contract from Vibe 3.1.2 to the installed 3.2.1, so a speckit implement run dispatches deepseek-flash at max thinking through one documented, hook-checked shape.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | The pin follows the installed binary. Vibe is neither downgraded nor upgraded, and the preflight stays an exact version match |
| D2 | Thinking stays max. A dispatch omits `--thinking`, the model row carries max, and the `vibe-closed-roster` rule refuses any `--thinking` value other than max |
| D3 | `--approval-policy` and the approval names under `--agent` are not adopted. The default policy already runs file writes and denies the shell, and `--auto-approve` stays the one switch for a run that needs the shell |
| D4 | `.vibe/config.toml` gains no setting, because 3.2.1 needs nothing from it. Only its stale no-flag comment is corrected |
| D5 | A read-only lineage passes `--enabled-tools read_file` alone, because 3.2.1 reports `grep` as matching no tool |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `rg -l 'vibe 3\.1\.2' .skilled/skills/cli-external-orchestration/cli-mistral-vibe .vibe/README.md` prints nothing
- [x] `node --test .skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.test.mjs` prints `fail 0`, and a dispatch with `--thinking low` is refused while one with no `--thinking` or `--thinking max` passes
- [x] `npx vitest run tests/unit/fanout-run.vitest.ts tests/unit/combo-matrix.vitest.ts tests/unit/executor-adapter-capabilities.vitest.ts` in `.skilled/skills/system-deep-loop/runtime` prints `failed` zero times, with `VIBE_VERSION` equal to `3.2.1`
- [x] `node --test .skilled/hooks/session-handover/tests/skilled-loop-wrapper-launch-arguments.test.cjs` prints `fail 0` with the two Vibe option tests, and prints `fail 2` against the 3.1.2 option list in `.skilled/bin/skilled-loop`
- [x] A live deepseek-flash dispatch on `vibe 3.2.1` with `--add-dir` writes one file into the added scratch directory, and its `export.json` records `exit_code` 0, `outcome` `finished` and `vibe_version` `3.2.1`
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/cli-external-orchestration/runtime-lifecycle/004-cli-mistral-vibe-creation/025-vibe-3-2-1-repin --strict` prints `RESULT: PASSED`
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Capture on 3.2.1 | Done | `evidence/capture-notes.md` and the `export-*.json` records beside it |
| Pin and contract edits | Done | `rg -l 'vibe 3\.1\.2'` over the packet and `.vibe/README.md` printed nothing |
| Hook rule and tests | Done | rule suite 66 pass, 0 fail, hook vitest 417 pass, runner 284 pass, bots 381 pass |
| Relaunch wrapper options | Done | `skilled-loop` lists `--thinking` and `--approval-policy`: launch-arguments suite 70 pass, and 68 pass with 2 fail on the old list |
| Live end-to-end proof | Done | `evidence/export-e2e.json`: `exit_code` 0, `outcome` `finished`, `vibe_version` `3.2.1`, file in `evidence/e2e-proof.txt` |

### Deviations and findings

| Item | Note |
|------|------|
| `--thinking` overrides the row | A `--thinking low` run recorded row `thinking` `low` in `export.json`, so the old no-reasoning-flag claim is false on 3.2.1 |
| `grep` is not a tool name | 3.2.1 warns that `grep` in `--enabled-tools` matches no tool, so the read-only lineage allowlist drops it |
<!-- /ANCHOR:log -->
