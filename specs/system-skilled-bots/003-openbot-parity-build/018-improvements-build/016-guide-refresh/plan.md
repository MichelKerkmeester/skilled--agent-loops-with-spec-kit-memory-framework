---
title: "Implementation Plan: Phase 16: guide-refresh"
description: "Six waves refresh both guides on Vibe `deepseek-flash` at max: the surface read and the inventory, every block rerun, the two guides, the example runs and the Fable pass, the fixes, then the gates."
trigger_phrases:
  - "guide refresh plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/016-guide-refresh"
last_updated_by: "018-016-orchestrator"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 16: guide-refresh

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown in the skill folder `.skilled/skills/system-skilled-bots` and in this folder, with the Node one-liners that check it |
| **Framework** | The sk-doc validators `validate_document.py`, `hvr_scan.py` and `install-guide-contract.test.cjs`, and the Node CLI `.skilled/bin/bots.cjs` as the source of every literal the guides quote |
| **Storage** | None. Every block runs in a `mktemp -d` world (D4), and no runtime file changes |
| **Testing** | The sk-doc validators, the human-voice scan, one Fable medium pass per guide and the Node one-liners of REQ-007 and REQ-011 |

### Overview
Both guides describe what 018 built. The install guide keeps its ten H2 sections and the user guide its twelve, with new material landing as H3 under an existing H2 (D2). Every `bash` block is run again on the merged code in a `mktemp -d` world (D4), a provider-bound step reads `Documented, not run here` (D5), and the 013 inventory's Verdict column is copied from `results.csv` (D10).
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Every unit in "Depends on" has merged into `system-skilled-bots`
- [x] The Measured Behavior checks in spec.md have been re-run on the merged code and still show the gap
- [x] `Base: <sha>` is written in implementation-summary.md

### Definition of Done
- [x] Both guides pass their class, the install guide passes the contract test, and the section counts stay at ten and twelve
- [x] Neither guide holds a hard voice blocker, and the voice evidence records two publish rows
- [x] Every built surface is named in a guide
- [x] Every `bash` block has a row in the example runs, and each row outside MESSAGING CLIENTS reads `ran` with an exit code and a transcript
- [x] The Fable medium pass records zero wrong claims for each guide
- [x] Every inventory verdict matches its results row
- [x] Strict validation passes and no acceptance row reads `Unmet`
- [x] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Evidence-first document refresh

### Key Components
- **`$SK/INSTALL-GUIDE.md`**: Keeps its ten H2 sections, and new material lands as H3 under an existing H2 (D2).
- **`$SK/USER-GUIDE.md`**: Keeps its twelve H2 sections, and the tunnel subsection sits under `## 8. LOOPS AND WORKFLOWS` (D2, D7).
- **`$P/013-manual-testing-scenarios/scratch/scenario-inventory.md`**: Its Verdict column is copied from `results.csv` (D10).
- **`$F/evidence/`**: One row per `bash` block in `example-runs.md`, the voice scan, the claim review and the transcripts (D4, D9).
- **`$F/scratch/`**: The `mktemp -d` world, a copy of 017's `scratch/world.sh`, and the surface and delta notes (D4).

