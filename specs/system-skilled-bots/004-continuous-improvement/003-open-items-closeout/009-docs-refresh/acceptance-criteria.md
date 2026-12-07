---
title: "Acceptance Criteria: Phase 9: docs-refresh"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "docs refresh acceptance"
  - "screenshot refresh criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/009-docs-refresh"
    last_updated_at: "2026-12-06T11:06:10Z"
    last_updated_by: "docs-refresh-lane"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-009-docs-refresh"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Acceptance Criteria: Phase 9: docs-refresh

<!-- SPECKIT_LEVEL: 2 -->

<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `009-docs-refresh`
**Level:** 2
**Status:** In Progress
**Date:** 2026-12-06
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the docs after the fixes, When `/local-doc-alignment system-skilled-bots` runs again, Then its report lists no open finding | Not met. Runs 1 to 4 found 33, 24, 13 and 9 findings, each set fixed after its cited code was read again (`evidence/alignment/run1-report.md` to `run4-report.md`). Run 5 could not read a doc: the provider's daily cap stopped all three lanes and the critic (`evidence/alignment/run5-report.md`). Runs 6 to 9 read the docs after the cap reset and found 33, 18, 9 and 9 findings with an Opus critic that also looked for copies of each wrong claim in sibling docs. Every one was fixed after its cited code was read (`evidence/alignment/run6-report.md` to `run9-report.md`). No run has yet returned with none open | Unmet | - |
| AC-002 | REQ-002 | Given the sheet test, When it runs before and after the `manualLines` fix, Then it fails first and passes after | `evidence/red/channel-setup-red.txt` (1 failed), `evidence/green/channel-setup-green.txt` (44 passed) | Met | - |
| AC-003 | REQ-002 | Given BOT-184, When a DeepSeek worker runs it on the stub and on pi, Then both rows read PASS | `evidence/scenario-runs.md` rows BOT-184 stub and pi, logs `runs/BOT-184-stub-r2.txt` and `runs/BOT-184-external-r2.txt` | Met | - |
| AC-004 | REQ-003 | Given the published pictures, When the contact sheet's `<img>` sources are counted against `find assets/screenshots -name '*.png'`, Then both read 162 and every source exists | `grep -o '<img ' contact-sheet.html | wc -l` printed 162, `find ... -name '*.png' | wc -l` printed 162, 0 missing sources | Met | - |
| AC-005 | REQ-003 | Given the capture runs at `744bb64dcea`, When their run records are read, Then 112 desktop and 16 phone shots are settled or nosettle with no failed shot | `evidence/capture/desktop-run.tsv` 101 settled and 11 nosettle, `evidence/capture/phone-run.tsv` 16 settled | Met | - |
| AC-006 | REQ-004 | Given `ARCHITECTURE.md`, When each `bots.cjs:N` pointer is printed beside its line, Then each lands on the statement its sentence names | `evidence/pointers-verified.txt`, 131 pointers | Met | - |
| AC-007 | REQ-005 | Given `fable-review.md`'s four Do not adopt tables, When `decision-record.md` ADR-001 is read, Then it holds every row with a reason | ADR-001 holds 7, 7, 5 and 6 rows, 25 in all | Met | - |
| AC-008 | REQ-006 | Given the playbook, When the validator runs, Then it prints `scenarios=160`, `operator=154` and `violations=0` | `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=160 categories=19 operator=154 routing_gold_excluded=6 violations=0 warnings=0` | Met | - |
| AC-009 | REQ-007 | Given the hub description of 128 characters, When strict packaging and `parent-skill-check.cjs` run, Then both pass with no description warning | `package_skill.py --check --strict` prints `Result: PASS` with no description warning, `parent-skill-check.cjs .skilled/skills/system-skilled-bots` prints `OK ... 0 warnings`, and the hub manifest re-minted for the new description reads `fresh` in `compiled-route-guard.cjs` | Met | - |
| AC-010 | REQ-001 | Given the close gate, When `npm test`, `npm run typecheck`, `cargo test`, `cargo fmt --check` and `cargo clippy -D warnings` run, Then each exits 0 | `npm test` through `suite-lock.sh`: `Tests  1885 passed (1885)`, baseline 1884 plus the new case. `npm run typecheck` exit 0. `cargo test --locked`: 16 `test result: ok`, 0 failed. `cargo fmt --check` exit 0. `cargo clippy --all-targets -- -D warnings` exit 0 | Met | - |
| AC-011 | REQ-001 | Given the child, When the coordinator reviews it, Then the review accepts it | Four Opus 5.5 medium reviews. Round 1 found 0 P0, 2 P1 and 7 P2 on `99c35c4ee0c`, round 2 found 2 P1 and 3 P2 on `483d2458554`, round 3 found 1 P1 and 7 P2 on `b6f67765426`, each fixed. Round 4 on `615d6c43795` printed `VERDICT PASS P0=0 P1=0 P2=3`, and its three P2 replacements are applied | Met | - |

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

**Closeable:** No

AC-001 is unmet until the confirming alignment run reads the docs after the provider cap resets.
<!-- /ANCHOR:closure -->
