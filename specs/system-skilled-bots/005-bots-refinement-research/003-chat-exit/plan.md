---
title: "Implementation Plan: Phase 3: chat-exit"
description: "Plan for change set A: two exit-code returns and one stderr cause line in the chat send function of the bots CLI, proven by a spawned CLI run against a planted live claim."
trigger_phrases:
  - "chat exit plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: chat-exit

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js CommonJS for `.skilled/bin/bots.cjs`, and TypeScript for the runtime tests |
| **Framework** | None. The CLI is one script that the tests and the screen start as a child process |
| **Storage** | A file queue under the identity state root, with `inbox/`, `claimed/` and owner sidecar files |
| **Testing** | vitest 4.1.12 in `.skilled/skills/system-skilled-bots/runtime`, run as `npx vitest run --no-coverage` |

### Overview
Change set A keeps the exit codes of a chat send honest. A line that the drain holds or another drain claims is saved, so it leaves with exit 6, the code the screen already draws as a waiting notice without restoring the draft. A quarantined chat send also writes one `bots:` line that names its cause, so the status row shows a cause instead of a bare exit code. The change is two return values and one stderr line in `sendMessage`, plus two test cases, and the proof is a spawned CLI run against a planted live claim.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Problem statement clear and scope documented
- [ ] Success criteria measurable
- [ ] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met (REQ-001 to REQ-004, SC-001 and SC-002 in `spec.md`)
- [ ] `npx vitest run --no-coverage tests/cli-chat.vitest.ts`, run in the runtime folder, prints the baseline passed count plus 2 and 0 failed
- [ ] `node --check .skilled/bin/bots.cjs` exits 0
- [ ] Docs updated (spec, plan, tasks and implementation summary of this folder), and no file outside this folder and the two code files changes
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Other: exit-code mapping in one send function. The function maps each drained outcome of one chat line to an exit code and a stderr sentence.

### Key Components
- **`sendMessage` in `.skilled/bin/bots.cjs`**: maps the drain's line for the sent request to an exit code. This phase edits three of its branches. Today the held and claimed lines exit 1, which the screen reads as a failure.
- **`EXIT_CODES` in `runtime/lib/run-context`**: names `waiting` as 6. Used unchanged.
- **Screen exit handling in `bots-tui`** (`src/cli/write.rs` and `src/update/chat.rs`): unchanged. Exit 6 draws a waiting notice and keeps the draft empty, and this change relies on that.

### Approach per item

- **C1, not-drained branch.** When the drain returns no line for the sent request, `sendMessage` writes its existing `was not drained` sentence and returns `EXIT_CODES.waiting` in place of `runFailure`. That case covers a line held behind a live claim on an earlier line of its conversation. It also covers a line that waits for its not-before time (`request-drain.ts:685-688` returns without a line), which is a wait too, so exit 6 is right there as well.
- **C1, lost-claim branch.** When the drain reports `lost-claim`, the branch writes its existing sentence and returns `EXIT_CODES.waiting`. Another drain runs the line, and its reply lands in the conversation, so the line is saved and waits. The sentence changes to `bots: <requestId> was claimed by another drain, which runs it`, so the exit 6 notice on screen reads as a wait (OQ-1 in `spec.md`, decided as change).
- **R13, quarantined outcome.** Before the send returns, one `if` on `line.outcome === 'quarantined'` writes `bots: <requestId> quarantined: <reason>` to stderr. It goes after the reply line is printed and before the final `runFailure` return, and it is preceded by one comment that states why the status row needs a cause. The drain already reports `<id> quarantined: <reason>` on its own stdout (`tests/quarantine.vitest.ts:62`), so the new line uses the same words behind the `bots:` prefix that the status row reads.

### Data Flow
The CLI saves the human message before the drain, then enqueues one request and runs one drain pass for that request id. The pass returns a line for the request or no line at all. `sendMessage` maps that to an exit code. Exit 6 says the line is saved and a reply comes later, and it prints no reply. Exit 1 says the send failed, and for a quarantined line the reply is already in the conversation and the new stderr line names the cause.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads the branch lines, captures the cli-chat baseline and settles OQ-1 (T001 to T003). Implementation changes the two return values, adds the quarantine line and adds the two cases (T004 to T009). Verification runs the new cases, the whole file, the syntax, scope and comment checks and the packet validator (T010 to T016).

Follow the ordered tasks in `tasks.md`. It owns the task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

### Observable check
With a live claim planted on an earlier line of the same conversation, `bots chat manual-ok --message hello` exits 6 and prints `was not drained`, and the new line stays in the inbox. The new held-line case runs this check through a spawned CLI.

The planted claim takes its shape from two existing cases. The earlier request is enqueued with `source` set to `CHAT_SOURCE` and `conversationId` set to `manual-ok`, as `tests/cli-chat.vitest.ts:246` does. The drain holds a later line only when an earlier claimed request names the same conversation (`lib/request-drain.ts:671-674` and `:683`). The webhook request in `tests/orphan-triage.vitest.ts:45-50` names no conversation, so copying that recipe alone would leave the new line free to run. The request is then renamed into `claimed/` and given an owner sidecar that names the test process pid, as `tests/orphan-triage.vitest.ts:50` does. That makes the claim read as live (`lib/request-queue.ts:551-553`). If it read as orphaned, the drain would quarantine it and the new line would run, so the exit 6 assertion would fail. The case cannot pass by accident.

### Coverage floor
- **Not-drained branch.** Happy path: the held-line case (T008). Edge case: the line stays in the inbox and no run record is written, asserted in the same case.
- **Lost-claim branch.** No spawned-CLI test. The request id is assigned at enqueue, so no test can plant the competing claim first. Its check is the read in T005 and REQ-002. This is a known gap, recorded as OQ-2.
- **Quarantined outcome.** Happy path: the failed chat run in the quarantine cause case (T009). Edge case: exactly one `bots:` line on stderr, so the status row cannot read a second cause.
- **Existing cases.** Every case already in `cli-chat.vitest.ts` runs again (T010). The one that drives a failed run through the `crash` bot must still pass with the new line on its stderr.

### Test commands
- `cd .skilled/skills/system-skilled-bots/runtime && npx vitest run --no-coverage tests/cli-chat.vitest.ts`, for the whole file
- The same command with `-t 'held behind a live claim'` or `-t 'names its quarantine cause'`, for one case
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

No new package. The change needs the vitest 4.1.12 install already present under `.skilled/skills/system-skilled-bots/runtime`. The dependency that matters across phases is the line-number link to phase 008, which `spec.md` section 6 records.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: the cli-chat file fails on an existing case, or the screen shows a waiting notice for a line that did not wait.

Revert the one commit that carries `.skilled/bin/bots.cjs` and the cli-chat test file. The screen needs no revert, because this phase does not change it. Before any commit exists, restore those two files from git to their starting state. Phase 008 needs no revert, since it re-reads its anchors after this phase lands, and a rolled-back phase leaves the old numbers in place.
<!-- /ANCHOR:rollback -->

---
