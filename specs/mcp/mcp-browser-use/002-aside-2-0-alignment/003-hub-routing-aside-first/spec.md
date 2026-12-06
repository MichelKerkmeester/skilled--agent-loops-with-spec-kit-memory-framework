---
title: "Feature Specification: Phase 3: hub-routing-aside-first"
description: "The mcp-browser-use hub ranks Chrome DevTools before Aside and Aside before Bladebro, and describes Aside as a deterministic REPL mode only. The operator decided that Aside comes first, with Bladebro and then Chrome DevTools as the fallback when Aside is not installed."
trigger_phrases:
  - "hub routing aside first"
  - "phase 3 hub routing aside first"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 3: hub-routing-aside-first

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill every row: level, priority, status, date and branch. Use the real branch name. GOOD: Priority P1. Status Draft. Branch `feat/rotate-logs-keep`. WEAK: Priority TBD. Status maybe. -->

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-06 |
| **Branch** | `worktrees/658-aside-2-0-alignment` |
| **Parent Spec** | ../spec.md |
| **Phase** | 3 of 3 |
| **Predecessor** | 002-aside-catalog-and-playbook-v2 |
| **Successor** | None |
| **Handoff Criteria** | The parent-skill checker passes for the hub and a replayed generic browser request selects the Aside mode |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 3** of the Bring the mcp-aside-devtools mode and the mcp-browser-use hub routing up to Aside 2.0 specification.

**Scope Boundary**: The hub files under `.skilled/skills/mcp-browser-use/` (`SKILL.md`, `mode-registry.json`, `hub-router.json`, `ROUTER.md`, `README.md`, `graph-metadata.json`), the mode's own `.skilled/skills/mcp-browser-use/mcp-aside-devtools/ROUTER.md`, and the advisor rebuild.

**Dependencies**:
- Phases 1 and 2 complete, so the hub describes a mode that already matches Aside 2.0.

**Deliverables**:
- A hub that routes generic browser work to Aside first, falls back to Bladebro and then Chrome DevTools, and still sends Chrome-only work to Chrome DevTools.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
The mcp-browser-use hub ranks Chrome DevTools before Aside and Aside before Bladebro, and its capability table says console and network capture are not offered by Aside. The operator decided on 2026-12-06 that Aside comes first, with Bladebro and then Chrome DevTools as the fallback when Aside is not installed on the device. Requests that name Aside sessions, memory, history, hosts or sub-profiles also carry no hub signal today.

### Purpose
A generic browser request reaches the Aside mode first, and reaches Bladebro and then Chrome DevTools when Aside is unavailable.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
```text
$ rg -n 'tie-break' .skilled/skills/mcp-browser-use/SKILL.md
76:- **tie-break**: the order that ranks modes when more than one scores. Chrome DevTools comes before Aside. Aside comes before Bladebro.
$ rg -n 'Not offered' .skilled/skills/mcp-browser-use/SKILL.md
40:| Console and network | `bdg console --list`, CDP network methods | Not offered: Aside 1.26.626.1517 rejects console and network event listeners | `see logs` rings |
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Change the tie-break order to Aside, Bladebro, Chrome DevTools in the hub router, the registry and the hub `SKILL.md`.
- State the availability fallback: when `command -v aside` fails, or the Aside app is unreachable or signed out, the request goes to Bladebro, and to Chrome DevTools when Bladebro is unavailable.
- Keep Chrome-only requests on Chrome DevTools: raw CDP, Lighthouse, performance traces, HAR export and the user's own Chrome instance.
- Add the Aside 2.0 signals to the registry and the hub graph metadata, and map the new REPL reference in the mode's `ROUTER.md`.
- Update the hub capability table so its Aside column matches the mode at 2.0.0.0, then rebuild the advisor.

### Out of Scope
- Changing how Bladebro or Chrome DevTools work - only their rank changes.
- A runtime probe inside the hub router that tests for the binary - the router is a static scorer, so the availability check is a rule the selected mode follows.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/mcp-browser-use/SKILL.md` | Modify | Mode table, capability table, tie-break and fallback prose |
| `.skilled/skills/mcp-browser-use/mode-registry.json`, `.skilled/skills/mcp-browser-use/hub-router.json` | Modify | Tie-break order and Aside signals |
| `.skilled/skills/mcp-browser-use/ROUTER.md`, `.skilled/skills/mcp-browser-use/README.md`, `.skilled/skills/mcp-browser-use/graph-metadata.json` | Modify | Same order and signals on each surface |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/ROUTER.md` | Modify | Map `references/repl-api.md` and the new intents |
| `.skilled/skills/mcp-browser-use/manual-testing-playbook/` routing scenarios | Modify | Expect the new order |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The tie-break order in the hub router, the registry and the hub `SKILL.md` reads Aside, then Bladebro, then Chrome DevTools. |
| REQ-002 | The hub `SKILL.md` and the Aside mode state the availability fallback from Aside to Bladebro to Chrome DevTools, with `command -v aside` as the first check. |
| REQ-003 | A replayed request for a Lighthouse audit, a raw CDP call, a HAR export and the user's own Chrome each still selects the Chrome DevTools mode. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-004 | Requests naming `aside session`, `aside memory`, `aside history`, `aside host`, `sub-profile` and `aside skills` select the Aside mode, and none of the new signals captures an out-of-domain phrase in a replay. |
| REQ-005 | The parent-skill checker, run with the hub path given explicitly, reports the hub as conforming. |
| REQ-006 | After the advisor rebuild, an advisor probe for `use aside session resume` returns the `mcp-browser-use` hub. |
| REQ-007 | The hub capability table no longer says console and network are not offered by Aside. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: A replayed generic request, `open this site and check the form`, selects `mcp-aside-devtools`.
- **SC-002**: A replayed request, `run a Lighthouse audit on this page`, selects `mcp-chrome-devtools`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The hub router replay tool and the parent-skill checker | Routing cannot be proven | Report the order change as edited and unreplayed |
| Risk | Promoting Aside pulls Chrome-only debugging requests away from Chrome DevTools | High | Replay the four Chrome-only requests before and after the change and keep their result |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- FILL: Name one measurable limit per line. Write `N/A` and one reason when the packet runs no service, or delete the whole section. GOOD: The option adds under 5 ms to a run. WEAK: Performance is good. -->
<!-- /ANCHOR:nfr -->

### Performance
N/A: the phase runs no service.

### Security
- **NFR-S01**: A fallback never changes account, profile or permission mode without saying so.

### Reliability
N/A: no running service.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES
<!-- FILL: Name the empty input, the maximum input and the failure path. One line each. Write `N/A` with one reason, or delete the whole section. GOOD: Empty input: an empty `logs/archive/` deletes nothing and exits 0. Maximum: `--keep 3` over 10,000 archives keeps the newest 3. Failure path: a missing `--keep` value exits 2 with usage. WEAK: Handle edge cases. -->

- Empty input: A request that names no browser tool and no capability goes to Aside.
- Maximum input: A request matching all three modes resolves by the new tie-break.
- Failure path: `command -v aside` fails: the mode reports it and names Bladebro as the next mode.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT
<!-- FILL: Score each row with the number the change earns. The total must match the level. Write `N/A` with one reason, or delete the whole section. GOOD: Scope 6/25: one option in `scripts/rotate-logs.sh`. Total 18/100. WEAK: Complexity is medium. -->

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 10/25 | About 8 hub files and one mode router |
| Risk | 14/25 | A shared routing contract changes |
| Research | 8/20 | Read the router and its replay tooling |
| **Total** | **32/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- None.
<!-- /ANCHOR:questions -->

---


