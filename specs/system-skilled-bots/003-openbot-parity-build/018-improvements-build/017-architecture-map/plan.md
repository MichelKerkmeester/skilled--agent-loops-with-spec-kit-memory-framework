---
title: "Implementation Plan: Phase 17: architecture-map"
description: "Four waves: the merge check and `Base:`, the handoff where Fable 5.2 high writes both files and a fresh Opus high agent reviews them, the two link lines and the conflict fixes on Vibe `deepseek-flash` at max, then the gates."
trigger_phrases:
  - "architecture map plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 17: architecture-map

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown in `$SK/ARCHITECTURE.md`, `$SK/README.md` and `$SK/SKILL.md` plus one standalone HTML file with inline SVG at `$SK/assets/architecture-map.html` |
| **Framework** | The sk-doc validators `validate_document.py` and `hvr_scan.py`, the `/design:diagram` workflow with `--output-format html-svg` (D2) and the TypeScript runtime under `$RT` and the Node CLI `$B` as the source of every claim the map makes |
| **Storage** | None. No D row names a file under the bots state root, and the child writes no runtime file |
| **Testing** | The sk-doc validators, the human-voice scan, the module and verb loops of REQ-005 and REQ-006 and the fresh Opus high review (D3) |

The Files list names no runtime file and no crate file, so no vitest run and no cargo gate applies. The runtime modules under `$RT` and the CLI `$B` are read as the source of every claim, never changed.

### Overview
One place where the whole of skilled bots and how it connects is planned and documented before any other 018 child builds, and each later child keeps it current. `ARCHITECTURE.md` follows sk-doc's skill architecture template with its eight fixed sections and ASCII diagrams in fenced `text` blocks (D1), and the HTML map is one standalone file built through `/design:diagram` (D2). Every part is shown twice, as built and as planned, each planned connection tagged `[planned: <child slug>]` until that child lands (D5).
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit in "Depends on" has merged into `system-skilled-bots`
- [ ] The Measured Behavior checks in spec.md have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in implementation-summary.md

### Definition of Done
- [ ] Both product files exist, the HTML map opens with `<!doctype html>` and holds an `<svg>`
- [ ] `ARCHITECTURE.md` passes the `readme` class and holds no hard voice blocker
- [ ] No spec id, `specs/` path, phase talk or "packet" appears in `ARCHITECTURE.md`
- [ ] Every module in `runtime/lib/*.ts` and every top-level verb in `bots --help` is named in `ARCHITECTURE.md`
- [ ] The fresh Opus high review records `Final verdict: PASS`
- [ ] `README.md` and `SKILL.md` link both files, the routing files are unchanged, and no plan conflict is left open
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Tagged connection map

### Key Components
- **`$SK/ARCHITECTURE.md`**: The map itself. It follows sk-doc's skill `ARCHITECTURE.md` template, `sk-create-readme/assets/architecture-template.md`, with its eight fixed sections, and its diagrams are ASCII in fenced `text` blocks with no Mermaid (D1). Every part is shown as built and as planned, and every current-state claim cites `path:line` (D5).
- **`$SK/assets/architecture-map.html`**: One standalone file built through `/design:diagram` with `--output-format html-svg`. It opens with `<!doctype html>` and draws the map as inline SVG (D2).
- **`$SK/README.md` and `$SK/SKILL.md`**: One link line each, written by Vibe, so the skill root points at both files (D4, D8).
- **`$F/evidence/review.md`**: The Opus high record of every claimed connection checked against the code, and its last line reads `Final verdict: PASS` (D3).
- **`$F/evidence/plan-conflicts.md`**: One row per place a later child's plan gets a connection wrong, `018-channel-setup` and `019-first-run-setup` included, each ending `| open |` or `| fixed |`. It also reads the parity interaction spec and key map of `016.004` (D7).
- **Later children's spec docs**: Only where `plan-conflicts.md` names a conflict, one Vibe brief per file, before that child builds (D7).

