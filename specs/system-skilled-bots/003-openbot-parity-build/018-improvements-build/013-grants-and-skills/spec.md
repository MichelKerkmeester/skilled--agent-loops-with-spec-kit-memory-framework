---
title: "Feature Specification: Phase 13: grants-and-skills"
description: "An approved skill lands as a loadable skill, and the operator can give one bot a standing grant for one action kind that always expires and can be listed and revoked."
trigger_phrases:
  - "grants and skills"
  - "phase 13 grants and skills"
  - "approvals that stick"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 13: grants-and-skills

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

An approved skill proposal does not land as a skill, and the operator has no bounded standing grant for one bot and one action kind. This phase installs the confirmed draft under the skills folder inside the 16 KiB budget and adds a grant store with an expiry, a list verb and a revoke verb. The first goal criterion proves that each row has a named test that passes and that the decision record carries its `**Scope**` row.

**Key Decisions**:
- D1: Draft lands, loader reads it
- D2: Record quotes the Q040 answer
- D3: One bot, one kind, 24-hour cap
- D4: Grant store, verbs, the grant row with its confirm line

**Critical Dependencies**: `018.017` `017-architecture-map`, `018.001` `001-trust-gates` and `016.004` `004-claude-code-ui-parity`, all met, and `018.008` `008-record-provenance`, whose `surface` field and `answer.ts` this child extends. `018.009` `009-screen-commands` and `018.012` `012-channel-messages` are file order only: `018.009` gates the crate task and both gate `bots.cjs`. `018.011` `011-declared-chain` is file order only on `state-root.ts` and gates T004

---
<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 13 of 19 |
| **Predecessor** | `012-channel-messages` |
| **Successor** | `014-trigger-extensions` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 13** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: Approvals that stick: an approved skill lands as a skill, and the operator can give one bot a standing grant for one action kind that always expires. Rows IO-29 and IO-31, and the parity row UI-30.

**Dependencies**:
- `018.017` `017-architecture-map`, in wave W19.
- `018.001` `001-trust-gates`, in wave W20.
- `018.008` `008-record-provenance`, in wave W25.
- `018.009` `009-screen-commands`: file order only, on the crate's `keys.rs`, `state.rs`, `cli.rs` and `view/overlay.rs`, and `.skilled/bin/bots.cjs`. This child's edits there wait for its merge, which parks T006 and the `bots.cjs` briefs of T003 and T005. Nothing else waits.
- `018.012` `012-channel-messages`: file order only, on `.skilled/bin/bots.cjs`, `contracts/records.md` and `contracts/refusals.md`. This child's edits there wait for its merge, which parks the `bots.cjs` briefs of T003 and T005, and T007. Nothing else waits.
- `016.004` `004-claude-code-ui-parity`, the approved Claude Code parity key map and interaction spec, which this child's screen work follows. It merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is").
- The IO-31 answer is recorded: "Bot + kind, with expiry", decision Q040.

**Deliverables**:
- The runtime library: `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts`, `skills.ts`, `answer.ts`, `approval-ladder.ts`, `needs-you.ts`, `runner.ts`, `state-root.ts` and `.skilled/bin/bots.cjs`.
- The screen crate: `.skilled/crates/bots-tui/src/keys.rs`, `src/state.rs`, `src/model.rs`, `src/cli.rs`, `src/view/overlay.rs` and `tests/answer_flow.rs`.
- The tests `skill-proposal`, `answer` and `approval-ladder`.
- The contracts `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` and `refusals.md`.
- The decision record `decision-record.md` in this folder.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An approved skill proposal does not land as a skill. The confirmed draft is not installed under the skills folder, nothing checks that it loads inside the byte budget, and the draft is seeded with a stub line instead of the run's steps. An operator also has no bounded standing grant: no way to give one bot one action kind with an expiry, and no way to list or revoke it.

