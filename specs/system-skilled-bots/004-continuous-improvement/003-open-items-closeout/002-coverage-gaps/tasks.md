---
title: "Tasks: Phase 2: coverage-gaps"
description: "One setup task, six implementation tasks and five closing tasks that fill the coverage gaps the OpenBot parity build left, each with the command that decides it."
trigger_phrases:
  - "coverage gaps tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 2: coverage-gaps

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

`P` is `.skilled/skills/system-skilled-bots`, the skill root that holds the component pictures, the terminal-screen shots and the playbook. `C` is `specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/002-coverage-gaps`, this child. Paste this block once and run every `Verify:` line from the repository root on branch `worktrees/657-openbot-closeout-coverage`, the lane worktree the operator's Q145 answer cut from `system-skilled-bots`:

```bash
P=.skilled/skills/system-skilled-bots
C=specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/002-coverage-gaps
```

A finished task is ticked by replacing the space inside its box with an `x`, and a ticked task quotes the output that ticked it after `Done <date>:`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm the start state and the gap before any task changes a file: the crate's gallery test, the component pictures against the component rows the gallery test defines, and the playbook package. Each check re-runs a Measured Behavior command of `spec.md`. If a number no longer shows the gap, stop and report instead of drawing anything. Verify: `cargo test -q --locked --manifest-path $P/runtime/bots-tui/Cargo.toml --test gallery` prints `5 passed`, `git ls-tree --name-only e84cfbc050c $P/assets/screenshots/components/desktop/ | wc -l` prints `      29` while `grep -c '^    ("' $P/runtime/bots-tui/tests/gallery.rs` prints `35`, and `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0 warnings=0` with `scenarios=88`. Done 2026-12-05: the gallery test printed `5 passed`, the two counts printed `      29` and `35`, and the validator printed `scenarios=88 categories=17 violations=0 warnings=0`. The Q144 reference pack the drawing tasks follow was committed in `8ee500f55ff` and is read from `../007-terminal-visual-recommendations/scratch/q144/`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 (REQ-001) Draw the six components the index missed, `highlight`, `markdown`, `selection_mark`, `sidebar`, `theme_list` and `welcome`, into `$P/assets/screenshots/components/desktop/<name>.png`, then add their rows 30 to 35 to `$P/assets/screenshots/components/index.md`, each row naming its source file, its state and the tokens it draws. Verify: `ls $P/assets/screenshots/components/desktop/*.png | wc -l` prints `35` and `rg -c '^\| 3[0-5] \|' $P/assets/screenshots/components/index.md` prints `6`. Done 2026-12-05 in `be8948ef239`: the six pictures and the six index rows are committed, and the capture renderer reproduced an existing picture byte for byte under the same settings.
- [ ] T002 (REQ-002) State: PENDING. Rewrite the 87-row cut 2 shot list at `$C/scratch/capture/shots-cut2.tsv`, copied from 020.008 and still untracked, so that each shot's wait string and expect string settle on the text the redesigned screen draws. Then retake both cut 2 binaries with it, `2c389fca444` the base and `eb97668426e` the end, rerun the text equality AC-013 asks for and record the counts. The retake uses the harness copy in `$C/scratch/capture/`, whose `BC_SHOTS`, `BC_OUT`, `BC_RENDER` and `BC_FIXTURES` overrides point it at the rewritten list, a fresh output folder, the wide renderer and the conversation payloads. Verify: `wc -l < $C/scratch/capture/shots-cut2.tsv` prints `87`, the retake of each binary prints no `the expected text never showed` line, and the AC-013 equality rerun records none of the 87 shots missing its text, against the 59 of 87 the criterion records today.
- [ ] T003 (REQ-003) State: PENDING. Write the two playbook scenarios the operator's manual checks describe, BOT-089 in `$P/manual-testing-playbook/terminal-screen/real-window-look.md` for the desktop-grade look in a real window at 140x40, 46x36 and 92x12 with truecolor and mode 2026 recorded, and BOT-090 in `$P/manual-testing-playbook/terminal-screen/real-window-captures.md` for the seven main screens captured by hand. Each scenario carries an `EXECUTOR` switch that selects the stub executor or the pi executor, and each gets its section in `$P/manual-testing-playbook/manual-testing-playbook.md`. Verify: `ls $P/manual-testing-playbook/terminal-screen/real-window-look.md $P/manual-testing-playbook/terminal-screen/real-window-captures.md` exits 0, `rg -c '^### BOT-08[89] \|' $P/manual-testing-playbook/manual-testing-playbook.md` prints `2`, and the package validator prints `violations=0 warnings=0`.
- [x] T004 (REQ-004) Draw the six fixture conversations from the scenarios lane as shots 105 to 111 in `$P/assets/screenshots/terminal-screen/desktop/`, then add their rows to `$P/assets/screenshots/terminal-screen/index.md` and `$P/assets/screenshots/terminal-screen/contact-sheet.html`. Wiring the fixtures into crate tests waits until the crate lane has merged and the coordinator says so, so it stays out of this child. Verify: `rg -c '^\| 1(0[5-9]|1[01]) \|' $P/assets/screenshots/terminal-screen/index.md` prints `7` and `ls $P/assets/screenshots/terminal-screen/desktop/1{0[5-9],1[01]}-*.png | wc -l` prints `7`. Done 2026-12-05 in `eaaa9b8c279`: seven pictures committed, all seven settled, with the six payloads and the contact sheet rows beside them.
- [ ] T005 (REQ-005) State: PENDING. Run each new scenario twice with an external DeepSeek pi worker, once with the stub executor and once with the pi executor on llmgateway `glm-5.3-flash`, inside a detached tmux with a clean environment, as the operator's Q146 answer requires. Record each run in `$C/evidence/scenario-runs.md`, creating the folder, with one row per run in the form `| <scenario id> | <executor and model> | PASS/FAIL/SKIP | <evidence> |`. A real-window turn is the operator's alone, so it records SKIP with the blocker that stopped the worker. Verify: `rg -c '^\| BOT-08[89] \| .* \| (PASS|FAIL|SKIP) \|' $C/evidence/scenario-runs.md` prints `4`.
- [ ] T006 (REQ-006) State: PENDING. Record, for child 006 or child 007, the finding that links, block quotes, tables and rules draw as raw markdown text, as shots 105 and 111 show. `$P/runtime/bots-tui/src/text/markdown.rs` has no table, quote or link handling, and the fix belongs to whichever of those children owns the markdown surface, so nothing in the crate changes here. Verify: `rg -c 'raw markdown' $(dirname $C)/00[67]-*` prints `1` and `git status --porcelain -- $P/runtime/bots-tui/src/text/markdown.rs` prints nothing.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [ ] T007 Run the crate gate on the final state. Verify: `cargo test -q --locked --manifest-path $P/runtime/bots-tui/Cargo.toml --test gallery` prints `5 passed`, against the 35 components and 142 states the test enumerates.
- [ ] T008 Run the playbook package validator with both new scenarios indexed. Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0 warnings=0` and `rg -c '^### BOT-08[89] \|' $P/manual-testing-playbook/manual-testing-playbook.md` prints `2`.
- [ ] T009 Count the pictures and the shot rows the packet promises. Verify: `ls $P/assets/screenshots/components/desktop/*.png | wc -l` prints `35`, `rg -c '^\| 3[0-5] \|' $P/assets/screenshots/components/index.md` prints `6` and `rg -c '^\| 1(0[5-9]|1[01]) \|' $P/assets/screenshots/terminal-screen/index.md` prints `7`.
- [ ] T010 Run the spec validator on this child. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`.
- [ ] T011 HANDOFF (coordinator) State: PENDING. The final Opus 5.5 medium review reads the six implementation tasks against the six REQ rows of `spec.md`, the runs in `$C/evidence/scenario-runs.md` and the counts T007 to T010 printed. Its row stays Pending until the review runs. Verify: the review row records its verdict and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [ ] All tasks marked `[x]`
- [ ] No `[B]` blocked tasks remaining
- [ ] Manual verification passed
- [ ] The two new scenarios are indexed, the package validator prints `violations=0 warnings=0`, and the counts print `35` component pictures with `6` rows 30 to 35 and `7` shot rows 105 to 111.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the problem, the measured behavior, the in-scope REQ rows and the four gaps.
- **Plan**: `plan.md` holds the technical approach, the affected surfaces and the testing strategy.
- **Acceptance**: `acceptance-criteria.md` holds the rows that decide closure, including the cut 2 text equality T002 reruns.
- **Goal**: `goal.md` holds the durable directive and the completion criteria that decide done.
- **Decision record**: `../decision-record.md` holds the operator answers this child runs against, including Q145 and the lane worktree.
- **Phase parent**: `../spec.md` holds the ten children of the close-out phase and the shared files table.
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

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [ ] CHK-001 [P0] Requirements documented in spec.md
- [ ] CHK-002 [P0] Technical approach defined in plan.md
- [ ] CHK-003 [P1] Dependencies identified and available
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality

- [ ] CHK-010 [P0] Code passes lint/format checks
- [ ] CHK-011 [P0] No console errors or warnings
- [ ] CHK-012 [P1] Error handling implemented
- [ ] CHK-013 [P1] Code follows project patterns
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist

- [ ] CHK-020 [P0] All acceptance criteria met
- [ ] CHK-021 [P0] Manual testing complete
- [ ] CHK-022 [P1] Edge cases tested
- [ ] CHK-023 [P1] Error scenarios validated
<!-- /ANCHOR:testing -->

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [ ] CHK-FIX-001 [P0] Each actionable finding has a finding class: `instance-only`, `class-of-bug`, `cross-consumer`, `algorithmic`, `matrix/evidence`, or `test-isolation`.
- [ ] CHK-FIX-002 [P0] Same-class producer inventory completed, or instance-only status proven by grep.
- [ ] CHK-FIX-003 [P0] Consumer inventory completed for changed helpers, policies, schema fields, response fields, docs, and tests.
- [ ] CHK-FIX-004 [P0] Security/path/parser/redaction fixes include adversarial table tests for delimiter, joined-input, outside-root, no-op, and fallback cases.
- [ ] CHK-FIX-005 [P1] Matrix axes and row count are listed before completion is claimed.
- [ ] CHK-FIX-006 [P1] Hostile env/global-state variant executed when tests or code read process-wide state.
- [ ] CHK-FIX-007 [P1] Evidence is pinned to a fix SHA or explicit diff range, not a moving branch-relative range.
<!-- /ANCHOR:fix-completeness -->

<!-- ANCHOR:security -->
## Security

- [ ] CHK-030 [P0] No hardcoded secrets
- [ ] CHK-031 [P0] Input validation implemented
- [ ] CHK-032 [P1] Auth/authz working correctly
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation

- [ ] CHK-040 [P1] Spec/plan/tasks synchronized
- [ ] CHK-041 [P1] Code comments adequate
- [ ] CHK-042 [P2] README updated (if applicable)
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization

- [ ] CHK-050 [P1] Temp files in scratch/ only
- [ ] CHK-051 [P1] scratch/ cleaned before completion
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | [ ]/12 |
| P1 Items | 13 | [ ]/13 |
| P2 Items | 1 | [ ]/1 |

**Verification Date**: PENDING
<!-- /ANCHOR:summary -->

---



