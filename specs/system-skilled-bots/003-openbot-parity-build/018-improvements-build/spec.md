---
title: "Feature Specification: Phase 18: improvements-build"
description: "A phase parent with nineteen themed children that map the architecture first, then build the 57 ranked rows of the 016 synthesis and a guided setup in value order, and end with a refresh of both guides."
trigger_phrases:
  - "improvements build"
  - "phase 18 improvements build"
  - "ranked improvement rows build"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build"
    last_updated_at: "2026-11-29T20:00:00Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned nineteen themed children"
    next_safe_action: "Build 017 alone in W19. 016.004 has merged its interaction spec and key map"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-parent"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: phase-parent-spec | v2.3 -->
<!-- SPECKIT_LEVEL: 2 -->
# Feature Specification: Phase 18: improvements-build

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build` |
| **Phase** | 18 of 18 |
| **Predecessor** | `017-user-and-install-guides` |
| **Successor** | None |
| **Handoff Criteria** | All nineteen children close with every acceptance row `Met`, or `Waived` against a decision record, each merges into `system-skilled-bots` in wave order and `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $N --recursive --strict` prints `RESULT: PASSED` for this folder and every child. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The 016 research ranked 57 improvement rows across the CLI, the screen, routines, channels, records, approvals, recipes and event-driven workflows, and none of them is built. The operator decided on 2026-11-29 to build all of them in this packet, grouped into themed phases (Q039), answered the three questions the plan raised (Q040), added the two setup children (Q041) and asked for Claude Code parity in the screen (Q042).

### Purpose
Build the 016 synthesis's 57 ranked rows and a guided setup as themed phases, and leave both guides describing the result.

> **Phase-parent note:** This `spec.md` and `goal.md` are the only authored documents at the parent level. The plan, tasks, acceptance criteria and continuity of each phase live in the nineteen child folders listed in the Phase Documentation Map below.
<!-- /ANCHOR:problem -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- An architecture map of the whole system first, in child 017, which every later child keeps current
- A guided `bots channel setup <channel>`, in child 018, that installs tools after a typed yes, ships the app configs, walks the secrets, the probe and the link, and installs the listener job
- A guided first-run `bots setup`, in child 019, with a check form, an undo and a pointer from `/doctor:install`
- All 57 rows of `016-improvement-research/003-synthesis-and-peer-review/research/research.md`, each in exactly one child's rows table
- A clean rename of the hub's author mode to `create` first, in child 015, so every later child writes the new paths
- A standing grant of one bot and one action kind that always expires, in child 013, by the operator's answer
- The Claude Code parity key map and interaction spec of `016-improvement-research/004-claude-code-ui-parity`, which the screen children 001, 003, 009 and 013 build to once the operator approves it (Q042)
- A last child that refreshes both guides for everything the others built

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot. The child-write bar stays, and every new write verb joins it
- A fifth hub mode. WF-06 closes `Waived` against Q040, and child 015 renames the author mode instead
- A public bind for the event intake. It listens on 127.0.0.1 only
- The desktop app, a research skip list and a browser computer per bot, which the parent goal's D6 keeps out

### Files to Change

| File Path | Change Type | Phase | Description |
|-----------|-------------|-------|-------------|
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Create/Modify | 017, then 001 to 015, 018 and 019, with 016 checking it | The architecture map, kept current by each child that changes a connection |
| `.skilled/commands/bots/` and `.skilled/skills/system-skilled-bots/skilled-bot-creation/` | Move/Modify | 015, 005 | The author mode, command and packet renamed to `create`, then the recipe input, then the packet and mode id to `skilled-bot-creation` |
| `.skilled/skills/system-skilled-bots/` hub routing files and `.skilled/skills/system-skilled-advisor/runtime/` corpus, bridges and baseline | Modify | 015, 005 | The renamed mode and the workflow, loop, recipe and trigger aliases |
| `.skilled/bin/bots.cjs` | Modify | 002, 004, 006 to 013, 018, 019 | New verbs and lines, one owner at a time |
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`, `channel-setup.ts`, `host-tools.ts` and `first-run-setup.ts` | Create | 018, 019 | The setup engine, the channel steps, the host tools and the first-run steps |
| `.skilled/skills/system-skilled-bots/assets/channels/` and `scripts/setup-bootstrap.cjs` | Create | 018, 019 | The shipped app configs and step sheets, and the dependency-free first stage |
| `.skilled/commands/doctor/bots.md`, `install.md`, `_routes.yaml`, their `assets/` and `scripts/tests/doctor-install-contract.test.cjs` | Modify | 019 | Step 6 of `/doctor:install` and the check leg of `/doctor:bots` |
| `.skilled/skills/system-skilled-bots/runtime/lib/` and `runtime/tests/` | Create/Modify | 001, 002, 004, 006 to 014, 018 and 019 | The modules and their row-named tests |
| `.skilled/crates/bots-tui/` | Modify | 001, 003, 004, 007, 009, 013, 019 | The screen changes, one crate unit at a time |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` and `scripts/fixtures/` | Modify | 006, 011, 014 | The `workflow.*` checks and their defect fixtures |
| `.skilled/skills/system-skilled-bots/assets/recipes/` | Create | 005, 010, 019 | The recipe gallery and the worked ClickUp case |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/` | Modify | 001, 002, 004, 006 to 014, 018, 019 | The contract pages each change touches |
| `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md` and `USER-GUIDE.md` | Modify | 015, 016 | The rename, then the refresh for everything 018 built |
| `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/scenario-inventory.md` | Modify | 016 | The Verdict column matched to `results.csv` |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:phase-map -->
## PHASE DOCUMENTATION MAP

