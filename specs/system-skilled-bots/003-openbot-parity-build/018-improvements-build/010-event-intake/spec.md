---
title: "Feature Specification: Phase 10: event-intake"
description: "An operator-side loopback intake verifies, dedupes and filters ClickUp, GitHub and Linear events and enqueues the matching bot."
trigger_phrases:
  - "event intake"
  - "phase 10 event intake"
  - "loopback event intake listener"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 10: event-intake

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

An operator has no way to turn a ClickUp, GitHub or Linear event into a bot run, and seen markers have no retention rule. This phase adds an operator-side loopback intake that verifies each provider signature over raw bytes, checks a signed timestamp where the provider sends one, dedupes on a domain-event key, filters and enqueues the matching bot. The proof is S1: every row of this phase has a named test and the WF-09 and WF-18 tests pass.

**Key Decisions**: D1 loopback bind only, D2 intake is never a bot, D3 one adapter row per provider, D4 Linear tolerance 60 seconds and replay defence by provider, D5 ClickUp key from webhook and history, D6 2xx for duplicate and filtered, D7 untrusted label on prompt text, D8 healthz 200 and kept-alive job, D9 prune timestamp-signing sources only.

**Critical Dependencies**: 018.017 and 018.001, both merged, and 018.006, 018.007 and 018.008, whose event start, kept-alive job and event key field this child builds on. 018.009 is file order only. It gates `bots.cjs` and `contracts/cli-json.md`, and not this child's start. 018.018 is file order only on `installer.ts`, `plist-render.ts`, `label.ts` and `state-root.ts`, and gates the briefs of T005 and T006 that write them.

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
| **Parent Spec** | `../spec.md` |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 10 of 19 |
| **Predecessor** | `009-screen-commands` |
| **Successor** | `011-declared-chain` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 10** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: The front half of an event-driven run: an operator-side loopback listener that verifies, dedupes, filters and enqueues. Rows: WF-09 (with WF-16 merged in), WF-18.

**Dependencies**:
- `018.017`: the architecture map, which builds first and shows every connection this child adds.
- `018.001`: 017 merged.
- `018.006`: 018.001, 018.002 and 018.005.
- `018.007`: 018.001, 018.002 and 018.004.
- `018.008`: 018.004 and 018.007.
- `018.009`: file order only, on `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. This child's edits there wait for its merge, which parks the `bots.cjs` brief of T006 and T008. Nothing else waits.

**Deliverables**:
- New `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts`, `event-adapters.ts`, `tests/event-intake.vitest.ts` and fixtures.
- `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts`, `request-queue.ts`, `repo-config.ts`, `plist-render.ts`, `installer.ts`, `label.ts`, `state-root.ts`, `.skilled/bin/bots.cjs` and `.skilled/skills/system-skilled-bots/runtime/lib/README.md`.
- `.skilled/skills/system-skilled-bots/assets/recipes/clickup-code-review/`.
- The runtime tests `request-queue` and `repo-config`.
- `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`, `cli-json.md` and `refusals.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator has no way to turn a ClickUp, GitHub or Linear event into a bot run. Nothing verifies a provider signature over raw bytes, checks a signed timestamp where the provider sends one, dedupes on a domain-event key or filters before enqueueing. Seen markers have no retention rule.

### Purpose
An operator-side loopback intake verifies, dedupes and filters ClickUp, GitHub and Linear events and enqueues the matching bot.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root, with `RT=.skilled/skills/system-skilled-bots/runtime`, `CR=.skilled/crates/bots-tui`, `B=.skilled/bin/bots.cjs` and `P=specs/system-skilled-bots/003-openbot-parity-build`.

