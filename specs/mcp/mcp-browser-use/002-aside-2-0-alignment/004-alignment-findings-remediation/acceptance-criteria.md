---
title: "Acceptance Criteria: Phase 4: alignment-findings-remediation"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "alignment findings remediation acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment/004-alignment-findings-remediation"
    last_updated_at: "2026-12-06T16:42:23Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-004-alignment-findings-remediation"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 4: alignment-findings-remediation

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** 004-alignment-findings-remediation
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
| AC-001 | REQ-001 | Given the two report runs and their fix plans, When the literal pass runs, Then every row that names a file and a line is applied and no P0 row is left open without a reason | `apply-fixes.cjs --root <worktree>` applied 5 from the change-range run and 29 from the doc run, 34 of 80. Neither fix plan carries an open P0 row, see `scratch/skilled-alignment/fix-plan.md:1` and `scratch/doc-alignment/fix-plan.md:1` | Met | - |
| AC-002 | REQ-002 | Given the doctor and the handshake probe, When each runs against a stub `aside`, Then the server is killed by the watchdog and no process is left behind | The stub test left 1 `aside mcp` process on the old script and 0 on the new one. The process substitution is at `.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh:72` | Met | - |
| AC-003 | REQ-003 | Given a read-only prompt that lists, shows or inspects an Aside surface, When the advisor scores it, Then the browser hub is allowed to run the CLI | The branch at `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/fusion.ts:693` lifts it, and the cases at `.skilled/skills/system-skilled-advisor/runtime/tests/scorer/route-gates.vitest.ts:112` pass, among them `list my aside sessions`. The suite reported 195 files, 3569 passed, 4 skipped | Met | - |
| AC-004 | REQ-004 | Given the worktree, When the link checker runs, Then untracked runtime state under `.state/` is skipped and it prints 0 broken links | `check-markdown-links.cjs` printed `7960 files, 16307 links checked, 0 broken`. The helper is at `.skilled/skills/system-spec-kit/runtime/cli/check-markdown-links.cjs:90` | Met | - |
| AC-005 | REQ-005 | Given the Aside mode docs, When the parity labels, both REPL routing-recall scenarios and the negative control, the DOM example and the install step are read, Then each matches build 2.26.1206.512 | `.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md:227` lists the four status labels. The DOM example opens a tab before it inspects the page. The missing-binary scenario now expects the install pointer `bash scripts/install.sh` that the doctor prints, not a curl one-liner | Met | - |
| AC-006 | REQ-006 | Given the feature catalog, When its Install row is read, Then `install/settings-and-update.md` is listed and the page covers the settings group, the Computer Use switch and the updater | `rg -c 'settings-and-update'` on the catalog printed 2. The entry is listed at `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md:105` | Met | - |
| AC-007 | REQ-007 | Given the Aside playbook package, When the package validator runs, Then it reports the new scenarios and no violation | It printed `PASS package=mcp-browser-use/mcp-aside-devtools ... scenarios=38 categories=8 operator=38 ... violations=0 warnings=0`. The new scenarios start at `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md:161` | Met | - |
| AC-008 | REQ-008 | Given the Chrome DevTools docs, When the sandbox, cookie and invalid URL pages are read, Then each carries the live result | `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/manual-testing-playbook/recovery-and-failure/invalid-url.md:51` records `bdg "fake url"` exiting 80 with `Error: Invalid URL format: 'fake url' (contains spaces)`. The sandbox page asks for no `CHROME_FLAGS`, and the cookie page states the isolation objective | Met | - |
| AC-009 | REQ-009 | Given both changed hubs, When the manifest and sync checks run, Then the `mcp-tooling` manifest is fresh and every served copy matches | `compiled-route-manifest.cjs freshness --hub mcp-tooling` printed `"fresh":true` for `.skilled/bin/lib/compiled-routing/013-live-activation/activation/mcp-tooling/manifest.json:1`. `compiled-route-sync.cjs --check` printed `all 69 served copies match their authored files` | Met | - |
| AC-010 | REQ-010 | Given the 22 prompts, When the replay runs through the compiled front door from the final state, Then the output matches the phase 3 replay | The 22 lines are identical and the diff printed nothing against `specs/mcp/mcp-browser-use/002-aside-2-0-alignment/003-hub-routing-aside-first/scratch/replays/replay.out:1`. `open this site and check the form` still prints `route:mcp-aside-devtools` and `run a Lighthouse audit on this page` prints `route:mcp-chrome-devtools` | Met | - |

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

Every row is Met with evidence observed on 2026-12-06 in worktree 659.
<!-- /ANCHOR:closure -->
