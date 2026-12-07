---
title: "Feature Specification: Open items close-out for the skilled-bots OpenBot parity work"
description: "Closes every open item the OpenBot parity build left: deferred review findings, coverage gaps, the reference repo recommendations, a channel history system, stale docs, the final gate and the merge into main."
trigger_phrases:
  - "open items closeout phase parent spec"
  - "skilled bots open items closeout"
  - "leave nothing open untested unverified undocumented"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout"
    last_updated_at: "2026-12-05T14:40:00Z"
    last_updated_by: "coordinator"
    recent_action: "Phase parent scaffolded with ten children and the operator scope answers"
    next_safe_action: "Author the parent goal, then plan child 001 and child 003 as the first two lanes"
    blockers: []
    key_files:
      - "specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/fable-review.md"
      - "specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/research.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "89ccf26b-46fe-4aad-ab79-61aad588531b"
      parent_session_id: "1922316a-1307-40a9-b74e-e9cb0dc98a67"
    completion_pct: 2
    open_questions: []
    answered_questions:
      - "Q138 to Q143, see decision-record.md"
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->

<!-- SPECKIT_LEVEL: 2 -->

# Feature Specification: Open items close-out for the skilled-bots OpenBot parity work

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-05 |
| **Branch** | `system-skilled-bots` (integration worktree 549), merged into `main` by child 010 |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | 004-continuous-improvement |
| **Predecessor** | 002-reference-repo-review |
| **Successor** | None |
| **Handoff Criteria** | Every child validates strict, every acceptance row is Met, and child 010 records the main merge |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The OpenBot parity epic closed on `85c4b1a0100` with all six of its goal criteria passing, and it still left work open. Five review findings were deferred, six checklist rows stayed unticked, six components have no picture, 59 comparison shots were taken at a timeout, the operator's manual checks are not written as steps, and the user guide and `ARCHITECTURE.md` draw a screen and a chat flow the code no longer has. Two reference repo reviews ranked 36 recommendations, and the second one found four runtime faults the first missed. A request for a busy bot is quarantined within minutes. The dispatch blocks the event loop, so no run can be cancelled. A chat from Telegram, Slack, Signal or WhatsApp carries no history. Liveness rests on a bare pid. None of these is built or tested, and the integration branch is not merged into `main`.

### Purpose
Every open item of the parity work ends built and tested, or recorded as declined by the operator, documented and merged into `main`, so nothing stays open, untested, unverified or undocumented.

> **Phase-parent note:** This spec.md is the ONLY authored document at the parent level. All detailed planning, task breakdowns, checklists, and decisions live in the child phase folders listed in the Phase Documentation Map below. This keeps the parent from drifting stale as phases execute and pivot.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- The deferred review findings of 020.006, 020.007, 020.010, 020.011 and 020.012, each fixed with a test that fails first, and the open checklist rows of 020.006 and 020.007 made honest and ticked.
- The coverage gaps: six component pictures, the 59 timed-out comparison shots, the operator's manual checks written as playbook steps, and the six scenario fixtures wired into tests and shots.
- Fable's four runtime faults, each confirmed by a failing test before it is fixed.
- A channel history system for the four network chat transports, designed from the operator's named references.
- Every ranked recommendation in sections 1 to 4 of `fable-review.md`, reconciled with `research.md`, each confirmed against our code before it is built. Lifts come only from MIT or Apache-2.0 sources, with a notice row.
- The docs every behaviour change touches, plus the stale Activity frame and chat flow.
- The full gate, the merge of `system-skilled-bots` into `main` and the removal of worktrees 640 to 654.

### Out of Scope
- The rows under "Do not adopt" in `fable-review.md`. They stay unbuilt, and child 009 records each one with its reason.
- Any code from an AGPL, GPL, BUSL or unlicensed reference tree.
- A push or a worktree removal without the operator's yes at that step.