### Purpose
An approved skill lands as a loadable skill, and the operator can give one bot a standing grant for one action kind that always expires and can be listed and revoked.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ node $B answer x yes --scope always 2>&1 | head -1
bots: grant-scope-unsupported: stored approval rules are not supported, answer with --scope once or --scope deny
$ sed -n 204p $P/006-approval-grants/spec.md | rg -o "Bot plus kind is too wide"
Bot plus kind is too wide
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- IO-29: Make an approved skill proposal land as a skill: install the confirmed draft under the skills folder, check that it loads inside the byte budget, and seed the draft with the run's steps instead of a stub line
- IO-31: A bounded standing grant: one action kind, one bot, an expiry, given and revoked by the operator
- UI-30: the standing grant as row 2 of the prompt's numbered list, with a confirm line and no letter key, as section 8 step 4 of `016.004`'s `design/interaction-spec.md` assigns it

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| IO-29 | Make an approved skill proposal land as a skill: install the confirmed draft under the skills folder, check that it loads inside the byte budget, and seed the draft with the run's steps instead of a stub line | Medium | M | 39 |
| IO-31 | A bounded standing grant: one action kind, one bot, an expiry, given and revoked by the operator | Medium | L | 46 |

### UI rows

The parity row this child builds, step 4 of section 8 of `016.004`'s `design/interaction-spec.md`. It builds on the list of UI-05 and the view of UI-04, which 018.001 lands. Its rule is in section 7 of that file and its keys in `016.004`'s `design/key-map.md`.

| Row | Rule | Key map | Files |
|-----|------|---------|-------|
| UI-30 | Row 2, `Approve and stop asking for <kind> from <bot> until <time>`, opens a confirm line. It has no letter key and is never drawn on a choice item | New confirm mode in `overlay` with `Enter` and `Esc`. No letter key | `keys.rs`, `state.rs`, `model.rs` and `view/overlay.rs` |

### Decisions

