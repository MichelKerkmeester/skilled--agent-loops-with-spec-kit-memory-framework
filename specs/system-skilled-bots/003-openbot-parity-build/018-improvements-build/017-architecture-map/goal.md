---
title: "Goal: Phase 17: architecture-map"
description: "The durable directive this packet executes against and the criteria that decide when it is done."
trigger_phrases:
  - "architecture map goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map"
    last_updated_at: "2026-11-29T19:49:44Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the durable directive"
    next_safe_action: "Execute against the completion criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-goal-017"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 17: architecture-map

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Plan and document the architecture of the whole of skilled bots, how every part connects as built and as the 018 children will leave it, in one `ARCHITECTURE.md` with ASCII diagrams and one HTML system map that every later child keeps current, as phase 17 of the 018 improvements build.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | `ARCHITECTURE.md` follows sk-doc's skill `ARCHITECTURE.md` template, `sk-create-readme/assets/architecture-template.md`, with its eight fixed sections. Its diagrams are ASCII in fenced `text` blocks. No Mermaid. |
| D2 | The HTML map is one standalone file built through `/design:diagram` with `--output-format html-svg`. It opens with `<!doctype html>` and draws the map as inline SVG. |
| D3 | Fable 5.2 high reads the code and writes both files. A fresh Opus high agent checks every claimed connection against the code. On `REVISE`, Fable high makes one revision pass and Opus high re-checks. The record is `evidence/review.md`, and its last line reads `Final verdict: PASS`. |
| D4 | The writing tasks stop at `HANDOFF ARCHITECTURE`. The unit orchestrator cannot dispatch agents, so the top orchestrator dispatches the writer and the reviewer. Vibe writes only the link lines and the packet docs. |
| D5 | A planned connection is tagged `[planned: <child slug>]` and a built one `[built: <child slug>]`. A `Waived` row shows no connection. Every current-state claim cites `path:line`. |
| D6 | The docs are in product voice, as 017's guides are: no spec id, no `specs/` path, no phase talk and the word "packet" is not used (a mode lives in a "mode folder"). |
| D7 | The writer lists every place a later child's plan gets a connection wrong in `evidence/plan-conflicts.md`, one row per conflict ending `\| open \|` or `\| fixed \|`. It also covers `018-channel-setup` and `019-first-run-setup`, and reads the parity interaction spec and key map of `016.004`. Each is fixed in that child's spec docs through a Vibe brief before that child builds. |
| D8 | The skill-root entry follows `.skilled/repo-rules/skill-hub-routing.md` as 017 did: no mode, router or manifest file changes, so `generate-leaf-manifest.cjs --check` and `parent-skill-check.cjs` still pass. |

<!-- /ANCHOR:directive -->

---

<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `ls .skilled/skills/system-skilled-bots/ARCHITECTURE.md .skilled/skills/system-skilled-bots/assets/architecture-map.html` exits 0, `head -1 .skilled/skills/system-skilled-bots/assets/architecture-map.html | rg -c -i '^<!doctype html>'` prints `1`, and `rg -c '<svg' .skilled/skills/system-skilled-bots/assets/architecture-map.html` prints at least `1`.
- [x] `python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-skilled-bots/ARCHITECTURE.md --type readme` exits 0, and `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py .skilled/skills/system-skilled-bots/ARCHITECTURE.md` exits 0.
- [x] `rg -i -e 'specs/' -e '\bREQ-[0-9]{3}\b' -e '\bAC-[0-9]{3}\b' -e '\bCHK-[0-9]{3}\b' -e '\bT0[0-9]{2}\b' -e '\bQ0[0-9]{2}\b' -e '\bphase [0-9]' -e 'this phase' -e '\bpacket\b' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` exits 1.
- [x] `for f in .skilled/skills/system-skilled-bots/runtime/lib/*.ts; do rg -q -F "$(basename "$f")" .skilled/skills/system-skilled-bots/ARCHITECTURE.md || echo "missing $f"; done; for v in $(node .skilled/bin/bots.cjs --help 2>&1 | sed -n 's/^  \([a-z][a-z-]*\).*/\1/p' | sort -u); do rg -q -F "bots $v" .skilled/skills/system-skilled-bots/ARCHITECTURE.md || echo "missing $v"; done` prints nothing.
- [x] `rg -c '^Final verdict: PASS$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map/evidence/review.md` prints `1`, and `for p in P01 P02 P03 P04 P05 P06 P07 P08 P09 P10 P11 P12; do rg -q "^\| $p \|" specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map/evidence/review.md || echo "no review row for $p"; done` prints nothing.
- [x] `rg -l 'ARCHITECTURE\.md' .skilled/skills/system-skilled-bots/README.md .skilled/skills/system-skilled-bots/SKILL.md | rg -c .` prints `2`, and `rg -l 'architecture-map\.html' .skilled/skills/system-skilled-bots/README.md .skilled/skills/system-skilled-bots/SKILL.md | rg -c .` prints `2`, `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --check .skilled/skills/system-skilled-bots` exits 0, and `test -f specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map/evidence/plan-conflicts.md && rg -c '\| open \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map/evidence/plan-conflicts.md` prints nothing.
- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Goal authored | Done | `node .skilled/skills/sk-doc/sk-create-goal/scripts/check-goal.cjs specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map` prints `RESULT: PASSED (5/5 checks)` |
| Depends on | Met | 016.004 merged as `7abc37ddf0d` with its `design/interaction-spec.md` and `design/key-map.md`. 017 merged as `e96dc2fa237` |
| Build | Done | Both product files, the review record, the link lines and 81 plan-conflict fixes across 13 later children, from Base `ec905e66069`. The regression gates still pass |
| Acceptance criteria | Met | All 13 rows of `acceptance-criteria.md` read `Met` with observed evidence |

### Deviations and findings

| Item | Note |
|------|------|
| `ARCHITECTURE.md` is validated as `readme` | `validate_document.py` lists no architecture class, and on `system-deep-loop/ARCHITECTURE.md` it warns `document_type_fallback` without `--type` and exits 0 with `--type readme` |
<!-- /ANCHOR:log -->
