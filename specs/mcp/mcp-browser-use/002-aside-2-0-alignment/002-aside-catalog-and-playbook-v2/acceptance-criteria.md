---
title: "Acceptance Criteria: Phase 2: aside-catalog-and-playbook-v2"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "aside catalog and playbook v2 acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment/002-aside-catalog-and-playbook-v2"
    last_updated_at: "2026-12-06T09:29:50Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-aside-catalog-and-playbook-v2"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 2: aside-catalog-and-playbook-v2

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** `002-aside-2-0-alignment/002-aside-catalog-and-playbook-v2`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-06
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the two folders, When ripgrep lists files naming 1.26.626.1517, Then every hit names it as the earlier build | `rg -l '1\.26\.626\.1517'` over `feature-catalog` and `manual-testing-playbook` printed nothing, so no file names that build. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md:19` | Met | - |
| AC-002 | REQ-002 | Given the capture entry and the two probe scenarios, When they are read, Then each names `page.console.logs()` and the request and response events as working | `rg -c page.console.logs` printed 6, 11 and 1 for the capture entry, the console probe and the network probe. Each names the request and response events as registering. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/probes-and-gaps/console-probe.md:15` | Met | - |
| AC-003 | REQ-003 | Given the session-continuation scenario, When ripgrep searches it, Then `aside session resume` is found and `--session` is not | `rg -c 'aside session resume'` printed 5 and `rg -c -- '--session '` printed nothing. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/agent-task/session-continuation.md:15` | Met | - |
| AC-004 | REQ-004 | Given the catalog root, When its links are listed, Then all five new entries are linked and each linked file exists | The link check printed `broken=0` and the count of the five entry names printed 6. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md:61` | Met | - |
| AC-005 | REQ-005 | Given the playbook root, When its scenario list is read, Then the five new scenarios and the profile-binding scenario are listed and each file exists | The link check printed `broken=0`. The root lists ASD-022 to ASD-026 and titles ASD-010 `Profile binding`. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md:193` | Met | - |
| AC-006 | REQ-006 | Given the two folders, When the sk-doc catalog and playbook checks run, Then they report no error | `validate_catalog_package.py` printed `PASS: 0 violations`. `validate-playbook-package.cjs` printed `scenarios=34` and `violations=0`. `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md:283` | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT
<!-- FILL: Write Yes or No and one sentence. Name a criterion by its id only when it blocks closure. Never write a count of criteria or an id range, because every added row makes it wrong. GOOD: No. AC-002 is unmet. WEAK: All eight criteria AC-001 to AC-008 are met. -->

**Closeable:** Yes

Every row is Met with evidence observed on 2026-12-06.
<!-- /ANCHOR:closure -->
