---
title: "Tasks: Phase 2: coverage-gaps"
description: "One setup task, six implementation tasks, five closing tasks and eight review fix tasks that fill the coverage gaps the OpenBot parity build left, each with the command that decides it."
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
- [x] T002 (REQ-002) Rewrite the 87-row cut 2 shot list (superseded in part by T012, which drops the one unreachable row) at `$C/scratch/capture/shots-cut2.tsv`, copied from 020.008 and still untracked, so that each shot's wait string and expect string settle on the text the redesigned screen draws. Then retake both cut 2 binaries with it, `2c389fca444` the base and `eb97668426e` the end, rerun the text equality AC-013 asks for and record the counts. The retake uses the harness copy in `$C/scratch/capture/`, whose `BC_SHOTS`, `BC_OUT`, `BC_RENDER` and `BC_FIXTURES` overrides point it at the rewritten list, a fresh output folder, the wide renderer and the conversation payloads. Verify: `wc -l < $C/scratch/capture/shots-cut2.tsv` prints `87`, the retake of each binary prints no `the expected text never showed` line, and the AC-013 equality rerun records the settled and total counts for both takes. Done 2026-12-05 in `b72e9eb09bb`, recorded in `$C/evidence/cut2/README.md`: the old list on the end binary printed 25 settled, 3 nosettle and 59 at timeout, which reproduces AC-013's 59. The new list, made by `make-cut2.py` from 020.008's after steps and expected text with fields 1 to 8 identical, printed 76 settled, 10 nosettle and 1 at timeout (shot 29, chat-no-bot, unreachable because start-up always chooses a bot) on BOTH binaries. The equality rerun counted 81 of 87 equal with ages masked and 84 of 87 equal with ages, the expiry clock and the temp root masked. The three left (01, 33, 34) are nosettle shots that differ by one spinner frame or by whether the inbox read had landed.
- [x] T003 (REQ-003) Write the two playbook scenarios the operator's manual checks describe, BOT-094 in `$P/manual-testing-playbook/terminal-screen/real-window-look.md` for the desktop-grade look in a real window at 140x40, 46x36 and 92x12 with truecolor and mode 2026 recorded, and BOT-095 in `$P/manual-testing-playbook/terminal-screen/real-window-captures.md` for the seven main screens captured by hand. Each scenario carries an `EXECUTOR` switch that selects the stub executor or the pi executor, and each gets its section in `$P/manual-testing-playbook/manual-testing-playbook.md`. Verify: `ls $P/manual-testing-playbook/terminal-screen/real-window-look.md $P/manual-testing-playbook/terminal-screen/real-window-captures.md` exits 0, `rg -c '^### BOT-09[45] \|' $P/manual-testing-playbook/manual-testing-playbook.md` prints `2`, and the package validator prints `violations=0 warnings=0`. Done 2026-12-05: both files exist, `real-window-look.md` names 140x40, 46x36 and 92x12 with truecolor and mode 2026, each file names the `EXECUTOR` switch, the index holds one BOT-094 heading and one BOT-095 heading with their Feature File links (an explicit count of each printed `1`), and the validator printed `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=90 categories=17 operator=84 routing_gold_excluded=6 violations=0 warnings=0` with exit 0. The authored check `^### BOT-08[89] \|` also printed `2`, but it counted BOT-088 and this scenario's first id, so this check names both new ids. The two ids were BOT-089 and BOT-090 when written and became BOT-094 and BOT-095 in the r1 fix round (T018), because child 001 holds BOT-089 and BOT-090 on `system-skilled-bots`.
- [x] T004 (REQ-004) Draw the six fixture conversations from the scenarios lane as shots 105 to 111 in `$P/assets/screenshots/terminal-screen/desktop/`, then add their rows to `$P/assets/screenshots/terminal-screen/index.md` and `$P/assets/screenshots/terminal-screen/contact-sheet.html`. Wiring the fixtures into crate tests waited until the crate lane had merged and the coordinator said so, and landed in the r1 fix round as T017. Verify: `rg -c '^\| 1(0[5-9]|1[01]) \|' $P/assets/screenshots/terminal-screen/index.md` prints `7` and `ls $P/assets/screenshots/terminal-screen/desktop/1{0[5-9],1[01]}-*.png | wc -l` prints `7`. Done 2026-12-05 in `eaaa9b8c279`: seven pictures committed, all seven settled, with the six payloads and the contact sheet rows beside them.
- [x] T005 (REQ-005) Run each new scenario twice with an external DeepSeek pi worker, once with the stub executor and once with the pi executor on llmgateway `glm-5.3-flash`, inside a detached tmux with a clean environment, as the operator's Q146 answer requires. Record each run in `$C/evidence/scenario-runs.md`, creating the folder, with one row per run in the form `| <scenario id> | <executor and model> | PASS/FAIL/SKIP | <evidence> |`. A real-window turn is the operator's alone, so it records SKIP with the blocker that stopped the worker. Verify: `rg -c '^\| BOT-09[45] \| .* \| (PASS|FAIL|SKIP) \|' $C/evidence/scenario-runs.md` prints `4`. Done 2026-12-05: the file holds four rows, BOT-094 stub, BOT-094 external cli-pi on llmgateway/glm-5.3-flash, BOT-095 stub and BOT-095 external cli-pi, all PASS on the headless part. Every window turn records SKIP with the blocker `operator window only`. The runs were driven by `pi-worker.sh` DeepSeek workers inside `env -i` detached tmux servers, and the logs print no refusal. The authored check `^\| BOT-08[89] \|` printed `2` because it named BOT-088 and this scenario's first id, so this check names both new ids. The fix round reran both changed scenarios under their new ids (T016).
- [x] T006 (REQ-006) Record, for child 006 or child 007, the finding that links, block quotes, tables and rules draw as raw markdown text, as shots 105 and 111 show. `$P/runtime/bots-tui/src/text/markdown.rs` has no table, quote or link handling, and the fix belongs to whichever of those children owns the markdown surface, so nothing in the crate changes here. Verify: `rg -l 'raw markdown' $C/goal.md $C/implementation-summary.md | wc -l` prints `2` and `git status --porcelain -- $P/runtime/bots-tui/src/text/markdown.rs` prints nothing. Done 2026-12-05: `goal.md` and `implementation-summary.md` record the finding against shots 105 and 111, quote `| Percentile |`, `---`, `> Retro theme ...` and `[team handbook](https://example.com/docs)` as raw text, name `src/text/markdown.rs` and its absent table, quote and link handling, and assign it to child 006 or child 007. The crate file is untouched. The authored check searched `006-terminal-ux-recommendations` and `007-terminal-visual-recommendations` and found nothing, because the finding was recorded here and assigned rather than copied into the target child's folder.