> This spec uses phased decomposition. Each phase is an independently executable child spec folder. All implementation details (plan, tasks, checklist, decisions, continuity) live inside the phase children.

| Phase | Folder | Focus | Status |
|-------|--------|-------|--------|
| 1 | 001-trust-gates/ | Only a roster actor starts a run from a chat, event text reaches a bot as untrusted data and the approval overlay shows the whole question. Rows IO-02, WF-01 and IO-01, and the parity rows UI-05, UI-03 and UI-04 | Complete |
| 2 | 002-cli-clarity/ | A checker refusal names its invariant, a `--json` failure is one object, the Skilled tree is remembered and a failed read is told from an empty list. Rows IO-04, IO-05, IO-17, IO-09, IO-26 and IO-07 | Complete |
| 3 | 003-screen-fixes/ | The eleven deferred screen findings. Rows IO-06, IO-16 and IO-32, and sixteen parity rows | Complete |
| 4 | 004-routine-clock/ | Next fire, last run, missed slots, one failure notice per streak and a schedule preview. Rows IO-03, IO-11, IO-08, IO-18, IO-21 and IO-24 | Complete |
| 5 | 005-recipe-gallery/ | Five recipes, a create route that starts from one and a gate that keeps them valid. Rows WF-02, WF-04, WF-12 and WF-13 | Complete |
| 6 | 006-declared-workflows/ | The workflow file, its steps and the event start, checked by the one checker. Rows WF-05, WF-07, WF-03, WF-08 and WF-19 | Complete |
| 7 | 007-channel-health/ | Kept-alive listeners with health, and the channel signals an operator lacks. Rows IO-13, IO-20, IO-10, IO-19 and IO-35 | Complete |
| 8 | 008-record-provenance/ | Records name their surface, run, event and workflow, and runs and lost events get a verb. Rows IO-14, IO-15, WF-11, IO-22, IO-23, WF-14 and IO-34 | Complete |
| 9 | 009-screen-commands/ | Palette verbs, list filters, a first-run page and a conversation picker. Rows IO-12, IO-25, IO-30 and IO-33, and eleven parity rows | Complete |
| 10 | 010-event-intake/ | An operator-side loopback intake for ClickUp, GitHub and Linear events. Rows WF-09 and WF-18 | Complete |
| 11 | 011-declared-chain/ | The drain follows an approved chain under a stored hash and a step cap. Row WF-10 | Complete |
| 12 | 012-channel-messages/ | The WhatsApp window, prompts edited in place and one Slack thread per run. Rows IO-28, IO-27 and IO-38 | Complete |
| 13 | 013-grants-and-skills/ | An approved skill lands as a skill, and a bot-plus-kind grant that always expires. Rows IO-29 and IO-31, and the parity row UI-30 | Complete |
| 14 | 014-trigger-extensions/ | A poll cursor, a reconcile leg under one key and several cron starts. Rows WF-15, WF-17 and IO-37 | Complete |
| 15 | 015-create-mode-rename/ | The author mode becomes `create` by a clean rename, and WF-06 closes `Waived`. A second pass gives each mode packet and its mode id one `skilled-bot-` name, such as `skilled-bot-creation`. Row WF-06 | Complete |
| 16 | 016-guide-refresh/ | Both guides describe what 018 built. Rows WF-20 and IO-36 | Complete |
| 17 | 017-architecture-map/ | The whole system and how its parts connect, as built and as planned, in `ARCHITECTURE.md` and one HTML map. It builds first. Rows MAP-01 and MAP-02 | Complete |
| 18 | 018-channel-setup/ | A guided `bots channel setup <channel>` that installs tools after a typed yes, ships the app configs, walks the secrets, the probe and the link, and installs the listener, daemon and tunnel jobs. Rows CS-01 to CS-11 | Complete |
| 19 | 019-first-run-setup/ | A guided `bots setup` that puts skilled bots to work in a repo, with `--check`, `--remove` and a pointer from `/doctor:install`. Rows FS-01 to FS-11 | Complete |

