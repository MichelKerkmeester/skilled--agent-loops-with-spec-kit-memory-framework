---
title: "Implementation Summary"
description: "Planned state of phase 12: nothing is built yet."
trigger_phrases:
  - "channel messages implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages"
    last_updated_at: "2026-11-29T18:41:07Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-012-channel-messages"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 012-channel-messages |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 12: channel-messages

WhatsApp knows its window, an answered prompt says so in place, and one Slack thread holds a run. The phase follows a message's life in a chat: the WhatsApp window, a prompt that says it was answered and one Slack thread per run.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts`, `channel-whatsapp.ts`, `channel-slack.ts`, `channel-telegram.ts`, `channel-approval.ts`, `channel-queue.ts` | Planned | The window record, the edit flag and the thread `ts` |
| `.skilled/bin/bots.cjs` | Planned | `channel list` shows the closed window |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts`, `channel-conformance.vitest.ts`, `cli-channel.vitest.ts` | Planned | One named test per row, and the shared edit and thread shapes |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` section 14, `refusals.md` | Planned | The closed-window failure and the `whatsapp-window-closed` refusal |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The open tasks T000 to T004 are built, verified and committed. The unit waits at `HANDOFF SURFACE` for the surface set. Z4 completes this section after the review.

Base: 384f58ee72311c20d31817b734388c1efbc9a53f

At open on that base, 018.017, 018.007 and 018.008 had merged, and both Measured Behavior checks still showed the gap: `rg -c -e thread_ts -e "chat\.update" $RT/lib` found nothing with exit 1, and `rg -c 'edit: false' $RT/lib/channel.ts` printed `5`. T000 to T004 run at open. T005, T006, Z1 and Z5 are parked until the surface set reaches this unit, which takes the merges of 018.018, 018.009, 018.010 and 018.011 ahead of it in the surface order, or a pass the parallel rules allow.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 2 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 3 | Two test files outside Files to Change were edited: `tests/channel.vitest.ts` and `tests/channel-support.ts` | Both pin the `edit: false` rows D2 flips. The matrix check, the fake's override in `refuses an undeclared operation`, the conformance design table, the fake platform's edit routes and the edit target of a conformance intent follow D2. No other unit in flight names either file. `spec.md` Files to Change and CHK-023 now list them |
| 4 | D1 needed no change in `channel-queue.ts` | The WhatsApp send returns `whatsapp-window-closed` with retryable and sentBeforeError false before any secret read, and the drain's existing non-retryable branch ends the entry `failed`. `vt channel-transports.vitest.ts IO-28` proves the end state and zero fetch calls |
| 5 | A chat with no recorded inbound is sent as before | `whatsappWindow` reads such a chat as `unknown`, because a chat linked before this change has no record and the runtime cannot judge its window. The provider still decides |
| 6 | The WhatsApp wire-table test records a fresh inbound before its send | Its fixture messages carry a 2025 timestamp, so the window now reads closed for that chat. The window is read from the message's own timestamp, not the arrival time |
| 7 | T005 also wires the drain hook in `bots.cjs` | An answer given on the host leaves the prompt in the approval index, and only a drain pass that calls `queueAnsweredPromptEdits` rewrites it. `drainHooks` in `bots.cjs` is in the surface set, so the wiring waits with T005. Until then a host answer is rewritten only where a caller passes `beforePass`, as the IO-27 tests do |
| 8 | The beforePass hook receives the pass's own instant | A first build queued the rewrite with the wall clock after the drain fixed its instant, so the edit was sometimes not due. Seven runs of `IO-27 slack` failed once before the fix. Reverting the fix fails two IO-27 cases every time |

### Build record

