---
title: "Tasks: Phase 17: architecture-map"
description: "Nine tasks in four waves, from the setup gate and the start commit through the architecture writer, the Opus review and its revision pass, to the two link lines and the plan-conflict fixes, then the close."
trigger_phrases:
  - "architecture map tasks"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 17: architecture-map

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [W#] [P?] Description (file paths). Verify: the command prints the expected output`

Every command runs from the repository root. Paste this block once:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/018-improvements-build
SK=.skilled/skills/system-skilled-bots; RT=$SK/runtime; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
vt() { (cd "$RT" && NO_COLOR=1 npx vitest run "tests/$1" -t "^$2 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'); }
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
rows_tested() { for r in "$@"; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" "$RT/tests" "$CR/tests" "$CR/src" || echo "no test for $r"; done; }
F=$N/017-architecture-map
```

`vt <file> <ROW>` prints `1` when at least one test named `<ROW> ...` passes and none in the filter fails, `ct <prefix>` prints at least `1` and `rows_tested <rows>` prints nothing when every row has a test.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T000 Confirm every unit in Depends on has merged into `system-skilled-bots`, re-run the Measured Behavior checks of spec.md on the merged code, and write `Base: <sha>` (the output of `git rev-parse HEAD`) into `$F/implementation-summary.md`. It also confirms 016.004 has merged: `ls $P/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` exits 0. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha, and each Measured Behavior check still shows the gap. If a check no longer shows it, stop and report.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T001 [W1] Orchestrator: confirm `017-user-and-install-guides` has merged, write `Base:` (`$F/implementation-summary.md`). It also confirms 016.004 has merged: `ls $P/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` exits 0. Verify: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha.
- [x] T002 [W2] [P] `HANDOFF ARCHITECTURE`: the top orchestrator dispatches Fable 5.2 high to read the code and write `ARCHITECTURE.md`, the HTML map through `/design:diagram` and `evidence/plan-conflicts.md`. The writer covers the twelve parts P01 to P12 and tags the seven planned connections listed in spec.md (`$SK/ARCHITECTURE.md`, `$SK/assets/architecture-map.html`, `$F/evidence/plan-conflicts.md`). The conflict list also covers `018-channel-setup` and `019-first-run-setup`, and also reads the parity interaction spec and key map of `016.004`. Verify: REQ-001, `ls $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` exits 0. REQ-002, `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/ARCHITECTURE.md --type readme` exits 0. REQ-003, `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $SK/ARCHITECTURE.md` exits 0. REQ-004, `rg -i -e 'specs/' -e '\bREQ-[0-9]{3}\b' -e '\bAC-[0-9]{3}\b' -e '\bCHK-[0-9]{3}\b' -e '\bT0[0-9]{2}\b' -e '\bQ0[0-9]{2}\b' -e '\bphase [0-9]' -e 'this phase' -e '\bpacket\b' $SK/ARCHITECTURE.md` exits 1. REQ-005, `for f in $RT/lib/*.ts; do rg -q -F "$(basename "$f")" $SK/ARCHITECTURE.md || echo "missing $f"; done` prints nothing. REQ-006, `for v in $(node $B --help 2>&1 | sed -n 's/^  \([a-z][a-z-]*\).*/\1/p' | sort -u); do rg -q -F "bots $v" $SK/ARCHITECTURE.md || echo "missing $v"; done` prints nothing. REQ-008, `head -1 $SK/assets/architecture-map.html | rg -c -i '^<!doctype html>'` prints `1`, and `rg -c '<svg' $SK/assets/architecture-map.html` prints at least `1`.
- [x] T003 [W2] [P] A fresh Opus high agent checks every claimed connection and writes `evidence/review.md` (`$F/evidence/review.md`). It writes one row per part, each starting `| P<nn> |`. Verify: REQ-007, `rg -c '^Final verdict: PASS$' $F/evidence/review.md` prints `1`, and `for p in P01 P02 P03 P04 P05 P06 P07 P08 P09 P10 P11 P12; do rg -q "^\| $p \|" $F/evidence/review.md || echo "no review row for $p"; done` prints nothing.
- [x] T004 [W2] [P] On `REVISE`, one Fable high revision pass and one Opus high re-check (`$SK/ARCHITECTURE.md`, `$SK/assets/architecture-map.html`, `$F/evidence/review.md`). Verify: REQ-007, `rg -c '^Final verdict: PASS$' $F/evidence/review.md` prints `1` after the re-check.
- [x] T005 [W3] [P] The link lines in `README.md` and `SKILL.md`, one worker each (`$SK/README.md`, `$SK/SKILL.md`). Verify: REQ-009, `rg -l 'ARCHITECTURE\.md' $SK/README.md $SK/SKILL.md | rg -c .` prints `2`, `rg -l 'architecture-map\.html' $SK/README.md $SK/SKILL.md | rg -c .` prints `2`, `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --check $SK` exits 0, and `node .skilled/commands/doctor/scripts/parent-skill-check.cjs $SK | rg -c '^OK: parent-skill-check'` prints `1`.
- [x] T006 [W3] [P] One Vibe brief per spec file `plan-conflicts.md` names, each marking its row `| fixed |` (`$F/evidence/plan-conflicts.md`, and the spec docs it names). Verify: REQ-010, `ls $F/evidence/plan-conflicts.md` exits 0, and `rg -c '\| open \|$' $F/evidence/plan-conflicts.md` prints nothing.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] Z2 Fable 5.2 medium, one pass. Read the link lines in `$SK/README.md` and `$SK/SKILL.md` and every plan-conflict edit T006 made, against D1 to D8, the build goal's D1 to D6, 018's D1 to D9 and the child-write bar. Write `evidence/link-review.md` with rows `| Commit | Finding | Model | Effort | Verdict |`. Verify: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/link-review.md` prints at least `1`.
- [x] Z4 Orchestrator: run the gates, mark acceptance rows, write `implementation-summary.md`, set the 018 map status. Verify: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`.
<!-- /ANCHOR:phase-3 -->

---

## Waves

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 (orchestrator) confirm `017-user-and-install-guides` has merged, write `Base:` | `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha |
| W2 | 0 | T002 `HANDOFF ARCHITECTURE`: the top orchestrator dispatches Fable 5.2 high to read the code and write `ARCHITECTURE.md`, the HTML map through `/design:diagram` and `evidence/plan-conflicts.md`. T003 a fresh Opus high agent checks every claimed connection and writes `evidence/review.md`. T004 on `REVISE`, one Fable high revision pass and one Opus high re-check | REQ-001 to REQ-008, REQ-011 |
| W3 | 2 | T005 the link lines in `README.md` and `SKILL.md`, one worker each. T006 one Vibe brief per spec file `plan-conflicts.md` names, each marking its row `\| fixed \|` | REQ-009, REQ-010 |
| W4 | 1 | Z2, then Z4 | S7 |

The executor is Vibe `deepseek-flash` at max. A failed worker re-runs once on Vibe, then on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, and a unit that fails both is held. No two live workers ever write the same file. Tasks that share a file run one after another in one worker slot.

---

<!-- ANCHOR:completion -->
## Completion Criteria

The criteria in goal.md decide done. In helper form they are:

- [x] REQ-001 joined with REQ-008: `ls $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` exits 0, `head -1 $SK/assets/architecture-map.html | rg -c -i '^<!doctype html>'` prints `1`, and `rg -c '<svg' $SK/assets/architecture-map.html` prints at least `1`.
- [x] REQ-002 joined with REQ-003: `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/ARCHITECTURE.md --type readme` exits 0, and `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $SK/ARCHITECTURE.md` exits 0.
- [x] REQ-004: `rg -i -e 'specs/' -e '\bREQ-[0-9]{3}\b' -e '\bAC-[0-9]{3}\b' -e '\bCHK-[0-9]{3}\b' -e '\bT0[0-9]{2}\b' -e '\bQ0[0-9]{2}\b' -e '\bphase [0-9]' -e 'this phase' -e '\bpacket\b' $SK/ARCHITECTURE.md` exits 1.
- [x] REQ-005 joined with REQ-006: `for f in $RT/lib/*.ts; do rg -q -F "$(basename "$f")" $SK/ARCHITECTURE.md || echo "missing $f"; done` prints nothing, and `for v in $(node $B --help 2>&1 | sed -n 's/^  \([a-z][a-z-]*\).*/\1/p' | sort -u); do rg -q -F "bots $v" $SK/ARCHITECTURE.md || echo "missing $v"; done` prints nothing.
- [x] REQ-007: `rg -c '^Final verdict: PASS$' $F/evidence/review.md` prints `1`.
- [x] REQ-009 joined with REQ-010: `rg -c -e 'ARCHITECTURE\.md' -e 'architecture-map\.html' $SK/README.md $SK/SKILL.md` prints at least `1` for each file, `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --check $SK` exits 0, `node .skilled/commands/doctor/scripts/parent-skill-check.cjs $SK | rg -c '^OK: parent-skill-check'` prints `1`, `ls $F/evidence/plan-conflicts.md` exits 0, and `rg -c '\| open \|$' $F/evidence/plan-conflicts.md` prints nothing.
- [x] S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: `spec.md` holds the rows MAP-01 and MAP-02, the decisions D1 to D8, the requirements REQ-001 to REQ-011 and the measured behavior.
- **Plan**: `plan.md` holds the implementation phases, the testing strategy and the rollback plan.
- **Acceptance**: `acceptance-criteria.md` holds AC-001 to AC-013, the labelled command fences V-004, V-005, V-006, V-007, V-008, V-009, V-009a and V-009b, and the tags check.
- **Goal**: `goal.md` holds the objective, the decisions and the completion criteria that decide done.
- **Parent phase spec**: `../spec.md` holds the phase documentation map, the phase transition rules, the build order W19 to W34 and the phase handoff criteria.
- **Parent packet spec**: `../../spec.md` holds the 003 openbot parity build that 018 belongs to.
<!-- /ANCHOR:cross-refs -->

---

## Verification Checklist

<!-- ANCHOR:protocol -->
## Verification Protocol

| Priority | Handling | Completion Impact |
|----------|----------|-------------------|
| **[P0]** | HARD BLOCKER | Cannot claim done until complete |
| **[P1]** | Required | Must complete OR get user approval |
| **[P2]** | Optional | Can defer with documented reason |

Some checks below pass before the build by design. A doc guard reads this folder's own `spec.md`, `plan.md`, `tasks.md` or `acceptance-criteria.md` and checks that the plan docs agree. A pre-implementation check confirms the merged state or the Measured Behavior gap before the first wave. A regression guard says so on its own line and must still pass after the build. Every other check fails until the build lands.

A task that fails its verify twice is marked `[B]` BLOCKED with its output, and the wave stops until the orchestrator clears it.

- [x] CHK-001 [P0] No task line reads `[B]` when the phase closes: `rg -c '^- \[ \] T[0-9]{3} \[B\]' $F/tasks.md` prints nothing
- [x] CHK-002 [P1] A P1 item left undone names its approval in `$F/implementation-summary.md`
<!-- /ANCHOR:protocol -->

---

<!-- ANCHOR:pre-impl -->
## Pre-Implementation

- [x] CHK-003 [P0] T000 wrote the start commit: `sed -n 's/^Base: //p' $F/implementation-summary.md` prints a sha
- [x] CHK-004 [P0] `017-user-and-install-guides` has merged and its two guides sit beside the map: `ls $SK/INSTALL-GUIDE.md $SK/USER-GUIDE.md` exits 0
- [x] CHK-005 [P1] The Measured Behavior block of `spec.md` still shows the gap: `ls $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` exits 1
<!-- /ANCHOR:pre-impl -->

---

<!-- ANCHOR:code-quality -->
## Code Quality

- [x] CHK-010 [P0] `ARCHITECTURE.md` passes the class sk-doc resolves for it (REQ-002): `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/ARCHITECTURE.md --type readme` exits 0
- [x] CHK-011 [P0] No hard voice blocker (REQ-003): `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $SK/ARCHITECTURE.md` exits 0
- [x] CHK-012 [P0] Product voice, with no spec id, `specs/` path, phase talk or "packet" (REQ-004, D6): the product-voice check exits 1
- [x] CHK-013 [P1] The diagrams are ASCII in fenced `text` blocks and no Mermaid (D1): `rg -c -i 'mermaid' $SK/ARCHITECTURE.md` prints nothing
<!-- /ANCHOR:code-quality -->

---

<!-- ANCHOR:testing -->
## Testing Checklist

- [x] CHK-020 [P0] Both product files exist (REQ-001): `ls $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` exits 0
- [x] CHK-021 [P0] Every module in `runtime/lib/*.ts` is named (REQ-005): the module check prints nothing
- [x] CHK-022 [P0] Every top-level verb in `bots --help` is named (REQ-006): the verb check prints nothing
- [x] CHK-023 [P0] The HTML map is a standalone document with an SVG (REQ-008): `head -1 $SK/assets/architecture-map.html | rg -c -i '^<!doctype html>'` prints `1`, and `rg -c '<svg' $SK/assets/architecture-map.html` prints at least `1`
- [x] CHK-024 [P1] A fresh Opus high review passed every claimed connection (REQ-007): `rg -c '^Final verdict: PASS$' $F/evidence/review.md` prints `1`
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:fix-completeness -->
## FIX ADDENDUM: FIX COMPLETENESS

- [x] CHK-030 [P0] Every finding the Opus high review raised is fixed, one commit per finding (D3): `rg -c '^Final verdict: PASS$' $F/evidence/review.md` prints `1`
- [x] CHK-031 [P0] Every plan conflict the writer found is closed in its child's spec docs (REQ-010, D7): `rg -c '\| open \|$' $F/evidence/plan-conflicts.md` prints nothing
- [x] CHK-032 [P1] The writer's conflict list exists before any later child builds (D7): `ls $F/evidence/plan-conflicts.md` exits 0
<!-- /ANCHOR:fix-completeness -->

---

<!-- ANCHOR:security -->
## Security

- [x] CHK-040 [P0] The child-write bar still refuses every write verb, and this child adds none (S4): `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`
- [x] CHK-041 [P0] Neither product file holds a key, a token or a secret: `rg -c 'sk-[A-Za-z0-9]{20,}|API_KEY=' $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` prints nothing
- [x] CHK-042 [P1] No D row of this child adds a trust, signature or loopback surface, so a connection it does not build is tagged `[planned: <child slug>]` and never shown as built (D5): `rg -c -F '[planned: ' $SK/ARCHITECTURE.md` prints at least `1`
<!-- /ANCHOR:security -->

---

<!-- ANCHOR:docs -->
## Documentation

- [x] CHK-050 [P0] `README.md` and `SKILL.md` link both files (REQ-009): `rg -c -e 'ARCHITECTURE\.md' -e 'architecture-map\.html' $SK/README.md $SK/SKILL.md` prints at least `1` for each file
- [x] CHK-051 [P0] The routing files are unchanged (D8, REQ-009): `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --check $SK` exits 0, and `node .skilled/commands/doctor/scripts/parent-skill-check.cjs $SK | rg -c '^OK: parent-skill-check'` prints `1`. This is a regression guard that passes today and must still pass.
- [x] CHK-052 [P1] This child carries no Z1 because it changes no runtime surface, and its surface sync is the two link lines T005 writes: `rg -c -e 'ARCHITECTURE\.md' -e 'architecture-map\.html' $SK/README.md $SK/SKILL.md` prints at least `1` for each file
- [x] CHK-053 [P1] `ARCHITECTURE.md` follows the eight fixed sections of `sk-create-readme/assets/architecture-template.md` (D1): `rg -c '^## ' $SK/ARCHITECTURE.md` prints `8`
<!-- /ANCHOR:docs -->

---

<!-- ANCHOR:file-org -->
## File Organization

- [x] CHK-060 [P1] The child writes only the two product files, the two link lines, its own folder and the spec docs `evidence/plan-conflicts.md` names: `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" || echo 'no Base line'; test -n "$BASE" && git diff --name-only "$BASE" HEAD` lists no other path
- [x] CHK-061 [P1] The review record and the conflict list live in `$F/evidence/`: `ls $F/evidence/` lists `review.md` and `plan-conflicts.md`
- [x] CHK-062 [P1] The HTML map sits beside the skill root in `$SK/assets/`: `ls $SK/assets/architecture-map.html` exits 0
<!-- /ANCHOR:file-org -->

---

<!-- ANCHOR:summary -->
## Verification Summary

| Category | Total | Verified |
|----------|-------|----------|
| Tasks | 9 | 9 of 9 done |
| REQ rows | 11 | 11 of 11 done |
| Acceptance rows | 13 | 13 of 13 done |

**Verification Date**: 2026-11-30
<!-- /ANCHOR:summary -->

---
