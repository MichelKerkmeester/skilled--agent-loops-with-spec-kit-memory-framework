---
title: "Acceptance Criteria: Remove the SQLite style database and the FTS accelerator from sk-design-md-generator"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "remove style database acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "sk-design/022-remove-style-database"
    last_updated_at: "2026-12-11T15:04:21Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-022-remove-style-database"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Remove the SQLite style database and the FTS accelerator from sk-design-md-generator

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA
<!-- FILL: Fill the packet id, the level, the status and the date. GOOD: `004-rotate-logs-keep`. Level 1. Draft. 2026-10-24. WEAK: Packet TBD. -->

**Packet:** `sk-design/022-remove-style-database`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-11
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA
<!-- FILL: Write one row per requirement. The Then clause names a command. GOOD: AC-001: When `--keep 3` runs, Then `ls logs/archive | wc -l` prints 3. WEAK: The feature works. When a row repeats a review until no P0 or P1 is left, name a round cap and the exit for a round that makes no progress in the same row. GOOD: review again after each fix, at most 3 rounds, and a round whose P1 count does not fall stops with its findings kept as follow-ups. WEAK: review again until a round reports 0 active P1. -->

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the skill after the change, When `rg -l "node:sqlite\|DatabaseSync\|fts5"` runs over the skill without `node_modules` and `changelog`, Then it prints nothing and `styles/lib/database`, `styles/tests/database`, `styles/tests/oracle`, `styles/database` and `persistent-adapter.mjs` are absent | `rg -l` exit 1 with no output, the five paths absent, ranker now `.skilled/skills/sk-design/sk-design-md-generator/styles/lib/engine/rank-lexical.mjs:190` | Met | - |
| AC-002 | REQ-002 | Given the committed corpus, When `style-library.mjs query --request '{"text":"product interface restrained motion","limit":3}'` runs, Then it exits 0 and prints `ok: true`, `rankingMode: "source-scan"`, `degraded: false` and three cards | CLI exit 0, `ok true`, `source-scan`, `degraded false`, 3 cards, through `.skilled/skills/sk-design/sk-design-md-generator/styles/lib/engine/style-library.mjs:188` | Met | - |
| AC-003 | REQ-003 | Given the engine tests, When `node --test styles/tests/engine/index.mjs` runs, Then it reports 0 failures | `tests 21`, `pass 21`, `fail 0`, suite list `.skilled/skills/sk-design/sk-design-md-generator/styles/tests/engine/index.mjs:5` | Met | - |
| AC-004 | REQ-004 | Given the committed retrieval manifest, When `style-library.mjs build --check` runs, Then it exits 0 | `build --check` exit 0 against `.skilled/skills/sk-design/sk-design-md-generator/styles/lib/paths.mjs:28` | Met | - |
| AC-005 | REQ-005 | Given the repository, When `rg` searches `.skilled`, `.claude`, `.opencode` and `.env.example` for `persistent-adapter`, `SK_DESIGN_STYLE_DB`, `lib/database`, `tests/database`, `tests/oracle`, `rank-fts`, `useFts` and `--backend`, excluding changelogs, `.skilled/output` and the generated retrieval fixtures, Then it prints nothing | Both `rg` sweeps exit 1 with no output, facade entry `.skilled/skills/sk-design/sk-design-md-generator/styles/lib/engine/style-library.mjs:118` | Met | - |
| AC-006 | REQ-006 | Given the regenerated sk-doc fixtures, When `test_readme_manifest.py` and `test_readme_verdict_parity.py` run, Then they print `manifest=reproducible` and `PARITY PASS` and exit 0 | `.skilled/skills/sk-doc/scripts/tests/test_readme_manifest.py:79` printed `manifest=reproducible` and `.skilled/skills/sk-doc/scripts/tests/test_readme_verdict_parity.py:100` printed `PARITY PASS`, both exit 0 | Met | - |
| AC-007 | REQ-007 | Given a scan limit below the eligible record count, When `rankEligibleStyles` runs, Then it returns `degraded: true`, and the engine test for it passes | `.skilled/skills/sk-design/sk-design-md-generator/styles/tests/engine/rank-lexical.test.mjs:27` and `.skilled/skills/sk-design/sk-design-md-generator/styles/tests/engine/rank-lexical.test.mjs:44` pass against `.skilled/skills/sk-design/sk-design-md-generator/styles/lib/engine/rank-lexical.mjs:189` | Met | - |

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

Every criterion is Met with evidence observed in this run and confirmed by the gate review.
<!-- /ANCHOR:closure -->
