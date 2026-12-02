---
title: "Implementation Summary"
description: "Built state of phase 12: the WhatsApp window, prompts rewritten in place and one Slack thread per run."
trigger_phrases:
  - "channel messages implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages"
    last_updated_at: "2026-11-29T18:41:07Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Closed the unit at Z4"
    next_safe_action: "Merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-012-channel-messages"
      parent_session_id: null
    completion_pct: 100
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
| **Status** | Complete |
| **Completed** | 2026-12-01 |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The build is done and passed its review on 2026-12-01. A WhatsApp send outside the chat's 24-hour window ends `failed` with `whatsapp-window-closed` before any network call, and `channel list` shows each linked chat's window. Slack and Telegram rewrite an answered prompt in place, on every chat that holds it, so it ends with one line that says who answered and how. Later Slack messages of a run post in the thread of its first message.

### Phase 12: channel-messages

WhatsApp knows its window, an answered prompt says so in place, and one Slack thread holds a run. The phase follows a message's life in a chat: the WhatsApp window, a prompt that says it was answered and one Slack thread per run.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts`, `channel-whatsapp.ts`, `channel-slack.ts`, `channel-telegram.ts`, `channel-approval.ts`, `channel-queue.ts` | Modified | The window record, the edit flag, the edit entry with its answer line and form, the rewrite sweep and the thread `ts` |
| `.skilled/bin/bots.cjs` | Modified | `channel list` shows each chat's window, and every drain pass queues the rewrites of prompts answered on the host |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-transports.vitest.ts`, `channel-conformance.vitest.ts`, `cli-channel.vitest.ts`, `channel-approval.vitest.ts`, `channel-queue.vitest.ts`, `channel.vitest.ts`, `channel-support.ts` | Modified | One named test per row and the tests that pin each review fix |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` section 14, `refusals.md`, `cli-json.md` and its `channel-list.json` golden, `runtime-architecture.md`, `versioning.md` | Modified | The closed-window failure, the `whatsapp-window-closed` refusal, the new queue entry fields and the moved line citations |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `assets/architecture-map.html`, the lib and tests READMEs, the execution reference and two feature catalog pages | Modified | Z5 and Z1: the built connections and the moved citations |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

T000 to T006, Z1 to Z5 are built, verified and committed. The pre-review and three review rounds ran, and every finding is fixed in its own commit. The unit closes at `HANDOFF CLOSE`, and the coordinator merges it and sets its row in the 018 map.

Base: 384f58ee72311c20d31817b734388c1efbc9a53f

At open on that base, 018.017, 018.007 and 018.008 had merged, and both Measured Behavior checks still showed the gap: `rg -c -e thread_ts -e "chat\.update" $RT/lib` found nothing with exit 1, and `rg -c 'edit: false' $RT/lib/channel.ts` printed `5`. T000 to T004 ran at open. The surface set reached this unit once 018.011 merged as `6ea1189a742`, which the worktree took in as `b3213979fc4`, and T005, T006, Z1 and Z5 ran on that head.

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
| 7 | T005 also wires the drain hook in `bots.cjs` | An answer given on the host leaves the prompt in the approval index, and only a drain pass that calls `queueAnsweredPromptEdits` rewrites it. `drainHooks` in `bots.cjs` now passes `beforePass`, so every drain, send and listener pass queues the rewrite with the pass's own instant. `IO-27 the drain verb rewrites a prompt answered on the host` in `cli-channel.vitest.ts` fails when that line is removed |
| 8 | The beforePass hook receives the pass's own instant | A first build queued the rewrite with the wall clock after the drain fixed its instant, so the edit was sometimes not due. Seven runs of `IO-27 slack` failed once before the fix. Reverting the fix fails two IO-27 cases every time |
| 9 | `channel list` shows the window as one line per linked WhatsApp chat and a top-level `windows` key, not as a value on the channel row | The window belongs to a chat and the channel row counts a whole channel, so it follows the `held` line's per-chat form. No existing key changed and the payload contract stays `1`. CHK-030's wording names the row, so it stays open for Z2 |
| 10 | Z1 re-anchored citations in the living pages only | 128 citations in `ARCHITECTURE.md`, `cli-json.md`, `records.md`, `refusals.md` and `versioning.md` moved. Each one maps to the code line it cited at `6ea1189a742`, six by hand: five where the cited line itself changed and one range widened to take in the new window lines. Citations in other units' closed records, the research and review lineages and this folder's Measured Behavior capture are pinned to the commits they record, so they were left, as were the screen's `design/contracts.md` and `design/architecture.md` |
| 11 | Z5 corrected the map as well as moving its tags | The guide named `channel-queue.ts` as the module that ends a closed-window send. The WhatsApp transport does it. Z5 also added the new import edge from `channel-approval.ts` to `channel-queue.ts` and the `channels/inbound/whatsapp/` folder |
| 12 | One T005 brief carried a defect | The first `cli-channel` brief updated the one whole-document `toEqual` it named and missed the second, in `IO-09`. The next brief on the same file fixed it, so the worker's retry was not spent |
| 13 | CHK-023 reads this unit's own commits | `Base..HEAD` also lists the files of the five units merged into this worktree. `git log --first-parent --no-merges` over the same range lists the named files plus the Z1 surface pages and the Z3 test `tests/channel-queue.vitest.ts`, which the Z1 and Z3 tasks allow |
| 14 | Z4 leaves the 018 map status to the merge | The coordinator sets each unit's row in `018-improvements-build/spec.md` when it merges the unit, as it did for 007 to 011, and this unit commits no parent file |
| 15 | The review pass is an Opus high row under Q049 | The pre-review ran on Opus 5.5 high because Fable was out, and the round two and three re-reviews ran on Opus 5.5 high under the operator's review split, which keeps Fable for the full Z2. AC-009 and S6 in tasks.md now accept a Fable medium or an Opus high pass row, as the goal's criterion 5 already did |

