---
title: "Implementation Summary"
description: "The deep review of the OpenBot parity build: five lineages, 152 findings, 28 fixes with revert proofs and a CONDITIONAL verdict capped by the codex blocked stop."
trigger_phrases:
  - "deep review implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/015-deep-review"
    last_updated_at: "2026-11-29T15:00:00Z"
    last_updated_by: "unit-015-orchestrator"
    recent_action: "Closed the deep review with verdict CONDITIONAL"
    next_safe_action: "Coordinator records Q036 at the parent"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-014-deep-review"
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
| **Spec Folder** | 015-deep-review |
| **Status** | Complete |
| **Completed** | 2026-11-29 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The review read the code and docs phases 001 to 014 built as one artifact. Five lineages returned 72 findings, the seeded intake and the Q027 bridge took the registry to 152, and the fix pass closed every P0 and P1. Twenty-eight ledger rows read `pass`, each with a revert proof and a Fable review, and 123 P2 advisories stay open under goal D6. The verdict is CONDITIONAL, capped by the codex lineage's blocked stop rather than by an open defect.

### The review outcome

| Row | Holds |
|-----|-------|
| Verdict | Review verdict: CONDITIONAL |
| Found | P0 0, P1 26, P2 23 at synthesis. P0 0, P1 24, P2 127 after the Fable verify with F152. |
| Fixed | F001, F002, F005, F010, F013, F015, F016, F017, F018, F019, F025, F058, F059, F060, F064, F065, F079, F085, F086, F092, F093, F099, F104, F115, F119, F120, F130, F152 |
| Deferred | 123 F ids, listed in `review/fix-ledger.md`. 122 are P2 advisories under goal D6. F023 is a P2 test gap, deferred because no P1 fix touched `tests/cli-chat.vitest.ts` and the F120 follow-up `1c8304a2133` touched `lib/conversation.ts` after triage without reopening the gap. |

### Fixes

