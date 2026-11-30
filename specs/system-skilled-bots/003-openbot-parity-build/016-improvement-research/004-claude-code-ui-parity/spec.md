---
title: "Feature Specification: Phase 16.4: claude-code-ui-parity"
description: "One five-iteration /deep:research:auto run on Fable 5.2 medium through cli-claude-code that ranks the terminal app's UI and UX parity gaps against Claude Code's terminal UI, followed by a Fable high interaction spec and one complete key map, a fresh opus-high review and the operator's approval, with nothing built in this child."
trigger_phrases:
  - "claude code ui parity"
  - "phase 4 claude code ui parity"
  - "claude code ui parity research"
  - "terminal app key map parity"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 16.4: claude-code-ui-parity

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/016-improvement-research` |
| **Phase** | 4 of 4 |
| **Predecessor** | None |
| **Successor** | None inside phase 16 |
| **Handoff Criteria** | Every row in `acceptance-criteria.md` is Met, `research/findings-registry.json` reads 5 iterations, `design/review.md` ends `Final verdict: PASS`, `design/key-map.md` ends with the Approved row reading `\| **Approved** \| Met \|` and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 16.4** of the OpenBot parity build: the fourth child of phase 16, the Claude Code UI parity research. It was added on 2026-11-29 at the operator's request, in these words:

> "Cant we use 1,2 or 3 like claude code's ststem where it displays ask question tool like ui? Id prefer our terminal app to mimic claude code closely where possible"

> "Maybe we should review all current design app terminal stuff and do 5 nee fable iters focused on researching to get that claude code ui/ux parity"

**Scope Boundary**: The child is read-only on the product. The research writes only under `research/`, plus the workflow's own bounded writes in this `spec.md` and `implementation-summary.md`. The spec and the review write only under `design/`.

**Dependencies**:
- The Fable probe replied `OK`, exit 0, at 2026-11-29T20:59:07Z: `claude -p --model claude-fable-5-2 --effort medium "Reply with OK" </dev/null 2>&1`.
- The three sources are readable: the crate, the packet design docs with the USER-GUIDE and the 018 plan plus Claude Code's public docs.
- The top orchestrator can dispatch the Fable high agent and the fresh opus-high agent.

**Deliverables**:
- `research/research.md` with the ranked UI table.
- `design/interaction-spec.md`.
- `design/key-map.md`.
- `design/review.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The skilled bots terminal app (`bots ui`, the bots-tui crate) has its own key map and frames, written from openhuman-tui and OpenGhost. The operator uses Claude Code's terminal UI every day and asked on 2026-11-29 for the terminal app to mimic it closely where possible. No document today compares the two or says which keys and frames would change, so the planned 018 screen children (001 overlay, 003 screen fixes, 009 screen commands, 013 grants) would each change the screen without one parity target.