### Build record

| Task | Executor | Files | Verify, as the orchestrator ran it |
|------|----------|-------|------------------------------------|
| T000 | Orchestrator | `implementation-summary.md`, `tasks.md` | `sed -n 's/^Base: //p'` prints `384f58ee72311c20d31817b734388c1efbc9a53f`. Both gap checks still showed the gap |
| T001 | cli-pi, two briefs | `channel.ts`, `channel-queue.ts` | `npm run typecheck` exit 0. `channel`, `channel-queue`, `channel-approval` and `delivery` suites 58 of 58 |
| T002 | cli-pi, two briefs | `channel-whatsapp.ts`, `channel-transports.vitest.ts` | `vt channel-transports.vitest.ts IO-28` prints `1` (3 tests). Removing the window check fails one of them |
| T003 | cli-pi, five briefs | `channel-slack.ts`, `channel-transports.vitest.ts`, `channel-conformance.vitest.ts` | `vt ... IO-38` prints `1`. `vt ... IO-27` prints `1` (3 tests). Removing the `thread_ts` line fails IO-38, and removing the edit queued on a chat answer fails `IO-27 slack` |
| T004 | cli-pi, six briefs | `channel-telegram.ts`, `channel-approval.ts`, `channel.ts`, `channel-queue.ts`, `channel.vitest.ts`, `channel-support.ts`, `channel-conformance.vitest.ts`, `channel-transports.vitest.ts` | `vt ... "IO-27 telegram"` prints `1`. Conformance 50 of 50 with `telegram edit R3 R4 R5` and `slack edit R3 R4 R5` |
| T005 | Vibe `deepseek-flash`, four briefs | `bots.cjs`, `cli-channel.vitest.ts` | `vt cli-channel.vitest.ts IO-28` prints `1`. `cli-channel.vitest.ts` 23 of 23. Emptying the window list fails IO-28, and removing the `beforePass` line fails the IO-27 drain case. The child-write bar prints `2` |
| T006 | Vibe `deepseek-flash`, two briefs | `contracts/records.md`, `contracts/refusals.md` | `rg -c 'whatsapp-window-closed'` prints `1` for each page |
| Z1 | Vibe `deepseek-flash`, eleven briefs | The citations of `ARCHITECTURE.md`, `cli-json.md` and its `channel-list.json` golden, `runtime-architecture.md`, `versioning.md`, `records.md`, `refusals.md`, the lib and tests READMEs, the execution reference and two feature catalog pages | Each re-anchored page equals the checker's expected file byte for byte. The playbook validator prints `PASS` with `scenarios=58` and `violations=0` |
| Z5 | Vibe `deepseek-flash`, three briefs | `ARCHITECTURE.md`, `assets/architecture-map.html` | `rg -c -F '[planned: channel-messages]'` finds nothing in either file |

### Pre-review fixes

The Opus 5.5 high pre-review under Q049 returned VERDICT revise with 1 P1 and 4 P2. Each finding has its own commit, and `evidence/review.md` holds each one's revert proof. The answer line now travels apart from the prompt text as `editSuffix` on the queue entry and the send intent, so each transport rebuilds the prompt's last message before it adds the line (`59f3143bd30`). The line flattens and bounds the answer (`b43c4917736`). Two test commits pin the missing-target guard (`a198bd14353`) and the same-chat thread filter (`cae3e78acf6`), and the limitations were corrected (`7a090220d05`). Briefs ran on cli-pi until the operator brought Vibe back, then on Vibe `deepseek-flash`.

One brief stopped on a defect in the brief itself: flipping the Telegram row made the fake in `refuses an undeclared operation` declare edit. The worker reported it rather than guess, and a corrected brief added `edit: false` to that fake's overrides. The orchestrator changed one test comment by hand to drop a semicolon.

