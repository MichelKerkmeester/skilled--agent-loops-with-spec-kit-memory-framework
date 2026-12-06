---
title: "Tasks: Phase 1: deferred-review-findings"
description: "Two setup tasks, nine implementation tasks and three verification tasks that close the four deferred review findings, from the OSC 8 link runs and the failed-line restore to the packager walk."
trigger_phrases:
  - "deferred review findings tasks"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 1: deferred-review-findings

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

Every command runs from the repository root. `CR` is `.skilled/skills/system-skilled-bots/runtime/bots-tui`. `L` is `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh`. `N` is `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Fast-forward the worktree and measure the baseline (`$CR`). Verify: `git merge --ff-only system-skilled-bots` exits 0 and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0. Done: 1090 passed, 0 failed, 1 ignored over 14 binaries.
- [x] T002 Confirm each finding in the code before fixing it. Verify: the red runs in `spec.md` Measured Behavior. Done: all four reproduced, the OSC 8 cost at 460296 bytes against 4296 plain.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 OSC 8 runs: add `LinkRuns` and `coalesce_links` and build the terminal on them (`$CR/src/components/pane_frame.rs`, `$CR/src/lib.rs`). Verify: `cargo test --locked --manifest-path $CR/Cargo.toml --lib dl_11` prints `2 passed`. Done: red `4000 opens for 40 linked rows`, green 2 passed, 8856 bytes against 4296 plain.
- [x] T004 Carry the conversation on `Msg::ChatSent` and restore a failed line only on its own bot and conversation (`$CR/src/state/messages.rs`, `$CR/src/data.rs`, `$CR/src/update/mod.rs`, `$CR/src/update/chat.rs`, tests). Verify: `cargo test --locked --manifest-path $CR/Cargo.toml --test chat` prints `162 passed`. Done: red `another conversation's draft took the failed line: "hi"`, then green.
- [x] T005 Walk into a crate in the packager and skip only cargo-owned names and `target/` (`.skilled/skills/sk-doc/sk-create-skill/scripts/package_skill.py`). Verify: `python3 -m pytest -q .skilled/skills/sk-doc/scripts/tests/test_package_skill_regressions.py` prints `49 passed`. Done: red 1 failed, green 49 passed, the bots skill check `Result: PASS`, kebab warnings 23 before and 23 after with none under the crate.
- [x] T006 Retarget the `crates/` redirect (`.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json`). Verify: the JSON parses, `node .skilled/skills/sk-doc/shared/scripts/cite-drift-gate.mjs --base HEAD` exits 0 and both drift test files pass. Done: 294 older citations before and after, gate tests 5 of 5, scan tests 67 of 67.
- [x] T007 Q143 narrowing on disjoint files by eight cli-pi workers, then the re-export lines and a compiler probe of the name-matched items (`$CR/src/{cli,layout,state,text,update}/`). Verify: the `git grep` count in spec.md Measured Behavior prints 18 folder items and 25 lines at the fix commit, and `cargo clippy --locked --all-targets -- -D warnings` exits 0. Done: 137 folder items at `pub(crate)` before, 18 after; 145 `pub(crate)` lines in Rust files before, 25 after.
- [x] T008 Update the docs that describe each change (`$CR/src/components/README.md`, `$CR/src/state/README.md`, `$CR/src/update/README.md`, `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `$N/010-ui-architecture/design/ui-architecture.md`). Verify: `rg -c 'LinkRuns' $CR/src/components/README.md` prints `2` and `rg -c 'Visibility, closed' $N/010-ui-architecture/design/ui-architecture.md` prints `1`.
- [x] T009 Tick the open rows of 020.006 (T000, CHK-001, CHK-005, CHK-010, CHK-019, CHK-030) and 020.007 (CHK-001, CHK-020) on honest checks. Verify: `rg -c '^- \[ \] CHK-[0-9]+ \[P0\]' $N/006-history-and-search/tasks.md $N/007-composer-extras/tasks.md` prints nothing, and both folders print `RESULT: PASSED` under `validate.sh --strict`.
- [x] T010 Record commit `9f18a27505c`'s misleading message (`implementation-summary.md`). Verify: `rg -c '9f18a27505c' implementation-summary.md` prints at least `1`.
- [x] T011 Add scenarios BOT-089 and BOT-090 and their index rows (`.skilled/skills/system-skilled-bots/manual-testing-playbook/`). Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `scenarios=90` and `violations=0`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T012 Run BOT-089 and BOT-090 each with the stub and with `VARIANT=external`, driven by cli-pi workers in clean tmux sessions (Q146). Verify: `evidence/scenario-runs.md` holds four rows, each PASS or a SKIP naming its blocker. Done: four PASS rows; the first BOT-089 external run failed against the first wording, the scenario was corrected and both BOT-089 variants were rerun.
- [x] T013 Run the whole gate. Verify: `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0, `cargo fmt --check` and clippy with `-D warnings` exit 0. Done: 1092 passed, 0 failed, 1 ignored over 14 binaries, exit 0 (baseline 1090); fmt 0, clippy 0. After review r1: 1093 passed, 0 failed, 1 ignored, exit 0, with the chat worker's conversation test.
- [x] T014 Validate this child. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <this folder> --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the four scenario runs in `evidence/scenario-runs.md`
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

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] Requirements documented in spec.md: `rg -c '^\| REQ-' spec.md` prints `9`.
- [x] CHK-002 [P0] Technical approach defined in plan.md: the architecture section names `LinkRuns` and `Msg::ChatSent.conversation`.
- [x] CHK-003 [P1] Dependencies identified and available: `command -v cargo tmux script` prints three paths.
<!-- /ANCHOR:pre-impl -->

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` exit 0 in `$CR`.
- [x] CHK-011 [P0] The full crate suite through `suite-lock.sh` exits 0.
- [x] CHK-012 [P1] A run of link cells never crosses a draw, a row or a gap: `coalesce_links` checks the row, the next column and the target.
- [x] CHK-013 [P1] No ephemeral labels in code comments: `git diff -U0 -- $CR/src | rg '^\+.*//.*(Q14[0-9]|REQ-|T0[0-9]{2}|specs/)'` prints nothing.
<!-- /ANCHOR:code-quality -->

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] All acceptance criteria met: `rg -c '\| Unmet \|' acceptance-criteria.md` prints nothing. AC-010 is Met on the coordinator's review r1 (opus, medium, pass).
- [x] CHK-021 [P0] Manual testing complete: four rows in `evidence/scenario-runs.md`.
- [x] CHK-022 [P1] Edge case: a partial redraw closes every open, `dl_11_a_redrawn_link_closes_every_open` passes through the wrapper.
- [x] CHK-023 [P1] Error scenario: a failed send on its own conversation still puts the line back, the second half of the `tx_06_` test.
<!-- /ANCHOR:testing -->

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Classes: OSC 8 cost `algorithmic`, failed line `cross-consumer`, packager `instance-only`, redirect `instance-only`, narrowing `class-of-bug`.
- [x] CHK-FIX-002 [P0] Same-class producers: `rg -n 'CrosstermBackend::new' $CR/src` names one production terminal, and `rg -n 'restore_failed_text\(' $CR/src` names its three callers, all passing the conversation.
- [x] CHK-FIX-003 [P0] Consumers: every `Msg::ChatSent` constructor carries `conversation`, and the README and user guide sentences that describe the restore name the conversation.
- [x] CHK-FIX-004 [P0] The link invariant: every open has its close in the same draw, held by both `dl_11_` tests counting opens against closes.
- [x] CHK-FIX-005 [P1] Matrix: the restore runs on the same bot and conversation, the same bot and another conversation, and another bot (`io_06_f106_`), three rows.
- [x] CHK-FIX-006 [P1] No test here reads process-wide state.
- [x] CHK-FIX-007 [P1] Evidence is pinned to the diff range `6405b358a11..HEAD` of this worktree, not a moving branch.
<!-- /ANCHOR:fix-completeness -->

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No hardcoded secrets: the scenarios read the llmgateway key from the environment the `pi` CLI already uses.
- [x] CHK-031 [P0] Input validation: `link_parts` accepts only a cell that opens with `ESC ] 8 ; ;`, names a non-empty target and ends with the close.
- [x] CHK-032 [P1] Auth: not applicable, no auth surface changed.
<!-- /ANCHOR:security -->

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] Spec, plan, tasks, acceptance criteria and summary agree on the counts and the commit.
- [x] CHK-041 [P1] Code comments: `LinkRuns`, `coalesce_links` and `restore_failed_text` each say why.
- [x] CHK-042 [P2] READMEs updated: components, state and update.
<!-- /ANCHOR:docs -->

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] Temp files live in the session scratchpad and the gitignored worker run folders only.
- [x] CHK-051 [P1] `git status --short` lists only the files this child names.
<!-- /ANCHOR:file-org -->

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 13 | 13/13 |
| P1 Items | 12 | 12/12 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-05
<!-- /ANCHOR:summary -->