| Findings | Severity | Commits | Revert proof | Fable review |
|----------|----------|---------|--------------|--------------|
| F001, F002 | P1 | affad5e0ee7, cfad8e5081d, c0f64590e7d and 9a42ae18d3e | installer.ts reverted, FAIL refuses a cron start under the floor when another bot in the checkout is under it too | raised P1: round 1 found the mapping needed every FAIL line to be this bot floor line and round 2 found the BOT-038 lines still expected checker-failed, settled by cfad8e5081d, c0f64590e7d and 9a42ae18d3e, which round 3 read clean |
| F059 | P1 | b313b7a564c | answer.ts reverted, FAIL queues one resume when the same answer is sent twice | clean |
| F058 | P1 | 6d14c45149c and a2fe0afdee1 | channel-queue.ts reverted, FAIL keeps a platform failure that lands while the send is still running | raised P2: the kept platform failure skipped report.failed, so channel drain exited 0 (channel-queue.ts:709). Settled by follow-up a2fe0afdee1, whose test asserts the count and fails with it reverted. Follow-up reviewed clean |
| F104 | P1 | 36ea0a6696e | call line in cli.rs reverted, FAIL chat_send_drops_the_progress_line | clean |
| F115 | P1 | b0718954e83 | installer.ts reverted, FAIL holds a bot that gains a cron trigger after a grant-only install | clean |
| F060 | P1 | 2692526d0b4 | answer.ts, bots.cjs reverted, FAIL records the pinned operator as the actor on a scheduled fire | clean |
| F099 | P2 | 3abe89a8a11 | refusals.md reverted, FAIL the drain exit paragraph limits exit 4 to a refusal before the walk | clean |
| F130 | P2 | 719b744e7ef | lib.rs reverted, FAIL version_exits_cleanly_when_the_reader_is_gone | clean |
| F093 | P1 | 6399926eb06 | runner.ts reverted, FAIL keeps the parked tree when the resumed dispatch starts no child | clean |
| F064 | P1 | 3489c825045 and c9111f83e05 | channel-queue.ts reverted, FAIL sends one entry once when two drains run at the same time | raised P2: the start-of-drain sweep wrote unknown from its listed snapshot, a race older than the fix. Settled by follow-up c9111f83e05, which takes the claim and reads the entry again before it writes unknown. Follow-up reviewed clean |
| F025 | P2 | d3a7a220c6b | runner.ts reverted, FAIL exits 1 for a failed run whose audited runner exited non-zero | raised P2: the guard compares against the CLI EXIT_CODES.recursionGuard rather than the audit RECURSION_GUARD_EXIT_CODE, both 3 today at runner.ts:1677. Deferred as a note, because no fix worker was on runner.ts in this round |
| F092 | P1 | de1b03806f1 | request-drain.ts, request-queue.ts reverted, FAIL quarantines a claimed resume request whose owner is gone instead of dispatching it again | raised P2: a claim with no sidecar is judged by its enqueue mtime (request-queue.ts:364), a takeover cleanup can remove the winner sidecar (:324 and :346) and two drains quarantining one orphan abort the loser with request-vanished (request-drain.ts:243). None causes a double run or a lost entry. Deferred as P2 notes |
| F065 | P1 | 81294ec46a3 | delivery.ts reverted, FAIL queues the asking chat first, so a declared target on its channel is the one left not-attempted | clean |
| F079 | P1 | b2ec3c5c8c8, 0676e1a8c51 and b77f52c8bee | channel-approval.ts, channel-whatsapp.ts reverted, FAIL removes a failed prompt only for the chat that failed | raised P1: round 1 found afterFailed removed the entry with no chat check and round 2 found the WhatsApp failed-status path did the same, settled by 0676e1a8c51 and b77f52c8bee, which round 3 read clean |
| F085 | P1 | d0f21a7feff | channel-terminal.ts reverted, FAIL answers the newest prompt it printed | clean |
| F119 | P1 | 8d865b295a9 | request-drain.ts reverted, FAIL a chat request that stops the pass is quarantined with a failed reply, not put back | clean |
| F005, F010 | P1 | 4a7586bf706 | README.md reverted, FAIL the README names desktop as the one channel | clean |
| F086 | P1 | 89a88fea2fe | channel.ts, channel-queue.ts, channel-approval.ts, channel-slack.ts reverted, FAIL measures the Slack cap against the drawn label | clean |
| F120 | P1 | ba56957a7dc and 1c8304a2133 | conversation.ts reverted, FAIL accepts a long body with a full conversation, because the block gives way before the message is refused | raised P1: round 1 found the pre-append chat check at conversation.ts:585 called buildBotPrompt without the flag, settled by 1c8304a2133, which round 2 read clean |
| F013 | P1 | 63ca779515f | bot-check.cjs reverted, FAIL fails a bot that declares apps in a checkout whose UTCP config does not parse | clean |
| F015, F016, F017, F018, F019 | P1 | 3db14710b27, 5302bfbd13f and 2104eda012d | fusion.ts, explicit.ts reverted, FAIL lets a skill answer a list prompt that carries its two-word signal | raised P1: round 2 found the list or show lift accepted another skill generic two-word signal at fusion.ts:661-666, settled by 2104eda012d, which round 3 read clean. The vocabulary commit 5302bfbd13f read clean in round 2 |
| F152 | P2 | ee89bf39e03 | bots.cjs reverted, FAIL 3 cli-run tests, among them bots answer --scope > grant-scope-unsupported | raised P2: the old text no rule store lands in this phase remains in 006-approval-grants/design/refusals.md:26 and 003-terminal-screen/001-ux-and-component-map/design/key-map.md:119. Deferred note: those are earlier phases design history, which the unit rules say not to edit. The 013 scratch transcripts keep it as recorded evidence |

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/` (15 files) | Modified | The runtime fixes, one finding cluster per file, from the floor refusal and the resume enqueue to the request quarantine and the conversation block, plus the README channel list |
| `.skilled/skills/system-skilled-bots/runtime/tests/` (14 files) | Modified | The regression test each fix needs, written to fail with the fix reverted |
| `.skilled/bin/bots.cjs` | Modified | The pinned operator on a scheduled answer, the failed prompt removal for one chat and the unsupported scope refusal wording |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | Modified | The UTCP config parse failure that fails an apps bot |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/routines/` (2 files) | Modified | The floor and cron slot scenarios now expect the floor refusal |
| `.skilled/skills/system-skilled-bots/` routing and docs (6 files) | Modified | The named bot request routes to its mode, and the definition checker, needs-you answer and run queue docs follow the code |
| `.skilled/skills/system-skill-advisor/runtime/` (3 files) | Modified | The scorer keeps a declared hub phrase inside a longer prompt and lifts a list prompt only on a signal naming the skill |
| `.skilled/crates/bots-tui/` (4 files) | Modified | The chat progress line stays out of the status row and `bots-ui --version` no longer panics on a closed pipe |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Modified | The checker-failed row and the channel drain exit 4 rule |
| The two compiled-routing manifests | Modified | Generated by the routing regeneration that the named bot request fix needs |
| `review/` | Created | The review packet: the config, the registry, the ledger, the report, the Fable verification, the scenario re-run and the state log |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The fan-out ran five lineages: vibe-1 and vibe-2 on `cli-mistral-vibe` `deepseek-flash`, pi on `cli-pi` `deepseek-v4.1-flash-1017` at max, devin on `cli-devin` `deepseek-v4-1-flash-max` and codex on `cli-codex` `gpt-6-luna` at xhigh with the fast service tier. OpenCode was dropped for quota by operator option A and its share went to Vibe with `--count=2`. Four lineages converged and codex stopped blocked on its coverage gate after six iterations.

