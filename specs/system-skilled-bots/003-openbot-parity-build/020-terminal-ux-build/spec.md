---
title: "Feature Specification: Phase 20: terminal-ux-build"
description: "A phase parent for the terminal UX build: the 28 reviewed TX rows of the 016.006 research built in seven children, the key-map delta for the 16 key-changing rows first and approved by the operator, one crate unit at a time behind 019.003."
trigger_phrases:
  - "terminal ux build"
  - "phase 20 terminal ux build"
  - "tx rows build"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build"
    last_updated_at: "2026-12-02T08:00:00Z"
    last_updated_by: "020-plan"
    recent_action: "Planned the phase parent and its seven children"
    next_safe_action: "Run child 001 from its tasks.md T000 once D2 holds"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-parent"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->

<!-- SPECKIT_LEVEL: 2 -->
<!-- CONTENT DISCIPLINE: PHASE PARENT
  FORBIDDEN content (do NOT author at phase-parent level):
    - merge/migration/consolidation narratives (consolidate*, merged from, renamed from, collapsed, X→Y, reorganization history)
    - migrated from, ported from, originally in
    - heavy docs: plan.md, tasks.md, decision-record.md, implementation-summary.md. These belong in child phase folders only
  REQUIRED content (MUST author at phase-parent level):
    - Root purpose: what problem does this entire phased decomposition solve?
    - Sub-phase list: which child phase folders exist and what each one does
    - What needs done: the high-level outcome the phases work toward
-->

# Feature Specification: Phase 20: terminal-ux-build

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Draft |
| **Created** | 2026-12-02 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build` |
| **Phase** | 20 of 20 |
| **Predecessor** | `019-performance-audit` |
| **Successor** | None |
| **Handoff Criteria** | Child 001 closes with `design/key-map.md` reading `\| **Approved** \| Met \|` and every acceptance row Met. Children 002 to 007 close with no Unmet row and merged into `system-skilled-bots` in crate order, and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $N --recursive --strict` prints `RESULT: PASSED` for this folder and every child. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The 016.006 research ranked 28 rows, `TX-01` to `TX-28`, that bring the terminal app closer in UI and UX to Claude Code and the best terminal UIs in the context repos and online, and its `research/review.md` ends `Final verdict: PASS`. The research merged in commit `31e19203852` and none of the 28 rows is built: `rg -c 'fn tx_' .skilled/crates/bots-tui` finds nothing at that head (exit 1), so no row has a test yet. The operator asked on 2026-12-01 for a build phase, decision Q058 in `../decision-record.md`.

### Purpose
Build the 28 reviewed TX rows in seven children, the key-map delta first and approved by the operator, so the terminal app works closer to Claude Code.

> **Phase-parent note:** This `spec.md` and `goal.md` are the only authored documents at the parent level. The plan, tasks, acceptance criteria and continuity of each work stream live in the seven child folders listed in the Phase Documentation Map below.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- The 28 `TX-` rows the 016.006 review passed, built in seven children, each row in exactly one child's Rows table and none from the research's Rejected table (AUTO-DECISION 2)
- The key-map delta for the 16 key-changing rows first, in child 001, stopped at the operator's approval before any child with a key-changing row builds (AUTO-DECISION 3)
- The three lifted Codex modules, each with its Apache-2.0 header, its NOTICE lines and a `THIRD_PARTY_NOTICES.md` entry naming its source path (AUTO-DECISION 6, PD-2)
- The two in-crate renderers, the markdown subset renderer and the code tokenizer, with no new dependency in `Cargo.toml` (PD-3)
- A pty or snapshot test in `.skilled/crates/bots-tui/tests/` for every behaviour a row changes, named `tx_NN_`, with the crate gate green through `suite-lock.sh` (AUTO-DECISION 7, PD-12)
- One crate unit at a time, 019.003 first on the files its `tasks.md` names, then 020.002 to 020.007 (PD-1)
- The manual testing playbook at 58 scenarios, where a row that changes visible behaviour updates an existing scenario or records the gap for 018.016's sweep (AUTO-DECISION 7, PD-13)

### Out of Scope
- Any row the research's Rejected table lists (AUTO-DECISION 2)
- Any key change before the operator approves the delta, and any key the delta does not list for a child's rows (AUTO-DECISION 3)
- Any new dependency in `.skilled/crates/bots-tui/Cargo.toml` (PD-3)
- Any product change in child 001, which writes only its own design and evidence files
- Any change that lets a bot start, queue, schedule or answer another bot, and any reopening of the build goal's D1 to D6 (D7)
- Any Anthropic branding, logo or wording (D7)
- A new manual testing scenario, because the playbook count never changes (AUTO-DECISION 7)
- Any item the build goal's D6 keeps out, since no row reopens D1 to D6 (D7)

