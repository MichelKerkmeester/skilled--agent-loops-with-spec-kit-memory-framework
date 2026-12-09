---
title: "Feature Specification: Phase 17: orphan-session-adopt"
description: "An operator answer captured in a session that ended without a save stays pending forever, because /speckit:save writes only the calling session's answers. This phase documents an adopt route in the save command and teaches the decision-table matcher to consume an answer by the source key a written record names."
trigger_phrases:
  - "orphan session adopt"
  - "phase 17 orphan session adopt"
  - "adopt ended session answers"
  - "orphaned operator answers"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 17: orphan-session-adopt

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-09 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 17 of 17 |
| **Predecessor** | 016-stop-hook-auto-record |
| **Successor** | None |
| **Handoff Criteria** | `save.md` carries the adopt route, the matcher consumes an answer by its source key, and fdd43528 is saved and no longer listed by the orphan scan |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 17** of the decision capture specification. Phase 012 scoped every save to the calling session, so a save lists another session's pending answers and writes none of them.

**Scope Boundary**: The save command document, its presentation asset and the decision-table matcher. The writer needs no change, because it already writes any `sourceKey` it receives. The matcher does: it compared each answer with a hand-written answer column, and a record the writer wrote has none.

**Dependencies**:
- `sweep-transcript.mjs --transcript <path>`, which lists the pending answers of any Claude transcript
- `match-decision-table.js --session <id> --record <path> --apply`, which records matched rows as consumed under the project it runs in

**Deliverables**:
- An adopt route in `/speckit:save` section 4
- Source-key matching in `match-decision-table.js`, so the consume step clears an adopted answer under the project that holds its queue
- The answers of session fdd43528 saved through the route, as the operator asked on 2026-12-09
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
`/speckit:save` tells the operator about every orphaned session the scan lists and writes no entry for any of them, so an answer given in a session that ended without a save has no route into a decision record. A second gap hides orphans that were saved: the writer records consumed keys under the project root of the packet it writes, so an answer captured under one project and saved into a nested repository's packet stays listed under the first project.

### Purpose
An operator can name an ended session and a packet, and one documented save writes that session's answers there and stops the scan from listing them.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ grep -c 0207b86a <queue>/59173e590520/consumed.jsonl <queue>/03c953b365e2/consumed.jsonl
59173e590520 consumed hits: 0
03c953b365e2 consumed hits: 13
$ node match-decision-table.js --scan-orphans --project-root "AI Systems"   (first line)
13 0207b86a-a9f1-4645-83d1-aad41cf0211e
$ node sweep-transcript.mjs --transcript <fdd43528 transcript>   (run from the AI Systems root)
exit=0, pending 6 chat 0
```
Session 0207b86a was saved into a Muesli packet on 2026-12-08, and its 13 answers are still listed as orphans under the AI Systems project. `<queue>` is `.skilled/skills/.state/decision-capture`.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Replace the "Write no entries for them in this save" sentence of `save.md` with an adopt route the operator triggers by naming a session and a packet
- Name the listing step: run the runtime's sweep on that session's stored transcript from the project that holds its queue
- Name the consume step for a queue under another project: `match-decision-table.js --apply` run there after the save writes the record
- Match a queued answer whose exact key the record names in a `<!-- source: <key> -->` line, before any scoring
- Save session fdd43528 (packets 006 and 007 of the Muesli repo) through the route

### Out of Scope
- A new script or writer option - the writer already accepts another session's keys
- Session ea1d6c8f - its one answer is a commit-scope process question, and the operator chose "Don't save it" on 2026-12-09. Its packet has since moved to the Product Owner repo
- Sessions whose transcript is gone (f52a98f9, e1ecf0aa) and fe9324a6, which worked in no packet - the operator chose to leave them queued
- Clearing the false orphans of already saved sessions such as 0207b86a - a separate run of the same consume step, offered to the operator

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/commands/speckit/save.md` | Modify | Adopt route in section 4, step 3 |
| `.skilled/commands/speckit/assets/save-presentation.txt` | Checked | Orphans line names the adopt route, only if its wording now misleads |
| `.skilled/skills/system-spec-kit/runtime/lib/continuity/decision-table-matcher.ts` | Modify | `parseSourceKeys` and the `sourceIds` match before scoring |
| `.skilled/skills/system-spec-kit/runtime/cli/continuity/match-decision-table.ts` | Modify | Passes the record's source keys to the matcher |
| `.skilled/skills/system-spec-kit/runtime/api/index.ts` | Modify | Exports `parseSourceKeys` |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/match-decision-table.vitest.ts`, `cli/tests/decision-table-matcher.vitest.ts` | Modify | A cross-project source-key match, and the parser's edge case |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | `save.md` writes an orphaned session's answers only when the operator names that session and a packet | `rg -n 'adopt' .skilled/commands/speckit/save.md` shows the route, and the sentence that writes nothing without an operator request stays |
| REQ-002 | An adopted answer stops being listed by the orphan scan of the project that holds its queue | After the save, `match-decision-table.js --scan-orphans` run from that project prints no line for the adopted session |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | Each adopted entry lands in the packet the operator named, with the session's own key | The packet's `decision-record.md` holds one row per adopted answer, and its appendix holds the verbatim question and answer |
| REQ-004 | `match-decision-table.js --apply` consumes a queued answer whose exact key the record names as a source | The CLI test with a writer record outside the project root prints `1 Q002 1.00` and the consumed log holds that key |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The scan from the AI Systems root lists no line for fdd43528 after its save and consume step.
- **SC-002**: Muesli packets 006 and 007 hold the six adopted answers, two and four.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The ended session's transcript | No transcript means no listing step | The route names the transcript as a precondition and leaves such a session queued |
| Risk | The edit goes live for every linked project as soon as it is saved | A wrong instruction reaches all runtimes at once | `git checkout` of the changed files and a rebuild revert it. A wrong consume reverts with `match-decision-table.js --release <key>` |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None. On 2026-12-09 the operator chose the adopt route ("Update save command"), this phase folder ("C) New phase 017 (Recommended)"), the sessions to save ("Save the 2 clear ones (Recommended)"), a code change for the cross-project consume ("Teach the matcher keys (Recommended)") and to leave ea1d6c8f unsaved ("Don't save it (Recommended)").
<!-- /ANCHOR:questions -->

---
