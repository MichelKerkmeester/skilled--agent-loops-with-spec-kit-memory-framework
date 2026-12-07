---
title: "Implementation Plan: Phase 2: coverage-gaps"
description: "Fill every coverage gap the OpenBot parity build left, from six missing component pictures and a cut 2 shot list written against the wrong text to two real-window playbook scenarios and the twice-run evidence behind them."
trigger_phrases:
  - "coverage gaps plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: coverage-gaps

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

This child closes the coverage gaps the OpenBot parity build left behind, so the phases after it inherit no untested surface. Six component pictures and their index rows land in the component set, the cut 2 shot list is rewritten so each wait and expect string sits on the redesigned screen text and both cut 2 binaries are retaken with it, two real-window scenarios join the playbook with a stub or pi executor switch, and the six fixture conversations become shots 105 to 111 and, once the crate lane merged, a crate test target. The review r1 fix round dropped the one cut 2 row the redesigned screen cannot reach, committed the equality script with its frames and renumbered the two scenarios to BOT-094 and BOT-095. Proof is the gallery test, the playbook validator printing `violations=0`, 35 component pictures, seven shot rows and a strict packet validation that prints `RESULT: PASSED`.

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown, TSV, Bash, Python and Node, plus one Rust test target (the crate's `src/` is read only) |
| **Framework** | system-skilled-bots rubric harness: the capture harness, the playbook validator and the spec-kit gates |
| **Storage** | In-tree files: the screenshots, the playbook package and `evidence/scenario-runs.md` |
| **Testing** | `cargo` gallery test, `validate-playbook-package.cjs`, `validate.sh --strict` and twice-run scenario evidence |

### Overview

Writes go to pi workers on llmgateway DeepSeek V4.1 Flash, and a full suite takes the suite lock so two runs never overlap. The capture harness runs from a copy in this child's `scratch/capture/`, where `BC_SHOTS`, `BC_OUT`, `BC_RENDER` and `BC_FIXTURES` choose the shot list, the output directory, the renderer and the fixtures, so base `2c389fca444` and end `eb97668426e` are retaken from one list without editing the shared harness. Each new scenario runs twice inside a detached tmux with a clean environment, once with the stub executor and once with the pi executor on llmgateway glm-5.3-flash, and each verdict lands as a row in `evidence/scenario-runs.md`.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready

- [ ] Problem and scope documented: the gap list names six components, 59 of 87 cut 2 shots, three operator check sets and six fixtures, and every one of them has a file path in `spec.md`
- [ ] Success criteria measurable: each gate command in `acceptance-criteria.md` prints a named value
- [ ] Dependencies identified: `python3 -c 'import PIL'`, `node --version`, `cargo --version` and `tmux -V` all exit 0

### Definition of Done

- [ ] All acceptance criteria met
- [ ] The gallery test passes, the validator prints `violations=0`, the component pictures number `35`, the shot rows number `7` and `validate.sh --strict` prints `RESULT: PASSED`
- [ ] Every new scenario carries an evidence row per executor, with a real-window turn recorded as SKIP and its blocker named
- [ ] Docs updated (spec/plan/tasks)
- [ ] The coordinator's final review row reads Met
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern

Index, capture, verify.

### Key Components

- **The capture harness copy in `scratch/capture/`**: chooses the shot list, the output directory, the renderer and the fixtures through `BC_SHOTS`, `BC_OUT`, `BC_RENDER` and `BC_FIXTURES`, so one rewritten `shots-cut2.tsv` retakes both cut 2 binaries and `render_wide.py` draws the frames from the payloads under `payloads/`. Without the copy the retake would edit the shared harness in place and could not run two binaries against one row set.
- **The two rubric indexes and the playbook package**: `components/index.md` and `terminal-screen/index.md` carry the picture rows, `manual-testing-playbook.md` carries the scenario rows and the validator holds the package at `violations=0`. Without them a picture or a scenario can sit on disk and stay unreachable from the index an operator reads.

### Data Flow

A shot list row names the shot, its size, its fixtures, the text to expect and the wait script that settles it. `capture.sh` runs each row in its own tmux session against the chosen binary, `render_wide.py` turns the captured frame into a PNG under `BC_OUT`, and the settled rows feed the index and the contact sheet. A scenario row runs from the playbook through the chosen executor, and its verdict lands as a row in `evidence/scenario-runs.md`.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

Setup stages the harness copy and the six fixture payloads. Implementation closes the picture rows, the rewritten cut 2 shot list and the two real-window scenarios. Verification runs the gate commands and records both executor runs per scenario.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

The gate is five commands, each read with its exit status:

- `cargo test -q --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery` passes its 5 tests over 35 components and 142 states
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0`
- `ls .skilled/skills/system-skilled-bots/assets/screenshots/components/desktop/*.png | wc -l` prints `35`
- `rg -c '^\| 1(0[5-9]|1[01]) \|' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` prints `7`
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh <child> --strict` prints `RESULT: PASSED`

Beyond those, the scenario evidence covers what no single command can: each new scenario runs once with the stub executor and once with the pi executor, and the verdict lands in `evidence/scenario-runs.md` as `| <scenario id> | <executor and model> | PASS/FAIL/SKIP | <evidence> |`. A real-window turn is operator only and records SKIP with its blocker.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

- `bash`, `git` and `tmux` for the harness, the retake and the detached scenario runs
- `python3` with Pillow, and the SF Mono, Menlo and Apple Symbols faces, for `render_wide.py`
- `node` for the playbook validator
- `cargo` and the Rust toolchain for the gallery test, read only
- llmgateway access for the pi workers on DeepSeek V4.1 Flash and for the pi executor on glm-5.3-flash
- the suite lock, taken before any full suite
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a retake proves no wait or expect string settles on either cut 2 binary, the package validator drops below `violations=0`, or a new scenario cannot carry two executor rows
- **Procedure**: stop and revert this child's commits newest first with `git revert --no-edit <sha>`, one commit at a time: `eaaa9b8c279` (the seven fixture shots), then `be8948ef239` (the six component pictures), then `8ee500f55ff` (the reference pack). Nothing outside this child's folder and the two screenshot sets moves, so there is no state to migrate.
- **After**: the tree returns to 29 component pictures and no shots 105 to 111, and the playbook back to its 88 scenarios with `violations=0`
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| The component picture set and its index | owns the picture and the index row the rubric names for a component | update: six pictures and rows 30 to 35 | 35 files in `components/desktop/` and 35 gallery components |
| The cut 2 shot list in this child's capture scratch | owns the wait and expect strings both cut 2 binaries are retaken with | update | both binaries retaken, the text equality rerun, counts recorded |
| The playbook package and its validator | owns the scenario contract an operator runs and the package gate | update: two new scenarios and their index rows | validator prints `violations=0` with the two new ids |
| The terminal-screen index and contact sheet | how a reader finds a shot | update: rows 105 to 111 | the index carries 7 rows numbered 105 to 111 |
| The crate gallery test and crate `src/` | how the crate registers a component picture | not a consumer: unchanged, out of scope | the gallery test still passes 5 tests over 35 components |
| The scenario run evidence | how a twice-run verdict is recorded | create: `evidence/scenario-runs.md` | one row per scenario and executor, PASS, FAIL or SKIP with its evidence |

Required inventories:
- Same-class producers: `rg -n 'highlight|markdown|selection_mark|sidebar|theme_list|welcome' .skilled/skills/system-skilled-bots/assets/screenshots/components/index.md` must return one row per component.
- Consumers of changed symbols: `rg -n 'BOT-094|BOT-095' .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` must return the two index rows, and `rg -n '10[5-9]|11[01]' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` the seven shot rows.
- Matrix axes: three independent axes, the executor (stub or pi), the window size (140x40, 46x36 or 92x12) and the cut 2 binary (base `2c389fca444` or end `eb97668426e`). Every cut 2 shot takes both binaries, and every sized real-window turn takes both executors where the screen is the subject and SKIP where the window makes it operator only.
- Algorithm invariant: a shot settles only when both its wait and its expect string appear in the screen text the chosen binary draws. The adversarial cases are the six fixture conversations, whose block quotes, tables, rules and links draw as raw markdown text, so a wait string written from what the design intends rather than from what the renderer prints would hang.
<!-- /ANCHOR:affected-surfaces -->


<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | the harness copy and the six fixture payloads | Implementation |
| Implementation | Setup, and the capture harness in `scratch/capture/` | Verification |
| Verification | Implementation, and the suite lock before a full suite | the docs refresh handoff, which needs every picture and scenario this child names to exist |
<!-- /ANCHOR:phase-deps -->

---