### Data Flow
Fable 5.2 high reads the code and writes both files, and a fresh Opus high agent then checks every claimed connection against the code (D3). On `REVISE`, Fable high makes one revision pass and Opus high re-checks, and the record lands in `evidence/review.md` (D3). The writing tasks stop at `HANDOFF ARCHITECTURE`, so the top orchestrator dispatches the writer and the reviewer while Vibe writes only the link lines and the packet docs (D4). Every place a later child's plan gets a connection wrong is listed in `evidence/plan-conflicts.md` and fixed in that child's spec docs through a Vibe brief before that child builds (D7).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$SK/ARCHITECTURE.md` | Owns the map: every part as built and as planned, each connection tagged, every current-state claim citing `path:line` (D1, D5) | update | REQ-001 to REQ-006, REQ-011 |
| `$SK/assets/architecture-map.html` | Owns the standalone HTML map, opening with `<!doctype html>` and drawing inline SVG (D2) | update | REQ-008 |
| `$SK/README.md` and `$SK/SKILL.md` | Own the two link lines to both files (D4, D8) | update | REQ-009 |
| `$F/evidence/review.md` | Owns the Opus high record, whose last line reads `Final verdict: PASS` (D3) | update | REQ-007 |
| `$F/evidence/plan-conflicts.md` | Owns the conflict list, one row per conflict ending `\| open \|` or `\| fixed \|` (D7) | update | REQ-010 |
| Later children's spec docs | Take the fix for each conflict `plan-conflicts.md` names, one Vibe brief per file (D7) | update | REQ-010 |
| `$RT/lib/*.ts` | The 51 modules the map names, read as the source of every current-state claim (D5) | unchanged | REQ-005 |
| `$B` | The Node CLI whose `--help` verb lines the map names, 19 verbs at `ba5e43cfd1b` | unchanged | REQ-006 |
| `$CR` | The crate, whose terminal app and CLI boundary the map shows, read for its claims | unchanged | REQ-007 |
| `validate_document.py` and `hvr_scan.py` | The sk-doc validators that read `ARCHITECTURE.md` | unchanged | REQ-002, REQ-003 |
| `leaf-manifest.json` and the parent-skill check | The routing files that read the skill root, and no mode, router or manifest file changes (D8) | unchanged | REQ-009 |

Required inventories:
- Same-class producers: `rg -n '\[planned: |\[built: ' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html`.
- Consumers of changed symbols: `rg -n 'ARCHITECTURE\.md|architecture-map\.html' $SK/README.md $SK/SKILL.md`.
- Matrix axes: the axes are the two product files and the two tag states, `[planned: <child slug>]` and `[built: <child slug>]`. The required rows are REQ-005 and REQ-006, the 51 modules and the 19 verbs.
- Algorithm invariant: the invariant is that every current-state claim cites `path:line` and every planned connection carries a child slug (D5). The adversarial case is a `Waived` row, which shows no connection (D5).
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 (orchestrator) confirm `017-user-and-install-guides` has merged, write `Base:` | `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha |
| W2 | 0 | T002 `HANDOFF ARCHITECTURE`: the top orchestrator dispatches Fable 5.2 high to read the code and write `ARCHITECTURE.md`, the HTML map through `/design:diagram` and `evidence/plan-conflicts.md`, which also covers `018-channel-setup` and `019-first-run-setup` and reads the parity interaction spec and key map of `016.004`. T003 a fresh Opus high agent checks every claimed connection and writes `evidence/review.md`. T004 on `REVISE`, one Fable high revision pass and one Opus high re-check | REQ-001 to REQ-008, REQ-011 |
| W3 | 2 | T005 the link lines in `README.md` and `SKILL.md`, one worker each. T006 one Vibe brief per spec file `plan-conflicts.md` names, each marking its row `\| fixed \|` | REQ-009, REQ-010 |
| W4 | 1 | Z2, then Z4 | S7 |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Row | File it reads | Check it needs | Tool |
|-----|-----|---------------|----------------|------|
| REQ-001 | MAP-01 | `$SK/ARCHITECTURE.md` and `$SK/assets/architecture-map.html` | `ls` on both paths exits 0 | `ls` |
| REQ-002 | MAP-01 | `$SK/ARCHITECTURE.md` | `validate_document.py --type readme` exits 0 | `python3` |
| REQ-003 | MAP-01 | `$SK/ARCHITECTURE.md` | `hvr_scan.py` exits 0 | `python3` |
| REQ-004 | MAP-01 | `$SK/ARCHITECTURE.md` | The product-voice check exits 1, printing nothing | `rg` |
| REQ-005 | MAP-01 | `$SK/ARCHITECTURE.md` and `$RT/lib/*.ts` | The module loop prints nothing, over 51 modules | `bash`, `rg` |
| REQ-006 | MAP-01 | `$SK/ARCHITECTURE.md` and `$B` | The verb loop prints nothing, over 19 verbs | `bash`, `rg`, `node` |
| REQ-007 | MAP-01 | `$F/evidence/review.md` | The `Final verdict: PASS` count prints `1` | `rg` |
| REQ-008 | MAP-02 | `$SK/assets/architecture-map.html` | The first line prints `1` and the `<svg` count prints at least `1` | `head`, `rg` |
| REQ-009 | MAP-01 | `$SK/README.md`, `$SK/SKILL.md` and the routing files | The link count prints at least `1` for each file, `generate-leaf-manifest.cjs --check` exits 0 and the parent-skill check prints `1` | `rg`, `node` |
| REQ-010 | MAP-01 | `$F/evidence/plan-conflicts.md` and the child spec docs it names | `ls` exits 0 and the open count prints nothing | `ls`, `rg` |

No REQ needs a vitest or cargo test, because the child changes no runtime surface and its Files list names no crate file.

The whole-gate checks the goal names:

| Gate | Check |
|------|-------|
| Goal 1 | Both product files exist, the HTML map opens with `<!doctype html>` and holds an `<svg>` |
| Goal 2 | `ARCHITECTURE.md` passes the `readme` class and holds no hard voice blocker |
| Goal 3 | The product-voice check exits 1, so no spec id, `specs/` path, phase talk or "packet" appears |
| Goal 4 | The module and verb loops print nothing |
| Goal 5 | `evidence/review.md` prints `1` for `Final verdict: PASS` |
| Goal 6 | Both link lines print at least `1`, the leaf manifest check exits 0 and no plan conflict is left open |
| Goal 7 | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| `017` `017-user-and-install-guides`, merged | Internal | Green, merged before W19 | The two guides and their link lines in `README.md` and `SKILL.md` are the surface this child sits beside, so the map would have no neighbour to link from |
| `016.004` `004-claude-code-ui-parity`, merged with `design/interaction-spec.md` and `design/key-map.md` | Internal | Green | D7 reads both, so W19 cannot start until they merge. Met: 016.004 merged as `7abc37ddf0d` |
| `npm` in `$RT` | Not in scope | N/A | The Files list names no runtime file, so no runtime test and no type check runs |
| `cargo` | Not in scope | N/A | The crate is not in this child's Files list, so no crate gate runs |
| `python3` and the sk-doc validators | Internal | Green | REQ-002 and REQ-003 cannot run |
| `node` | Internal | Green | REQ-006 and REQ-009 cannot run |
| `bash`, `rg`, `ls` and `head` | Internal | Green | REQ-001, REQ-004, REQ-005, REQ-007, REQ-008 and REQ-010 cannot run |
| The `/design:diagram` workflow | Internal | Green | The HTML map cannot be built (D2) |
| Fable 5.2 high and a fresh Opus high agent | Internal | Green, dispatched by the top orchestrator | The two product files cannot be written or reviewed (D3, D4) |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A claimed connection fails the Opus high check and the revision pass does not clear it. A product file fails its class or the voice scan. A plan conflict is left open when its child builds.
- **Procedure**: Revert this child's commits in reverse order, newest first. D1, D2 and D8 say it writes two new files, two link lines and its own folder, so no runtime file, no mode, router or manifest file and no code path is touched. The two product files are new, so a revert deletes them and the two link lines go with them. Each conflict fix is one Vibe brief on a later child's spec docs, so a revert restores that child's docs before it builds.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
017 and 016.004 ──► 018.017 ──► 018.001 to 018.016, 018.018 and 018.019
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| `017` `017-user-and-install-guides` | None, it merges before W19 | `018.017` |
| `016.004` `004-claude-code-ui-parity` | Its research and review, merged with both design files. Operator approval gates only the screen children | `018.017` |
| `018.017` `017-architecture-map` | `017` merged, and `016.004` merged with its `design/interaction-spec.md` and `design/key-map.md` | `018.001` to `018.016`, `018.018` and `018.019` |

The table lists the edges that reach this child. The 018 plan holds the full map.
<!-- /ANCHOR:phase-deps -->

---
