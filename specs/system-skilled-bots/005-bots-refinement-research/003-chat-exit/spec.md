---
title: "Feature Specification: Phase 3: chat-exit"
description: "Change set A of the bots refinement build: `bots chat` reports a saved, queued line as a waiting exit (6) and names the cause of a quarantined chat send on stderr."
trigger_phrases:
  - "chat exit"
  - "phase 3 chat exit"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: chat-exit

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `worktrees/671-bots-refinement-research` |
| **Parent Spec** | ../spec.md |
| **Phase** | 3 of 10 |
| **Predecessor** | 002-tui-ux-followup |
| **Successor** | 004-notices-status-retention |
| **Handoff Criteria** | The cli-chat test file passes with the two new cases, and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the Build phases that implement the 20 combined bots recommendations and the terminal app polish observations specification. It carries change set A of `research/combined-synthesis.md` (section 4): item C1 from band 1, and the operator-included observation R13 (section 5), which the synthesis says can ride in the same function.

**Scope Boundary**: The exit codes of the two not-drained and lost-claim branches of `sendMessage`, and one stderr cause line for a quarantined chat send. Both live in `.skilled/bin/bots.cjs`. No screen code changes.

**Dependencies**:
- `002-tui-ux-followup`, which produced the combined synthesis that ranks C1 and R13.
- Phase 008 (docs and router) cites `.skilled/bin/bots.cjs` lines below this phase's edit. See the dependency row in section 6.

**Deliverables**:
- The two-value and one-line edit to `sendMessage` in `.skilled/bin/bots.cjs`.
- Two new cases in `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts`.
- This packet's spec, plan, tasks and implementation summary.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A line that `bots chat` has already saved and queued can leave with exit 1, which the screen reads as a failed send. Two branches of `sendMessage` in `.skilled/bin/bots.cjs` do this: a line another drain has claimed (lines 1571-1574), and a line held behind an earlier line of its conversation (lines 1567-1570). The screen then puts the typed line back in the draft so `Enter` sends it again, which queues the same message again and makes the bot answer each copy. A quarantined send also exits 1 with no `bots:` line that says why, so the status row shows only `bots: chat --message exited 1`.

### Purpose
A saved line reports exit 6, the code the screen already draws as a waiting notice without restoring the draft, and a quarantined send names its cause on one stderr line.

<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Run in `.skilled/skills/system-skilled-bots/runtime`, before and after the edit:

```
$ npx vitest run --no-coverage tests/cli-chat.vitest.ts
      Tests  23 passed (23)     # before
      Tests  25 passed (25)     # after
```

Both runs had 0 failed and exit 0. The held-line case alone printed `Tests 1 passed | 24 skipped` and the quarantine cause case printed the same. The new exit code is measured, not read: the held-line case starts the CLI as its own process and asserts status 6.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Return `EXIT_CODES.waiting` (6) from the not-drained branch of `sendMessage`, in place of `EXIT_CODES.runFailure` (1).
- Return `EXIT_CODES.waiting` from the lost-claim branch of `sendMessage`, in place of `EXIT_CODES.runFailure`.
- Write one stderr line, `bots: <requestId> quarantined: <reason>`, when the drained line is quarantined, before the send returns exit 1.
- Change the lost-claim sentence from `bots: <requestId> lost-claim` to `bots: <requestId> was claimed by another drain, which runs it` in the same branch (OQ-1), because exit 6 draws that sentence on screen as the waiting notice.
- Add two cases to the `bots chat` describe block of `cli-chat.vitest.ts`: the held line, and the quarantine cause.

