---
title: "Implementation Summary"
description: "Phase 1 gates chat run starts on the roster with a start-specific reply, fences queued request text as untrusted data, adds an allow-list event renderer and gives the approval overlay one numbered, wrapped and paged list. Two Fable medium review rounds passed."
trigger_phrases:
  - "trust gates implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates"
    last_updated_at: "2026-11-30T09:34:15Z"
    last_updated_by: "018-001-unit-orchestrator"
    recent_action: "Closed the phase: every acceptance row Met, two review rounds passed"
    next_safe_action: "Merge into system-skilled-bots, then set the 018 map row to Done"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-trust-gates"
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
| **Spec Folder** | 001-trust-gates |
| **Status** | Complete |
| **Completed** | 2026-11-30 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Three paths let someone other than the operator shape a run, or let an operator approve unread. After this phase only a roster actor starts a run from a chat, event text reaches a bot as untrusted data, and the approval overlay shows the whole question.

### Phase 1: trust-gates

- **The roster gate.** `mayStartFromChat` in `channel-link.ts` returns the roster's verdict, and the Telegram, Slack, WhatsApp and Signal transports ask it first, before the address check and before their one `enqueueFromCheckout(` call. An actor off the roster queues nothing and gets `M24`, `<actor> is not an owner or member of this host's roster, so no run was started.` A host with no roster gets `M17`. `M14` stays the answer refusal. The terminal stays ungated, because its actor is the OS user.
- **Unlink and the roster lock.** `unlinkChannel` drops the channel's pending link code and keeps a lockout. `rosterAdd` and `rosterRemove` hold the links lock, so two roster writes at once both land.
- **The request block.** `buildBotPrompt` in `dispatch.ts` wraps the request text of every queued request whose source is not `answer` in `<request>` tags with `REQUEST_UNTRUSTED_LABEL`, and escapes any request tag inside the text. The runner never passes a request's own source, so a request that names its source `answer` is still wrapped.
- **The event field renderer.** `renderEventFields(fields, allowList)` in `request-record.ts` keeps only own fields on the allow-list, takes strings and finite numbers, and flattens control characters.
- **The prompt list.** The overlay draws one numbered list in both shapes, with a `❯` cursor, `Enter` and digit picks, a `Type an answer…` row, word wrap to the panel width and `PgUp` and `PgDn` paging with `↑n` and `↓n` counts. A pick on a row not in full view moves toward it and sends nothing.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts`, `channel-telegram.ts`, `channel-slack.ts`, `channel-whatsapp.ts`, `channel-signal.ts`, `channel.ts` | Modified | Roster gate, start reply `M24`, unlink code drop and roster lock |
| `.skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts`, `request-record.ts` | Modified | Request block with the untrusted label, and the allow-list renderer |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts`, `channel-conformance.vitest.ts`, `channel.vitest.ts`, `dispatch.vitest.ts`, `request-record.vitest.ts`, `runner.vitest.ts` | Modified | The IO-02 and WF-01 tests and the review regression tests |
| `.skilled/crates/bots-tui/src/view/overlay.rs`, `keys.rs`, `state.rs` | Modified | The numbered list, its keys, wrap and paging |
| `.skilled/crates/bots-tui/tests/answer_flow.rs`, `tests/answer_flow/prompt_list.rs`, `tests/answer_flow/no_write.rs`, `design/mockups.md` | Modified or created | The `io_01_`, `ui_05_`, `ui_03_` and `ui_04_` tests and the frames they load |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md` | Modified | Names `REQUEST_UNTRUSTED_LABEL` |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `assets/architecture-map.html` | Modified | Trust-gates tags moved to built, and the `dispatch` import of `request-record` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Base: 91571882eb4d80b8af5b6a9d2bd696427e9fff86