### Phase Transition Rules

- Each phase MUST pass `.skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh` independently before the next phase begins
- Parent spec tracks aggregate progress via this map
- Use `/speckit:resume [parent-folder]/[NNN-phase]/` to resume a specific phase
- Run `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $N --recursive` on parent to validate all phases as integrated unit
- Children build in the wave order below, not in number order. 017 builds first, alone in W19, because every later child keeps its map current. 015 builds next, in W20, because every later child writes `skilled-bot-creation/` paths. From W22 on a child opens once every child it needs by behaviour has merged. A child it only shares a file with gates that file, in the order `../spec.md` BUILD ORCHESTRATION gives
- The screen children 001, 003, 009 and 013 start only once the parity key map of `016-improvement-research/004-claude-code-ui-parity` reads `| **Approved** | Met |`, and build to its interaction spec. It does, by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is"). Section 8 of `016.004`'s `design/interaction-spec.md` gives 001 UI-05, UI-03 and UI-04, 003 sixteen rows, 009 eleven rows and 013 UI-30. UI-31 stays unowned until an 018 child owns the steps field of the Activity payload
- 017 starts only once `016-improvement-research/004-claude-code-ui-parity` has merged its `design/interaction-spec.md` and `design/key-map.md`, because its writer reads both. W19's wait on 016.004 is met: it merged as `7abc37ddf0d`.
- The waves keep the crate order section 8 of that spec needs: 001 (W20) before 003 (W21), 009 (W23) and 013 (W24), and 003 before 009, because UI-18 needs UI-06. 009 lists 018.003 in its Depends on, so a later wave move cannot break the order
- No two live workers ever write the same file, across every child of a wave. A file with several owners has one at a time, from that owner's first write until it merges

### Build order

| Wave | Units | Workers |
|---|---|---|
| W19 | 018.017 architecture map, alone | 2 |
| W20 | 018.015 at 3, 018.001 at 3 | 6 |
| W21 | 018.002 at 3, 018.003 at 2, 018.005 at 4 | 9 |
| W22 | 018.006 at 3, 018.004 at 4, 018.007 at 4, 018.008 at 4 | 15 |
| W23 | 018.009 at 2, 018.018 at 4 | 6 |
| W24 | 018.010 at 4, 018.011 at 3, 018.012 at 3, 018.013 at 3 | 13 |
| W25 | 018.014 at 3, 018.019 at 4 | 7 |
| W26 | 018.016 at 3 | 3 |

Eight waves. The largest is W22 at 15 workers, the operator's cap, so the bound for 018 is 15. W24 names 13. W19's architecture files are written by Fable 5.2 high and reviewed by Opus high, which the top orchestrator dispatches. Its 2 Vibe workers write only the link lines. Inside W20, 018.001's Z1 starts only after 018.015 has merged, because both write feature catalog, playbook and `runtime/lib/README.md` pages. Inside W21, 018.003's Z1 and Z5 start only after 018.002 has merged, and 018.005's only after 018.003 has merged, because their Z1 and Z5 write the same catalog, reference, contract and architecture pages. From W22 on, the units of a wave run at once. Each builds the tasks whose files are free, then waits at its surface stop for `bots.cjs`, the contract pages, Z1 and Z5, which pass from one unit to the next in the surface order of `../spec.md` BUILD ORCHESTRATION.

