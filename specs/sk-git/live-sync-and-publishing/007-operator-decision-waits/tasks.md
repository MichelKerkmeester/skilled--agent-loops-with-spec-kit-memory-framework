---
title: "Tasks: Operator decision waits"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "operator decision waits tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Operator decision waits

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

`G` is `.skilled/skills/sk-git/scripts`. `H` is `.skilled/hooks/session-handover`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Capture the six suite counts and both `--check` results before any edit (`scratch/` of the session). Verify: the suites print 66, 7, 29, 87, 92 and 9 passing tests with 0 failures, and both checks print PASS.
- [x] T002 Record the measured advisory silence on `gh pr create` (`spec.md`). Verify: the command in `spec.md` section 2 prints only `exit=0`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Add declared skill and repo-rule waits to the mandatory-wait bullet (`AGENTS.md`). Verify: `rg -n 'a loaded skill or repo rule' AGENTS.md` prints one line.
- [x] T004 Regenerate the shipped manifest (`.skilled/commands/doctor/assets/agents-md-manifest.json`). Verify: `node .skilled/commands/doctor/scripts/agents-md-manifest.cjs --check` prints PASS.
- [x] T005 Add the writer and receiver rules for operator answers (`.skilled/commands/speckit/handoff.md`). Verify: `rg -n 'covers only the change' .skilled/commands/speckit/handoff.md` prints at least one line.
- [x] T006 Add the same two rules to the writer and claim text (`H/lib/nudge.cjs`). Verify: `node --test H/tests/nudge.test.cjs` passes.
- [x] T007 Assert both lines in the nudge tests (`H/tests/nudge.test.cjs`). Verify: removing either line from `nudge.cjs` fails a test.
- [x] T008 Pass the rule to each check as a third argument (`.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.mjs`). Verify: `node --test` on its test file passes 66 or more.
- [x] T009 Widen the shape to `gh`, add `command-pattern` and `readAdvisoryRules` (`G/lib/git-rule-checks.mjs`). Verify: `node --test G/lib/git-rule-checks.test.mjs` passes.
- [x] T010 Add unit tests for the shape, the check and the loader (`G/lib/git-rule-checks.test.mjs`). Verify: the new tests appear in the run and pass.
- [x] T011 Load rules through the loader and label `gh` commands (`G/hooks/git-preflight-advisory.mjs`). Verify: `node --test G/hooks/git-preflight-advisory.test.mjs` passes.
- [x] T012 Add hook tests for `gh pr create`, `gh pr view` and a rule from another skill (`G/hooks/git-preflight-advisory.test.mjs`). Verify: the new tests appear in the run and pass.
- [x] T013 [P] Switch the Pi, dsh and OpenCode adapters to the loader (`G/hooks/pi/git-preflight-advisory.ts`, `G/hooks/dsh/git-preflight-advisory.mjs`, `.opencode/plugins/sk-git-preflight-advisory.js`). Verify: `rg -n 'readAdvisoryRules' <the three files>` prints three or more lines and `source-root-consumers.test.cjs` passes.
- [x] T014 Add the `finish-needs-operator-choice` rule (`.skilled/skills/sk-git/hard-rules.json`). Verify: the measured command prints an advisory naming the rule.
- [x] T015 [P] Describe the pattern rule, the `gh` shape and the loader (`G/hooks/README.md`, `G/lib/README.md`). Verify: `rg -n 'command-pattern' G/hooks/README.md G/lib/README.md` prints a line in each.
- [x] T016 Add the optional `OPERATOR DECISIONS` subsection (`.skilled/skills/sk-doc/sk-create-skill/assets/skill/skill-md-template.md`). Verify: `rg -n 'OPERATOR DECISIONS' <template>` prints a line.
- [x] T017 Declare the finish choice and point NEVER #3 at it (`.skilled/skills/sk-git/SKILL.md`). Verify: `python3 .skilled/skills/sk-doc/sk-create-skill/scripts/package_skill.py .skilled/skills/sk-git --check` prints PASS.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T018 Rerun the six suites and both checks (`scratch/` of the session). Verify: every count is at or above its baseline with 0 failures, and both checks print PASS.
- [x] T019 Rerun the measured command (`spec.md`). Verify: the output names `finish-needs-operator-choice`.
- [x] T020 Validate the packet (`specs/sk-git/live-sync-and-publishing/007-operator-decision-waits`). Verify: `validate.sh --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the measured command names the new rule
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Acceptance**: See `acceptance-criteria.md`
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

- [x] CHK-001 [P0] Requirements documented in spec.md
- [x] CHK-002 [P0] Technical approach defined in plan.md
- [x] CHK-003 [P1] Baseline counts captured before the first edit
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `node --check` passes on every changed `.mjs`, `.cjs` and `.js` file
- [x] CHK-011 [P0] No code comment carries a spec path, packet number or task id
- [x] CHK-012 [P1] Every new path fails open: bad regex, missing `match`, unreadable file
- [x] CHK-013 [P1] The change follows the module's existing header and section pattern
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met
- [x] CHK-021 [P0] The measured command names the new rule
- [x] CHK-022 [P1] Edge cases tested: invalid regex, `gh pr view`, rule from another skill
- [x] CHK-023 [P1] The six baseline suites pass at or above their counts
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets
- [x] CHK-031 [P0] A rule's `match` is compiled inside a try block, so a hostile pattern cannot crash the hook
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan and tasks agree on the four fixes
- [x] CHK-041 [P1] The hooks and lib READMEs describe `command-pattern`
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files in the session scratchpad only
- [x] CHK-051 [P1] No unrelated file changed in the worktree
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 8 | 8/8 |
| P1 Items | 9 | 9/9 |
| P2 Items | 0 | 0/0 |

**Verification Date**: 2026-12-01
<!-- /ANCHOR:summary -->

---
