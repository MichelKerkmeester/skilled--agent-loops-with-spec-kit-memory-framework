---
title: "Feature Specification: Bots refinement research"
description: "A 30-iteration deep research run over the system-skilled-bots skill that finds where its runtime logic, commands, automations, architecture and screen design need refining, upgrading or expanding, and rejects any change that does not fix a named failure."
trigger_phrases:
  - "bots refinement research"
  - "skilled bots refinement research"
  - "bots overengineering research"
importance_tier: "normal"
contextType: "research"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Bots refinement research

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
| **Branch** | `worktrees/671-bots-refinement-research` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The `system-skilled-bots` skill grew through a nine-phase first build, an OpenBot parity build and six overnight fix cycles, and each of those reviewed its own units against its own plan. Nobody has yet asked, across the whole skill at once, which parts of the runtime, the commands, the automations, the architecture and the terminal screen really need refining, upgrading or expanding, and which apparent gaps are settled design.

The operator's request, verbatim: "Run 30 iters deep expanded research, planned & scoped by a fresh fable 5.2 medium and than orchestrated by you. Using deepseek flash max agents and or luna max fast. We want to check if certain things in our logic, commands, automations, architecture, design, etc really broadly need refining or upgrading or expanding without overengineering".

### Purpose
A ranked list of recommendations, each carrying a concrete failure, `path:line` evidence, the reason the current design misses it, the smallest change and a check against the decision records, with everything short of that bar recorded as an observation.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
### Research Findings (abridged from `research/research.md`)

The architecture holds, and every lock, new mode or new layer was ruled out on evidence. The real gaps are at seams where two parts read one outcome differently. Top confirmed recommendations, each one file:

- **R1:** a chat line that is `lost-claim` or `not drained` exits 1, so the screen offers a resend that sends it twice. Return `waiting` instead (`bots.cjs:1567-1574`, `chat.rs:978-984`).
- **R2:** `/bots:run drain` reports a healthy drain with requests left as a failure (`bots.cjs:974-976`, `bots-run-auto.yaml:58-59`).
- **R3:** `/bots:run` never shows the CLI output on success, so a chat reply is invisible (`bots-run-presentation.txt:74-82`).
- **R4:** `/bots:run answer` cannot pass `--scope` or `--expires` (`bots-run-auto.yaml:33-34,53`).
- **R5:** `/bots:create` checks the bot id on the recipe path only (`bots-create-auto.yaml:42-44`).
- **R6:** the post-commit hook hides a failed enqueue (`post-commit:153-155`).
- **R7:** Esc discards a typed answer (`overlay.rs:82-87`).
- **R8:** `/bots:run channel listen` never returns (`bots-run-auto.yaml:38,55`).

One structural addition: a test comparing each command's verbs and flags with `VERB_SPECS`, which retires seven drift findings at once.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
N/A: this packet is research. It changes no runtime behavior, so no command measures a before state.
The research reads origin/main df6c66b8245 in worktree 671-bots-refinement-research.
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Plan the research with a Fable 5.2 medium planner: lenses, 20 key questions, frontier seeds, a lineage split and a recommendation bar, written to `scratch/research-plan.md`.
- Run `/deep:research` as a three-lineage fan-out at expansive depth: Luna (`gpt-6-luna`, max, fast tier) for runtime, queue and scheduling at 12 iterations, OpenCode DeepSeek V4.1 Flash max for commands, docs and tests at 9, and Vibe DeepSeek Flash for the screen, chat and architecture at 9.
- Merge and synthesize the lineages into `research/research.md` and rank the recommendations through the no-overengineering bar.

