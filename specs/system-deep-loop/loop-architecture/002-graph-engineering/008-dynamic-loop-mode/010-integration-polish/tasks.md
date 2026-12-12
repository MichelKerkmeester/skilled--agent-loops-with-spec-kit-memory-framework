---
title: "Tasks: Phase 10: integration-polish"
description: "Ordered tasks for the /deep:loop integration polish: one task per literal brief, then the generator and verification steps the orchestrator runs."
trigger_phrases:
  - "integration polish tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 10: integration-polish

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

`B` is the brief folder in the session scratchpad. Task T001 to T019 each run brief `B/T0NN.md` unchanged, and `B/INDEX.md` lists them. `H` is `.skilled/skills/system-deep-loop/`. The loop-file probe lives in this packet's `checks/` folder, so it outlasts the scratch cleanup.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Capture the baselines (`.skilled/commands/deep/loop.md`). Verify: `generate-command-routers.cjs --check` prints `path-drift=1`, `bash checks/probe-loop-frontmatter.sh` exits 1 and the loop tests print `tests 78`, `fail 0`. [baseline: path-drift=1, probe exit 1, tests 78 fail 0]
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 Add the frontmatter rule and example to the loop contract (`H/deep-loop/references/loop-contract.md`). Verify: `bash checks/probe-loop-frontmatter.sh` prints `+ GREP_CONVENTION` and exits 0. [probe prints + GREP_CONVENTION, exit 0]
- [x] T002 Add the frontmatter `loop.md` test (`H/deep-loop/scripts/tests/loop.test.cjs`). Verify: `node --test` on the tests folder prints `tests 79`, `fail 0`. [tests 79, fail 0]
- [x] T003 Tell the draft step to write the block (`.skilled/commands/deep/assets/deep-loop.yaml`). Verify: the YAML loads, the new line greps once and the tests print `fail 0`. [deep-loop.yaml greps 1, tests fail 0]
- [x] T004 Create the presentation asset (`.skilled/commands/deep/assets/deep-loop-presentation.txt`). Verify: 5 numbered sections and 5 `STATUS=` lines. [5 numbered sections, 5 STATUS= lines]
- [x] T005 Add the mandatory input gate (`.skilled/commands/deep/loop.md`). Verify: `validate_document.py --type command` prints `Total issues: 0` and the gate heading greps once. [Total issues: 0, gate at line 11]
- [x] T006 Name the presentation asset in OWNED ASSETS (`.skilled/commands/deep/loop.md`). Verify: `generate-command-routers.cjs --check` prints `path-drift=0` and exits 0. [routers --check exit 0, path-drift=0]
- [x] T007 Take the no-suffix prompt from the asset (`.skilled/commands/deep/loop.md`). Verify: `Total issues: 0` and the new phrase greps once. [Total issues: 0, asset named]
- [x] T008 Point the presentation boundary at the asset (`.skilled/commands/deep/loop.md`). Verify: `Total issues: 0` and `lives only in` greps once. [Total issues: 0]
- [x] T009 Add the second identity phrase (`H/deep-loop/changelog/v1.0.0.0.md`). Verify: the shape check passes, `Total issues: 0`, and `"deep-loop 1.0.0.0"` greps once. [shape pass, identity phrase greps 1]
- [x] T010 Note the frontmatter block in the packet entry (`H/deep-loop/changelog/v1.0.0.0.md`). Verify: the shape check passes and `Total issues: 0`. [shape pass, Total issues: 0]
- [x] T011 Add the Upgrade section and spec folder line (`H/changelog/v2.3.0.0.md`). Verify: the shape check passes, `Total issues: 0`, and `## Upgrade` greps once. [shape pass, Total issues: 0]
- [x] T012 Drop the LM ids and add the Upgrade section (`H/changelog/v2.3.0.1.md`). Verify: the shape check passes and `Total issues: 0`. [shape pass, Total issues: 0]
- [x] T013 Drop the RB id and add the Upgrade section (`H/changelog/v2.3.0.2.md`). Verify: the shape check passes and `Total issues: 0`. [shape pass, Total issues: 0]
- [x] T014 Bump the hub to 2.3.0.3 (`H/SKILL.md`, `H/description.json`, `H/mode-registry.json`, `H/hub-router.json`). Verify: each file greps `2.3.0.3` once and `2.3.0.2` zero times, and the three JSON files parse. [2.3.0.3 greps 1, 2.3.0.2 zero]
- [x] T015 Create the hub entry (`H/changelog/v2.3.0.3.md`). Verify: the shape check passes, `Total issues: 0`, and `parent-skill-check.cjs .skilled/skills/system-deep-loop` prints OK with 13a and 13b on 2.3.0.3. [shape pass, parent-skill-check OK at 2.3.0.3]
- [x] T016 Add the loop files subsection (`.skilled/skills/system-spec-kit/references/structure/folder-structure.md`). Verify: `validate_document.py --type reference` prints `Total issues: 0` and the heading greps once. [loop-state.jsonl hit folder-structure.md:306-310, Total issues: 0]
- [x] T017 Name the loop files in the spec kit (`.skilled/skills/system-spec-kit/SKILL.md`). Verify: the new line greps once. [loop-state.jsonl hit SKILL.md:72]
- [x] T018 Bump the spec kit to 2.18.0.1 (`.skilled/skills/system-spec-kit/SKILL.md`). Verify: `^version: 2.18.0.1$` greps once. [^version: 2.18.0.1$ greps 1]
- [x] T019 Create the spec kit entry (`.skilled/skills/system-spec-kit/changelog/v2.18.0.1.md`). Verify: the shape check passes and `Total issues: 0`. [shape pass, Total issues: 0]
- [x] T020 Confirm the command mirrors, step G1 (`B/INDEX.md`). Verify: the four prompt sync `--check` runs, `validate-command-tree-parity.sh` and `generate-command-routers.cjs --check` each exit 0. [routers --check exit 0, sync and parity exit 0]
- [x] T021 Recompile the deep contracts, step G2.1 (`.skilled/commands/deep/assets/compiled/`). Verify: `check-contract-drift.cjs` exits 0. [check-contract-drift OK commands=2, exit 0]
- [x] T022 Refresh the routing manifest when stale, step G2.2 and G2.3 (`.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-deep-loop/manifest.json`). Verify: `compiled-route-manifest.cjs freshness` prints `"fresh":true`, and `generate-leaf-manifest.cjs --check` exits 0. [manifest freshness "fresh":true]
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T023 Replay routing and run the hub checks, step G3 (`H/hub-router.json`). Verify: `parent-skill-check.cjs` prints OK, the `/deep:loop` prompt routes to `deep-loop`, the hub-only prompt defers, and admission, bridges, catalog and skill and agent mirror checks exit 0. [parent-skill-check OK, replays route and defer, admission exit 0]
- [x] T024 Rerun the probe and the loop tests, step G4 (`H/deep-loop/scripts/tests/`). Verify: the probe exits 0 and the tests print `tests 79`, `fail 0`. [probe exit 0, tests 79 fail 0]
- [x] T025 Validate the packet tree (`specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode`). Verify: `validate.sh --strict --recursive` prints `RESULT: PASSED` for every folder. [010 validate.sh --strict RESULT: PASSED, Errors: 0]
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]` [T000 to T025 ticked]
- [x] No `[B]` blocked tasks remaining [no blocked task]
- [x] Manual verification passed: `probe-loop-frontmatter.sh` exits 0 [probe exit 0]
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
- **Briefs**: `B/INDEX.md`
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

A task that fails its check three times is marked `[B]` with the failing output, and the operator decides.
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-001 [P0] `spec.md` lists REQ-001 to REQ-007, and `rg -c '^\| REQ-' spec.md` prints 7 [7 REQ rows]
- [x] CHK-002 [P0] `plan.md` names the generator steps, and `rg -n 'compile-command-contracts' plan.md` prints a line [plan.md:105]
- [x] CHK-003 [P1] The operator approved extending parent criterion 6 before T016 [operator approved, goal D5]
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `node --test` on the deep-loop tests prints `fail 0` [tests 79, fail 0]
- [x] CHK-011 [P0] `validate_document.py` reports 0 issues on every changed markdown file [Total issues: 0]
- [x] CHK-012 [P1] `hvr_scan.py` reports 0 hard blockers on each new file [review round 3 APPROVED, 93/100]
- [x] CHK-013 [P1] No code comment names a task id or spec path: `rg -n 'T0[0-9][0-9]|010-integration' H/deep-loop/scripts/tests/loop.test.cjs` prints nothing [no task ids in test]
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Every row of `acceptance-criteria.md` is Met [AC-001 to AC-007 Met]
- [x] CHK-021 [P0] `probe-loop-frontmatter.sh` exits 0 [probe + GREP_CONVENTION, exit 0]
- [x] CHK-022 [P1] `/deep:loop` with only a suffix stops at the input gate (read `loop.md` against the gate text) [input gate at loop.md:11 before ROUTER CONTRACT at loop.md:18]
- [x] CHK-023 [P1] Both route replays return their expected action [route and defer replays]
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-FIX-001 [P0] Each gap has a class: router drift and loop-file validation are `class-of-bug` (any command in the family, any loop packet); the changelog gaps are `instance-only`. [router drift and loop-file validation class-of-bug, changelog gaps instance-only]
- [x] CHK-FIX-002 [P0] Same-class producers checked: `generate-command-routers.cjs --check` covers all 43 routers, and `find specs -name loop.md -not -path '*/scratch/*'` prints nothing. [routers --check covers 43, find prints nothing]
- [x] CHK-FIX-003 [P0] Consumers checked: `loop.cjs`, `validate.sh` and the runtime command mirrors, as the plan's affected surfaces table lists. [contract drift, admission and four prompt sync checks exit 0]
- [x] CHK-FIX-004 [P0] N/A: no security, path or redaction code changes. [N/A, no security code changes]
- [x] CHK-FIX-005 [P1] Matrix: two axes, loop.md with and without frontmatter, crossed with validate and `loop.cjs check`, four rows, all observed. [probe positive and negative runs cover both frontmatter states]
- [x] CHK-FIX-006 [P1] N/A: no code reads new process-wide state. [N/A, no new process-wide state]
- [x] CHK-FIX-007 [P1] Evidence is pinned to the uncommitted worktree diff of the files in `spec.md`. [uncommitted worktree, no commit made]
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-030 [P0] No secret in any new file: `rg -n -i 'token|secret|password' .skilled/commands/deep/assets/deep-loop-presentation.txt` prints nothing [no secret words]
- [x] CHK-031 [P0] The input gate refuses inferred input: `rg -n 'Never infer it' .skilled/commands/deep/loop.md` prints one line [one line]
- [x] CHK-032 [P1] `allowed-tools` in `loop.md` is unchanged [allowed-tools unchanged at line 4]
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-040 [P1] `spec.md`, `plan.md` and `tasks.md` name the same 19 briefs and four generator steps [19 briefs and four generator steps named]
- [x] CHK-041 [P1] The test carries its intent in its name, with no task id in a comment [no task ids in test]
- [x] CHK-042 [P2] Root README needs no change: `rg -n 'deep:loop' README.md` prints lines 260 and 614 [README.md:260, README.md:614]
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-050 [P1] The loop-file probe lives in `checks/`, and other probes and copies live in the session scratchpad [probe in checks/, scratch holds .gitkeep]
- [x] CHK-051 [P1] scratch/ cleaned before completion [scratch holds only .gitkeep]
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| P0 Items | 12 | 12/12 |
| P1 Items | 13 | 13/13 |
| P2 Items | 1 | 1/1 |

**Verification Date**: 2026-12-11
<!-- /ANCHOR:summary -->

---
