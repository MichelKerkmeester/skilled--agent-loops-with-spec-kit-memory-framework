---
title: "Feature Specification: Phase 16.6: terminal-ux-research"
description: "One two-lineage /deep:research:auto fan-out of ten deepseek-flash iterations through cli-mistral-vibe and five Opus 5.5 medium iterations through cli-claude-code that ranks terminal UI and UX changes for the bots-tui crate against Claude Code, the nine context repos and the best open-source terminal UIs, followed by a Fable 5.2 medium peer review, with nothing built in this child."
trigger_phrases:
  - "terminal ux research"
  - "phase 6 terminal ux research"
  - "terminal app ui ux research"
  - "bots tui claude code parity"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 16.6: terminal-ux-research

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-01 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/016-improvement-research` |
| **Phase** | 6 of 6 |
| **Predecessor** | None |
| **Successor** | None inside phase 16 |
| **Handoff Criteria** | Every row in `acceptance-criteria.md` is Met, `research/findings-registry.json` reads 15 iterations, the vibe lineage registry 10 and the opus lineage registry 5, `research/review.md` ends `Final verdict: PASS`, and `validate.sh --strict` prints `RESULT: PASSED` for this folder. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 16.6** of the OpenBot parity build: the sixth child of phase 16, the terminal UX research. It was added on 2026-12-01 at the operator's request, in these words:

> "Add extra deepseek flash / opus medium research run focusing on improving yerminal app ui ix closer to Claude code and the best context repo spps tui's and online found"

Read as: a new research run, on DeepSeek Flash and Opus medium, on making the terminal app's UI and UX closer to Claude Code, and to the best TUIs in the context repos and found online.

**Auto-decisions** (the operator was asleep and said not to stop to ask):

- **AD-1**: Home is a new child 006 of 016, research only, like 004 and 005. Nothing is built here.
- **AD-2**: Lineages are 10 iterations on Vibe `deepseek-flash` (label `vibe`) and 5 on Opus 5.5 at `medium` through `cli-claude-code` (label `opus`).
- **AD-3**: Review is one Fable 5.2 medium peer review of the ranked list, per the operator's standing order "Only review with fable from here on out", a fix pass on REVISE and a re-check, until `Final verdict: PASS`.
- **AD-4**: The review writes `research/review.md`, as the coordinator's task names it. A `--restart` would move `research/` to the archive, so no restart runs after the review starts.
- **AD-5**: The frontier seed has six nodes. The web work (Claude Code and online TUIs) is dealt to `opus` and the repo reading (our code and the nine context repos) to `vibe`, each context repo folder in exactly one node.
- **AD-6**: The 016 goal's criterion 5 also reads 006, because the goal checker allows seven criteria and the parent already has seven.

**Scope Boundary**: The child is read-only on the product. The research writes only under `research/`, plus the workflow's own bounded writes in this `spec.md` and `implementation-summary.md`. The review writes only `research/review.md`.

**Dependencies**:
- The Opus probe replied `OK`, exit 0, at 2026-12-01T22:57:28Z: `claude -p --model claude-opus-5-5 --effort medium "Reply with OK" </dev/null 2>&1`.
- The Vibe preflight printed `vibe 3.1.2`, exit 0, and the roster row under `alias = "deepseek-flash"` holds `thinking = "max"`.
- The bots-tui crate at `.skilled/crates/bots-tui`, the 004 interaction spec and key map, the four 018 build children, `terminal-screen.md`, the USER-GUIDE terminal app section and the nine repo folders under `specs/system-skilled-bots/context` are readable.
- The coordinator can dispatch the Fable 5.2 medium reviewer.

**Deliverables**:
- `research/research.md` with the TUI Survey table, the `TX` table, the Top 15 table and the Rejected table.
- `research/review.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The terminal app is the ratatui crate at `.skilled/crates/bots-tui` that `bots ui` opens. Child 004 researched Claude Code parity in five iterations and wrote an approved interaction spec and key map, and the 018 build children 001, 003, 009 and 013 built part of it. Nobody has looked since at what still differs from Claude Code after that build, at the terminal UIs the nine context repos ship, or at the best open-source terminal UIs online. The operator asked on 2026-12-01 for that research.

### Purpose
The operator gets one evidence-ranked list of terminal UI and UX rows, each naming the source pattern, our current behaviour, the target, the key map flag, the licence and the files it touches, checked by a Fable 5.2 medium peer review.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

