---
title: "Acceptance Criteria: Phase 17: architecture-map"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "architecture map acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map"
    last_updated_at: "2026-11-29T19:49:44Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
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
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 17: architecture-map

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/017-architecture-map`
**Level:** 2
**Status:** Complete
**Date:** 2026-11-29
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Paste this block once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/018-improvements-build
SK=.skilled/skills/system-skilled-bots; RT=$SK/runtime; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
vt() { (cd "$RT" && NO_COLOR=1 npx vitest run "tests/$1" -t "^$2 " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'); }
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
rows_tested() { for r in "$@"; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" "$RT/tests" "$CR/tests" "$CR/src" || echo "no test for $r"; done; }
F=$N/017-architecture-map
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the skill root, When both product files are listed, Then `ARCHITECTURE.md` and `assets/architecture-map.html` exist there | `ls $SK/ARCHITECTURE.md $SK/assets/architecture-map.html` exits 0 Observed: `ls` exits 0 for both files. | Met | - |
| AC-002 | REQ-002 | Given `ARCHITECTURE.md`, When it is validated as `readme`, Then it passes that class | `python3 .skilled/skills/sk-doc/scripts/validate_document.py $SK/ARCHITECTURE.md --type readme` exits 0 Observed: `VALID`, `Total issues: 0`, exit 0. | Met | - |
| AC-003 | REQ-003 | Given `ARCHITECTURE.md`, When the Human Voice Rules scan runs, Then it reports no hard blocker | `python3 .skilled/skills/sk-doc/sk-create-with-human-voice/scripts/hvr_scan.py $SK/ARCHITECTURE.md` exits 0 Observed: `hard blockers: 0`, exit 0. | Met | - |
| AC-004 | REQ-004 | Given `ARCHITECTURE.md`, When it is searched for a spec id, a `specs/` path, phase talk or the word `packet`, Then it holds none of them | V-004 below exits 1 Observed: V-004 prints nothing and exits 1. | Met | - |
| AC-005 | REQ-005 | Given every module in `runtime/lib/*.ts`, When `ARCHITECTURE.md` is searched, Then each module is named there | V-005 below prints nothing Observed: V-005 prints nothing over all 51 modules. | Met | - |
| AC-006 | REQ-006 | Given every top-level verb in `bots --help`, When `ARCHITECTURE.md` is searched, Then each verb is named there | V-006 below prints nothing Observed: V-006 prints nothing over all 19 verbs. | Met | - |
| AC-007 | REQ-007 | Given every connection `ARCHITECTURE.md` claims, When a fresh Opus high review checks them against the code, Then it passes them all, with one review row for each of the twelve parts | `rg -c '^Final verdict: PASS$' $F/evidence/review.md` prints `1`, and V-007 below prints nothing Observed: the count prints `1` after the Opus high re-check, and V-007 prints nothing. | Met | - |
| AC-008 | REQ-008 | Given `assets/architecture-map.html`, When it is opened, Then it is a standalone document that draws an SVG | V-008 below prints `1`, and `rg -c '<svg' $SK/assets/architecture-map.html` prints at least `1` Observed: V-008 prints `1` and the `<svg` count prints `8`. | Met | - |
| AC-009 | REQ-009 | Given `README.md` and `SKILL.md`, When both are read, Then each links both product files and the routing files stay unchanged | V-009a and V-009b below each print `2`, `node .skilled/skills/sk-doc/sk-create-skill/scripts/generate-leaf-manifest.cjs --check $SK` exits 0, and V-009 below prints `1` Observed: V-009a prints `2`, V-009b prints `2`, the leaf check prints `leaf-manifest.json OK` and exits 0, and V-009 prints `1`. | Met | - |
| AC-010 | REQ-010 | Given every plan conflict the writer found, When `evidence/plan-conflicts.md` is read, Then no row reads `open` and each is fixed in its child's spec docs | `ls $F/evidence/plan-conflicts.md` exits 0, and `rg -c '\| open \|$' $F/evidence/plan-conflicts.md` prints nothing Observed: `ls` exits 0, the open count prints nothing, and all 81 rows read `fixed`. | Met | - |
| AC-011 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed: `RESULT: PASSED`, and the `Unmet` count prints nothing. | Met | - |
| AC-012 | REQ-011 | Given `ARCHITECTURE.md`, When its planned connections are read, Then each of the seven carries its tag | The tags check prints nothing Observed: the tags check prints nothing. | Met | - |
| AC-013 | Gate | Given the link lines and the plan-conflict edits, When one Fable medium review reads them, Then it records a pass | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/link-review.md` prints at least `1` Observed: the count prints `14`, and the round 2 overall row reads `pass`. | Met | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-004.** This checks `ARCHITECTURE.md` for a spec id, a `specs/` path, phase talk or the word `packet` and exits 1 printing nothing.

```bash
rg -i -e 'specs/' -e '\bREQ-[0-9]{3}\b' -e '\bAC-[0-9]{3}\b' -e '\bCHK-[0-9]{3}\b' -e '\bT0[0-9]{2}\b' -e '\bQ0[0-9]{2}\b' -e '\bphase [0-9]' -e 'this phase' -e '\bpacket\b' $SK/ARCHITECTURE.md
```

**V-005.** This checks that every module in `runtime/lib/*.ts` is named in `ARCHITECTURE.md` and prints nothing.

```bash
for f in $RT/lib/*.ts; do rg -q -F "$(basename "$f")" $SK/ARCHITECTURE.md || echo "missing $f"; done
```

**V-006.** This checks that every top-level verb in `bots --help` is named in `ARCHITECTURE.md` and prints nothing.

```bash
for v in $(node $B --help 2>&1 | sed -n 's/^  \([a-z][a-z-]*\).*/\1/p' | sort -u); do rg -q -F "bots $v" $SK/ARCHITECTURE.md || echo "missing $v"; done
```

**V-007.** This checks that the review holds one row for each of the twelve parts and prints nothing.

```bash
for p in P01 P02 P03 P04 P05 P06 P07 P08 P09 P10 P11 P12; do rg -q "^[|] $p [|]" $F/evidence/review.md || echo "no review row for $p"; done
```

**V-008.** This checks that the first line of the HTML map is `<!doctype html>` and prints `1`.

```bash
head -1 $SK/assets/architecture-map.html | rg -c -i '^<!doctype html>'
```

**V-009.** This checks that the parent skill check still passes and prints `1`.

```bash
node .skilled/commands/doctor/scripts/parent-skill-check.cjs $SK | rg -c '^OK: parent-skill-check'
```

**V-009a.** This checks that `README.md` and `SKILL.md` both link `ARCHITECTURE.md` and prints `2`.

```bash
rg -l 'ARCHITECTURE\.md' $SK/README.md $SK/SKILL.md | rg -c .
```

**V-009b.** This checks that `README.md` and `SKILL.md` both link the HTML map and prints `2`.

```bash
rg -l 'architecture-map\.html' $SK/README.md $SK/SKILL.md | rg -c .
```

**The tags check.** This checks that each of the seven planned connections carries its tag in `ARCHITECTURE.md` and prints nothing.

```bash
for t in event-intake declared-chain declared-workflows grants-and-skills record-provenance channel-health create-mode-rename; do rg -q -F "[planned: $t]" $SK/ARCHITECTURE.md || echo "no tag $t"; done
```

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

Every row is `Met` with its observed evidence. The two product files, the review record, the link lines and the 81 plan-conflict fixes are in place.
<!-- /ANCHOR:closure -->