### Out of Scope
- Editing any bots source, doc or test - the output is findings, and any build goes through `/speckit:plan` afterwards.
- Reopening a settled decision in the 001, 003 or 004 decision records, or a fix a 004 cycle shipped - unless an iteration brings new evidence against it.
- Other skills - except where bots code imports or calls them.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `specs/system-skilled-bots/005-bots-refinement-research/scratch/research-plan.md` | Create | The planner's questions, seeds, lineage split and recommendation bar |
| `specs/system-skilled-bots/005-bots-refinement-research/research/` | Create | Lineage state, iterations, merged registry and `research.md` |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | The fan-out runs 30 iterations across its three lineages | `ls research/lineages/*/iterations/iteration-*.md \| wc -l` prints 30, or the shortfall is named with its cause |
| REQ-002 | `research/research.md` ranks recommendations that each carry the five-part bar from `scratch/research-plan.md` section 6 | Every ranked item names a failure, a `path:line`, the missed guard, the smallest change and a history check |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | Every recommendation in the top tier is checked against the cited code by the orchestrator, not taken from a lineage on trust | Each top-tier item records the file the orchestrator opened to confirm it |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `research/research.md` exists with a ranked recommendation list and a separate observations list.
- **SC-002**: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/005-bots-refinement-research --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The three executor providers (OpenAI for Luna, OpenCode Go, Mistral for Vibe) | A lineage that cannot reach its provider runs no iterations | The runner reports each lineage's status, and the synthesis names any lineage that fell short |
| Risk | Cheap executors present plausible but wrong `path:line` claims | High | The orchestrator opens the cited code for every top-tier item before ranking it |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None.
<!-- /ANCHOR:questions -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, verification, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-opus-followup/ | Five Opus medium iterations on the open questions, observations O1, O2, O6 and O7, and the schedule and status result paths | Complete |
| 2 | 002-tui-ux-followup/ | Five Opus medium iterations on the bots terminal app and its general UI and UX | Complete |
| 3 | 003-chat-exit/ | Build set A: chat send reports a queued line as waiting (C1), with the quarantine cause line (R13) | Complete |
| 4 | 004-notices-status-retention/ | Build set B: fatigue notice (C2), intake status note (C7), needs-you delivery state (C11), done-requests bound (C19) | Complete |
| 5 | 005-command-assets-drift-test/ | Build set C: command assets (C3, C8, C9, C10, C12, C17, C18) and the two-way VERB_SPECS drift test | Complete |
| 6 | 006-answer-send-safety/ | Build set D: keep typed answers (C4) and tie a failed send to its conversation (C6) | Complete |
| 7 | 007-commit-hook-trace/ | Build set E: commit hook prints one line when the enqueue fails (C5) | Complete |
| 8 | 008-docs-and-router/ | Build set F: quarantine recovery paragraph (C13) and router phrases and anchors (C20) | Complete |
| 9 | 009-screen-cues/ | Build set G: one waiting count (C14), PgUp while typing (C15), Alt+T on Inbox (C16) | Complete |
| 10 | 010-terminal-polish/ | Terminal app polish: the screen observations O3, O9, O11, O13 to O22 and R24, each verified before it is built | Complete |
| 11 | 011-open-work-loop/ | A review-and-fix loop over the build: open items found, fixed and closed until a cycle found none | Complete |
| 12 | 012-tui-style-trials/ | Six design-system styles tried on the real terminal screen, five pictures each, for the operator to pick from | Complete |
| 13 | 013-claude-dark-theme/ | The chosen style built in: Claude Code's dark theme and Claude's light palette in the sheet, every screenshot retaken | Complete |
| 14 | 014-alignment-remediation/ | The doc and skilled alignment findings on the merged bots work fixed or recorded, with grant, stop, channel link and listener requests routed | Complete |
| 15 | 015-alignment-residuals/ | The five lane A runtime findings fixed with tests, `bots grants list` routed through a scorer fix, and Rust changes checked by the local alignment battery | Complete |

### Phase Transition Rules

- Each phase MUST pass `validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `validate.sh --recursive` on parent to validate all phases as integrated unit

### Phase Handoff Criteria

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 001-opus-followup | 002-tui-ux-followup | None: independent research runs on different focus areas | Each child passes `validate.sh --strict` on its own |
| 002-tui-ux-followup | 003-chat-exit | `research/combined-synthesis.md` exists and ranks the 20 recommendations | Every build phase cites its items from that file |
| 003-chat-exit | 004-notices-status-retention | None: the change sets touch separate files and can land in any order | The phase's own observable check passes and `validate.sh --strict` prints `RESULT: PASSED` |
| 004-notices-status-retention | 005-command-assets-drift-test | None: the change sets touch separate files and can land in any order | The phase's own observable check passes and `validate.sh --strict` prints `RESULT: PASSED` |
| 005-command-assets-drift-test | 006-answer-send-safety | None: the change sets touch separate files and can land in any order | The phase's own observable check passes and `validate.sh --strict` prints `RESULT: PASSED` |
| 006-answer-send-safety | 007-commit-hook-trace | None: the change sets touch separate files and can land in any order | The phase's own observable check passes and `validate.sh --strict` prints `RESULT: PASSED` |
| 007-commit-hook-trace | 008-docs-and-router | None: the change sets touch separate files and can land in any order | The phase's own observable check passes and `validate.sh --strict` prints `RESULT: PASSED` |
| 008-docs-and-router | 009-screen-cues | 006 has landed, because 006 and 009 both edit the screen's `update/chat.rs` | The phase's own observable check passes and `validate.sh --strict` prints `RESULT: PASSED` |
| 009-screen-cues | 010-terminal-polish | 006 and 009 have landed, because 010 edits the same screen files | The phase's own observable check passes and `validate.sh --strict` prints `RESULT: PASSED` |
| 010-terminal-polish | 011-open-work-loop | 003 to 010 have landed, because the loop reviews the finished build | The loop's last cycle finds no open item and `validate.sh --strict` prints `RESULT: PASSED` |
| 011-open-work-loop | 012-tui-style-trials | None: the trials draw the current screen and change no shipped file | The trial pictures exist and `validate.sh --strict` prints `RESULT: PASSED` |
| 012-tui-style-trials | 013-claude-dark-theme | The operator picked a style from the trials | `cargo test` passes, the screenshots are retaken and `validate.sh --strict` prints `RESULT: PASSED` |
| 013-claude-dark-theme | 014-alignment-remediation | The bots work merged into main and both alignment runs reported | The four documents pass `validate_document.py`, `cargo test` and the runtime vitest suite pass, and `validate.sh --strict` prints `RESULT: PASSED` |
| 014-alignment-remediation | 015-alignment-residuals | The operator asked to fix the three items 014 recorded with a reason | The bots and advisor suites pass, no routing metric falls below its baseline, and `validate.sh --strict` prints `RESULT: PASSED` |
<!-- /ANCHOR:phase-map -->