### Files to Change

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/*.ts` | Modify | 003, 004, 005, 008 | Queue, drain, dispatch, liveness, channel and record changes |
| `.skilled/skills/system-skilled-bots/runtime/tests/*` | Modify/Create | 001 to 008 | Failing-first tests, the property test |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/**` | Modify | 001, 006, 007 | OSC 8, visibility narrowing, screen UX and visual items |
| `.skilled/bin/bots.cjs` | Modify | 005, 006, 008 | New verbs: `stop`, `runs show`, `activity --explain`, `ui` download |
| `.skilled/skills/system-skilled-bots/assets/screenshots/**` | Modify/Create | 002, 009 | Component pictures, retaken shots, final refresh |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/**` | Modify/Create | 002, 009 | Operator steps for the manual checks, scenarios for new behaviour |
| `.skilled/skills/system-skilled-bots/{USER-GUIDE,ARCHITECTURE,INSTALL-GUIDE}.md` | Modify | 009 | The docs refresh |
| `.github/workflows/bots-runtime.yml` | Modify | 008 | Payload contract guard, release binaries |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-deferred-review-findings/ | The five deferred review findings, the `pub(crate)` narrowing (Q143) and the open checklist rows of 020.006 and 020.007 | Complete |
| 2 | 002-coverage-gaps/ | Six component pictures, the 59 timed-out shots retaken, manual checks as playbook steps, six scenario fixtures wired in | Complete |
| 3 | 003-runtime-faults/ | The property test over the queue and lease (4.2, Q142) first, then faults 1.1, 1.2 and 1.4, each red first | Complete |
| 4 | 004-channel-history-system/ | A conversation history for the four network chat transports, researched from the operator's named references (Q141), fault 1.3 | Complete |
| 5 | 005-logic-recommendations/ | Items 1.5 to 1.13 of `fable-review.md`, including the until-continuation (Q142) | Complete |
| 6 | 006-terminal-ux-recommendations/ | Items 2.1 to 2.8 | Complete |
| 7 | 007-terminal-visual-recommendations/ | Items 3.1 to 3.6; 3.4 from 107 columns and 3.5 as mocked (Q147); the six Q148 polish changes (Q149) and a design-led redesign at the ceiling of a terminal UI, approved on mockups first (Q150) | Complete |
| 8 | 008-other-recommendations/ | Items 4.1 to 4.4 and 4.6 to 4.9, including the release binaries and systemd timers (Q142) | In Progress |
| 9 | 009-docs-refresh/ | Item 4.5, the Activity frame, the chat flow, the "Do not adopt" record, the final screenshot refresh | Complete |
| 10 | 010-final-gate-and-merge/ | Full gate, the merge into `main`, worktree removal | Pending |
| 11 | 011-bot-identity-and-sessions/ | Session titles with rename (Q160), a unique `alias` per bot shown everywhere and addressable as `@alias` (Q161), an optional per-bot `AGENTS.md` before every run and chat (Q162). Built after 005 and 007, before 009 (Q159) | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before it is marked Complete.
- Phases run in three lanes, because one file has one writer at a time. The runtime lane runs 003, 004, 005 and the runtime half of 008 in that order. The crate lane runs the crate half of 001, then 006, then 007, with one crate writer at a time. Child 002 and the record half of 001 run beside both lanes.
- Child 009 starts after 005, 006, 007 and 008 close, and child 010 starts after 009.
- Parent spec tracks aggregate progress via this map.
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase.
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit.

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-deferred-review-findings | 006-terminal-ux-recommendations | The crate half of 001 is merged, so the crate lane is free | `cargo test --locked` through `suite-lock.sh` exits 0 on the merge |
| 002-coverage-gaps | 009-docs-refresh | Every picture and playbook step 002 names exists | `validate-playbook-package.cjs` prints `violations=0` |
| 003-runtime-faults | 004-channel-history-system | The property test and the three fault fixes are merged | `npm test` through `suite-lock.sh` exits 0 with the property test in its count |
| 004-channel-history-system | 005-logic-recommendations | The history system is merged | `npm test` exits 0 and 004 is strict PASSED |
| 005-logic-recommendations | 011-bot-identity-and-sessions | The logic items are merged, so the runtime lane is free for 011's runtime half | `npm test` and `npm run typecheck` exit 0 |
| 011-bot-identity-and-sessions | 008-other-recommendations | 011's runtime half is merged, so the runtime lane is free | `npm test` and `npm run typecheck` exit 0 |
| 006-terminal-ux-recommendations | 007-terminal-visual-recommendations | The UX items are merged | `cargo test --locked` exits 0 |
| 007-terminal-visual-recommendations | 011-bot-identity-and-sessions | The visual items are merged, so the crate lane is free for 011's crate half | `cargo test --locked` exits 0 |
| 011-bot-identity-and-sessions | 009-docs-refresh | Session titles, aliases and AGENTS.md are merged | `npm test` and `cargo test --locked` exit 0 and 011 is strict PASSED |
| 008-other-recommendations | 009-docs-refresh | The other items are merged | `npm test` and `cargo test --locked` exit 0 |
| 009-docs-refresh | 010-final-gate-and-merge | Every doc matches the code it describes | 009's doc alignment report lists no open finding |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- The operator named "grokbot" and "codex dots" among the history references. Neither is a folder under `specs/system-skilled-bots/context/`, so child 004 confirms what each name points to before it reads them.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: See sub-folders `[0-9][0-9][0-9]-*/` for per-phase spec.md, plan.md, tasks.md
- **Parent Spec**: See `../spec.md`
- **Operator decisions**: See `decision-record.md` for Q138 to Q151
- **Graph Metadata**: See `graph-metadata.json` for `derived.last_active_child_id` pointer

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

- The phase parent tracks the eleven child phase folders that close the open items of the skilled-bots OpenBot parity work.
- Each child carries its own requirements, and each behaviour change lands with a test that fails before the fix.
<!-- /ANCHOR:requirements -->