Every task ran on a Vibe `deepseek-flash` worker, and no task fell back to `cli-pi`. W1 ran T001, T003 and T005a in parallel, then T002, T004 and T005b, then T006. W2 ran T007, then Z1 with three follow-up workers for pages the first pass could not reach. Z5 ran beside T006. The build landed as `1058461cc7d`. The first Fable medium review returned `revise` with 3 P1 and 8 P2. Z3 fixed them on six workers in `133df971b40`, `c1b6378312b`, `808c5aeca2a` and `5a0f6ecd300`. P2-4 waited on the operator, whose answer of 2026-11-30 (Q044) landed as `887087b19fa` and `ec64f31de93`. The second round passed with one P2, fixed in `f49e759b007`. Each fix's test was shown to fail with the fix reverted, and `evidence/review.md` holds one row per finding.

### Deviations

The plan unit recorded deviations 1 to 6. The build added 7 to 12.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | `channel-signal.ts` is in scope as fact, not inference | `rg -n 'enqueueFromCheckout\(' $RT/lib/channel-*.ts` lists `channel-signal.ts` |
| 2 | The terminal transport is not gated, and D1 names the four chat transports | `channel-terminal.ts` holds one ungated `enqueueFromCheckout(` call, and its actor is the OS user, which is the operator |
| 3 | Z1 waits for 018.015 inside W20 | Both write feature catalog, playbook and `runtime/lib/README.md` pages, and 018.015 had merged before Z1 ran |
| 4 | `ct io_01_` is joined to S1 | A child goal holds three to seven criteria (`check-goal.cjs` `criteria-count`), and the plan listed eight |
| 5 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines |
| 6 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe |
| 7 | CHK-024 names sixteen files plus the two architecture files, and the build changed 26 more, outside this folder. Tests the crate's layout needs (6): `channel.ts` and `channel.vitest.ts` for the `M24` reply, `runner.vitest.ts` for the request-source test, `tests/answer_flow/prompt_list.rs` (a new module of `answer_flow.rs`), `tests/answer_flow/no_write.rs` (UI-05 binds `1`) and `design/mockups.md` (the frames `tests/common/frames.rs` loads). The reply catalogue (2): `011-messaging-channels/001-channel-ux-and-message-map/design/message-catalog.md` and its `golden/M24-run-not-approver.txt`. Surface sync inside Z1's search list (13): the crate `README.md`, `runtime/lib/README.md`, both feature-catalog pages, both playbook pages, `skilled-bot-execution/references/messaging-channels.md`, `skilled-bot-status/references/terminal-screen.md`, and `contracts/answer-seam.md`, `records.md`, `refusals.md`, `runtime-architecture.md` and `versioning.md`. Sync of lines this change made false, outside Z1's list (5): `USER-GUIDE.md`, `src/README.md`, `src/view/README.md`, `tests/README.md` and `tests/answer_flow/README.md` | `git diff --name-only 91571882eb4..HEAD` lists 51 files: these 26, the 18 CHK-024 names and 7 files of this folder. The first review judged every extra legitimate (P2-10) |
| 8 | T000 and Z4 ran in the orchestrator, not on a worker, and the orchestrator changed one word of `terminal-screen.md` line 249 | T000 wrote one `Base:` line. Z4 is the orchestrator's by tasks.md. The word fixed a count the worker got wrong |
| 9 | The orchestrator wrote the frame-update and citation-remap scripts, and workers ran them | The remap moved 50, 15 and 16 citations across three runs, each checked against its source line |
| 10 | D1 is amended: a refused run start sends `M24`, or `M17` with no roster, and `M14` stays for answers | The operator's answer of 2026-11-30, Q044 in the parent decision-record on the integration branch |
| 11 | The paging test uses thirteen options, not twelve | With twelve, row 0 is the last page's first line, so it never leaves the view and keeping the cursor is right |
| 12 | `goal.md`'s durable slice was cut from 4445 to 3997 characters with every D-row and criterion kept | `goal.cjs packet` prints `packet_durable_chars=3997`. It prints `packet_budget=unknown`, because the goal slice module applies no budget to a phase child |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| `mayStartFromChat` in `channel-link.ts` gates every chat transport and returns the roster's verdict | A refusal queues nothing and sends `M24`, or `M17` when the host has no roster, so the reply names why. The terminal stays ungated because its actor is the OS user, which is the operator |
| The gate runs before the address check | An actor off the roster gets the same reply for any address, so it cannot learn which bot ids this host runs |
| `unlinkChannel` drops the channel's pending link code | The pending code is the only thing unlink drops, because a lockout stays |
| Roster writes hold the lock that `links.json` writes hold | Two roster writes at once both land |
| `REQUEST_UNTRUSTED_LABEL` in `dispatch.ts` wraps the request text of every queued request whose `source` is not `answer` | Its wording copies the second sentence of `MEMORY_LABEL`. The runner never passes a request's own source, because any producer can name its source `answer` |
| `renderEventFields(fields, allowList)` in `request-record.ts` is the only way an event field reaches a prompt | One path means a field off the allow-list never appears in the rendered text |
| D6 is superseded by section 7 of `016.004`'s `design/interaction-spec.md` | The prompt builds UI-05, UI-03 and UI-04 and binds the keys `016.004`'s `design/key-map.md` lists for them |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

