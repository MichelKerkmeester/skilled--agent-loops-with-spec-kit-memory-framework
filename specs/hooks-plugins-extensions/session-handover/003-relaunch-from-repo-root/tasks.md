---
title: "Tasks: Relaunch from repo root and subfolder-safe Claude hook guard"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "relaunch from repo root tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Relaunch from repo root and subfolder-safe Claude hook guard

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation
<!-- FILL: Keep the prefix table and add the two shell variables this task list uses. GOOD: `R` is `scripts/rotate-logs.sh`. `A` is `logs/archive/`. WEAK: Variables are defined below. -->

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

`W` is `.skilled/bin/skilled-loop`. `G` is `.skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/sync-hook-registrations.cjs`.

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup
<!-- FILL: Replace the sample tasks with the real setup steps. Each task names a file and a verify command. GOOD: T001 Confirm `logs/archive/` holds 10 archives. Verify: `ls logs/archive | wc -l` prints 10. WEAK: T001 Set up the project. -->

- [x] T001 Capture the session-handover baseline (`.skilled/hooks/session-handover/tests/`). Verify: `node --test .skilled/hooks/session-handover/tests/*.test.cjs` prints pass 1079 and fail 0.
- [x] T002 [P] Capture the hook registration baseline (`hook-registration-sync.vitest.ts`). Verify: the Vitest run prints 10 passed.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation
<!-- FILL: Write one implementation task per file change. Add a `Verify:` line with the command and its expected output. GOOD: T002 Add the `--keep <n>` branch. Verify: `--keep 3` leaves 3 archives. WEAK: T002 Implement the feature. -->

- [x] T003 [P] Add the relaunch-from-subfolder case (`.skilled/hooks/session-handover/tests/skilled-loop-wrapper-repo-root.test.cjs`). Verify: it fails before T005 with the subfolder as `records[1].cwd`.
- [x] T004 [P] Add the guard subfolder and other-checkout cases (`.skilled/skills/system-spec-kit/runtime/cli/tests/hook-registration-sync.vitest.ts`). Verify: they fail before T006.
- [x] T005 Resolve the git top level before the relaunch `cd` (W). Verify: the T003 case passes.
- [x] T006 Give the guard a second test at the git top level (G). Verify: the T004 cases pass.
- [x] T007 Regenerate the registration files (`.claude/settings.json`). Verify: `node G --check` prints PASS.
- [x] T008 [P] Update the three docs (`.skilled/bin/README.md`, `.skilled/hooks/mcp-route-guard/claude/README.md`, `.skilled/hooks/decision-capture/claude/README.md`). Verify: `rg -n 'git top level' <doc>` prints a line in each.
- [x] T013 Restate the advisor parity test's ban on git as the anchor (`.skilled/skills/system-skilled-advisor/runtime/tests/hooks/settings-driven-invocation-parity.vitest.ts`). Verify: the file passes 41 of 41.
- [x] T014 Export `CLAUDE_PROJECT_DIR` in the guard's fallback branch (`sync-hook-registrations.cjs`). Verify: the exported-variable Vitest case passes and the subfolder `dispatch-preflight-lint` probe returns deny.
- [x] T015 Start a relaunch from a nested checkout at the start checkout's top level (`.skilled/bin/skilled-loop`). Verify: the nested-checkout wrapper case passes.
- [x] T016 Keep a recorded cwd that holds its own tree (`.skilled/bin/skilled-loop`). Verify: the own-tree wrapper case passes.
- [x] T017 Amend D1 and D2 in `goal.md`. Verify: `check-goal.cjs` prints RESULT: PASSED.
- [x] T018 Skip the own-tree rule for a cwd strictly below a start folder that holds a tree (`.skilled/bin/skilled-loop`). Verify: the two start-folder wrapper cases pass and the wrapper file reports 10 of 10.
- [x] T019 Start a cwd strictly below the start tree at the start tree (`.skilled/bin/skilled-loop`). Verify: the start-tree subfolder wrapper case passes and the wrapper file reports 11 of 11.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification
<!-- FILL: Write one verification task per requirement. Each one runs a command. GOOD: T003 Run both invocations. Verify: `ls logs/archive | wc -l` prints 3 and 10. WEAK: T003 Test everything. -->

- [x] T009 Run the session-handover suite and the two sync tests. Verify: fail 0 in each.
- [x] T010 Resync the user-level hooks (`~/.claude/settings.json`). Verify: `node .skilled/bin/sync-claude-user-hooks.mjs --check` prints OK.
- [x] T011 Prove the guard in both settings files with jq. Verify: the count of owned commands without the new guard prints 0 for each file.
- [x] T012 Validate the packet. Verify: `validate.sh <packet> --strict` prints RESULT: PASSED.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria
<!-- FILL: Keep the three completion lines and add the one artifact that proves the phase is done. GOOD: `--keep 3` leaves 3 archives and the suite passes. WEAK: Work is complete. -->

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References
<!-- FILL: Name the spec and plan files. Add the decision record when the packet has one. GOOD: Specification: `spec.md`. Plan: `plan.md`. WEAK: See the other docs. -->

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---