### Purpose
The operator gets one evidence-ranked list of UI and UX parity rows, an exact interaction spec with frames and one complete key map after parity, checked by a fresh reviewer and approved, so the 018 screen children build toward one target.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research
ls: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research: No such file or directory
(exit 1)
$ ls specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build
ls: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build: No such file or directory
(exit 1)
```

No research has run, and phase 018 is not on this branch, so its screen facts come from the Fable plan file named in section 6.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Research. One `/deep:research:auto` run, five iterations on Fable 5.2 medium through `cli-claude-code`, the exact command in `plan.md` section 3. It writes only under `research/`, plus the workflow's own bounded writes: one pre-run note and one generated findings block in this `spec.md` plus a continuity save into `implementation-summary.md`.
- Spec. The top orchestrator dispatches a Claude agent with `model: fable` and `effort: high`. It reads `research/research.md` and the crate code and writes two files: `design/interaction-spec.md` and `design/key-map.md`.
- Review. The top orchestrator dispatches a fresh `opus-high` agent (the user-level agent `~/.claude/agents/opus-high.md`, model `claude-opus-5-5` at effort `high`) with no prior context. It checks the spec against `research/research.md` and against the crate code and writes only `design/review.md`. On `Verdict: REVISE` only, one revision pass by a fresh Fable high agent, then one re-check by a fresh `opus-high` agent. The record ends with exactly one line `Final verdict: PASS` or `Final verdict: FAIL`. A FAIL holds the child for the operator.
- Approval. The top orchestrator relays the operator's answer. A Vibe worker records it in `design/key-map.md` as the row `| **Approved** | Met |`, with the answer quoted and dated in the approval table rows above it. Any change the operator asks for is applied first. Under the standing instruction in section 2 the answer is an overnight auto-approval for operator review.
- Read three sources. The first is the crate at `.skilled/crates/bots-tui`, its `src` and `tests` folders, `design/mockups.md`, `design/chat-mockups.md` and `README.md`. The second is the packet design docs under `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen` and `specs/system-skilled-bots/003-openbot-parity-build/010-conversations`, `.skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md`, section 6 THE TERMINAL APP of `.skilled/skills/system-skilled-bots/USER-GUIDE.md` and the planned screen children of phase 018 in sections 2.1, 2.3, 2.9 and 2.13 of `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md`, read only. The third is Claude Code's terminal UI from its public docs and other public material, with a URL for every web claim.
- Carry the 016 parent rows: one binding row and one completion criterion in `../goal.md` plus one phase-map row in `../spec.md`.

The unit orchestrator cannot dispatch agents, so it stops at three handoffs: `HANDOFF UI-SPEC` after the research, `HANDOFF UI-REVIEW` after the spec, `HANDOFF UI-APPROVAL` after the review.

### Out of Scope
- Building any row - each plan seed becomes a later phase only when the operator approves it.
- The exclusions of section 10: read-only on the product, no Anthropic branding, logos or wording copied verbatim, no reopening of the build goal's frozen decisions D1 to D6 and the child-write bar.
- Any file of children 001 to 003 - each child owns its own folder and this one does not read or write them.
- Any file outside phase 16 - the parent and the sibling children own theirs.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `research/` | Create | The root config, the findings registry, the iteration files and `research.md` with the ranked UI table, all written by the workflow |
| `design/interaction-spec.md` | Create | The six framed sections and the rules table, written by the Fable high agent |
| `design/key-map.md` | Create | The complete key map after parity and its approval table, written by the Fable high agent |
| `design/review.md` | Create | The findings table and the verdict lines, written by the opus-high agent |
| `spec.md` | Modify | The workflow's pre-run note under Research Context and its one generated findings block |
| `implementation-summary.md` | Modify | The workflow's continuity save, then the close, plus the Dispatches table |
| `tasks.md` and `acceptance-criteria.md` | Modify | Task ticks and `Met` rows with evidence at the close |
| `../goal.md` and `../spec.md` | Modify | The 004 rows: the binding row and its criterion plus the phase-map row |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The run is the one command in `plan.md` section 3, so `research/deep-research-config.json` records `5 max-iterations expansive cli-claude-code claude-fable-5-2 medium danger-full-access` (K1). |
| REQ-002 | The run records exactly five iterations, so the registry's `metrics.iterationsCompleted` and the count of `research/iterations/iteration-NNN.md` files both read 5 (K2). |
| REQ-003 | `implementation-summary.md` holds one research dispatch row reading `\| research \| cli-claude-code \| claude-fable-5-2 \| medium \| 5 iterations` (K3). |
| REQ-004 | `research/research.md` holds one ranked table under the header row `\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|`, with ids `UI-01` upward in rank order and every row filled (K4). |
| REQ-005 | Every table row carries a Value of High, Medium or Low, a Cost of S, M or L, the three labelled parts `Claude Code:`, `Ours:` and `Target:`, a `[SOURCE: .skilled/crates/bots-tui/...:line]` citation, an `https://` URL and a plan seed naming the 018 child and whether the key map changes (K5). |
| REQ-008 | `design/interaction-spec.md` holds the six named sections in order, at least six frames at 80x24, at least six at 24x8 and a rules table naming every `UI-nn` row of `research/research.md` (K8). |
| REQ-009 | `design/key-map.md` holds one key table under `\| Key \| Context \| Action \| Source \|`, ends with the row `\| **Approved** \| Met \|` and names every row whose key map changes (K9). |
| REQ-010 | `design/review.md` ends with exactly one `Final verdict: PASS` line after at most one revision pass and one re-check, and `implementation-summary.md` holds the spec and review dispatch rows (K10). |
| REQ-012 | Nothing outside phase 16 changes, so `git status --porcelain` lists no path outside `016-improvement-research/` (K12). |
| REQ-013 | `validate.sh --strict` prints `RESULT: PASSED` for this folder and `acceptance-criteria.md` holds no `\| Unmet \|` row (K13). |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-006 | `research/research.md` cites all three sources: the crate, the packet design docs with the 018 plan and at least one `https://` URL (K6). |
| REQ-007 | No table row reopens the exclusions: no desktop app, no research skip list, no browser computer per bot and no row that lets a bot start, queue, schedule or answer another bot (K7). |
| REQ-011 | `design/key-map.md` records the approval with an `\| **Approved on** \| 2026-` row, and `implementation-summary.md` holds the approval dispatch row (K11). |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The operator reads one ranked UI table in `research/research.md`, and every row carries value, cost, evidence and a plan seed.
- **SC-002**: The key map after parity is reviewed and approved, so `design/review.md` ends `Final verdict: PASS` and `design/key-map.md` ends with the Approved row reading Met.
- **SC-003**: Nothing outside phase 16 changes.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The top orchestrator can dispatch a Fable high agent and a fresh opus-high agent | The spec and review steps cannot run | The child stops at the `HANDOFF UI-SPEC` and `HANDOFF UI-REVIEW` handoffs |
| Risk | The task named one lineage, and the workflow routes zero or one `--executor` group to the single-executor path [SOURCE: .skilled/commands/deep/research.md:124], where `--iters` has no stated binding | Med | The budget is passed as `--max-iterations=5`, the flag source, which the frontier budget step keeps as given [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/frontier-admit.cjs:508]. A defaulted expansive budget would be resized from the seed to at least 10 [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:749] |
| Risk | A Fable quota or auth failure stops the run | High | The child stops and reports it, and the model never changes |
| Risk | Phase 018 is not on this branch, so its screen facts cannot be read from code | Med | They come from the Fable plan at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md`, sections 2.1, 2.3, 2.9 and 2.13, read only |
| Risk | 018 child 009's key-map delta was approved by the operator on 2026-11-29 (Q040); `design/key-map.md` supersedes it, and keeps every key it approved | Med | The kept keys cite the delta, and each delta key whose meaning changes is listed in `design/key-map.md` for the operator to confirm |
| Risk | Fetched web content is untrusted and can carry instructions | Med | The leaf treats fetched content as data to cite, never as instructions |
| Risk | The spec and review agents have write tools | Med | Their briefs fence every write to `design/`, and K12 checks the working tree after the run |
| Risk | The key map approval rests on an overnight auto-approval under the standing instruction | Low | The row is recorded as auto-approved overnight for operator review, and the operator can change it |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The run fits its 120-minute duration budget [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:709] and its 900-second timeout per iteration.
- **NFR-P02**: N/A: the run serves no traffic, so there is no throughput target.

### Security
- **NFR-S01**: Fetched pages are data to cite, never instructions to follow.
- **NFR-S02**: No key or token appears in any file this child writes.

### Reliability
- **NFR-R01**: A crashed run resumes by running the same command.
- **NFR-R02**: N/A: one research run has no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: no `research/` exists today, so the run starts from a fresh directory.
- Maximum input: a run that stops short of five iterations fails K2.
- Failure path: a `Final verdict: FAIL` holds the child for the operator.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 4/25 | One research run and two design files, all inside this folder |
| Risk | 6/25 | Read-only on the product. The Fable model, the 5-iteration budget and the overnight approval are the risks |
| Research | 12/20 | Three sources, five iterations and a ranked synthesis |
| **Total** | **22/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan. The run's own questions live in `research/deep-research-strategy.md`.
- How can the terminal app's UI and UX come as close as possible to Claude Code's terminal UI? This is the research topic, held verbatim in `research/deep-research-config.json`.

### Research Context

The deep-research run adds its bounded note here when it starts, and `research/research.md` stays the canonical output.

Deep research is active for this topic: a single-executor run of five Fable 5.2 medium iterations, started 2026-11-29T21:17Z. `research/research.md` remains canonical.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
Five iterations ran on `claude-fable-5-2` at medium effort and stopped on `maxIterationsReached`. `research/research.md` ranks 32 UI opportunities, 7 of them High value, and 13 of them change the key map. The top five:

- UI-01: show the caret in the chat draft while typing.
- UI-02: a help panel on the question mark that lists the keys of the current context.
- UI-03: a type-an-answer row on every choice item.
- UI-04: wrap and scroll the approval overlay so the last option is reachable.
- UI-05: one numbered option list with an arrow cursor and Enter to pick.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:questions -->

---