### Out of Scope
- The TUI code in `bots-tui`, which already maps exit 6 to a waiting notice with no restored draft (`write.rs:456` and `update/chat.rs:980`).
- The deferred branch, which already returns 6, and the drain, queue and claim code in `runtime/lib`.
- The `--message` loop path. Its caller discards the return value, so no loop control changes.
- The user guide and the run-queue reference, which already describe exit 6 as a saved, waiting line (`USER-GUIDE.md:1463` and `run-queue-and-answer.md:54`).
- The `EXIT_CODES` values, and every other change set, including the `ARCHITECTURE.md:82` anchors, which phase 008 owns.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/bin/bots.cjs` | Modify | `sendMessage`: the not-drained and lost-claim returns change from `runFailure` to `waiting`. The lost-claim sentence changes (OQ-1). One stderr cause line is added for the quarantined outcome. |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts` | Modify | Add `queueOf`, `entries` and `renameSync` to the imports, and add two `it` cases to `describe('bots chat')`. |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | When another drain's pass leaves a line held behind a live claim on an earlier line of its conversation, `bots chat <bot> --message <text>` exits 6, prints `bots: <requestId> was not drained, the next drain runs it` on stderr and leaves the line in the inbox. | The new held-line case asserts status 6, stderr containing `was not drained`, no run record and one entry left in the inbox, and it passes. |
| REQ-002 | The lost-claim branch of `sendMessage` returns `EXIT_CODES.waiting` when another drain claims the line first, and its sentence says that another drain runs the line (OQ-1). | `sed -n '1571,1574p' .skilled/bin/bots.cjs` shows the sentence `was claimed by another drain, which runs it` and a return of `EXIT_CODES.waiting`. No spawned-CLI test reaches this branch (see OQ-2), so this read is its check. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | A chat send whose drained line is quarantined exits 1 and writes exactly one `bots:` line to stderr in the form `bots: <requestId> quarantined: <reason>`. | The quarantine cause case runs the `crash` bot, asserts status 1 and asserts that exactly one stderr line matches `/^bots: \S+ quarantined: .+$/`. |
| REQ-004 | No existing case in `cli-chat.vitest.ts` changes outcome. | The whole file passes with the baseline passed count plus 2 and 0 failed (T010). |

<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: With a live claim planted on an earlier line of the same conversation, `bots chat manual-ok --message hello` exits 6 and writes `was not drained` to stderr, and the new line stays in the inbox. This is the observable check from the combined synthesis.
- **SC-002**: A chat send whose run is quarantined exits 1 and writes exactly one `bots:` line to stderr that names the quarantine reason.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Phase 008 (docs and router) cites `.skilled/bin/bots.cjs` lines below 1588, such as `ARCHITECTURE.md:82` with `bots.cjs:3690`, `:3728` and the early-exit lines at `:3909-3915`. | This change adds two lines inside `sendMessage`, so those citations move by two and point at the wrong lines if phase 008 runs on the old numbers. | Phase 008 re-reads its anchors after this phase lands, and its observable check names the lines it read. The parent phase map does not record this link, so the parent spec needs the same note. |
| Risk | On exit 6 the screen draws the first `bots:` line as the waiting notice, so the existing lost-claim sentence `bots: <requestId> lost-claim` would show as a waiting notice in jargon. | Medium: the notice is wrong in wording but right in outcome. | OQ-1 is settled as change (section 7), so T005 makes the one-sentence change in the same branch, with no screen change. |

<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- **OQ-1**: Should the lost-claim sentence change to one that says another drain runs the line, such as `bots: <requestId> was claimed by another drain, which runs it`? On exit 6 the screen draws the first `bots:` line as the waiting notice (`cli/write.rs:328-334` picks the line and `:456` draws it), so after this change the current text reads `bots: <requestId> lost-claim` as a waiting notice. Recommendation: change it, as one sentence in the same branch with no screen change. Decision: change, to the sentence the question proposes, operator accepted the recommended default.
- **OQ-2**: The lost-claim branch cannot be reached through a spawned CLI, because the CLI assigns the request id that a competing claim would have to name before the send starts. Accept the code read in T005 as its check, or add a test seam in a later phase? Recommendation: accept the code read for this phase. Decision: accept the code read in T005 as the check for this phase, operator accepted the recommended default.
<!-- /ANCHOR:questions -->

---
