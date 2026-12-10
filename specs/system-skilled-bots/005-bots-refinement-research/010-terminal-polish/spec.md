---
title: "Feature Specification: Phase 10: terminal-polish"
description: "Re-checks each terminal app observation from the combined synthesis against the code, then builds the eight items that hold and leaves the rest as drops or open questions."
trigger_phrases:
  - "terminal polish"
  - "phase 10 terminal polish"
  - "bots tui observations"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 10: terminal-polish

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P2 |
| **Status** | Complete. Four Verify commands misfired on their own wording and were closed on caller review (see `tasks.md`) |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/671-bots-refinement-research` |
| **Parent Spec** | ../spec.md |
| **Phase** | 10 of 10 |
| **Predecessor** | 009-screen-cues |
| **Successor** | None |
| **Handoff Criteria** | 006-answer-send-safety and 009-screen-cues have landed, because this phase edits the same screen files. Each kept item re-checks its cited lines by symbol name before its build starts. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 10** of the Build phases that implement the 20 combined bots recommendations and the terminal app polish observations specification.

**Scope Boundary**: The Rust terminal app in `.skilled/skills/system-skilled-bots/runtime/bots-tui/`, its golden files, its design mockups and one sentence in `.skilled/skills/system-skilled-bots/USER-GUIDE.md`. The CLI at `.skilled/bin/bots.cjs`, the command files and the parent spec stay unchanged.

**Dependencies**:
- `006-answer-send-safety` and `009-screen-cues` land first, because both edit the screen files this phase touches (the chat notice row and the status row).
- Source of truth: `research/combined-synthesis.md` section 5 (Observations) and `002-tui-ux-followup/research/research.md` for the run 3 detail.

**Operator decisions (2026-12-10)**: O13, O17, R24 and the parked-run follow-up of O3 are in scope and are built in this phase. O18 stays open and out of scope.

**Deliverables**:
- Eight builds, each with its own test: O3, O11 (the pty seam), O13, O14, O15, O16, O17 and R24.
- A verdict with its evidence for each of the 14 observations, in section 3.
- Five open questions in section 7, with the operator decision recorded for each. Only O18 remains open.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The combined synthesis keeps 14 terminal app observations that each failed part of its evidence bar. Some are deliberate by design (O19), some rest on a question the code can settle and some rest on a question only the operator can answer. Building them without a check could contradict a recorded decision or change a file that phases 006 and 009 also edit.

### Purpose
Each observation ends in one verdict (build, drop or operator decision) with the file and line that decided it. Every build ships with one test that fails before its change.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
N/A: this planning phase changes no code and runs no build or test. Each current-behavior claim in this packet cites the file and line that was read on 2026-12-10.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope

Each item below is a verdict with its evidence. The verification tasks in `tasks.md` re-check these lines by symbol name before any edit, because phases 006 and 009 move them.

- **O3, build**: a parked run (exit 5) draws as a waiting notice, as exit 6 does, and the notice names Alt+N. The CLI writes `bots: answer it with: bots answer <id> <text>` at `.skilled/bin/bots.cjs:1584`, and `cli/write.rs:456` passes that CLI line on for exits 0, 5 and 6. The build makes exit 5 return the screen's own sentence, `This run waits on you: Alt+N opens the next waiting item.`, and `update/chat.rs:991` files exit 5 as `Source::ChatWaiting`. That source draws with no mark and no key (`layout/chat.rs:176`, `state/status.rs:125`), which is the rule exit 6 already follows. Alt+N is bound in the Chat context (`keys/chat.rs:527`) and in the Main context (`keys/shell.rs:535`), so the sentence names a key that works while the composer types. The CLI and its shell sentence stay as they are.
- **O11, build**: the pty shims read the fixture scenario from a file named `scenario` beside their log, and fall back to `ok` when that file is absent. One pty case uses it to pin a drawn chat refusal. Three shims hard-code `'--fixture-scenario', 'ok'`: `write_shim` (`tests/pty_smoke.rs:221`), `write_held_shim` (`:249`) and `write_holding_shim` (`:2898`). All three read the file through one helper, so no shim keeps the literal. This is the one test-infrastructure change the phase allows.
- **O9, drop as a separate item**: the synthesis says screen failure states are unpinned, and that is partly wrong. The failed read page is pinned in `tests/golden/lists.txt` (line 6057 and others) and in `tests/render_keys.rs`, and the reducer tests already drive exit codes 1 and 4 (`update/reads.rs:995`, `update/overlay.rs:1007`). The gap that remains is the drawn path through the real binary, which the O11 case closes. No separate reducer test is added.
- **O13, build**: when the narrow status row clips, the `bots-ui:` speaker is dropped so the cause stays visible. `components/footer_keys.rs:308` clips the status spans with `clip_spans` (`components/mod.rs:96`), which keeps the head and cuts the tail, so a line such as `bots-ui: answer timed out after 1s, it may have landed` loses its cause first. `cli/write.rs:86` composes the speaker. The build removes that leading `bots-ui: ` in the clip path only, and only when the whole line does not fit the row. A row that fits keeps its speaker.
- **O14, build**: on a short body the chat failure moves to the status row with no key. The status row gets the resend label the notice row would draw, and only when the whole line fits, the same rule `with_rerun` uses for the re-run command. `layout/chat.rs:168-190` returns no notice key on a short body, and `components/status_line.rs:145-162` draws the failure without one. This builds after 006, because 006 edits the same notice code.
- **O15, build (doc only)**: one sentence in `USER-GUIDE.md` says that `--ascii` also replaces the user's own non-ASCII text with `?`, and points such users at `--mono`. `style/ascii.rs:16-43` maps every symbol outside its table, and the guide at line 1479 states the rule without its reach. `--mono` keeps the glyphs (`USER-GUIDE.md:1481`), so it is the right alternative.
- **O16, build**: below the 24 by 8 floor the too-small line names the terminal size and the floor. `components/too_small.rs:23-28` draws the fixed `TOO_SMALL` text. `style/metrics.rs:12-15` holds `MIN_COLS` and `MIN_ROWS`. The draw call at `screens/mod.rs:81` already receives the frame area that carries the size.
- **O17, build**: Alt+T, Alt+S and Ctrl+P also act while the composer types. Today Alt+T is bound in the Main context only (`keys/shell.rs:139`), Alt+S in Main and Inbox (`:607` and `:616`), and Ctrl+P in Main and Inbox (`:94` and `:256`). The composer while it types resolves against the Chat context alone (`state/context.rs:105`), so none of the three works there. The build adds three Chat rows in `keys/chat.rs`, each a help row, so the one-line typing footer that 003 Q125 requires (`specs/system-skilled-bots/003-openbot-parity-build/decision-record.md:161`) keeps its one line. The keys appear in the help panel, not the footer.
- **R24, build**: the read label above the tabs shows the shown tab's own last good read, not the newest read of any surface. `components/header.rs:189-198` takes the newer of `state.activity.last_ok_at` and `state.status.last_ok_at` (line 190), and its doc comment at 186-188 says newest. The build reads the shown tab's own field instead: `activity`, `inbox`, `routines` or `chat`. A tab whose read has never succeeded shows no label, which `read_label` already does for a missing read. The change moves the code comment, the golden frames and the two failure mockups in `design/mockups.md` (lines 543-546 and 847-850).

### Out of Scope

- **O18, open question, out of scope**: the Ctrl+C scope. The theme list and the detail bind no Ctrl+C row, which fits 003 K2 (`decision-record.md:1953`). Help and Health bind one (`keys/shell.rs:489`, `keys/health.rs:75`), and the Chat context binds one at `keys/chat.rs:446`. Whether K2 meant Help and Health as new modes is UNKNOWN, and only the operator can answer it. The build leaves the Ctrl+C bindings as they are. Open Question 4.
- **O19, drop**: the next-waiting jump clears the Inbox filter and keeps no return tab, by design. `update/lists.rs:348` says the filter is cleared so the selection can find the item, and the research records "nothing is lost" (`002-tui-ux-followup/research/research.md`, O19).
- **O20, drop**: the error page keeps only the first stderr line. The one second line a read verb can write is the usage block from `usageExit` (`.skilled/bin/bots.cjs:349-352`), and it needs a malformed argv. The screen's read calls do not send malformed argv, and the one variable argument, the conversation name, comes from the CLI's own list. No fix reaches the screen on a second line. The Setup check lists 14 `usageExit(` lines in the CLI, so the verdict rests on the read verbs that reach the screen, not on the count.
- **O21, drop**: the no-rows page names no refresh key. The page re-reads on every tick. `event.rs:29` sets a one-second tick. `update/reads.rs:36` reissues every due surface. `issue_fetch` (`update/reads.rs:493`) has no backoff. `update/reads.rs:132` clears the in-flight flag when a read completes, so a failed read is retried within a second.
- **O22, drop**: a timeout says `bots-ui:` and an exit says `bots:`. The speaker follows the origin of the line. The screen speaks for lines it composes (`cli/write.rs:86`, `cli/read.rs:78`), and it relays the CLI's own line for an exit (`cli/parse.rs:149`). Tests pin both (`cli/mod.rs:273`, `tests/answer_flow.rs:150`).

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` | Modify | Exit 5 returns the screen's waiting sentence as its warning, and exits 0 and 6 keep the CLI line (O3) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs` | Modify | The test `chat_send_routes_each_code` expects the new exit 5 warning (O3) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | Modify | Exit 5 is filed as `Source::ChatWaiting`, the same as exit 6 (O3) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/README.md` | Modify | The `on_chat_sent` note names exits 5 and 6 as waiting (O3) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/flow.rs` | Modify | The test `exit_5_reads_the_parked_reply` expects the waiting notice in place of no line (O3) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | Modify | The resend key rule of `chat_notice` moves into a helper that the status row also calls (O14) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs` | Modify | A short-body chat failure gets the resend label when it fits, with two tests (O14), and a helper drops the speaker of a clipped line (O13) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs` | Modify | The status row calls the speaker helper before it measures and clips the line, with one test (O13) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/too_small.rs` | Modify | Draws the terminal size and the floor, with one test (O16) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/frame.rs` | Modify | Removes the fixed `TOO_SMALL` constant once nothing reads it (O16) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/README.md` | Modify | Drops `TOO_SMALL` from the `frame.rs` row of the module table (O16) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/mod.rs` | Modify | The test helper `too_small_row` reads the new line instead of `TOO_SMALL` (O16) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | Modify | Three Chat rows for Alt+T, Alt+S and Ctrl+P, each a help row (O17) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/tests.rs` | Modify | A test resolves the three keys in the Chat context while the composer types (O17) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs` | Modify | The read label takes the shown tab's own read, and its doc comment says so, with one test (R24) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs` | Modify | All three shims read a `scenario` file beside their log, and one case pins a drawn chat refusal (O11) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden/lists.txt` | Modify | Regenerated with `BOTS_GOLDEN_WRITE=1`: the too-small blocks (O16), the read labels R24 moves and the help rows that name the three new keys (O17) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden/` (other files) | Modify only if regenerated | Any of `chat.txt`, `keys.txt`, `panels.txt` or `tiers.txt` that the same regeneration changes, with the same line rule as `lists.txt` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md` | Modify | Regenerated with `BOTS_FRAMES_WRITE=1` on the four frame targets: the R24 failure mockups at lines 543-546 and 847-850 and any other label the rule moves (R24) |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/chat-mockups.md` | Modify only if regenerated | Changed only when the same frame regeneration moves a chat label (R24) |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | One sentence after the `--ascii` rule at line 1479 (O15) |

The change set is the 19 rows above, plus the two conditional rows when the regeneration changes them. The copy of `design/mockups.md` into the packet 003 design folders is not in this table. `design/write-frames.sh` makes that copy, so this phase does not run the script (see the risks table).
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files. Each acceptance check names its command in `tasks.md`, where the exact command and its expected output are written out.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | Every observation in the synthesis section 5 (O3, O9, O11, O13 to O22 and R24) has a verdict of build, drop or operator decision, with the file and line that decided it. Each verdict is re-checked by symbol name before its build starts. | Tasks T001 to T015 each print their expected output, and `implementation-summary.md` lists the verdicts under Key Decisions. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-002 | O3: a parked run (exit 5) carries the screen's waiting sentence and draws as a waiting notice, with no mark and no key, as exit 6 does. The CLI line at `.skilled/bin/bots.cjs:1584` stays. | The `chat_send_routes_each_code` unit test (T016 and T017) and the `exit_5_reads_the_parked_reply` flow test (T018 and T019) pass, and the CLI line is still present (T001). |
| REQ-003 | O11: all three pty shims pass the scenario read from a `scenario` file beside their log, and fall back to `ok` when that file is absent. | The `pty_smoke` target passes with every existing case unchanged (T021). |
| REQ-004 | O11: one pty case draws a chat refusal from the real binary, so the notice row carries the CLI line `bots: quota-spent`. | The new case fails before T021 and passes after it (T020 and T021). |
| REQ-005 | O14: on a short body a failed chat send names its resend label on the status row, and a framed body draws no status-row copy of it. | The two `status_line` unit cases pass (T023 and T024). |
| REQ-006 | O15: `USER-GUIDE.md` says that `--ascii` replaces the user's own non-ASCII text and points such users at `--mono`, in the `--ascii` paragraph. | The phrase `own non-ASCII text` appears once in the guide (T035). |
| REQ-007 | O16: the too-small line names the terminal size and the 24 by 8 floor. | The too-small unit case renders a 48 by 6 terminal and finds `48x6` and `24x8` (T025 and T026). |
| REQ-008 | The golden regeneration changes only three kinds of line: the too-small blocks (O16), the read labels that R24 moves and the help rows that name Alt+T, Alt+S or Ctrl+P (O17). | T033 counts the changed golden lines that match none of those three kinds, and the count is 0. |
| REQ-009 | O13: when the status row clips, the `bots-ui:` speaker is dropped, and a row that fits keeps it. | The footer clip test passes (T027 and T028). |
| REQ-010 | O17: Alt+T, Alt+S and Ctrl+P resolve to their current actions while the composer types, and the typing footer keeps one line. | The Chat-context key test passes (T029 and T030), and the footer rows in the golden files do not change (T033). |
| REQ-011 | R24: the read label above the tabs shows the shown tab's own last good read, and the code comment, the golden frames and the two failure mockups say so. | The header unit test passes (T031 and T032), and the design mockups hold the regenerated labels with no other line changed (T034). |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The full bots-tui test set passes, and its output has no `test result: FAILED` line (T036).
- **SC-002**: The change set is the Files to Change table, and no other file under `.skilled/skills/system-skilled-bots` changes (T037).
- **SC-003**: The packet validates with `validate.sh` in strict mode, which prints `RESULT: PASSED` (T038).
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 006-answer-send-safety and 009-screen-cues land first | High: O14, O3 and O13 edit the same chat notice and status code, so a parallel build conflicts | Hold this phase at Planned until both show Complete in their spec |
| Dependency | `cargo` and `node` on the PATH | Medium: the build needs the Rust toolchain, and the pty shim runs under node | Run `command -v cargo` and `command -v node` before the build starts |
| Risk | Line numbers in this packet predate 006 and 009 | Medium: a verdict can go stale once those phases land | Each verification task finds its symbol by name before any edit |
| Risk | A parked run (exit 5) moves from a failure mark to a waiting notice | Medium: a reader who relied on the failure mark sees a softer row | The notice has no mark and no key, as exit 6 has. T018 pins it, and the next clean send clears it (`update/chat.rs:1008`) |
| Risk | The golden regeneration changes lines beyond the three kinds in REQ-008 | Medium: a hidden visual change ships unreviewed | T033 counts the other changed lines and fails the phase on any count above 0 |
| Risk | `design/write-frames.sh` copies the design documents into the packet 003 design folders | Medium: this phase owns neither folder, and the copies would drift from the TUI documents | T034 runs the four frame targets with `BOTS_FRAMES_WRITE=1` directly, and never runs the script. The packet 003 copies stay as they are until the operator decides |
| Risk | The help panel gains three Chat rows | Low: help frames change beside the R24 labels | REQ-008 allows the three key labels only, and T033 checks them |
| Risk | The pty case is flaky on CI | Medium: a flaky case blocks the whole suite | Assert on drawn rows, reuse `start_screen_env` and wait on no timer |
| Risk | The O14 key repeats the `Enter send` hint of the typing footer | Low: two send hints on one screen | Add the label only where the notice row is absent |
| Risk | The worktree index already holds staged entries from another session | Medium: a commit could sweep them in | The build runs no `git add` or `git commit`, and the operator commits |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

1. **O13, which fragment survives on a narrow status row**: the `bots-ui:` speaker or the cause? Recommendation: drop the speaker when the row clips, because the cause is the part the reader acts on. **Decision: drop the speaker when the row clips, operator accepted the recommended default.** Built in T027 and T028.
2. **O17, Alt chords in the composer**: should Alt+T, Alt+S and Ctrl+P work while the composer types? **Decision: bind them in the Chat context, as help rows only, so the typing footer keeps its one line. The operator decided this in phase 010 planning, and no recommended default was labelled.** Built in T029 and T030.
3. **R24, intent of the read label**: is the label meant to show the newest read of any surface, or the shown tab's own read? **Decision: the shown tab's own last good read. The operator decided this in phase 010 planning, and no recommended default was labelled.** Built in T031 and T032, with the regeneration in T033 and T034.
4. **O18, scope of 003 K2**: did K2 mean Help and Health as new modes? **Open.** No recommended default is stated, and the code cannot answer it. The build leaves the Ctrl+C bindings as they are, and O18 stays out of scope.
5. **O3 follow-up, the mark of a parked run**: should exit 5 draw as a waiting notice, as exit 6 does? **Decision: exit 5 draws as a waiting notice, as exit 6 does. The operator decided this in phase 010 planning, and no recommended default was labelled.** Built in T016 to T019.
<!-- /ANCHOR:questions -->