```text
$ SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs intake listen clickup 2>&1 | head -1
bots: unknown verb: intake
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- WF-09: Build an operator-side event intake listener on loopback with a per-provider adapter table for ClickUp, GitHub and Linear that verifies the signature over raw bytes, checks a signed timestamp where the provider sends one, dedupes on a domain-event key, filters and enqueues
- WF-18: Set a retention rule for seen markers

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| WF-09 | Build an operator-side event intake listener on loopback with a per-provider adapter table for ClickUp, GitHub and Linear that verifies the signature over raw bytes, checks a signed timestamp where the provider sends one, dedupes on a domain-event key, filters and enqueues | High | L | 19 |
| WF-18 | Set a retention rule for seen markers | Low | S | 48 |

### Decisions

| D | Decision |
|---|---|
| D1 | The listener binds 127.0.0.1 only. A public bind is out |
| D2 | The intake is never a bot. `intake` joins `CHILD_REFUSED_VERBS`, and the bar is checked before the verb's own argument checks |
| D3 | One adapter row per provider: event name, event id, signature header, signed timestamp with tolerance, body limit. The signature is checked over raw bytes |
| D4 | Linear's tolerance is 60 seconds. ClickUp's seen marker is the replay defence, because its event name and id both come from the signed body. GitHub's and Linear's delivery id and event name are unsigned headers, so GitHub's seen marker stops an honest redelivery and nothing more, and Linear's 60 second signed timestamp bounds its replay window. Amended by Q050 |
| D5 | ClickUp's key is `<webhook_id>:<history_item_id>`. T001 reads GitHub's redelivery doc before the GitHub key is fixed |
| D6 | The intake answers 2xx for a duplicate, a filtered event and a paused or disabled bot |
| D7 | Prompt text goes through `renderEventFields` and the untrusted label |
| D8 | `GET /healthz` answers 200. `bots schedule install intake` reuses 007's kept-alive job |
| D9 | A prune removes only markers of sources that sign a timestamp, older than `retention.seenMarkerDays` |
| D10 | The verb is `bots intake listen <provider> [--port <n>] [--secret <name>]`. `<provider>` is `clickup`, `github` or `linear` |
| D11 | The signing secret is a vault name, read through the vault when the listener starts. Its value never appears in argv, in the `intake` job plist or in a log line |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- A public bind is out (D1)
- The intake is never a bot (D2)
- `github` may not join `EVENT_SOURCES` until its dedupe key includes a digest of the signed body (Q050). Until then a GitHub event is verified and answered as filtered

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts` | Create | The loopback listener, `GET /healthz` answers 200 (D1, D8) |
| `.skilled/skills/system-skilled-bots/runtime/lib/event-adapters.ts` | Create | One adapter row per provider (D3) |
| `.skilled/skills/system-skilled-bots/runtime/tests/event-intake.vitest.ts` and its fixtures | Create | The WF-09 tests, REQ-001 to REQ-004 and REQ-008 |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | Modify | The event key and the seen marker (D5) |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Modify | A prune removes only markers of sources that sign a timestamp (D9) |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Modify | `retention.seenMarkerDays` (D9) |
| `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts` | Modify | `bots schedule install intake` reuses 007's kept-alive job (D8) |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Modify | Resolves the `intake` job id and writes its kept-alive job (D8) |
| `.skilled/skills/system-skilled-bots/runtime/lib/label.ts` | Modify | `parseLabel` accepts the `intake` job's label as its own kind, so the installer reads it and the bot sweep skips it (D8) |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | Modify | The seen markers live under the state root (D9) |
| `.skilled/bin/bots.cjs` | Modify | `intake` joins `CHILD_REFUSED_VERBS` (D2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Modify | Quotes the new modules and the verb |
| `.skilled/skills/system-skilled-bots/assets/recipes/clickup-code-review/` | Create | The worked-case recipe (REQ-007) |
| `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts` | Modify | The WF-18 prune test (REQ-006) |
| `.skilled/skills/system-skilled-bots/runtime/tests/repo-config.vitest.ts` | Modify | The `retention.seenMarkerDays` key (D9) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Modify | The event key and the seen marker (D5) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Modify | The 2xx answers for a duplicate, a filtered event and a paused bot (D6) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Modify | `intake-timestamp-stale` (REQ-002) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | WF-09 | A signed ClickUp fixture posted twice yields one request and one duplicate. A wrong signature yields none | `vt event-intake.vitest.ts "WF-09 clickup"` prints `1` |
| REQ-002 | WF-09 | A correctly signed Linear fixture stamped ten minutes ago is refused `intake-timestamp-stale` | `vt event-intake.vitest.ts "WF-09 linear"` prints `1` |
| REQ-003 | WF-09 | A GitHub fixture verifies over raw bytes, and an oversized body is refused | `vt event-intake.vitest.ts "WF-09 github"` prints `1` |
| REQ-004 | WF-09 | An event for a paused bot is answered 2xx and starts nothing | `vt event-intake.vitest.ts "WF-09 paused"` prints `1` |
| REQ-005 | WF-09 | The verb is refused inside a bot run before its own argument checks, in three shapes | V-005 in `acceptance-criteria.md` prints `3` |
| REQ-006 | WF-18 | After a prune, a ClickUp event older than the retention age is still a duplicate, and a Linear marker older than it is gone | `vt request-queue.vitest.ts WF-18` prints `1` |
| REQ-007 | WF-09 | The worked-case recipe passes the gate | `vt recipe-gate.vitest.ts WF-13` prints `1`, `ls -d $SK/assets/recipes/clickup-code-review` exits 0, and V-007 in `acceptance-criteria.md` prints `6` |
| REQ-008 | WF-09 | A planted signing secret value appears in no plist, no spawn argv and no captured line (D11) | `vt event-intake.vitest.ts "WF-09 secret"` prints `1` |

Each `vt` check prints `1`.

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every row of this phase has a named test and the WF-09 and WF-18 tests pass.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: Each of the three write verbs is refused inside a bot run.
- **SC-004**: The manual testing playbook validator passes with 58 scenarios and no violation.
- **SC-005**: The Fable medium review records a pass and no open failure.
- **SC-006**: Strict validation passes and no acceptance row reads `Unmet`.
- **SC-007**: The intake module binds loopback and never every interface.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | 018.017, the architecture map, which builds first and shows every connection this child adds | Blocks this phase | Lands in W19, before this phase's W27 |
| Dependency | 018.001, which needs 017 merged | Blocks this phase | Lands in W20, before this phase's W27 |
| Dependency | 018.006 | Blocks this phase | Lands in W22, before this phase's W27 |
| Dependency | 018.007 | Blocks this phase | Lands in W24, before this phase's W27 |
| Dependency | 018.008 | Blocks this phase | Lands in W25, before this phase's W27 |
| Dependency | 018.009, which waits for the approved parity key map of `016.004` (Q042) | File order only, on `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. One owner writes at a time | This child opens before it merges and parks the `bots.cjs` brief of T006 and T008 until it has |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | `bots.cjs` has twelve owners across W21 to W33 | High | One wave each. A held runtime unit holds every later one |
| Risk | CLI usage checks run before the child bar | Med | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |
| Risk | The ClickUp shared key may not be rebuildable from a poll | High | 014 T001 decides before any poller. If it cannot be rebuilt, 014 adds a second marker and 010's key stays |
| Risk | The GitHub delivery id, two lineages disagree | Med | 010 T001 reads GitHub's doc first |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: Each adapter row carries a body limit, so an oversized body is refused (D3).

### Security
- **NFR-S01**: The listener binds 127.0.0.1 only, and a public bind is out (D1).

### Reliability
- **NFR-R01**: `GET /healthz` answers 200 (D8).

---

## 8. EDGE CASES

- Empty input: An event for a paused bot is answered 2xx and starts nothing (REQ-004).
- Maximum input: An oversized body is refused (REQ-003).
- Failure path: A correctly signed Linear fixture stamped ten minutes ago is refused `intake-timestamp-stale` (REQ-002).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 25/25 | Files: 16, LOC: about 890, Systems: 3 providers |
| Risk | 20/25 | Auth: Y, API: Y, Breaking: N |
| Research | 8/20 | T001 reads three provider signing docs and GitHub's redelivery doc |
| Multi-Agent | 10/15 | Workstreams: 4 |
| Coordination | 10/15 | Dependencies: 5 |
| **Total** | **73/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | A Vibe worker invents a line or flag | H | M | Z2 and each child's row tests. Briefs name the exact REQ text |
| R-002 | `bots.cjs` has twelve owners across W21 to W33 | H | M | One wave each. A held runtime unit holds every later one |
| R-003 | CLI usage checks run before the child bar | M | M | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |
| R-004 | The ClickUp shared key may not be rebuildable from a poll | H | M | 014 T001 decides before any poller. If it cannot be rebuilt, 014 adds a second marker and 010's key stays |
| R-005 | The GitHub delivery id, two lineages disagree | M | M | 010 T001 reads GitHub's doc first |

---

## 11. USER STORIES

### US-001: Operator-side loopback event intake (Priority: P0)

**As an** operator, **I want** an operator-side event intake listener on loopback with a per-provider adapter table for ClickUp, GitHub and Linear that verifies the signature over raw bytes, checks a signed timestamp where the provider sends one, dedupes on a domain-event key, filters and enqueues, **so that** an event-driven run has a verified, deduped and filtered front half.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: Retention rule for seen markers (Priority: P2)

**As an** operator, **I want** a retention rule for seen markers, **so that** the front half of an event-driven run does not keep every seen marker forever.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

<!-- ANCHOR:questions -->
## 12. OPEN QUESTIONS

None block the plan.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Parent Spec**: See `../spec.md`
- **Goal**: See `goal.md`

---


