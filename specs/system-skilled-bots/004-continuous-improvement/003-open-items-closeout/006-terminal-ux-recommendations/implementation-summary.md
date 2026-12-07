---
title: "Implementation Summary"
description: "The terminal screen now takes the operator to what needs them: Alt+N walks the waiting questions and moves on after each answer, the bots column sorts by attention, unseen runs are marked, notices name the bot and question, the footer leads with the row action and links read as text then target."
trigger_phrases:
  - "terminal ux recommendations implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/006-terminal-ux-recommendations"
    last_updated_at: "2026-12-05T14:20:22Z"
    last_updated_by: "closeout-006-crate"
    recent_action: "Fixed review r1 and r2 findings and closed the child"
    next_safe_action: "Coordinator merges the crate lane at the close commit"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-terminal-ux-recommendations"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 006-terminal-ux-recommendations |
| **Completed** | 2026-12-05 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

You can now answer everything that waits on you without hunting for it. `Alt+N` opens the oldest waiting question from any tab, and once your answer lands the next one opens by itself, so a run of questions is one key and one answer each.

### Phase 6: terminal-ux-recommendations

The bots column puts the bot that needs you at the top, then failed and unseen runs, then working bots, then the rest. A click on a bot line or `Alt+J` and `Alt+K` switch to that bot. A run that ends while you look at another bot marks its bot `new` and counts on the Activity tab until you look at it. Under `--bell` a notice names the bot and the question, `bots: pb-ask asks: Ship the release notes now?`, rings once per item rather than on a count rise, and a failed run rings as `bots: <bot> run failed`, once. Kitty gets its own notice sequence. Footer line 1 starts with what `Enter` does on the selected row, and line 2 names one exit key. A link in a reply reads `the handbook (https://example.com/docs)`. The `✓ <bot> done` finish line now draws on every tab, the Chat tab included, once per run.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `runtime/bots-tui/src/state/attention.rs` | Created | Waiting items oldest first, the next item, the attention order, seen and unseen runs |
| `runtime/bots-tui/src/update/attention_tests.rs` | Created | Reducer tests for every key, click and mark |
| `runtime/bots-tui/src/keys/{mod,shell,chat,overlay,lists,tests}.rs` | Modified | The three new actions, the needs-you `Enter` row and the footer lead rule |
| `runtime/bots-tui/src/update/{mod,lists,overlay}.rs` | Modified | The handlers, the column click and the move-on after an answer |
| `runtime/bots-tui/src/components/{sidebar,tab_bar,footer_keys}.rs` | Modified | Attention order, `new`, the Activity count, the footer lead |
| `runtime/bots-tui/src/{app,notify_osc,lib,model}.rs` | Modified | Notices by item and by failed run, `--bell-failed`, OSC 99, `runId` |
| `runtime/bots-tui/src/text/markdown.rs` | Modified | Links |
| `runtime/bots-tui/src/update/{reads,chat}.rs` | Modified | Activity read on every poll, the finish line from a chat send, one window per run |
| `runtime/bots-tui/tests/`, `design/`, `tests/golden/` | Modified | Pins, goldens, design frames and three new gallery states |
| `USER-GUIDE.md`, `ARCHITECTURE.md`, `skilled-bot-status/references/terminal-screen.md`, `feature-catalog/terminal-screen/terminal-screen.md`, crate READMEs | Modified | The changed behaviour |
| `manual-testing-playbook/` | Created and modified | BOT-100 to BOT-105, the index, and BOT-070 and BOT-075 reworked to run on both executors |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Each item was confirmed against the code and pinned by a failing test first (`evidence/red-runs.md`), then built. The goldens and design frames were rewritten with `BOTS_GOLDEN_WRITE=1 BOTS_FRAMES_WRITE=1` and read back. Each new scenario then ran on the release binary through an external DeepSeek worker, once on the stub and once on a cli-pi bot. The first stub runs found three defects the unit tests had missed, each fixed with a new test and rerun, and a world gap in BOT-101's block. The whole suite ran last through `suite-lock.sh`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Only a prompt `Alt+N` opened moves on after an answer | An `Enter` on one row should never chain into a prompt for another, where a second stray `y` would approve it |
| Waiting items walk oldest first by asked time | The inbox read lists the newest first, and the drill from Activity already opens a bot's oldest item, so the two agree |
| A failure notice rings as `run failed`, and run ids dedupe it | The runtime files a failure notice for a failed run, and the item and the status row arrive on two reads, so without the id check one failure rang twice |
| Only the first status read counts runs as seen | A bot that first appears after a run is exactly the news the mark is for |
| `Ctrl+C exit` stays bound but leaves the footer | Two exit labels cost the footer a slot, and `Ctrl+D` works everywhere |
| Every poll reads Activity, and a returned chat send names its run | The status row is shared by every tab, so its data cannot come from one tab's read; the read joins the inbox's call, so no extra process starts |
| A held finish line keeps its window | A cli-pi send is seen both when it returns and by the next read, which restarted the five seconds |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cargo test --locked` through `suite-lock.sh` | PASS, 1118 passed, 0 failed, 1 ignored over 15 targets, `EXIT 0`. Baseline at the merged head: 1101 passed |
| `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` | PASS, both exit 0 with no warning |
| `validate-playbook-package.cjs --package system-skilled-bots` | PASS, `scenarios=98`, `violations=0 warnings=0` |
| Scenario runs BOT-100 to BOT-105 | PASS, 12 of 12, `evidence/scenario-runs.md` |
| BOT-070 and BOT-075 on both executors | PASS, 4 of 4, `evidence/scenario-runs.md` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **`bots ui` does not pass `--bell-failed`.** Start the binary directly with the flag until the runtime verb learns it.
2. **A bot with no run and no install has no column line.** The column reads status rows only, so a defined bot that never ran is absent and `Alt+J` cannot reach it. Its chat still works through `b`.
3. **A pi settings warning shows as a failed send.** The BOT-075 cli-pi run drew `✗ Warning: No models match pattern ...` with `Enter send again` after a send that succeeded, because the runtime passes pi's stderr through as the send's warning. Handed on as a finding.

### Review r1 fixes

Review r1 returned REVISE with one P1 and four P2 findings, all fixed in commit `42a7fb3062c`, each behaviour red first (`evidence/r1/red-runs.md`). A chat send now records the run it named, so an Activity read that lands after the five-second window no longer names the same run again. A bot whose failed run stops being news because it was shown keeps its place in the column while the walk goes on, so `Alt+J` no longer skips bots. `Alt+N` keeps a half-typed answer by item and opens the prompt on it again. The guide and the crate key table carry the Option-as-Meta clause and the three Alt rows, and the walk is named oldest first. BOT-100, BOT-101 and BOT-070 reran PASS on both executors (`evidence/r1/scenario-runs.md`), and the suite printed 1121 passed, 0 failed, 1 ignored.

### Review r2 fixes

Review r2 returned REVISE with three P2 findings, fixed in commit `5ffd6c9cdcf`, N1 and N3 red first (`evidence/r2/red-runs.md`). A chat send records when it started and keeps its note by the first run of its bot that began no earlier, so a scheduled run of the same bot that was at work when the send returned still draws its own finish line. A failed bot shown during a walk keeps its place until any other key or click ends the walk; a status read between two presses no longer reorders the column. For N2, BOT-100, BOT-101 and BOT-070 ran again on both executors from a release binary built from the clean tree at `5ffd6c9cdcf` (`evidence/r2/scenario-runs.md`), and the suite printed 1123 passed, 0 failed, 1 ignored.

<!-- /ANCHOR:limitations -->

---
