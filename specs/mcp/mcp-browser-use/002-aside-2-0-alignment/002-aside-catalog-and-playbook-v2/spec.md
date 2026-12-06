---
title: "Feature Specification: Phase 2: aside-catalog-and-playbook-v2"
description: "The Aside mode's feature catalog and manual testing playbook describe Aside 1.26.626.1517. They teach console and network capture as gaps and task continuation through a removed flag, and they hold no entry for sessions, memory, history, site skills, sub-profiles or remote hosts."
trigger_phrases:
  - "aside catalog and playbook v2"
  - "phase 2 aside catalog and playbook v2"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 2: aside-catalog-and-playbook-v2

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
| **Phase** | 2 of 3 |
| **Predecessor** | 001-aside-mode-v2-refresh |
| **Successor** | 003-hub-routing-aside-first |
| **Handoff Criteria** | The catalog and playbook roots list every new entry, and no catalog or playbook file names 1.26.626.1517 as the current build |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 2** of the Bring the mcp-aside-devtools mode and the mcp-browser-use hub routing up to Aside 2.0 specification.

**Scope Boundary**: `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/` and `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/` only.

**Dependencies**:
- Phase 1 complete, so each entry can point at the rewritten references.

**Deliverables**:
- A catalog and a playbook whose entries match the mode at version 2.0.0.0.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE
<!-- FILL: State the problem in two sentences: what breaks, and for whom. GOOD: The rotate-logs script never deletes old archives, so a host that copies `logs/archive` fills its disk. WEAK: The script has issues with output. -->

### Problem Statement
The Aside mode's feature catalog and manual testing playbook describe Aside 1.26.626.1517. A tester who runs the console probe scenario today is told to expect a gap, although `page.console.logs()` returns lines on 2.26.1206.512, and the session-continuation scenario runs a `--session` flag the CLI no longer accepts. Sessions, memory, history, site skills, sub-profiles and remote hosts have no catalog entry and no scenario.

### Purpose
Every catalog entry and playbook scenario of the Aside mode describes a command or call that runs on Aside 2.26.1206.512.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
<!-- FILL: Run the command this change affects and paste the command and its verbatim output. Quote every number the spec states about current behavior from this block. Write `N/A:` and a reason when no command applies. GOOD: `bash scripts/rotate-logs.sh` with 10 archives, then `ls logs/archive | wc -l` prints 10. WEAK: The script deletes old logs. -->
```text
$ rg -l '1\.26\.626\.1517' .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog .skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook | wc -l
      21
$ aside --help | rg -c -- '--session'
0
$ aside repl --file net-probe.js (excerpt, phase 1 probe)
 "requests": ["GET https://example.com/?probe=1", "GET https://example.com/s.js"],
 "responses": ["200 https://example.com/?probe=1", "200 https://example.com/s.js"]
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE
<!-- FILL: List three to five things this change does, each starting with a verb. Before you list a new file, module, option, layer or dependency, name what fails today without it, or drop it. GOOD: Add a `--keep <n>` option that deletes all but the newest n archives in `logs/archive/`. WEAK: Update the script and docs. -->

### In Scope
- Rewrite the existing catalog entries and scenarios that name the old build, the removed `--session` flag or the old capture gaps.
- Add five catalog entries: session control, memory and history, site skills, sub-profiles, remote hosts. Each documents commands the catalog has no entry for today.
- Add playbook scenarios for session inspect and stop, the `--json` result shape, four-tool MCP discovery, memory-mode discovery and console log capture.
- Rewrite the unbound-profile scenario as a profile-binding scenario that uses `browser_profiles` and `--profile`.
- Update the catalog root and the playbook root so they list every entry.

### Out of Scope
- Running every scenario live and recording a benchmark report - a dated report is its own piece of work, and scenarios that need a signed-in third-party site need the operator.
- Hub-level routing scenarios - phase 3 owns routing.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/**/*.md` | Modify | Match the v2 surface |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/` five new entry files | Create | Session control, memory and history, site skills, sub-profiles, remote hosts |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/**/*.md` | Modify | Match the v2 surface |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/` five new scenario files | Create | New v2 scenarios |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
<!-- FILL: Write one testable requirement per row. Name the exact command or output. GOOD: With 10 archives, `bash scripts/rotate-logs.sh --keep 3` exits 0 and `ls logs/archive | wc -l` prints 3. WEAK: The option should work well. -->
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | No file under `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog` or `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook` names 1.26.626.1517 as the current build. |
| REQ-002 | The console and network capture catalog entry and the two probe scenarios state the recorded result: `page.console.logs()` returns lines, the request and response events deliver, and `page.on('console')` throws. |
| REQ-003 | The session-continuation scenario uses `aside session resume <id>` and names no `--session` flag. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-004 | Five new catalog entries exist and the catalog root links each one. |
| REQ-005 | Five new scenarios and the rewritten profile-binding scenario exist and the playbook root lists each one. |
| REQ-006 | The sk-doc checks for the catalog and the playbook report no error. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA
<!-- FILL: Write one measurable outcome per line. A command can prove it. GOOD: With 10 archives in `logs/archive`, `bash scripts/rotate-logs.sh --keep 3` leaves 3. WEAK: The feature is successful. -->

- **SC-001**: `rg -l '1\.26\.626\.1517' .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog .skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook` prints only files that name it as the earlier build.
- **SC-002**: The catalog root links five more entries than it did at phase start.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES
<!-- FILL: Name one dependency and one risk. Give each a concrete mitigation. GOOD: A script that reads `--keep` with no value could delete every archive. Mitigation: reject a missing value with exit 2 and test it. WEAK: There may be some risk. -->

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Phase 1 references | Entries would cite files that still describe the old build | Wait for phase 1 |
| Risk | A scenario claims a result nobody ran | Med | Mark each new scenario as not yet run unless a phase 1 probe covers it |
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
- **NFR-S01**: No scenario asks a tester to paste cookie, memory or history values into a report.

### Reliability
N/A: no running service.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES
<!-- FILL: Name the empty input, the maximum input and the failure path. One line each. Write `N/A` with one reason, or delete the whole section. GOOD: Empty input: an empty `logs/archive/` deletes nothing and exits 0. Maximum: `--keep 3` over 10,000 archives keeps the newest 3. Failure path: a missing `--keep` value exits 2 with usage. WEAK: Handle edge cases. -->

- Empty input: A scenario whose precondition is missing (app closed, signed out) states the expected skip.
- Maximum input: N/A: no input size applies to documentation.
- Failure path: A scenario that expects a thrown error names the exact message recorded in the probe.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT
<!-- FILL: Score each row with the number the change earns. The total must match the level. Write `N/A` with one reason, or delete the whole section. GOOD: Scope 6/25: one option in `scripts/rotate-logs.sh`. Total 18/100. WEAK: Complexity is medium. -->

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 14/25 | About 45 Markdown files in two folders |
| Risk | 4/25 | Documentation only |
| Research | 6/20 | Probe results from phase 1 |
| **Total** | **24/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS
<!-- FILL: Write each open question as one line. Write `None` when nothing blocks. GOOD: Does a missing `--keep` value delete every archive? Decision: no, a missing value exits 2. WEAK: Edge cases are unclear. -->

- None.
<!-- /ANCHOR:questions -->

---