| Task | Executor | Files | Verify, as the orchestrator ran it |
|------|----------|-------|------------------------------------|
| T000 | Orchestrator | `implementation-summary.md`, `tasks.md` | `sed -n 's/^Base: //p'` prints `384f58ee72311c20d31817b734388c1efbc9a53f`. Both gap checks still showed the gap |
| T001 | cli-pi, two briefs | `channel.ts`, `channel-queue.ts` | `npm run typecheck` exit 0. `channel`, `channel-queue`, `channel-approval` and `delivery` suites 58 of 58 |
| T002 | cli-pi, two briefs | `channel-whatsapp.ts`, `channel-transports.vitest.ts` | `vt channel-transports.vitest.ts IO-28` prints `1` (3 tests). Removing the window check fails one of them |
| T003 | cli-pi, five briefs | `channel-slack.ts`, `channel-transports.vitest.ts`, `channel-conformance.vitest.ts` | `vt ... IO-38` prints `1`. `vt ... IO-27` prints `1` (3 tests). Removing the `thread_ts` line fails IO-38, and removing the edit queued on a chat answer fails `IO-27 slack` |
| T004 | cli-pi, six briefs | `channel-telegram.ts`, `channel-approval.ts`, `channel.ts`, `channel-queue.ts`, `channel.vitest.ts`, `channel-support.ts`, `channel-conformance.vitest.ts`, `channel-transports.vitest.ts` | `vt ... "IO-27 telegram"` prints `1`. Conformance 50 of 50 with `telegram edit R3 R4 R5` and `slack edit R3 R4 R5` |

### Pre-review fixes

The Opus 5.5 high pre-review under Q049 returned VERDICT revise with 1 P1 and 4 P2. Each finding has its own commit, and `evidence/review.md` holds each one's revert proof. The answer line now travels apart from the prompt text as `editSuffix` on the queue entry and the send intent, so each transport rebuilds the prompt's last message before it adds the line (`59f3143bd30`). The line flattens and bounds the answer (`b43c4917736`). Two test commits pin the missing-target guard (`a198bd14353`) and the same-chat thread filter (`cae3e78acf6`), and the limitations were corrected (`7a090220d05`). Briefs ran on cli-pi until the operator brought Vibe back, then on Vibe `deepseek-flash`.

One brief stopped on a defect in the brief itself: flipping the Telegram row made the fake in `refuses an undeclared operation` declare edit. The worker reported it rather than guess, and a corrected brief added `edit: false` to that fake's overrides. The orchestrator changed one test comment by hand to drop a semicolon.

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The last inbound instant is recorded per WhatsApp chat | A send outside 24 hours ends `failed` with `whatsapp-window-closed` before any network call, and a template fallback is not built |
| Slack and Telegram declare `edit: true` | A prompt is rewritten on any answer, a terminal answer included |
| The first Slack message's `ts` is stored per run | Later messages of that run carry it as `thread_ts` |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cd .skilled/skills/system-skilled-bots/runtime && npm run typecheck` | Exit 0 |
| `bash .skilled/skills/.state/openbot-build/suite-lock.sh <runtime> npm test` | Exit 0. 61 files and 1099 tests passed, against the base's 61 files and 1080 tests. The 19 new tests are 3 IO-28, 2 IO-38, 10 IO-27 and 4 IO-38 conformance cases, 8 of them from the pre-review fixes |
| `rows_tested IO-28 IO-27 IO-38` and the filtered run of the three rows | Every row has a `describe('<row> ` test, and each filtered run passes |
| `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs` with `run x` and `drain` | 2 lines read `bots: child-write-refused` |
| `validate-playbook-package.cjs --package system-skilled-bots` | `PASS` with `scenarios=58` and `violations=0` |
| Crate | Not touched, so the cargo gates do not apply |
| REQ-002, the contracts, Z1, Z5 and the review | Not run. They wait for the surface set |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The receipt line that answers a chat message is not in the run's thread.** The receipt is queued when the message is turned into a request, before any run exists, so it carries no run id. The run's own messages thread under the run's first delivered message instead. Putting the run in the receipt's thread needs the request to carry the inbound Slack `ts`, because the request's `delivery` value `<channel>:<chatId>` carries no message id, and `request-record.ts` is not in this unit's Files to Change. The 007 pair review named the same gap. Z2 reads this pair.
3. **A rewrite changes only the prompt's last message.** The rewrite edits the message that carries the buttons. It rebuilds that message with the cuts its send used and adds the answer line whole. When the result is over one Slack section or one Telegram message, code points are dropped from the start of the message and never from the line, so the start of a near-cap last message is lost from the rewrite. A prompt sent as several messages keeps its earlier messages as they were.
4. **A resumed run's outcome does not join the parked run's thread.** A resumed run is a new run, so its outcome posts as a new top-level message rather than under the parked run's prompt. `noticeKey(runId, channel)` gives one run one notice per channel, and an answer resumes as a new run. REQ-004 holds for the answer receipt, the only later post one run makes in a chat. Z2 should rule on whether IO-38 needs a follow-up row.
5. **The W29 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---

