---
title: "Acceptance Criteria: OpenScale DeepSeek V4.1 Flash provider for cli-pi, cli-opencode and deep-loop fan-out"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "openscale deepseek provider acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "cli-external-orchestration/model-rosters/009-openscale-deepseek-provider"
    last_updated_at: "2026-12-09T11:30:00Z"
    last_updated_by: "implementer"
    recent_action: "All seven criteria Met after both live round-trips replied"
    next_safe_action: "Commit the worktree branch and merge it to main"
    blockers: []
    key_files:
      - ".pi/models.json"
      - "opencode.json"
      - ".skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "2026-12-09-openscale-provider"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: OpenScale DeepSeek V4.1 Flash provider for cli-pi, cli-opencode and deep-loop fan-out

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** cli-external-orchestration/model-rosters/009-openscale-deepseek-provider
**Level:** 2
**Status:** Complete
**Date:** 2026-12-09
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the Pi block, When `pi --list-models` runs and a Pi dispatch names the model with a placeholder key, Then the row lists and OpenScale answers | `pi --list-models` printed `openscale    deepseek/deepseek-v4.1-flash  1.0M     384K     yes       yes`. The dispatch printed `401: {"message":"Invalid API key.",…,"code":"invalid_api_key"}` | Met | - |
| AC-002 | REQ-002 | Given the OpenCode block, When `opencode models --standalone` runs and `opencode run` names the model with a placeholder key, Then the id lists and OpenScale answers | The listing printed `openscale/deepseek/deepseek-v4.1-flash`. The run emitted `"type":"provider.auth","message":"Invalid API key.","status":401` | Met | - |
| AC-003 | REQ-003 | Given a cli-pi lineage naming `openscale/deepseek/deepseek-v4.1-flash`, When the fan-out builds its command, Then it passes the literal as the selector at `--thinking max`, and an unpinned lineage still gets `llmgateway/deepseek-v4.1-flash-1017` | `fanout-run.vitest.ts` qualified-selector and default-model cases. `npm test` printed `Tests  4103 passed, 11 skipped (4114)` | Met | - |
| AC-004 | REQ-004 | Given the diff, When it is searched for key material, Then only the Keychain command, the env name and the placeholder appear | The Pi `apiKey` is `!security find-generic-password -s openscale-api-key -w`, and OpenCode names `OPENSCALE_API_KEY`. The import pipeline passes the key over stdin | Met | - |
| AC-005 | REQ-005 | Given the moved default, When `node --test cli-opencode/scripts/tests/` runs, Then it passes, and fails when `opencode.json` reverts | `pass 24`, `fail 0`. The negative control printed `✖ opencode.json selects the default model wherever it selects one` | Met | - |
| AC-006 | REQ-006 | Given the cli-pi docs, When a reader looks for the default, Then the roster and `SKILL.md` name OpenScale for a direct dispatch and DevPass for the fan-out | `cli-pi/references/providers-and-models.md` §2 `openscale` row and §3 table, `cli-pi/SKILL.md` provider list | Met | - |
| AC-007 | REQ-007 | Given the stored plan key, When the two round-trips in `.pi/custom-providers.md` §6 run, Then each prints a model reply | 2026-12-09: `pi -p --offline --model openscale/deepseek/deepseek-v4.1-flash --thinking max --mode text` printed `ok`, exit 0. After the Keychain import, `opencode run --standalone -m openscale/deepseek/deepseek-v4.1-flash#max` with no `OPENSCALE_API_KEY` emitted `"type":"text","text":"ok"`, exit 0 | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** Yes

All seven criteria are Met, AC-007 by a live reply through each runtime on 2026-12-09.
<!-- /ANCHOR:closure -->
