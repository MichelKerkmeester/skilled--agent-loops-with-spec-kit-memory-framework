---
title: "Implementation Summary"
description: "Built state of phase 17: the architecture map, its HTML system map, the link lines and 81 plan-conflict fixes."
trigger_phrases:
  - "architecture map implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map"
    last_updated_at: "2026-11-30T04:30:00Z"
    last_updated_by: "018-017-unit-orchestrator"
    recent_action: "Closed the unit: every acceptance row Met and the gates green"
    next_safe_action: "Re-check rows 69 to 81, then merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-017-architecture-map"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 017-architecture-map |
| **Status** | Complete |
| **Completed** | 2026-11-30 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The skill root now holds `ARCHITECTURE.md` and `assets/architecture-map.html`, and both `README.md` and `SKILL.md` link them. The plans of 13 later children were corrected in 81 literal fixes, so none of them builds against a connection the code does not have.

### Phase 17: architecture-map

This phase gives you one place where the whole of skilled bots and how it connects is planned and documented, before any other 018 child builds, and kept current by each of them. It documents how every part connects as built and as the 018 children will leave it, in one `ARCHITECTURE.md` with ASCII diagrams and one HTML system map.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `.skilled/skills/system-skilled-bots/assets/architecture-map.html` | Created | Architecture doc and HTML system map |
| `.skilled/skills/system-skilled-bots/README.md`, `.skilled/skills/system-skilled-bots/SKILL.md` | Modified | One link line each |
| `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map/evidence/` | Created | `review.md`, the Opus high review record, `link-review.md`, the Fable medium link review, and `plan-conflicts.md`, the writer's 47 plan conflicts plus 34 found by the link review The conflicts cover `018-channel-setup` and `019-first-run-setup` and reading the parity interaction spec and key map of `016.004` |
| The `spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md` and `implementation-summary.md` that `plan-conflicts.md` names, in children 001 to 004, 006 to 010, 013, 015, 018 and 019, with their regenerated `graph-metadata.json` | Modified | One literal fix per row, 81 rows |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Four waves. W1 confirmed the merges and wrote `Base:`. In W2, Fable 5.2 high wrote both product files and the conflict list. A fresh Opus high review returned REVISE, Fable high revised once and the Opus high re-check passed. In W3, Vibe workers wrote the AR-13 citation fix, the two link lines and every plan-conflict fix, one worker per file. Each fix was replayed in memory first and every worker's file was compared byte for byte with that replay. The Fable medium link review asked for two more rounds of rows, 48 to 68 and 69 to 81, and passed round 2.

Base: ec905e66069c15f4657c12fa4bb574308743843e

W1 confirmed on 2026-11-30 at the Base commit. `7abc37ddf0d` (016.004) and `e96dc2fa237` (017) are both ancestors of HEAD and of `system-skilled-bots`. Both 016.004 design files and both guides exist. The Measured Behavior checks still show the gap: both product files are missing, 51 modules, 19 verbs, and `system-deep-loop/ARCHITECTURE.md` validates as `readme` at exit 0.

### Dispatches

