---
title: "Feature Specification: Stop a chat send and show its progress"
description: "A chat send in the bots screen cannot be stopped and its working line shows only seconds. This phase makes Esc stop the send's own run and lets the bots CLI report a short progress text that the working line shows."
trigger_phrases:
  - "stop and progress"
  - "esc stops a chat send"
  - "chat progress feed"
importance_tier: "important"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Stop a chat send and show its progress

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-07 |
| **Branch** | `worktrees/661-openbot-chat-ux-redesign` |
| **Parent Spec** | ../spec.md |
| **Phase** | 2 of 3 |
| **Predecessor** | 001-claude-code-look |
| **Successor** | 003-own-window-and-font |
| **Handoff Criteria** | Esc stops a send and the working line shows the CLI's progress text, `npm test` and `cargo test --locked` exit 0 and this phase validates strictly |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the chat and font build.

**Scope Boundary**: What a chat send does while it waits. The `chat` path of `.skilled/bin/bots.cjs`, `runtime/lib/run-control.ts`, and the crate's `cli/`, `keys/`, `update/` and `data.rs`. The look of the working line is phase 001's.

**Dependencies**:
- Phase 001's working line in pale blue, which this phase fills with text
- Ruling Q188 in `../../decision-record.md`

**Deliverables**:
- Esc that stops the pending send's own run, and a working line that says what the run is doing
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A chat send waits on its child with no deadline and no way out, and Esc while typing only leaves the input. The CLI prints one fixed `· <bot> · working…` line that the screen drops, so the working line can only count seconds while a run may take minutes.

### Purpose
Esc stops the chat's own run and nothing else, and the working line shows the run's latest step, as Q188 ruled.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Run from the worktree root at `164d7c60536`.
```text
$ grep -n "let code = match child.wait()" .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs
396:    let code = match child.wait() {
$ grep -n "progress = line.starts_with" .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs
306:            let progress = line.starts_with("· ") && line.ends_with(" · working…");
$ grep -n 'working…' .skilled/bin/bots.cjs
1449:  process.stderr.write(`· ${shownBot} · working…\n`);
```
`keys/chat.rs:155-159` maps Esc while typing to `Action::Close`, labelled `Esc leave`. `bots stop <bot>` exists, but `requestStop` in `runtime/lib/run-control.ts:140` asks every live run of the bot to end, so it would also stop a scheduled run of the same bot.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Let `requestStop` take one run id, so a caller can stop one run and leave the bot's other runs alone.
- Make the CLI's chat send end its own run on SIGTERM: find the run its request started, ask that run to stop, wait for it, report it and exit.
- Make the CLI's chat send write a `· <bot> · <step>…` line to stderr each time its run's latest event changes, built from the event type and never from output text.
- Make Esc, while a send is pending, signal the send's child and draw the turn as stopped. Esc with nothing pending still leaves the input.
- Make the screen read the progress lines while it waits and show the latest step in the working line.