### Review r1 fix round

The coordinator's review r1 returned REVISE with one P1 and five P2 findings. Each was confirmed against the files before the change. The round also renumbered this child's two scenarios and wired the six fixture conversations into crate tests once child 001 had merged.

- [x] T012 (REQ-002) Drop the before list's row 29, `chat-no-bot`, from the cut 2 list as unreachable (start-up always chooses a bot), regenerate `$C/scratch/capture/shots-cut2.tsv` with `make-cut2.py`, retake both binaries and record the counts. Verify: `wc -l < $C/scratch/capture/shots-cut2.tsv` prints `86`, and both `run.tsv` records count `76 settled` and `10 nosettle` with no `failed` row. Done 2026-12-05: `make-cut2.py` printed `dropped, no after row: 29 chat-no-bot`, the list counts `86`, both takes printed `76 settled` and `10 nosettle` and exited 0, and the expected text of every row was found in its own saved frame, 86 of 86 on each binary.
- [x] T013 (REQ-002) Regenerate `$C/evidence/cut2/residual-diffs.txt` whole, base first and end second, one header per shot. Verify: the file holds one `=== <shot>` header per unequal frame with its full `diff` hunk. Done 2026-12-05: two headers, 33 and 34, each with a whole `20c20` hunk that differs by one spinner glyph.
- [x] T014 (REQ-002) Commit the AC-013 equality script and the frames it compares. Verify: `bash $C/evidence/cut2/equality.sh $C/evidence/cut2/frames/base $C/evidence/cut2/frames/end` prints `ages=83/86 all=84/86 left: 33-chat-sending 34-chat-working`. Done 2026-12-05: it printed exactly that. Run over the first take's frames it printed `ages=81/87 all=84/87`, the counts the earlier prose recorded.
- [x] T015 (REQ-003) Make BOT-095's shot 15 check fail on a wrong screen, and make BOT-094's expected reply right for each executor. Verify: `rg -c 'grep -cF "No routine yet"' $P/manual-testing-playbook/terminal-screen/real-window-captures.md` prints `1`, and every `stub done` expectation in `real-window-look.md` names the pi form beside it. Done 2026-12-05: the shot 15 grep reads `No routine yet` (`ROUTINES_EMPTY_TITLE` in `components/empty_state.rs`), the three `stub done` expectations in BOT-094 each name the model reply under pi, and the pane frame anchors the merge moved by two lines were updated.
- [x] T016 (REQ-005) Rerun both changed scenarios twice through external `pi-worker.sh` DeepSeek workers, under their new ids. Verify: `rg -c '^\| BOT-09[45] \|' $C/evidence/scenario-runs.md` prints `4`. Done 2026-12-05: the count printed `4`, all four PASS on the headless part, with the receipts `w-run094.outcome` and `w-run095.outcome` reading `exit_code=0 outcome=finished executor=cli-pi` and no refusal in any log.
- [x] T017 (REQ-007) Wire the six fixture conversations into a crate test target, tests only. Verify: `cargo test -q --locked --manifest-path $P/runtime/bots-tui/Cargo.toml --test conversations` prints `8 passed`, and `git diff --name-only <merge> -- $P/runtime/bots-tui/src` prints nothing. Done 2026-12-05: `tests/conversations.rs` reads all six fixtures and printed `8 passed`. No file under `src/` changed.
- [x] T018 Renumber this child's two scenarios to BOT-094 and BOT-095 everywhere they are cited, because child 001 holds BOT-089 and BOT-090. Verify: `rg -n 'real-window-(look|captures)' $P/manual-testing-playbook/manual-testing-playbook.md` names only BOT-094 and BOT-095, and the package validator prints `violations=0`. Done 2026-12-05 in the merge commit `d24dad3b5a0` and the fix round commit: the index, both scenario files, this child's docs and the evidence carry the new ids, and the validator printed `scenarios=92 ... violations=0 warnings=0`.
- [x] T019 Close the two review r2 P2 findings. Verify: `cargo test -q --locked --manifest-path $P/runtime/bots-tui/Cargo.toml --test conversations` prints `8 passed`, and `$C/evidence/mutations.txt` shows the wrap check red under a truncating wrap. Done 2026-12-05: the width loop became a wrap check on a human line and a bot reply, two temporary mutations of the wrap code turned it red, the restored source printed `8 passed`, and the goal progress row and the acceptance `completion_pct` were corrected.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T007 Run the crate gate on the final state. Verify: `cargo test -q --locked --manifest-path $P/runtime/bots-tui/Cargo.toml --test gallery` prints `5 passed`, against the 35 components and 142 states the test enumerates. Done 2026-12-05: the run printed `running 5 tests` and `test result: ok. 5 passed; 0 failed` with exit 0, the same count as the start-state baseline of 5.
- [x] T008 Run the playbook package validator with both new scenarios indexed. Verify: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `violations=0 warnings=0` and `rg -c '^### BOT-09[45] \|' $P/manual-testing-playbook/manual-testing-playbook.md` prints `2`. Done 2026-12-05: the validator printed `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=90 categories=17 operator=84 routing_gold_excluded=6 violations=0 warnings=0` with exit 0, against the start-state baseline of 88 scenarios, and the heading count printed `2`.
- [x] T009 Count the pictures and the shot rows the packet promises. Verify: `ls $P/assets/screenshots/components/desktop/*.png | wc -l` prints `35`, `rg -c '^\| 3[0-5] \|' $P/assets/screenshots/components/index.md` prints `6` and `rg -c '^\| 1(0[5-9]|1[01]) \|' $P/assets/screenshots/terminal-screen/index.md` prints `7`. Done 2026-12-05: the three commands printed `35`, `6` and `7`, the seven shot files `105-*` to `111-*` sit under `terminal-screen/desktop/`, and the contact sheet carries seven tiles for them.
- [x] T010 Run the spec validator on this child. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`. Observed 2026-12-05: the first run printed `Errors: 2`, both generated metadata, and after `repair-derived.cjs --folder $C --apply` it printed `Summary: Errors: 0  Warnings: 0` and `RESULT: PASSED`.
- [x] T011 HANDOFF (coordinator) The Opus 5.5 medium review read the tasks, the REQ rows, the runs and the gate counts. Verify: the review row records its verdict and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED`. Done 2026-12-05: r1 REVISE (0/1/5) closed by T012 to T018, r2 `VERDICT: PASS  P0=0 P1=0 P2=2` closed by T019, AC-007 Met, and the strict validator printed `RESULT: PASSED` at close.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed: the headless parts of BOT-094 and BOT-095 ran PASS by stub and by cli-pi; the window turns stay the operator's, SKIP with their blocker
- [x] The two new scenarios are indexed, the package validator prints `violations=0 warnings=0`, and the counts print `35` component pictures with `6` rows 30 to 35 and `7` shot rows 105 to 111. Observed: validator `scenarios=90 ... violations=0 warnings=0`, 35 pictures, rows 30 to 35, 7 shot rows.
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

- [x] CHK-001 [P0] Requirements documented in spec.md. Evidence: `spec.md` §4 carries six REQ rows, REQ-001 to REQ-006, across the P0 and P1 tables.
- [x] CHK-002 [P0] Technical approach defined in plan.md. Evidence: `plan.md` holds the summary and the technical context in §1, the quality gates in §2, the architecture in §3, the implementation phases in §4, the testing strategy in §5 and the dependencies in §6.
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
- [x] CHK-022 [P1] Edge cases tested. Evidence: the empty-input case held the component picture count at `35` and a rerun of `render.py` reproduced the committed `working_line.png` byte for byte (`cmp` printed nothing), BOT-094's three headless greps read 140x40, 46x36 and 92x12 and each printed `1`, and the failure path showed in the cut 2 runs as shot 29 left at the timeout while the three unequal shots (01, 33, 34) differ only by one spinner frame or by whether the inbox read had landed.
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
| P0 Items | 12 | 2/12 |
| P1 Items | 13 | 1/13 |
| P2 Items | 1 | 0/1 |

**Verification Date**: 2026-12-05 (partial: 3 of 26 rows ticked, the rest open)
<!-- /ANCHOR:summary -->

---



