---
title: "Tasks: OpenScale DeepSeek V4.1 Flash provider for cli-pi, cli-opencode and deep-loop fan-out"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "openscale deepseek provider tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: OpenScale DeepSeek V4.1 Flash provider for cli-pi, cli-opencode and deep-loop fan-out

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Read OpenScale's API, model and plan docs (`openscale.so/docs`). Verify: base URL `https://api.openscale.so/v1`, model `deepseek/deepseek-v4.1-flash`, efforts `low`, `high` and `max` recorded in `.pi/custom-providers.md` §6.
- [x] T002 Read the OpenCode 2 config schema (`https://opencode.ai/config.json`). Verify: `provider` is marked deprecated and `providers` takes `package`, `settings`, `compatibility` and `models`.
- [x] T003 Create the worktree (`worktrees/665-openscale-provider`). Verify: `worktree-naming.sh create` printed `provisioned: 11 installed, 6 built, 4 already present, 0 failed`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T004 Add the Pi provider block and picker entry (`.pi/models.json`, `.pi/settings.json`). Verify: `pi --list-models` with the block prints `openscale    deepseek/deepseek-v4.1-flash  1.0M     384K     yes       yes`.
- [x] T005 Add the OpenCode provider block and move `model` and the agent models (`opencode.json`). Verify: `opencode models --standalone` prints `openscale/deepseek/deepseek-v4.1-flash`.
- [x] T006 Add the fan-out literal (`executor-config.ts`, `fanout-run.cjs`). Verify: the qualified-selector test builds `--model openscale/deepseek/deepseek-v4.1-flash --thinking max`.
- [x] T007 Move the direct-dispatch default in the cli-opencode and cli-pi docs, and add the roster rows (`cli-opencode/`, `cli-pi/`). Verify: `node --test cli-opencode/scripts/tests/` prints `fail 0`.
- [x] T008 Write the setup section (`.pi/custom-providers.md` §6) and the `/deep` executor-model note, then regenerate the contracts (`.skilled/commands/deep/assets/`). Verify: `compile-command-contracts.cjs --command deep/research` and `deep/review` both exit 0 after `--write`.
- [x] T009 Write changelogs and bump versions (cli-pi 1.5.23.0, cli-opencode 2.0.3.0, system-deep-loop 2.2.2.0). Verify: `check-frontmatter-versions.sh` prints `ok=3357` and exits 0.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T010 Run the deep-loop suite and typecheck (`system-deep-loop/runtime`). Verify: `npm test` prints `Test Files  232 passed (232)` and `Tests  4103 passed, 11 skipped (4114)`. `npm run typecheck` exits 0.
- [x] T011 Prove the wiring with a placeholder key (Pi and OpenCode). Verify: both print OpenScale's `401` with `invalid_api_key`.
- [x] T012 Prove OpenCode reads the imported credential (isolated `XDG_DATA_HOME`). Verify: with the imported placeholder, OpenScale answers `Invalid API key`. With no credential, it answers `Missing API key`.
- [x] T013 Live round-trip through Pi and OpenCode with the plan key. Verify: each prints a model reply. Evidence: both printed `ok`, exit 0, on 2026-12-09.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md. Evidence: REQ-001 to REQ-007 in `spec.md` §4.
- [x] CHK-002 [P0] Technical approach defined in plan.md. Evidence: `plan.md` §3.
- [x] CHK-003 [P1] Dependencies identified and available. Evidence: `plan.md` §6 names the plan key as the open one.
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] Code passes lint/format checks. Evidence: `npm run typecheck` exit 0, and both JSON configs parse.
- [x] CHK-011 [P0] No console errors or warnings. Evidence: the deep-loop suite's only output beyond results is the existing sandbox `WARN:` lines.
- [x] CHK-012 [P1] Error handling implemented. Evidence: no new code path. An off-roster id still hits the existing allowlist refusal.
- [x] CHK-013 [P1] Code follows project patterns. Evidence: the literal mirrors the `opencode-go/deepseek-v4.1-flash` entries in all four tables.
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met. Evidence: AC-001 to AC-007 Met.
- [x] CHK-021 [P0] Manual testing complete. Evidence: T013.
- [x] CHK-022 [P1] Edge cases tested. Evidence: missing key and wrong key both observed as OpenScale `401`s in T011 and T012.
- [x] CHK-023 [P1] Error scenarios validated. Evidence: the negative control put `opencode.json` back on the old id, and `default-model-id.test.cjs` failed `opencode.json selects the default model`.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

N/A. This packet adds a provider and fixes no finding.
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets. Evidence: the Pi `apiKey` is a `!security` command, the OpenCode block names only `OPENSCALE_API_KEY`, and the test keys were the literal `dummy-not-a-key`.
- [x] CHK-031 [P0] Input validation implemented. Evidence: the fan-out allowlist admits exactly one new literal.
- [x] CHK-032 [P1] Auth/authz working correctly. Evidence: T012 shows OpenCode sends the stored credential, and T011 shows Pi sends the configured key.
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec/plan/tasks synchronized
- [x] CHK-041 [P1] Code comments adequate. Evidence: each new table entry carries a comment naming why it is explicit-only.
- [x] CHK-042 [P2] README updated (if applicable). Evidence: cli-pi README dispatch examples use the new default.
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in scratch/ only. Evidence: probe configs and isolated stores lived in the session scratchpad.
- [x] CHK-051 [P1] scratch/ cleaned before completion. Evidence: `scratch/` holds only `.gitkeep`.
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 8/8 |
| P1 Items | 10 | 10/10 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-09
<!-- /ANCHOR:summary -->

---
