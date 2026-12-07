---
title: "Implementation Summary"
description: "Counts 160 scenarios on the stub and on a real external executor, the eight product faults the run and its reviews found and the gate each fix merged through."
trigger_phrases:
  - "final gate and merge implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/010-final-gate-and-merge"
    last_updated_at: "2026-12-06T23:45:00Z"
    last_updated_by: "coordinator"
    recent_action: "Wrote the run record: 160 rows, all PASS"
    next_safe_action: "None: merged into main and worktrees removed"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-010-final-gate-and-merge"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 010-final-gate-and-merge |
| **Completed** | 2026-12-07 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

The bots playbook now has a real run behind it, and the run and its reviews found eight product faults no earlier child had touched. All eight land in the `bots-tui` crate. The first also changes the runtime, which now exits 6 where it exited 4. The run record `evidence/scenario-runs.md` holds one PASS row for each of the 160 scenarios.

### Phase 10: final-gate-and-merge

Each earlier child ran only the scenarios it added or changed, so no single record proved that all 160 hold on the merged head. This child drives every scenario through an external agent on the stub executor and on a real one, judges each log against its Expected lines, and sends every product fault back to the lane that owns it. You gain a fault list the per-child runs could not show, and every fix carries a red log and a green log under `evidence/ci/`.

The faults, in the order the run and the reviews found them:

| Fault | What the reader saw | Fixed by | Evidence |
|-------|---------------------|----------|----------|
| 1 | A chat send to a busy bot exited 4 and the screen read it as a refusal. The runtime now exits 6 and the screen draws a plain waiting notice. | `bc34e480c37` (runtime), `ab121c87cf0` (crate) | `evidence/ci/chat-deferred-exit-{red,green}.txt`, `evidence/ci/chat-waiting-send-screen-{red,green}.txt` |
| 2 | Blank text rows stood under a long transcript on a desktop-size pane. | `a83b3f315b0` | `evidence/ci/chat-window-air-under-turns-{red,green}.txt` |
| 3 | One wheel notch on a long chat dropped a whole message from a scrolled window and brought it back on the next notch. | `4ff430b8f00` | `evidence/ci/chat-wheel-one-line-{red,green}.txt` |
| 4 | That fix made a scrolled window open on `↑ 0 earlier messages · PgUp` at the top of a conversation. A blank row now sits there, and `↑ Earlier lines · PgUp` sits inside the first message. | `a48461d4bee` | `evidence/ci/chat-earlier-zero-{red,green}.txt` |
| 5 | A row with a keycap emoji lost the character after it on an incremental write after a scroll. | `bedb631a441` | `evidence/ci/keycap-row-after-scroll-{red,green}.txt` |
| 6 | `PgUp` skipped lines between two pages, and the first `Up` on a reply taller than the window threw the reader forward onto the lines the window had named as hidden. | `d8fc6a33ff8` | `evidence/ci/chat-scroll-from-view-{red,green}.txt` |
| 7 | A send that went through drew the `pi` executor's own stderr line as a failed send, on the notice row and the status bar. | `dbac9c2be89` | `evidence/ci/clean-send-child-stderr-{red,green}.txt` |
| 8 | A transcript search hit that lay under a reply taller than the window was not drawn after the jump, and no key could bring it into view. | `7c91267fb78` | `evidence/ci/chat-search-hit-under-tall-reply-{red,green}.txt` |

Faults 4 and 6 came from the fourth Opus review and from scenario workers, not from a failing run. Faults 3, 5 and 7 came from a judge reading a failing run. Fault 8 came from the Opus review of the code this child changed: fault 6's fix had lifted the search jump off the lines it now keeps. No scenario drove the Chat tab search, so BOT-079 gained a turn that does.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/**` | Modified | The scenario files as a group, brought to the exit 6 notice, the line cut of a scrolled window, the first row of that window and the scroll steps |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | Modified | The playbook index, synced to the corrected scenarios and to each run batch |
| `evidence/runs/` | Create | Raw run logs, one per scenario, variant and rerun, 729 of them |
| `evidence/scenario-runs.md` | Create | The run record: 160 scenario rows, all PASS, and 441 superseded runs under them |
| `evidence/ci/` | Create | 48 red and green logs, one pair per product fix |
| `evidence/codeql/` | Create | The CodeQL cell escaper red and green plus the checker used to prove it |
| `bots-tui` crate source and test files | Modified | See the commits named above |
| Runtime exit code, run context and their docs | Modified | See the commits named above |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

The driver `S/driver.sh` takes a run list and a tag, writes one prompt per run and starts one DeepSeek worker per run on the Mistral Vibe CLI through `S/vibe-worker.sh`, at most five at once. Each worker starts its scenario's block in a detached tmux server under `env -i`, so no AI process sits in the run's ancestry, then judges the log against the Expected lines. The driver appends one row per run to `S/results.tsv`.

Every FAIL goes to a second DeepSeek worker that is told not to assume the scenario is the wrong side. A text defect is fixed in the scenario file and both variants rerun. A product defect goes to the owning lane, where it is fixed with a test that fails first.

Four Opus reviews read the scenario edits the judges made, as `review-closeout-010-scenarios-a.md` to `-d.md`, kept outside the repository in the build's state folder. Reviews a to c found faults 1 and 2. Review d returned FAIL with 0 P0, 4 P1 and 7 P2. Faults 4 and 6 came out of that round. A fifth Opus review read the code itself (`review-closeout-010-code-r1.md`) and returned FAIL with 0 P0, 1 P1 and 3 P2: the P1 is fault 8, two P2 were comments that misstated the code and one was BOT-140, which still expected exit 4 and had last passed before the exit 6 change.