| Task | Role | Model | Effort | Outcome |
|------|------|-------|--------|---------|
| T002 | writer | fable | high | Wrote `ARCHITECTURE.md` (834 lines), `assets/architecture-map.html` (8 SVG panels) and `evidence/plan-conflicts.md` (47 rows) |
| T003 | review | opus | high | REVISE, 2 P1 and 10 P2 |
| T004 | revision | fable | high | One revision pass over the twelve findings |
| T004 | re-check | opus | high | PASS, one P2 left (AR-13). `evidence/review.md` ends `Final verdict: PASS` |
| AR-13, T005, T006 | build | vibe | deepseek-flash max | One worker per file, 31 workers |
| Z2 | link review | fable | medium | revise, 2 P1 and 4 P2, recorded in `evidence/link-review.md` |
| Z2 fixes | build | vibe | deepseek-flash max | Plan-conflict rows 48 to 68, one worker per file, 20 workers |

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | The whole child is new: the 018 plan held sixteen children and no architecture map | Operator request and three AskUserQuestion answers of 2026-11-29, recorded in Q040 |
| 2 | It is numbered 017 but builds first, in W19 alone, and every later wave shifts by one | "First 018 step, kept current (Recommended)". Taking the next free number renames no folder |
| 3 | `ARCHITECTURE.md` is validated as `readme` | `validate_document.py` lists no architecture class, and on `system-deep-loop/ARCHITECTURE.md` it warns `document_type_fallback` without `--type` and exits 0 with `--type readme` |
| 4 | Planned connections carry a child slug, not a child number | A number such as `018.010` is a spec id, which the product voice rules keep out of a skill doc |
| 5 | There is no Z1 or Z3 | The Opus high review replaces the Fable medium pass, by the operator's answer "Fable high writes, Opus reviews (Recommended)" |
| 6 | Z2, a Fable 5.2 medium review of the link lines and the plan-conflict edits, is added | 018's D5 asks for a Fable medium review of each child before it merges, and the Opus high review covers only the two architecture files. An orchestrator auto-decision of 2026-11-29, for operator review |
| 7 | D9 is deleted | The rename child 015 owns the rename in both architecture files, and in W19 the mode folder is still `bots-author/`, which D5's `path:line` rule must be free to cite (plan review ruling, 2026-11-29) |
| 8 | AUTO-DECISION: D5 outranks the architecture template's rule "Describe current reality. Planned behavior goes in a spec, not here" | D5 and MAP-01 are frozen unit decisions that ask for each part as built and as planned. Proposed template amendment: allow tagged planned connections when a skill's own decision record asks for them. The operator approved it on 2026-11-30 through AskUserQuestion ("Allow tagged planned (Recommended)"), and it landed in `architecture-template.md` version 1.2.2.0 |
| 9 | AUTO-DECISION: the setup connections are tagged `[planned: channel-setup]` and `[planned: first-run-setup]`, and any other later child's connection takes its folder slug | D5's slug rule. The seven tags the tags check names are the floor, not the full set |
| 10 | AUTO-DECISION: the `/design:diagram` style-guide gate takes option (e), the shipped default | Options (a) to (d) write `style-guide.md`, which is outside this child's files |
| 11 | AUTO-DECISION: `plan-conflicts.md` uses `\| # \| Child \| File \| Section \| Plan says \| Code does \| Fix \| State \|`, State last with no trailing space | The `\| open \|$` check misses a row with a trailing space |
| 12 | AUTO-DECISION: in T006 the orchestrator flips the `plan-conflicts.md` rows to `fixed` itself after each worker's edit is verified | Several workers marking rows in the one file at once would break the same-file rule |
| 13 | AUTO-DECISION: the `graph-metadata.json` that strict validation rewrote in each of the 13 edited children is kept | The rewrite only derives the key files the edited docs now name, such as `installer.ts` and `label.ts` in 010, so a restore would leave the metadata stale. CHK-060's path list does not name these files, and Z4 records them there |
| 14 | AUTO-DECISION: row 66 edits the completion criteria in 015's `goal.md` | Its mirror loop is the same check as C5 and V-009, so leaving it at five scripts would contradict the fixed rows |
| 15 | AUTO-DECISION: AC-009 of 015 checks the four skill links with `test -L` on the two new links and `! test -L` on the two old ones | A plain `ls` or `test -e` passes on a dangling link, which is the failure the Z2 finding names |
| 16 | AUTO-DECISION: the new `cli.rs` owner row in 003's plan names REQ-004 and no single `ct` test | REQ-004 covers F030, F109 and F108, and the docs do not say which of them holds the cancelled read |
| 17 | AUTO-DECISION: the 018 map row for this child reads `Complete`, and the 018 `spec.md` joins the diff | `Complete` is the word the 003 map uses for the merged guides child. CHK-060 does not name the map row or the 13 children's `graph-metadata.json`, and Deviation 13 covers the latter |
| 18 | AUTO-DECISION: the 018 parent `graph-metadata.json` that validation rewrote is restored | The rewrite dropped `011-declared-chain/goal.md` from its key files. The 018 tree still validates with 20 `RESULT: PASSED` after the restore |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| `ARCHITECTURE.md` follows sk-doc's skill architecture template with its eight fixed sections, and its diagrams are ASCII in fenced `text` blocks | The template fixes the eight sections, and the diagrams are ASCII with no Mermaid |
| The HTML map is one standalone file built through `/design:diagram` with `--output-format html-svg` | It opens with `<!doctype html>` and draws the map as inline SVG |
| Fable 5.2 high writes both files and a fresh Opus high agent checks every claimed connection against the code | On `REVISE` Fable high makes one revision pass and Opus high re-checks, and the record's last line reads `Final verdict: PASS` |
| The writing tasks stop at `HANDOFF ARCHITECTURE`, and Vibe writes only the link lines and the packet docs | The unit orchestrator cannot dispatch agents, so the top orchestrator dispatches the writer and the reviewer |
| A planned connection is tagged `[planned: <child slug>]` and a built one `[built: <child slug>]` | A `Waived` row shows no connection, and every current-state claim cites `path:line` |
| The docs are in product voice, as 017's guides are | No spec id, no `specs/` path, no phase talk and no use of the word "packet", so a mode lives in a "mode folder" |
| The writer lists every wrong connection in `evidence/plan-conflicts.md`, one row per conflict ending `\| open \|` or `\| fixed \|`. It also covers `018-channel-setup` and `019-first-run-setup`, and reads the parity interaction spec and key map of `016.004` | Each is fixed in that child's spec docs through a Vibe brief before that child builds |
| The skill-root entry follows `.skilled/repo-rules/skill-hub-routing.md` as 017 did | No mode, router or manifest file changes, so `generate-leaf-manifest.cjs --check` and `parent-skill-check.cjs` still pass |
| The commit hook's re-mint of the two compiled-routing activation manifests, `.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-skilled-bots/manifest.json` and `specs/sk-doc/z_archive/019-skill-routing-refactor/015-router-unification-program/013-live-activation/activation/system-skilled-bots/manifest.json`, is kept | Only `selectedPolicy.effectivePolicyHash` changed in each. The hash is compiled from the hub's three authored files (`.skilled/bin/lib/compiled-routing/009-parent-hub-rollout/011-system-skilled-bots/harness/build-artifacts.cjs:47`), and the new link line in `SKILL.md`, one of the three, moved it (`build-artifacts.cjs:51`). D8 holds, because no mode, router or leaf-manifest file changed. `generate-leaf-manifest.cjs --check`, `parent-skill-check.cjs` and `compiled-route-sync.cjs --check` all exit 0 |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Acceptance rows | 13 of 13 `Met`. `rg -c '\| Unmet \|' acceptance-criteria.md` prints nothing |
| `validate_document.py ARCHITECTURE.md --type readme` | `VALID`, `Total issues: 0`, exit 0 |
| `hvr_scan.py ARCHITECTURE.md` | `hard blockers: 0`, exit 0 |
| Module, verb and tag loops | Print nothing over 51 modules, 19 verbs and 7 tags |
| `evidence/review.md` | One `Final verdict: PASS` line, rows P01 to P12 |
| `evidence/plan-conflicts.md` | 81 rows, all `fixed`, no `open` row |
| `generate-leaf-manifest.cjs --check` and `parent-skill-check.cjs` | `leaf-manifest.json OK`, exit 0, and `OK: parent-skill-check`, 0 warnings |
| `npm test` in the runtime | 57 files and 829 tests passed, exit 0, the same as the baseline |
| `validate-playbook-package.cjs --package system-skilled-bots` | `PASS`, `scenarios=58`, `violations=0 warnings=0` |
| `validate.sh` on the packet with `--recursive --strict` | Exit 0, 19 `RESULT: PASSED`, none failed |
| `check-goal.cjs` on this folder, the 018 parent and the 13 edited children | `RESULT: PASSED (5/5 checks)` for each |
| The child-write loop | `bots: child-write-refused` twice |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The line estimate.** The Level 2 rating rests on an inferred estimate, not a measurement: an S row is about 90 lines with tests and an M row about 300, and this phase holds one of each. The diff size after the build confirms or corrects it.
2. **The module and verb counts.** The module check reads 51 modules in `runtime/lib` and the verb check reads 19 verbs in `bots --help`, both at `ba5e43cfd1b`. Every 018 child adds a module or a verb, so both counts move. Re-running the two loops on the merged code confirms the doc still names every one.
3. **The conflict list.** D7 rests on one read of the code by the writer, so a wrong connection that read misses stays in that child's spec docs. A later child's build that hits a connection its docs get wrong confirms a miss.
<!-- /ANCHOR:limitations -->

---