| D | Decision |
|---|---|
| D1 | On approval the draft is written to its skill folder, the loader reads it, and an over-budget draft is refused by name. The draft body holds the run's recorded steps |
| D2 | IO-31 opens with a decision record that T001 writes from the recorded answer, "Bot + kind, with expiry" (Q040). It does not ask the operator again. The answer overrides the scope `006-approval-grants/spec.md:204` recorded as too wide |
| D3 | A grant covers one bot and one action kind, for any target. Every grant carries an expiry, and there is no grant without one. The cap is 24 hours. The cap is the orchestrator's default, not the operator's, so the record marks it revisable |
| D4 | A grant store under the state root, a ladder rung that reads it, `bots answer <item-id> <text> --scope always --expires <hours>` to give one, `bots grants list [--json]` and `bots grants revoke <grant-id>`, both refused inside a bot run, and the grant as row 2 of the approval prompt's numbered list, which names the kind, the bot and the expiry and opens a confirm line, with no letter key, as UI-30 of the parity interaction spec of `016.004` lays out. These names and the refusals `grant-expiry-required` and `grant-expiry-over-cap` are the orchestrator's defaults, revisable in the record |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- A grant with no expiry, which D3 bars: there is no grant without one
- Asking the operator again about the IO-31 scope, which D2 bars: it does not ask the operator again

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/skill-proposal.ts` | Modify | The draft is written to its skill folder and an over-budget draft is refused by name (D1) |
| `.skilled/skills/system-skilled-bots/runtime/lib/skills.ts` | Modify | The loader reads the installed skill within 16 KiB (REQ-001) |
| `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts` | Modify | `--scope always --expires <hours>` gives a grant, and no grant exists without an expiry (D4, REQ-005) |
| `.skilled/skills/system-skilled-bots/runtime/lib/approval-ladder.ts` | Modify | A ladder rung reads the grant store, so a live grant stops the next item asking (D4, REQ-004) |
| `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts` | Modify | The ladder rung reads the grant store before an item asks (D4) |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Modify | The run asks the ladder before it writes a needs-you item, so a live grant stops the item asking (D4) |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | Modify | A grant store under the state root (D4) |
| `.skilled/bin/bots.cjs` | Modify | `bots grants list [--json]` and `bots grants revoke <grant-id>`, both refused inside a bot run (D4, REQ-007) |
| `.skilled/crates/bots-tui/src/keys.rs` | Modify | The confirm mode of the grant row, with no letter key (D4, UI-30) |
| `.skilled/crates/bots-tui/src/state.rs` | Modify | The confirm line of the grant row and the row a digit or `Enter` picks (UI-30) |
| `.skilled/crates/bots-tui/src/model.rs` | Modify | Reads the grant an item carries (UI-30) |
| `.skilled/crates/bots-tui/src/cli.rs` | Modify | The answer call carries `--scope always --expires <hours>` (D4, UI-30) |
| `.skilled/crates/bots-tui/src/view/overlay.rs` | Modify | The grant row and its confirm line, naming the kind, the bot and the expiry (D4, REQ-008, REQ-009) |
| `.skilled/crates/bots-tui/tests/answer_flow.rs` | Modify | The crate tests for the grant row (REQ-008, REQ-009) |
| `.skilled/skills/system-skilled-bots/runtime/tests/skill-proposal.vitest.ts`, `answer.vitest.ts` and `approval-ladder.vitest.ts` | Modify | The row tests for REQ-001, REQ-002, REQ-004, REQ-005 and REQ-006 |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Modify | The grant record |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Modify | `grant-expiry-required` and `grant-expiry-over-cap` (D4) |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills/decision-record.md` | Create | The IO-31 decision record T001 writes from the recorded answer (D2, REQ-003) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | IO-29 | An approved proposal leaves a skill file the loader reads within 16 KiB | `vt skill-proposal.vitest.ts IO-29` prints `1` |
| REQ-002 | IO-29 | An over-budget draft is refused by name and writes nothing | `vt skill-proposal.vitest.ts "IO-29 budget"` prints `1` |
| REQ-003 | IO-31 | The decision record quotes the answer and names the scope, the 24-hour cap and the orchestrator's defaults | `rg -c -i '^\| \*\*Scope\*\* \|' $F/decision-record.md` prints `1` |
| REQ-004 | IO-31 | A one-hour `send` grant for one bot stops that bot's next `send` item from asking, and the one after expiry asks | `vt approval-ladder.vitest.ts IO-31` prints `1` |
| REQ-005 | IO-31 | No grant exists without an expiry: `--scope always` with no `--expires` is refused `grant-expiry-required`, and `--expires 25` is refused `grant-expiry-over-cap` | `vt answer.vitest.ts "IO-31 expiry"` prints `1` |
| REQ-006 | IO-31 | `bots grants list` prints each live grant with its bot, kind and expiry, and after `bots grants revoke <grant-id>` the next item asks again | `vt approval-ladder.vitest.ts "IO-31 revoke"` prints `1` |
| REQ-007 | IO-31 | Both grant verbs and the grant answer are refused inside a bot run before their own argument checks, malformed shapes included | V-007 in `acceptance-criteria.md` prints `4` |
| REQ-008 | IO-31 | The approval prompt's numbered list offers the grant as row 2, which names the kind, the bot and the expiry and opens a confirm line, with no letter key, as UI-30 of the parity interaction spec lays out | `ct io_31_` prints at least `1` |
| REQ-009 | UI-30 | On a decision item that carries a grant, once the operator's yes and the grant store exist, the list gains row 2, which names the kind, the bot and the expiry. Picking it by cursor or digit opens a confirm line and sends nothing, `Enter` on the shown confirm line sends the standing approval, no letter key picks it and on an operator no the row is never drawn | `ct ui_30_` prints at least `1`. It fails today, because no `ui_30_` test exists |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every row has a named test that passes, and the decision record carries its `**Scope**` row.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: The screen crate's format check, lint and tests pass.
- **SC-004**: Each of the four write verbs is refused `child-write-refused` inside a bot run.
- **SC-005**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-006**: One Fable medium review records a pass and no open failure.
- **SC-007**: Strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `018.017` `017-architecture-map`, wave W19 | W30 cannot start | W30 waits for W19 to merge |
| Dependency | `018.001` `001-trust-gates`, wave W20 | W30 cannot start | W30 waits for W20 to merge |
| Dependency | `018.008` `008-record-provenance`, wave W25 | W30 cannot start | W30 waits for W25 to merge |
| Dependency | `018.009` `009-screen-commands` | File order only, on the crate's `keys.rs`, `state.rs`, `cli.rs` and `view/overlay.rs`, and `.skilled/bin/bots.cjs`. One owner writes at a time | This child opens before it merges and parks T006 and the `bots.cjs` briefs of T003 and T005 until it has |
| Dependency | `018.012` `012-channel-messages` | File order only, on `.skilled/bin/bots.cjs`, `contracts/records.md` and `contracts/refusals.md`. One owner writes at a time | This child opens before it merges and parks the `bots.cjs` briefs of T003 and T005, and T007 until it has |
| Dependency | `016.004` `004-claude-code-ui-parity` approved | W30 cannot start, because this child's screen work follows the approved Claude Code parity key map and interaction spec | Met: 016.004 merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is") |
| Risk | The CI design guard | Med | `.github/workflows/bots-runtime.yml:180-189` diffs the crate fixtures against their packet copies, so both copies change in one commit |
| Risk | Additive JSON without a contract bump | Med | 018 D6 rests on `rg deny_unknown_fields $CR/src` printing nothing, which it does today. Re-run it |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | `bots.cjs` has twelve owners across W21 to W33 | High | One wave each. A held runtime unit holds every later one |
| Risk | CLI usage checks run before the child bar | Med | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: A skill file the loader reads stays within 16 KiB.