Because BOT-140 showed that a pass can go stale, the last step reran all 59 screen scenarios on the stub against the final binary, with BOT-079 and its new turn: 58 passed and BOT-085 failed on a step that read two counts before the poll that raises them. Its text now waits for that poll and both its variants pass.

Every merge ran the whole gate first: `npm 1886/101`, `tc 0`, `cargo 16`, `playbook 160/0`, `closeout 12/12`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| Every FAIL is judged by a second worker told not to assume the scenario is the wrong side | A judge that trusts the scenario turns each product defect into a text fix, and the crate keeps the bug |
| A scenario with no external variant runs on an adapted copy of its block, `cli-pi` on `glm-5.3-flash` in read-only (goal.md D2) | Only 76 of the 297 runs have a real external variant, so 63 runs would never meet a live model without their adapted copy. Expected lines only the stub can produce are N/A there |
| Vibe workers replace the `pi` workers | The lane started on `pi-worker.sh` and moved to `S/vibe-worker.sh`, so one driver ran the same DeepSeek model at most five at a time |
| A scrolled chat window is cut by line, and a window at rest is still cut at the start of a turn (fault 3) | No operator ruling covers this. The line cut is what lets one wheel notch move one line |
| The first row of a chat window is a counted marker, `↑ Earlier lines · PgUp`, or blank (fault 4) | No operator ruling covers this either. A blank row is what a conversation with nothing above it should draw |
| A search jump may rest on the lines under a reply taller than the window (fault 8) | No operator ruling. The reader asked for that line by name, so it is drawn. Every other key still steps off those lines |
| A page is one window less one line, and scroll steps count from the line the window at rest ends on (fault 6) | No operator ruling. It keeps the scroll off the lines a tall reply hides |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` | `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=160 categories=19 operator=154 routing_gold_excluded=6 violations=0 warnings=0`, `exit=0` |
| `wc -l < S/plan.tsv` | 297 lines: 150 stub, 76 external, 63 adapted, 8 route, across 160 scenario ids |
| Stub runs | Every scenario's last stub run passes. The 59 screen scenarios last ran on the binary that holds all eight fixes |
| Live runs | Every planned external and adapted variant ends on PASS or on not applicable. Seven scenarios carry a not applicable variant, where a live model cannot produce a line only the stub prints. Scenario texts a live model exposed were corrected and rerun: BOT-084, 087, 088, 101, 128 and 164 |
| Whole gate before each merge | `npm 1886/101`, `tc 0`, `cargo 16`, `playbook 160/0`, `closeout 12/12`, as the build ledger records it. The last gate, on the merge `a2e0ce9a44e`, printed `Tests 1886 passed (1886)` in 101 files, `tc=0`, `cargo=0 ok=16`, `scenarios=160 ... violations=0`, and the parent with all eleven children `RESULT: PASSED` |
| Merge into `main` | Pull request 122 on head `a2e0ce9a44e`: 50 checks pass and 2 skip after one rerun of the advisor job, merged as `1fe2078f7e8`; `git merge-base --is-ancestor origin/system-skilled-bots origin/main` exits 0 |
| Worktree removal | Worktrees 638 to 657, each merged into `main` with no tracked change, removed with sk-git's cleanup block; 648 forced for its 7 untracked files, and 639 and 643 finished by hand after a read-only plugin cache folder refused the delete. `git worktree list` holds none of them |
| `node S/make-record.cjs` | `wrote 160 rows, 441 superseded, 0 open`. `rg -c '^\| BOT-[0-9]{3} \|' evidence/scenario-runs.md` prints 160, the same pattern with `\| PASS \|` prints 160, and `rg -c '\| FAIL \|'` prints nothing |
| `rg -c 'LLMGATEWAY_API_KEY=[^<]' evidence` | prints nothing, exit 1 |
| `validate.sh --strict` on this folder | `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **Unexplained CI reds.** Four sorts of red passed on a rerun with no change. The spec-kit test `tests/upgrade-legacy-core-a.vitest.ts` went red in `CLI vitest project (2)` twice and is also red on main. A doctor test went red. Four 30 second timeouts landed in the advisor suite on `4d24e07c7b3`, three in `advisor-validate` and one in `python-ts-parity`, and the same four again on `a2e0ce9a44e`, whose change touched no advisor file. `tests/upgrade-legacy-containment.vitest.ts` went red once on `78a8f29014f` and passes locally 18 of 18. Cause: UNKNOWN for each. What would settle it is the same jobs on a known-good main commit.
2. **A load-sensitive timing test.** `data::tests::child_past_timeout_is_killed` measured 2.019 s against a 1.9 s bound in a gate run while five live scenario runs loaded the machine. The rerun passed. Cause: load, inferred, not proven. Rerun the test on an idle machine to confirm.
3. **A search hit under a tall reply can be moved off by a read.** When a chat read lands while the search rests on a line under the window at rest, the read lifts the scroll to the window over those lines, and `n` steps back onto the hit. In a window of exactly four rows the jump cannot draw such a hit at all, because that window holds one line. Neither case has a test. Read the hit in the `Ctrl+O` viewer when it happens.
4. **The keycap fix is proven on one terminal family.** Fault 5's test replays the byte stream the crate writes. A terminal that draws a keycap one column wide was not checked.
<!-- /ANCHOR:limitations -->

---