### Data Flow
T002 reads the merged `bots --help`, every refusal name and the crate key table into `scratch/surface.md`, and writes `scratch/delta.md` from the section map. T004 then runs every `bash` block of both guides on the merged code in a `mktemp -d` world, and `evidence/example-runs.md` holds one row per block (D4). T005 and T006 write the two guides from those notes, keeping ten H2 sections in the install guide and twelve in the user guide (D2), and the setup additions in spec.md. T008 runs one Fable medium pass per guide, and T009 fixes what it finds, rerunning any changed block (D9).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$SK/INSTALL-GUIDE.md` | Owns the install path: the `listen:<channel>` and `intake` jobs, the three new config keys and the named refusals | update | REQ-002, and REQ-005 for the named surfaces |
| `$SK/USER-GUIDE.md` | Owns the operator path: the recipes, the verbs, the keys and the tunnel subsection | update | REQ-003, REQ-005 and REQ-010 |
| `$P/013-manual-testing-scenarios/scratch/scenario-inventory.md` | Owns the Verdict column, copied from `results.csv` | update | REQ-011 |
| `$F/evidence/` | Owns the example runs, the voice scan, the claim review and the transcripts | update | REQ-007, REQ-008 and REQ-009 |
| `$F/scratch/` | Owns the `mktemp -d` world and the surface and delta notes | update | REQ-007 |
| `.skilled/bin/bots.cjs` | The Node CLI whose `--help`, refusal names and flags every guide literal is copied from | unchanged | REQ-006 |
| `.skilled/crates/bots-tui` | The crate whose key table T002 reads into `scratch/surface.md` | unchanged | REQ-005 |
| `validate_document.py`, `hvr_scan.py` and `install-guide-contract.test.cjs` | The sk-doc validators that read both guides | unchanged | REQ-002, REQ-003 and REQ-004 |

Required inventories:
- Same-class producers: `rg -n 'bots runs|bots workflow check|bots intake listen|bots schedule preview|bots grants list|listen:|skilledTree|fatigueThreshold' $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md`.
- Consumers of changed symbols: `rg -n '### Recipe [1-7]: |/healthz|Documented, not run here' $SK/USER-GUIDE.md $F/evidence`.
- Matrix axes: the axes are the two guides and the block kind, a local block or a provider-bound block. The required rows are REQ-007 and REQ-009.
- Algorithm invariant: the invariant is that every `bash` block of both guides has one row in `evidence/example-runs.md`, and a row outside MESSAGING CLIENTS reads `ran` with an exit code and a transcript (D4). The adversarial case is a provider-bound step, which reads `Documented, not run here` and is the only kind allowed to read `not-run` (D5).
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 3 | T001 (orchestrator) REQ-001 and `Base:`. T002 `scratch/surface.md`: the merged `bots --help`, every refusal name, the crate key table, and `scratch/delta.md` from the section map. T003 the inventory (IO-36) | REQ-011, and `rg -c '^exit codes: ' $F/scratch/surface.md` prints `1` |
| W2 | 1 | T004 run every block serially, the intake and tunnel probes included | T004's verify prints at least `49` |
| W3 | 2 | T005 the install guide, sequential section briefs. T006 the user guide, sequential section briefs | REQ-002, REQ-003, REQ-005, REQ-010 |
| W4 | 1 | T007 `evidence/example-runs.md`. T008 the Fable medium pass per guide. T010 the Fable medium pass over the architecture map against the merged code | REQ-007, REQ-012 |
| W5 | 2 | T009 fixes, one worker per guide, rerunning any changed block | REQ-004, REQ-006, REQ-008, REQ-009 |
| W6 | 1 | Z4 | S7 |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Row | File it reads | Check it needs | Tool |
|-----|-----|---------------|----------------|------|
| REQ-001 | Gate | `$N/0{01,02,03,04,05,06,07,08,09,10,11,12,13,14,15,17,18,19}-*/acceptance-criteria.md` | The `Unmet` count prints `0` | `rg` |
| REQ-002 | Guides | `$SK/INSTALL-GUIDE.md` | `validate_document.py --type install_guide` prints `Total issues: 0`, `install-guide-contract.test.cjs` exits 0, and the H2 count prints `10` | `python3`, `node --test`, `rg` |
| REQ-003 | Guides | `$SK/USER-GUIDE.md` | `validate_document.py --type readme` exits 0, and the H2 count prints `12` | `python3`, `rg` |
| REQ-004 | Guides | `$SK/INSTALL-GUIDE.md`, `$SK/USER-GUIDE.md` and `$F/evidence/voice.md` | `hvr_scan.py` exits 0, and the publish count prints `2` | `python3`, `rg` |
| REQ-005 | Guides | Both guides | The eight-surface loop prints nothing | `bash`, `rg` |
| REQ-006 | Guides | Both guides and the merged code | 017's V-005 command, with `S+'scripts/setup-bootstrap.cjs'`, `S+'scripts/recipe-instantiate.cjs'` and `.skilled/commands/bots/create.md` added to its code list, prints a third number of `0` | `bash`, `rg` |
| REQ-007 | Guides | `$F/evidence/example-runs.md` | 017's V-007 command with `E` set to this folder's `evidence/` prints `0 true true` | `node` |
| REQ-008 | Guides | `$F/evidence/claim-review.md` | The two Fable medium rows print `2` | `rg` |
| REQ-009 | WF-20 | `$F/evidence/transcripts/tunnel-up.txt` and `tunnel-down.txt` | Each prints its one `exit=` line, and the user guide names `/healthz` | `rg` |
| REQ-010 | Guides | `$SK/USER-GUIDE.md` and this folder's transcripts | The recipe count prints `7`, and 017's V-008 command prints `clean` | `rg`, `bash` |
| REQ-011 | IO-36 | `$P/013-manual-testing-scenarios/scratch/scenario-inventory.md` | The inventory one-liner prints `0` | `node` |
| REQ-012 | Map | `$SK/ARCHITECTURE.md` and `$F/evidence/claim-review.md` | `rg -c '\[planned:' $SK/ARCHITECTURE.md` prints nothing, the module and verb checks of child 017 (its V-005 and V-006) print nothing, and `rg -c '^\| ARCHITECTURE\.md \| [1-9][0-9]* \| 0 \| fable \| medium \|$' $F/evidence/claim-review.md` prints `1` | `rg` |

The whole-gate checks the goal names:

| Gate | Check |
|------|-------|
| Goal 1 | Both guides pass their class, the install guide passes the contract test, and the section counts print `10` and `12` |
| Goal 2 | `hvr_scan.py` exits 0 and `evidence/voice.md` prints `2` publish rows |
| Goal 3 | The eight-surface loop prints nothing |
| Goal 4 | The example-runs one-liner prints `0 true true` |
| Goal 5 | `evidence/claim-review.md` prints `2` |
| Goal 6 | The inventory one-liner prints `0` |
| Goal 7 | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `018.017` `017-architecture-map` | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds, so REQ-012 would have nothing to check |
| `018.001` to `018.015`, `018.018` and `018.019` | Internal | Yellow | A guide cannot describe a surface that has not merged, so REQ-005 would have nothing to find |
| `017` `017-user-and-install-guides` | Internal | Green, merged before W34 | There would be no guide to refresh, and REQ-002 and REQ-003 would have nothing to validate |
| `npm` in `$RT` | Not in scope | N/A | The Files list names no runtime file, so no runtime test and no type check runs |
| `cargo` | Not in scope | N/A | The crate is not in this child's Files list, so no crate gate runs |
| `python3` and the sk-doc validators | Internal | Green | REQ-002, REQ-003 and REQ-004 cannot run |
| `node` | Internal | Green | The contract test, REQ-007 and REQ-011 cannot run |
| `bash`, `rg`, `curl` and `mktemp` | Internal | Green | The blocks cannot be rerun in a `mktemp -d` world (D4) |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A guide names a surface the merged code does not hold, a `bash` block fails on the merged code, or the inventory's Verdict column disagrees with `results.csv`.
- **Procedure**: Revert this child's commits in reverse order, newest first. D1 says it writes only the two guides, the inventory file and its own folder, so no runtime file and no code path is touched. The inventory's Verdict column is copied from `results.csv` (D10), so a revert loses no executed result. Every block ran in a `mktemp -d` world (D4), so no launchd job is left behind.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.001 to 018.015 ─┐
018.017 to 018.019 ─┤
                    ├──► 018.016
017 ────────────────┘
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| `017` `017-user-and-install-guides` | `016`, which merged before it | `018.016` |
| `018.017` `017-architecture-map` | `017` merged, and `016.004` merged with its `design/interaction-spec.md` and `design/key-map.md` | Every other 018 child |
| `018.001` `001-trust-gates` | `018.017`, `017` merged and `016.004` approved | `018.003`, `018.006`, `018.007`, `018.010`, `018.013` and `018.018` |
| `018.002` `002-cli-clarity` | `018.017` and `017` merged | `018.004`, `018.006`, `018.007`, `018.018` and `018.019` |
| `018.003` `003-screen-fixes` | `018.017`, `018.001` and `016.004` approved | `018.004` |
| `018.004` `004-routine-clock` | `018.017`, `018.002`, `018.003` and `018.006` | `018.007` and `018.008` |
| `018.005` `005-recipe-gallery` | `018.017`, `017` merged and `018.015` | `018.006` and `018.019` |
| `018.006` `006-declared-workflows` | `018.017`, `018.001`, `018.002` and `018.005` | `018.004`, `018.010`, `018.011` and `018.019` |
| `018.007` `007-channel-health` | `018.017`, `018.001`, `018.002` and `018.004` | `018.008`, `018.009`, `018.010`, `018.012` and `018.018` |
| `018.008` `008-record-provenance` | `018.017`, `018.004` and `018.007` | `018.009`, `018.010`, `018.011`, `018.012` and `018.013` |
| `018.009` `009-screen-commands` | `018.017`, `018.007`, `018.008` and `016.004` approved | `018.010`, `018.013` and `018.019` |
| `018.010` `010-event-intake` | `018.017`, `018.001`, `018.006`, `018.007`, `018.008` and `018.009` | `018.011` and `018.014` |
| `018.011` `011-declared-chain` | `018.017`, `018.006`, `018.008` and `018.010` | `018.012` and `018.014` |
| `018.012` `012-channel-messages` | `018.017`, `018.007`, `018.008` and `018.011` | `018.013` and `018.018` |
| `018.013` `013-grants-and-skills` | `018.017`, `018.001`, `018.008`, `018.009`, `018.012` and `016.004` approved | `018.014` and `018.018` |
| `018.014` `014-trigger-extensions` | `018.017`, `018.010`, `018.011` and `018.013` | `018.018` |
| `018.015` `015-create-mode-rename` | `018.017` and `017` merged | `018.005`, `018.019` and `018.016` |
| `018.018` `018-channel-setup` | `018.017`, `018.001`, `018.002`, `018.007`, `018.012`, `018.013` and `018.014` | `018.019` |
| `018.019` `019-first-run-setup` | `018.017`, `018.002`, `018.005`, `018.006`, `018.009`, `018.015` and `018.018` | `018.016` |
| `018.016` `016-guide-refresh` | `018.001` to `018.015` and `018.017` to `018.019`, each merged, and 017 | None |

The table lists the edges that reach this child. The 018 plan holds the full map.
<!-- /ANCHOR:phase-deps -->

---