### Files to Change
Every write lands under the seven children's own folders, except the product files the rows change. Each child's `spec.md` section 3 lists its own files. One row per file group, with the children that own it.

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `001-key-map-delta/design/key-map.md` and `001-key-map-delta/evidence/review.md` | Create | 001 | The delta for the 16 key-changing rows, ending `\| **Approved** \| Unmet \|` until the operator approves it |
| `.skilled/crates/bots-tui/src/notify_osc.rs`, `paste_burst.rs` and `external_editor.rs` | Create | 002, 003, 007 | The three lifted Codex modules, each with its Apache-2.0 header and NOTICE lines (PD-2) |
| `.skilled/crates/bots-tui/src/view/markdown.rs` and `view/highlight.rs` | Create | 005 | The in-crate markdown renderer and code tokenizer (PD-3) |
| `.skilled/crates/bots-tui/src/keys.rs`, `state.rs`, `app.rs`, `lib.rs`, `terminal.rs`, `event.rs`, `theme.rs`, `data.rs`, `view/panes.rs`, `view/mod.rs`, `view/footer.rs`, `view/tabs.rs` and `view/overlay.rs` | Modify | 002 to 007 | The screen changes, one crate unit at a time in number order (PD-1) |
| `.skilled/crates/bots-tui/tests/end_to_end.rs`, `panes.rs`, `chat.rs`, `answer_flow.rs`, `pty_smoke.rs` and `render_keys.rs` | Modify | 002 to 007 | One pty or snapshot test per row, named `tx_NN_` (PD-12) |
| `.skilled/crates/bots-tui/README.md` | Modify | 002 to 007 | The key table, the glyph table, the licence section and the `NO_COLOR` line |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | Modify | 002 to 007 | The key and screen reference, one owner at a time |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modify | 003 to 007 | The guide lines for the keys and screens each child adds |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | Modify | 002, 003, 007 | One entry per lifted file, naming its source path (AUTO-DECISION 6) |
| `.skilled/bin/bots.cjs` | Modify | 004, 005 | The `ui` verb passes `--mouse` and `--theme` through (PD-4) |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json` | Modify | 002 | TX-21's startup baseline row (PD-10) |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` with their packet copies | Modify | 002 to 007, only when a frame changes | A frame fixture changes only when a row requires it, and its packet copy changes in the same commit (PD-11) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | 002 to 007, only when a row changes how parts connect | The architecture map, kept current |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/` | Modify | 002 to 007, only by updating an existing scenario | The count stays 58 (AUTO-DECISION 7) |
| Each child's own `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md`, `implementation-summary.md` and `evidence/review.md` | Create | 001 to 007 | The child's plan, tasks, criteria, goal, close and review rows |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | `001-key-map-delta/` | The key-map delta for the 16 key-changing rows TX-02, TX-03, TX-05, TX-06, TX-11, TX-12, TX-13, TX-15, TX-16, TX-17, TX-18, TX-19, TX-24, TX-26, TX-27 and TX-28, stopped at the operator's approval. It builds no row | Pending |
| 2 | `002-status-signals/` | TX-01, TX-07, TX-08, TX-21 and TX-23: the desktop notification, the spinner, the finish and fail toast, the startup baseline and colour off when stdout is not a terminal | Pending |
| 3 | `003-composer-editing/` | TX-02, TX-10, TX-11, TX-13 and TX-27: readline keys, the paste burst, modified Enter, the draft stash and the paste chip | Pending |
| 4 | `004-navigation-and-help/` | TX-03, TX-09, TX-14, TX-20, TX-24 and TX-26: detail at any width, described help, the palette over actions, match highlight, back after a drill and the mouse flag | Pending |
| 5 | `005-rendering-and-theme/` | TX-04, TX-17 and TX-19: markdown replies, themes and code highlight | Pending |
| 6 | `006-history-and-search/` | TX-05, TX-12, TX-16, TX-18, TX-22 and TX-25: reverse history search, transcript jumps, transcript search, the transcript viewer, the sticky header and print to scrollback | Pending |
| 7 | `007-composer-extras/` | TX-06, TX-15 and TX-28: queue a line during a send, the external editor and the at-sign file list | Pending |

### Phase Transition Rules

- Each phase MUST pass `.skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $N --recursive` on parent to validate all phases as integrated unit
- 001 opens on D2 alone: 016 with its child 006 merged and every 018 code unit merged (018.013, 018.014, 018.019, 018.016 and their follow-ups). It writes no product file, so no crate order holds it
- 002 opens on D2, on 019.003 on the shared files below, and on 019.001 merged for the TX-21 task only. It does not wait for 001, because none of its rows changes a key
- 003 to 007 open on D2, on 001's `design/key-map.md` reading `| **Approved** | Met |`, on 019.003 on the shared files below, and on the previous crate child merged
- The crate order is one unit at a time: 019.003 first on the files its `tasks.md` names, then 020.002, 020.003, 020.004, 020.005, 020.006 and 020.007 (PD-1). Inside a child the rows run one after another in one crate worker slot, and the doc files run in parallel slots after the code
- A file 019.003's `tasks.md` names waits for 019.003 merged. A file it does not name is free once 019.003's T002 has listed its files
- Every full `cargo test` runs through `suite-lock.sh`, and the crate gate (`cargo test --locked`, `cargo fmt --check`, `cargo clippy -D warnings`) stays green

### Shared files

A file two or more children write, or that 019.003 and a 020 child could both write, has one owner at a time. 019.003 names its files only once the operator approves its rows, so every crate and CLI file below is a possible shared file.

| File | Writers in order | Note |
|------|------------------|------|
| `.skilled/crates/bots-tui/src/keys.rs`, `state.rs`, `app.rs`, `lib.rs`, `terminal.rs`, `event.rs`, `theme.rs`, `data.rs`, `view/panes.rs`, `view/mod.rs`, `view/footer.rs`, `view/tabs.rs` and `view/overlay.rs` | 019.003, then 002, 003, 004, 005, 006 and 007 | One owner at a time. A file 019.003's `tasks.md` names waits for 019.003 merged, and a file it does not name is free once 019.003's T002 has listed its files |
| `.skilled/crates/bots-tui/tests/end_to_end.rs`, `panes.rs`, `chat.rs`, `answer_flow.rs`, `pty_smoke.rs` and `render_keys.rs` | 019.003, then 002, 003, 004, 005, 006 and 007 | The same rule. One test per row, named `tx_NN_` (PD-12) |
| `.skilled/crates/bots-tui/README.md` | 019.003, then 002, 003, 004, 005, 006 and 007 | The same rule. The key table, the glyph table, the licence section and the `NO_COLOR` line |
| `.skilled/crates/bots-tui/design/mockups.md` and `design/chat-mockups.md` | 019.003, then the child whose row changes a frame | The same rule. A frame fixture changes only when a row requires it, and its packet copy changes in the same commit (PD-11) |
| `.skilled/bin/bots.cjs` | 019.003, then 004, then 005 | The same rule. The `ui` verb passes `--mouse` and `--theme` through (PD-4) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | 019.003, then the child whose row changes how parts connect | The same rule |
| `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md` | 002, 003, 004, 005, 006 and 007 | One owner at a time, in number order (PD-1) |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | 003, 004, 005, 006 and 007 | One owner at a time, in number order (PD-1) |
| `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md` | 002, 003 and 007 | One owner at a time. One entry per lifted file, naming its source path (AUTO-DECISION 6) |
| `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json` | 019.001, then 002 | TX-21's edit waits for 019.001 merged, and 002's T000 writes the exact edit into the TX-21 task before that task runs (PD-10) |

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-key-map-delta | 003-composer-editing to 007-composer-extras | The approval record's last line reads `\| **Approved** \| Met \|` and every acceptance row is Met | `rg -c '^\| \*\*Approved\*\* \| Met \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` prints `1` |
| 002-status-signals | 003-composer-editing | No Unmet row and merged into `system-skilled-bots` (crate order) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/acceptance-criteria.md` prints nothing |
| 003-composer-editing | 004-navigation-and-help | No Unmet row and merged into `system-skilled-bots` (crate order) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing/acceptance-criteria.md` prints nothing |
| 004-navigation-and-help | 005-rendering-and-theme | No Unmet row and merged into `system-skilled-bots` (crate order) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/acceptance-criteria.md` prints nothing |
| 005-rendering-and-theme | 006-history-and-search | No Unmet row and merged into `system-skilled-bots` (crate order) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/acceptance-criteria.md` prints nothing |
| 006-history-and-search | 007-composer-extras | No Unmet row and merged into `system-skilled-bots` (crate order) | `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/acceptance-criteria.md` prints nothing |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- None block the plan.
- The seven AUTO-DECISIONs the coordinator took while the operator was asleep are the coordinator's, not the operator's, and are revisable (Q058).
- The thirteen plan decisions PD-1 to PD-13 are the coordinator's too, and revisable (Q058).
- The key-map delta's approval is the operator's step, and no worker can take it (AUTO-DECISION 3).
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: the seven `[0-9][0-9][0-9]-*/` folders beside this file
- **Parent Spec**: `../spec.md`
- **Parent Goal**: `../goal.md`, whose row for this phase binds this folder's `goal.md`
- **Decisions**: Q057 and Q058 in `../decision-record.md`
- **Research**: `../016-improvement-research/006-terminal-ux-research/research/research.md` and its `review.md`
- **Key map**: `../016-improvement-research/004-claude-code-ui-parity/design/key-map.md`