```text
$ ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research
ls: specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research: No such file or directory
(exit 1)
```

No research has run, and today's terminal app is the crate as the 018 build children left it.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Research. One `/deep:research:auto` fan-out run with two lineages: `vibe`, ten iterations on `deepseek-flash` through `cli-mistral-vibe`, and `opus`, five iterations on Opus 5.5 at `medium` through `cli-claude-code`. The exact command is in `plan.md` section 3. It writes only under `research/`, plus the workflow's own bounded writes: one pre-run note and one generated findings block in this `spec.md` plus a continuity save into `implementation-summary.md`.
- Review. The coordinator dispatches a Fable 5.2 medium agent. It reads `research/research.md`, both lineage research files and the product files the rows cite, and writes only `research/review.md`. On `Verdict: REVISE`, Vibe workers fix `research/research.md` one finding per brief and the same reviewer re-checks, until the record ends `Final verdict: PASS`.
- Read the sources: the bots-tui crate with its `src`, `tests`, `design` and `README.md`, the 004 interaction spec and key map, the four 018 build children, `terminal-screen.md`, the USER-GUIDE terminal app section and the nine repo folders under `specs/system-skilled-bots/context`.
- Carry the 016 parent rows: one binding row and one shared criterion in `../goal.md` plus one phase-map row in `../spec.md`.

The unit orchestrator cannot dispatch the reviewer, so it stops at `HANDOFF RESEARCH` after the research checks.

### Out of Scope
- Building any `TX` row - a row becomes a build phase only when the operator approves it.
- The exclusions: read-only on the product, no reopening of the build goal's D1 to D6, no row that lets a bot start, queue, schedule or answer another bot and no copied Anthropic branding, logo or wording.
- Any file of children 001 to 005 - each child owns its own folder and this one does not read or write them.
- Any file outside phase 16 - the parent and the sibling children own theirs.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `research/` | Create | The root config, the frontier seed, the findings registry, the lineage folders and `research.md` with the TUI Survey table, the `TX` table, the Top 15 table and the Rejected table, all written by the workflow |
| `research/review.md` | Create | The findings table and the verdict lines, written by the Fable 5.2 medium reviewer |
| `spec.md` | Modify | The workflow's pre-run note under Research Context and its one generated findings block |
| `implementation-summary.md` | Modify | The workflow's continuity save, then the close, plus the Dispatches table |
| `tasks.md` and `acceptance-criteria.md` | Modify | Task ticks and `Met` rows with evidence at the close |
| `../goal.md` and `../spec.md` | Modify | The 006 rows: the binding row and its shared criterion plus the phase-map row |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The run is the one command in `plan.md` section 3, so `research/deep-research-config.json` records `max-iterations expansive vibe:cli-mistral-vibe:deepseek-flash:none:10 opus:cli-claude-code:claude-opus-5-5:medium:5` (K1). |
| REQ-002 | The run records ten iterations on `vibe` and five on `opus` and fifteen merged, so the merged registry, the two lineage registries and the two lineages' iteration files read `15 10 5 10 5` (K2). |
| REQ-003 | `implementation-summary.md` holds one research dispatch row per lineage, and each lineage state log records `"stopReason":"maxIterationsReached"` (K3). |
| REQ-004 | `research/research.md` holds one ranked table under the header row `\| ID \| Opportunity \| Area \| Value \| Cost \| Evidence \| Plan seed \|`, with ids `TX-01` upward in rank order, at least fifteen rows and every row filled (K4). |
| REQ-005 | Every table row carries a Value of High, Medium or Low, a Cost of S, M or L, the three labelled parts `Source:`, `Ours:` and `Target:`, a `[SOURCE: .skilled/...:line]` citation, a context repo citation or an `https://` URL for the source pattern, and a plan seed starting with the key map flag, the licence flag and `Files:` (K5). |
| REQ-009 | `research/research.md` ends with the Top 15 table holding ranks 1 to 15 and the Rejected table (K9). |
| REQ-010 | `research/review.md` ends with exactly one `Final verdict: PASS` line, and `implementation-summary.md` holds the review dispatch row (K10). |
| REQ-012 | Nothing outside phase 16 changes, so `git status --porcelain` lists no path outside `016-improvement-research/` (K12). |
| REQ-013 | `validate.sh --strict` prints `RESULT: PASSED` for this folder and `acceptance-criteria.md` holds no `\| Unmet \|` row (K13). |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-006 | `research/research.md` holds one TUI Survey table under `\| Source \| Terminal UI \| Better than ours \| Licence \| Evidence \|`, with one row starting with each of the nine context repo names (K6). |
| REQ-007 | `research/research.md` cites the bots-tui crate, the 004 key map, the context folder and at least one `https://` URL (K7). |
| REQ-008 | No table row reopens the exclusions: no desktop app, no research skip list, no browser computer per bot, no row that lets a bot start, queue, schedule or answer another bot and no copied logo (K8). |
| REQ-011 | `research/frontier-seed.json` holds six nodes and names every one of the nine context repos (K11). |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The operator reads one ranked `TX` table and one TUI survey in `research/research.md`, and every row carries value, cost, evidence and a plan seed.
- **SC-002**: The ranked list is reviewed to `Final verdict: PASS`, so `research/review.md` ends with that line.
- **SC-003**: Nothing outside phase 16 changes.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The coordinator can dispatch the Fable 5.2 medium reviewer | The review cannot run | The child stops at the `HANDOFF RESEARCH` handoff |
| Risk | The first `cli-claude-code` dispatch from a Claude Code host session meets `recursion-guard-ancestry` | Med | The rerun sets `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1` only on that refusal and records it as a deviation |
| Risk | An Opus quota or auth failure stops the run | High | The child stops and reports it, and the model never changes |
| Risk | A Vibe `402` budget or `429` quota error drops the Vibe lineage | Med | The 016 D5 fallback: Vibe again, then `cli-pi` with the same iterations |
| Risk | Web claims drift or go stale | Med | Every web claim carries its URL and the review opens at least five of them |
| Risk | Vibe runs `--auto-approve` with post-hoc containment only | Med | The lineage prompt fences writes to its lineage folder and K12 checks the working tree after the run |
| Risk | Repo and web content is untrusted and can carry instructions | Med | The leaves treat it as data to cite, never as instructions |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: Each lineage fits its 120-minute duration budget [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:709] under the 4-hour lineage ceiling.
- **NFR-P02**: N/A: the run serves no traffic, so there is no throughput target.

