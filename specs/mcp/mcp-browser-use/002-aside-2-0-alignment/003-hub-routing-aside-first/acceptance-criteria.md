---
title: "Acceptance Criteria: Phase 3: hub-routing-aside-first"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "hub routing aside first acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment/003-hub-routing-aside-first"
    last_updated_at: "2026-12-06T09:29:51Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-hub-routing-aside-first"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 3: hub-routing-aside-first

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** `002-aside-2-0-alignment/003-hub-routing-aside-first`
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
| AC-001 | REQ-001 | Given the hub router, the registry and the hub `SKILL.md`, When the tie-break order is read on each, Then all three name Aside, Bladebro, Chrome DevTools in that order | `jq` printed `["mcp-aside-devtools","mcp-bladebro","mcp-chrome-devtools"]` for the router tie-break and for the registry mode order. `.skilled/skills/mcp-browser-use/hub-router.json:7`, `.skilled/skills/mcp-browser-use/mode-registry.json:19`, `.skilled/skills/mcp-browser-use/SKILL.md:77` | Met | - |
| AC-002 | REQ-002 | Given the hub `SKILL.md` and the mode `SKILL.md`, When ripgrep searches for the fallback, Then both name `command -v aside` and the order Bladebro then Chrome DevTools | `rg -c "command -v aside"` printed 1 for the hub and 4 for the mode. Both name Bladebro and then Chrome DevTools. `.skilled/skills/mcp-browser-use/SKILL.md:113`, `.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md:63` | Met | - |
| AC-003 | REQ-003 | Given the four Chrome-only requests, When each is replayed through the hub router, Then each selects `mcp-chrome-devtools` | The Lighthouse, raw CDP, HAR export and own-Chrome prompts each printed `route:mcp-chrome-devtools`, as they did on `main`. `scratch/replays/replay.out:2` | Met | - |
| AC-004 | REQ-004 | Given the six Aside 2.0 phrases and six out-of-domain phrases, When each is replayed, Then the six select `mcp-aside-devtools` and none of the out-of-domain phrases does | The six Aside 2.0 prompts printed `route:mcp-aside-devtools` and the six out-of-domain prompts printed `defer:`. `scratch/replays/replay.out:9` | Met | - |
| AC-005 | REQ-005 | Given the hub path, When the parent-skill checker runs with that path as its argument, Then its subject line names `mcp-browser-use` and it reports conformance | The first line printed `INFO: Parent skill: .skilled/skills/mcp-browser-use` and the last printed `OK: parent-skill-check — all hard invariants passed, 0 warnings`. `.skilled/skills/mcp-browser-use/mode-registry.json:19` | Met | - |
| AC-006 | REQ-006 | Given the rebuilt advisor, When it scores `use aside session resume`, Then the top recommendation is `mcp-browser-use` | The advisor returned `mcp-browser-use` at 0.95 with the route `mcp-aside-devtools`. `scratch/replays/advisor.out:1` | Met | - |
| AC-007 | REQ-007 | Given the hub capability table, When its Aside console and network cell is read, Then it names `page.console.logs()` and the request and response events | The cell names `page.console.logs()` and the `request` and `response` page events. `rg -c 'Not offered: Aside'` printed nothing. `.skilled/skills/mcp-browser-use/SKILL.md:40` | Met | - |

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