### Review rounds

Z2 round one ran on Fable 5.2 medium over `6ea1189a742..ddb9b56b868` and returned revise with 1 P1 and 6 P2. A Slack text-form prompt over 3,000 characters was rewritten to its last section piece, so the edit entry and the intent now carry `editForm` and a text-form rewrite is rebuilt to the message cap (`455fa489073`). `platformMessageIds` joined the queue entry table in `records.md` (`882afe9535b`). Three test commits pinned the WhatsApp window edges, a prompt sent as several messages and the rule that a thread belongs to one run (`86bfe7b3941`, `aeaecc016e5`, `bca39cc29c8`), and one pinned three guards on the rewrite path (`00ed1bdbd30`). The sweep now lists the queue at most once a pass (`7afc5865e0d`).

Round two, a narrow Opus 5.5 high re-review of `4f96f141424`, returned revise with 1 P1 and 1 P2. The skip that `7afc5865e0d` added checked only the first chat the approval index names, so a second chat delivered a pass later never got its rewrite. The skip is gone and the shared listing stays (`423a032e922`). Two end-to-end cases now drain an edit entry's form to the Slack wire, and the form tests check the send kind (`654a9f785f4`). `6157db8d3cb` recorded both fixes and followed two moved citations.

Round three, a narrow Opus 5.5 high re-review of `6157db8d3cb`, passed with 0 findings. All four mutants it ran were killed. Every review row is in `evidence/review.md`.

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
| `bash .skilled/skills/.state/openbot-build/suite-lock.sh <runtime> npm test` | Exit 0 at `654a9f785f4`, the last commit that changed runtime code: 67 files and 1291 tests passed, against 1269 at `2e1b71e7196` before the review fixes and 1080 on the base. No timeout |
| `rows_tested IO-28 IO-27 IO-38` and the filtered run of the three rows | Every row has a `describe('<row> ` test, and each filtered run passes |
| `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs` with `run x` and `drain` | 2 lines read `bots: child-write-refused` |
| `validate-playbook-package.cjs --package system-skilled-bots` | `PASS` with `scenarios=58` and `violations=0` |
| Crate | Not touched, so the cargo gates do not apply |
| `vt cli-channel.vitest.ts IO-28` and the contract checks | `1`, and `whatsapp-window-closed` is named in `records.md` and `refusals.md` |
| The review | Round three, the Opus 5.5 high re-review of `6157db8d3cb` under Q049, returned pass with 0 findings. `rg -c '\| fail \|$' evidence/review.md` prints nothing |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. At Z4 this unit's own commits outside the spec folders add 1,996 lines and remove 190: 516 added in the runtime modules and `bots.cjs` and 1,384 in tests, which fits Level 3.
2. **The receipt line that answers a chat message is not in the run's thread.** The receipt is queued when the message is turned into a request, before any run exists, so it carries no run id. The run's own messages thread under the run's first delivered message instead. Putting the run in the receipt's thread needs the request to carry the inbound Slack `ts`. 018.010 has merged and changed `request-record.ts` only for the seen marker, so the request's `delivery` value is still `<channel>:<chatId>` with no message id, and that file is still outside this unit's Files to Change. The 007 pair review named the same gap. Z2 reads this pair.
3. **A rewrite changes only the prompt's last message.** The rewrite edits the message that ends the prompt. It rebuilds that message with the cuts its send used, which the edit entry names as `editForm`: a Slack buttons prompt is cut to the 3,900-character message cap and then to the 3,000-character section cap its block allows, and a Slack text-form prompt only to the message cap. Telegram cuts at 4,096 bytes. The answer line is added whole. When the result is over the cap, code points are dropped from the start of the message and never from the line, so the start of a near-cap last message is lost from the rewrite. A Slack text-form rewrite over 3,000 characters goes as plain text with no section block. A prompt sent as several messages keeps its earlier messages as they were.
4. **A resumed run's outcome does not join the parked run's thread.** A resumed run is a new run, so its outcome posts as a new top-level message rather than under the parked run's prompt. `noticeKey(runId, channel)` gives one run one notice per channel, and an answer resumes as a new run. REQ-004 holds for the answer receipt, the only later post one run makes in a chat. The Z2 review accepted this for this unit. A follow-up row that threads the outcome and the receipt line together is an operator decision, and it carries to 018.016 as an operator follow-up candidate.
5. **The W29 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The unit's task file capped it at 2 live workers, so the bound of 3 was never reached and the wave's elapsed time was not measured.
6. **The user guide still says no transport edits a prompt.** `USER-GUIDE.md` says a prompt already sent is never rewritten. Z1's page list does not name the guides, and the planned guide refresh takes up every change of this build, so the line is left for it. The sentence at `USER-GUIDE.md:1100` carries to 018.016 as an operator follow-up candidate.
<!-- /ANCHOR:limitations -->

---