### Out of Scope
- Stopping a run the screen did not start: `bots stop` and the Activity tab keep that job
- Showing the run's output text while it runs: the post-run scan has not redacted it yet (`run-control.ts:8-11`)
- Recording the stop in the conversation file: the run record already holds it

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/run-control.ts` | Modify | An optional run id on `requestStop` |
| `.skilled/bin/bots.cjs` | Modify | The chat send's SIGTERM handler and its progress lines |
| `.skilled/skills/system-skilled-bots/runtime/tests/` | Modify | Tests for the scoped stop, the handler and the progress lines |
| `bots-tui/src/cli/write.rs`, `cli/child.rs` | Modify | A send that polls, reads progress lines, and can be stopped |
| `bots-tui/src/data.rs`, `update/chat.rs`, `state/chat.rs` | Modify | Carry the progress text and the stop to and from the send's worker |
| `bots-tui/src/keys/chat.rs` | Modify | Esc stops a pending send, else leaves |
| `bots-tui/src/components/working_line.rs`, `turn.rs` | Modify | The step text and the stopped turn |
| `manual-testing-playbook/` | Create | Scenarios for the stop and the progress text |
| `bots-tui/src/state/messages.rs`, `keys/mod.rs`, `update/mod.rs`, `app.rs`, `cli/mod.rs` | Modify | The progress message, the stop effect and action, their routing and the watched send's export, which the change needs to compile (followed from the rows above) |
| `bots-tui/src/components/chat_status.rs` | Modify | The input hint names `Esc stop` while a send is out (followed from the Esc row) |
| `bots-tui/tests/`, `src/keys/tests.rs`, `design/chat-mockups.md` | Modify | The fake CLI's step, stoppable and unstoppable sends, the tests and goldens that pin the working line and the Esc keys, and the chat frames rewritten for them (followed from the rows above) |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | `requestStop` given a run id writes a stop file for that run only. A second live run of the same bot gets none, and a test asserts both. |
| REQ-002 | A chat send that gets SIGTERM while its run is live asks that run to stop, waits for it, writes the stop line to stderr and exits non-zero. A test with a stub executor shows the executor's process group gone. |
| REQ-003 | Esc while a send is pending sends SIGTERM to the send's child. If the child is still alive after the CLI's own stop wait, the screen kills its process group. The turn is drawn as stopped by you, not as a red failure. |
| REQ-004 | Esc with no send pending still leaves the input and keeps the draft, as today. |
| REQ-005 | `npm test`, `npm run typecheck` and `cargo test --locked` exit 0. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-006 | While its run is live, the chat send writes `· <bot> · <step>…` to stderr each time the run's latest event type changes, at most once a second. The step comes from the event type through a fixed map, with `working` for any word the map lacks. |
| REQ-007 | The working line shows the latest step beside the seconds, such as `hello · using a tool… 14s · Esc to stop`. With no step yet it shows `working…`. |
| REQ-008 | The progress lines never reach a notice or a failure line. The screen's filter drops every `· <bot> · <step>…` line, not only `working…`. |
| REQ-009 | A playbook scenario for the stop and one for the progress text are written and run on an external executor CLI, with their verdicts recorded. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: On the stub, a chat send to a bot whose executor sleeps is stopped by Esc within the CLI's stop wait, and `bots status` shows that run stopped by the operator while a second run of the same bot keeps going.
- **SC-002**: On the stub, the working line shows at least two different steps during one send.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The run's lease side file names its request (`sideFilesNaming`) | High: the send cannot find its own run | Test the lookup on a live stub run first. Before the run starts there is nothing to stop, so the handler exits and the queued request stays for the next drain, which the turn says |
| Risk | A kill that lands between the reply write and the exit turns a landed reply into a stopped turn | Med | The screen rereads the transcript after any exit, so a reply that landed is drawn even when the turn says stopped |
| Risk | The stderr wording becomes a contract between the CLI and the screen | Med | One shared format, `· <bot> · <step>…`, tested on both sides |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The progress read tails at most 8 KiB of the run's log once a second, as `readRunProgress` does today.
- **NFR-P02**: The screen's wait loop polls the child and the stderr file no more often than its read poll steps.

### Security
- **NFR-S01**: No progress line carries output text, only an event type that passes `EVENT_WORD` and a step from the fixed map.
- **NFR-S02**: The stop signals only the send's own child and its own process group, never a pid read from a file.

### Reliability
- **NFR-R01**: A send that cannot find its run on SIGTERM exits with a line that says the message stays queued, and never leaves a half-written stop file.
- **NFR-R02**: A second Esc during a stop does nothing more.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: Esc with an empty draft and nothing pending leaves the input, as today.
- Maximum input: a run that emits thousands of events still writes at most one progress line a second.
- Failure path: a child that ignores SIGTERM is killed with its process group after the stop wait, and the turn says stopped.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 15/25 | About 11 files across the CLI, the runtime library and the crate |
| Risk | 16/25 | Process signals, a new stderr contract and a change to how a send waits |
| Research | 8/20 | The lease lookup and the executor's event words need a live check |
| **Total** | **39/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- Which event words do the shipped executors write? Decision: the step map is built from a stub run and one real executor run in setup. Unknown words show `working`.
<!-- /ANCHOR:questions -->

---