### Phase Handoff Criteria

A row gates the start of a child in its To cell only where `../spec.md` BUILD ORCHESTRATION lists that child as waiting for the From child. For every other pair the row gates the files the two share, and the From child merges first.

| From | To | Criteria | Verification |
|------|-----|----------|--------------|
| 017-architecture-map | every other child | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 017-architecture-map/acceptance-criteria.md` prints nothing |
| 015-create-mode-rename | 005-recipe-gallery, 019-first-run-setup and 016-guide-refresh | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 015-create-mode-rename/acceptance-criteria.md` prints nothing |
| 001-trust-gates | 003-screen-fixes, 006-declared-workflows, 007-channel-health, 010-event-intake, 013-grants-and-skills and 018-channel-setup | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 001-trust-gates/acceptance-criteria.md` prints nothing |
| 002-cli-clarity | 004-routine-clock, 006-declared-workflows, 007-channel-health, 018-channel-setup and 019-first-run-setup | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 002-cli-clarity/acceptance-criteria.md` prints nothing |
| 003-screen-fixes | 004-routine-clock and 009-screen-commands | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 003-screen-fixes/acceptance-criteria.md` prints nothing |
| 005-recipe-gallery | 006-declared-workflows and 019-first-run-setup | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 005-recipe-gallery/acceptance-criteria.md` prints nothing |
| 006-declared-workflows | 004-routine-clock, 010-event-intake, 011-declared-chain and 019-first-run-setup | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 006-declared-workflows/acceptance-criteria.md` prints nothing |
| 004-routine-clock | 007-channel-health and 008-record-provenance | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 004-routine-clock/acceptance-criteria.md` prints nothing |
| 007-channel-health | 008-record-provenance, 009-screen-commands, 010-event-intake, 012-channel-messages and 018-channel-setup | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 007-channel-health/acceptance-criteria.md` prints nothing |
| 008-record-provenance | 009-screen-commands, 010-event-intake, 011-declared-chain, 012-channel-messages and 013-grants-and-skills | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 008-record-provenance/acceptance-criteria.md` prints nothing |
| 009-screen-commands | 010-event-intake, 013-grants-and-skills and 019-first-run-setup | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 009-screen-commands/acceptance-criteria.md` prints nothing |
| 010-event-intake | 011-declared-chain and 014-trigger-extensions | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 010-event-intake/acceptance-criteria.md` prints nothing |
| 011-declared-chain | 012-channel-messages and 014-trigger-extensions | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 011-declared-chain/acceptance-criteria.md` prints nothing |
| 012-channel-messages | 013-grants-and-skills and 018-channel-setup | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 012-channel-messages/acceptance-criteria.md` prints nothing |
| 013-grants-and-skills | 014-trigger-extensions and 018-channel-setup | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 013-grants-and-skills/acceptance-criteria.md` prints nothing |
| 014-trigger-extensions | 018-channel-setup | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 014-trigger-extensions/acceptance-criteria.md` prints nothing |
| 018-channel-setup | 019-first-run-setup | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots` | `rg -c '\| Unmet \|' 018-channel-setup/acceptance-criteria.md` prints nothing |
| 019-first-run-setup | 016-guide-refresh | Every acceptance row reads `Met`, or `Waived` against a decision record, and the child has merged into `system-skilled-bots`, and every child 001 to 015, 017 and 018 has merged | `rg -c '\| Unmet \|' 019-first-run-setup/acceptance-criteria.md` prints nothing |
<!-- /ANCHOR:phase-map -->

---

<!-- ANCHOR:questions -->
## 4. OPEN QUESTIONS

- None block the plan.
- Child 013's grant verbs `bots grants list` and `bots grants revoke`, the flag `--expires`, the refusals `grant-expiry-required` and `grant-expiry-over-cap` and the 24-hour cap are the orchestrator's defaults, not the operator's, and are revisable. The grant is a numbered option in the approval prompt the parity interaction spec defines (Q042).
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Phase children**: the nineteen `[0-9][0-9][0-9]-*/` folders beside this file
- **Parent Spec**: `../spec.md`
- **Parent Goal**: `../goal.md`, whose row for this phase binds this folder's `goal.md`
- **Decisions**: Q039 to Q042 in `../decision-record.md`
- **Research**: `../016-improvement-research/003-synthesis-and-peer-review/research/research.md`