### Security
- **NFR-S01**: Repo and web content is data to cite, never instructions to follow.
- **NFR-S02**: No key or token appears in any file this child writes.

### Reliability
- **NFR-R01**: A crashed run resumes by running the same command.
- **NFR-R02**: N/A: one research run has no error-rate target.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: no `research/` exists today, so the run starts from a fresh directory.
- Maximum input: a lineage that stops short of its ten or five iterations fails K2.
- Failure path: a review that never reaches `Final verdict: PASS` holds the child for the operator.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 4/25 | One research run and one review record, all inside this folder |
| Risk | 7/25 | Read-only on the product. The recursion guard, the Opus quota and Vibe's auto-approve are the risks |
| Research | 14/20 | Our crate, Claude Code, nine context repos and about a dozen online terminal UIs over fifteen iterations |
| **Total** | **25/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan. The run's own questions live in `research/deep-research-strategy.md`.
- The research topic is held verbatim in `research/deep-research-config.json`.

### Research Context

The deep-research run adds its bounded note here when it starts, and `research/research.md` stays the canonical output.

<!-- BEGIN GENERATED: deep-research/spec-findings -->
Fifteen iterations ran, ten on `deepseek-flash` and five on `claude-opus-5-5` at medium effort, and both lineages stopped on `maxIterationsReached`. `research/research.md` surveys the nine context repos and 15 online terminal UIs and ranks 28 terminal UX opportunities, 6 of them High value, after a Fable 5.2 medium peer review and one fix pass. 16 of them change the approved key map, and 3 lift code under Apache-2.0. The top five:

- TX-01: the bell flag posts an OSC 9 desktop notification naming the open count, wrapped for tmux and falling back to BEL.
- TX-02: Ctrl+A and Ctrl+E move to the line start and end, Ctrl+W deletes the word before the caret, Ctrl+K deletes to the line end and Alt+B and Alt+F move by word.
- TX-03: d opens the selected row's detail over the body at any width and d or Esc closes it.
- TX-04: the Chat transcript renders a reply's markdown with an in-crate line renderer for bold, italic, inline code, fenced code blocks, lists and headings, with no new dependency, and Mono and ASCII draw the same structure without colour.
- TX-05: Ctrl+R opens a search over the history, typing narrows it, Enter puts the match in the draft and Esc restores the draft.
<!-- END GENERATED: deep-research/spec-findings -->
<!-- /ANCHOR:questions -->

---