Every check ran from the repository root on `f49e759b007` with the helpers tasks.md defines.

| Check | Result |
|-------|--------|
| `vt channel-link.vitest.ts IO-02`, `vt channel-conformance.vitest.ts IO-02`, `vt channel-link.vitest.ts "IO-02 unlink"`, `vt channel-link.vitest.ts "IO-02 roster lock"` | Each printed `1` (AC-001 to AC-003) |
| `vt dispatch.vitest.ts WF-01`, `vt request-record.vitest.ts WF-01` | Each printed `1` (AC-004, AC-005) |
| `ct io_01_`, `ct ui_05_`, `ct ui_03_`, `ct ui_04_` | Each printed `1` (AC-006, AC-015 to AC-017) |
| `rg -c 'REQUEST_UNTRUSTED_LABEL' $P/contracts/prompt-sections.md` | Printed `1` (AC-007) |
| V-S1: `rows_tested IO-02 WF-01` and the `^(IO-02\|WF-01) ` vitest filter | Printed nothing, then `1` (AC-008) |
| `cd $RT && npm test && npm run typecheck` | `Test Files 57 passed (57)`, `Tests 844 passed (844)`, exit 0, against 829 at Base (AC-009) |
| `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` on `$CR` | All exit 0. Ten suites ok: lib 152, `answer_flow` 31, then 41, 8, 2, 51 with 1 ignored, 2, 17 and two empty (AC-010) |
| V-S4 child-write loop | Printed `2` (AC-011) |
| `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` | `PASS ... scenarios=58 ... violations=0` (AC-012) |
| `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` and `rg -c '\| fail \|$' $F/evidence/review.md` | Printed `1`, then nothing (AC-013) |
| `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` | `RESULT: PASSED`, then nothing (AC-014) |
| Revert proofs | Each review fix's test failed with its fix reverted and passed once the file was restored and matched by `cmp`. `evidence/review.md` names each one |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The no-roster reply on a run start.** `M17` reads "answers from a chat are refused" on a run start too. Q044 names the existing no-roster reply, so this is as ruled.
2. **The prompt at the smallest screen.** The compact form of section 1 of the interaction spec is not built and no REQ of this child names it. At 24 by 8 the list has little room, so only `y`, `n` and `t` answer there, as before this phase. A later screen child owns it.
3. **Strings drawn the same under `--ascii`.** The cursor mark, the `…` of `Type an answer…`, the `↑n` and `↓n` counts and the `↑↓ move` label have no ASCII form. The reference page lists them, and the interaction spec sets no ASCII form for them.
4. **The 018 map row.** The status of this child in the 018 parent `spec.md` still reads `Pending`. The parent is outside this unit's write scope, so the top orchestrator sets it at merge.
<!-- /ANCHOR:limitations -->

---