### Security
- **NFR-S01**: Every grant carries an expiry under a 24-hour cap, and both grant verbs are refused inside a bot run.

### Reliability
- **NFR-R01**: A refused draft writes nothing, so a failed install leaves no partial skill file.

---

## 8. EDGE CASES

- Empty input: `--scope always` with no `--expires` is refused `grant-expiry-required` (REQ-005).
- Maximum input: `--expires 25` is refused `grant-expiry-over-cap`, and a draft over 16 KiB is refused by name (REQ-005, REQ-002).
- Failure path: Both grant verbs are refused `child-write-refused` inside a bot run (REQ-007).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 24/25 | Files: 14, LOC: ~1,100, Systems: 3 |
| Risk | 21/25 | Auth: N, API: N, Breaking: N, D rows: 4 |
| Research | 4/20 | Reads the recorded answer and `006-approval-grants/spec.md:204`, no outside source |
| Multi-Agent | 10/15 | Workstreams: 3 |
| Coordination | 12/15 | Dependencies: 4 |
| **Total** | **71/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | The CI design guard | M | M | `.github/workflows/bots-runtime.yml:180-189` diffs the crate fixtures against their packet copies, so both copies change in one commit |
| R-002 | Additive JSON without a contract bump | M | L | 018 D6 rests on `rg deny_unknown_fields $CR/src` printing nothing, which it does today. Re-run it |
| R-003 | A Vibe worker invents a line or flag | H | M | Z2 and each child's row tests. Briefs name the exact REQ text |
| R-004 | `bots.cjs` has twelve owners across W21 to W33 | H | M | One wave each. A held runtime unit holds every later one |
| R-005 | CLI usage checks run before the child bar | M | L | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |

---

## 11. USER STORIES

### US-001: Approved skill lands as a skill (Priority: P1)

**As an** operator, **I want** an approved skill proposal to land as a loadable skill, **so that** approvals stick.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: A bounded standing grant (Priority: P1)

**As an** operator, **I want** one bot to hold a standing grant for one action kind that always expires, **so that** approvals stick.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

<!-- ANCHOR:questions -->
## 12. OPEN QUESTIONS

None block the plan.

- The 24-hour cap is the orchestrator's default and is revisable, recorded in `decision-record.md` (D3).
- The grant verbs, `--scope always --expires`, the refusals `grant-expiry-required` and `grant-expiry-over-cap` are the orchestrator's defaults and are revisable, recorded in `decision-record.md` (D4).
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Parent Spec**: See `../spec.md`
- **Goal**: See `goal.md`

---


