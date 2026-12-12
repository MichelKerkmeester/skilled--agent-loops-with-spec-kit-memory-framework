---
title: "Acceptance Criteria: Alignment remediation for the bots work"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "bots alignment remediation acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/014-alignment-remediation"
    last_updated_at: "2026-12-11T23:05:35Z"
    last_updated_by: "claude"
    recent_action: "Met every criterion with the evidence named in each row"
    next_safe_action: "None; the packet is closed"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-014-alignment-remediation"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Alignment remediation for the bots work

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** 014-alignment-remediation
**Level:** 2
**Status:** Complete
**Date:** 2026-12-11
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the four documents the battery rejected, When `validate_document.py` reads each, Then each prints VALID, and each design mockup is byte-identical to its spec-folder source | `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md:15` opens `## 1. OVERVIEW`. `validate_document.py` printed VALID for both mockups and both screenshot indexes, and `cmp` of each mockup with its spec source exited 0, observed after the merge. | Met | - |
| AC-002 | REQ-002 | Given the bots skill, When it is searched for `accent chip`, Then no line matches | `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/look.rs:142` reads `The grey chip behind the active tab`. `rg -n "accent chip" .skilled/skills/system-skilled-bots` printed nothing and exited 1, observed after the merge. | Met | - |
| AC-003 | REQ-003 | Given the change, When the crate gates and the runtime suite run, Then fmt, clippy and tests pass and the vitest suite passes | `.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml:1` is the crate the gates ran on: `cargo test --locked --no-fail-fast` printed 1323 passed and 0 failed, `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` exited 0, and `npx vitest run --no-coverage` printed 1972 passed in 104 files after the merge. | Met | - |
| AC-004 | REQ-004 | Given probes P06 and P10 and the five new canary prompts, When the advisor and the compiled router score them, Then each reaches its mode | `.skilled/skills/system-skilled-bots/hub-router.json:59` carries the new execution phrases. `run-probes.cjs` printed P06 and P10 as pass after the merge, and the compiled router sent all five canary prompts to `skilled-bot-execution` or `skilled-bot-scheduling`. | Met | - |
| AC-005 | REQ-005 | Given the refreshed manifest, When the route status and the compiled-route tests run, Then the hub reads `compiled-serving` and no test fails that passed at HEAD | `.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-skilled-bots/manifest.json:1` holds the re-minted policy hash. `compiled-route-status.cjs --hub system-skilled-bots` printed `compiled-serving`, and the four test files printed admission 29/0, hub-registry 18/4, hyphen-parity 1/1 and manifest 47/1, against a HEAD baseline of 28/1, 18/4, 1/1 and 47/1. | Met | - |
| AC-006 | REQ-006 | Given both runs' findings, When the summary is read, Then each finding is fixed or carries a reason | `specs/system-skilled-bots/005-bots-refinement-research/014-alignment-remediation/implementation-summary.md:67` opens the disposition table, which names a reason for each finding left unchanged. | Met | - |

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

**Closeable:** Yes

Every row is Met with evidence observed on the merged tree.
<!-- /ANCHOR:closure -->