Two Fable medium verify passes read 44 rows before any fix worker ran: 23 P1 confirmed, 19 P1 downgraded to P2, 1 P1 refuted and 1 P2 raised to P1. The refuted row is F012, which moved to `resolvedFindings`.

The fix pass ran three rounds of Vibe `deepseek-flash` workers, at most four at once, one finding cluster per file. Every fix carries a revert proof in `review/fix-ledger.md`: the regression test printed FAIL with the fix reverted. A Fable medium reviewer read each fix commit before its ledger row could read `pass`, and the raised rows were settled by follow-up commits.

After the last fix, T018 re-ran the 23 scenarios whose owning phase a fix touched, under `env -u AI_SESSION_CHILD -u SKILLED_BOT_RUN_ID -u MISTRAL_API_KEY` and detached from the AI session. All 23 passed. The close gates then ran: the runtime suite, the typecheck, the post-commit leg, cargo test and clippy, the playbook validator, the advisor suite and `advisor_validate`. The Verification table holds each output.

The gate is `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/015-deep-review --strict`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Operator option A: OpenCode dropped for quota and its share went to Vibe with `--count=2` | The fallback keeps five lineages, which is the width the completion criterion reads, so the fan-out loses no executor group |
| Operator option B: the codex blocked stop accepted as recorded | All six of its `graph_convergence` rows read `dimensionCoverage 0`, so resuming the lineage would not have changed the coverage graph, and the cap is recorded in Deferred Items rather than hidden |
| Fail on unreadable only for F013 | `007-per-bot-apps/spec.md:280` makes a missing UTCP config legal, so failing it would contradict the phase that owns the rule. The unreadable half is fixed in `63ca779515f` |
| Widen 015 to the scorer | F015 to F019 are advisor scorer defects, and the review cannot close a P1 it is not allowed to fix. The coordinator records the widening at the parent as Q036 |
| F152 routed to 015 by the coordinator | The refusal wording is this phase's surface, so the finding lands where the fix can be made rather than in the phase that read the plan |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cd .skilled/skills/system-skilled-bots/runtime && npm test` | Test Files 57 passed (57), Tests 829 passed (829), exit 0. `suiteBaseline` 800 (57 files) |
| `npm run typecheck` | exit 0 |
| `post-commit-leg.test.sh` | post-commit-leg: 30 passed, 0 failed |
| `cargo test --locked` | exit 0, 296 passed, 0 failed, 1 ignored across 10 targets (292 at base plus 4 new tests) |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| Playbook validator | PASS package=system-skilled-bots scenarios=58 violations=0 warnings=0 |
| Advisor suite | 3566 passed, 1 failed (doctor-b-advisor-05, pre-existing at base), daemon tests passing. Baseline 3557 passed, 1 failed |
| `advisor_validate` | identical to the baseline captured on the unchanged scorer, overall 0.8214 |
| T012, T021 and CHK-012 | T012: 151 of 151 F rows read pass or deferred. T021: 28 of 28 pass rows carry clean or raised P<n>: how settled. CHK-012: 28 of 28 pass rows carry printed FAIL |
| T014 amended filter over `git diff --name-only e1aecb9f6be HEAD` | 0 files outside. The original filter leaves 5, the three advisor scorer files and the two generated manifests |
| Parent goal | `findingsBySeverity` P0 P1 prints 0 0 |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The verdict is capped at CONDITIONAL.** The codex lineage stopped `blockedStop` and all six of its `graph_convergence` rows read `dimensionCoverage 0`. Operator option B accepted the stop as recorded, so no open defect caps the verdict, the coverage gate does.
2. **123 P2 advisories stay open.** Goal D6 leaves a P2 open in the report and the fix pass fixes P0 and P1 only. Each row in `review/fix-ledger.md` names its class.
3. **The F013 missing-config half is deferred.** The checker fails an unreadable UTCP config, and a missing config stays legal per `007-per-bot-apps/spec.md:280`, by operator decision "Fail on unreadable only".
4. **The F152 old text remains in earlier phases' design history.** `006-approval-grants/design/refusals.md:26` and `003-terminal-screen/001-ux-and-component-map/design/key-map.md:119` still carry it, and the unit rules say not to edit an earlier phase's design history. The 013 scratch transcripts keep it as recorded evidence.
<!-- /ANCHOR:limitations -->

---

