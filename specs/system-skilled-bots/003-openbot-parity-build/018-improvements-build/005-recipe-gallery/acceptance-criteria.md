---
title: "Acceptance Criteria: Phase 5: recipe-gallery"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "recipe gallery acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery"
    last_updated_at: "2026-11-29T18:41:01Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-recipe-gallery"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 5: recipe-gallery

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/005-recipe-gallery`
**Level:** 2
**Status:** Draft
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
F=$N/005-recipe-gallery
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the recipe gallery, When its folders are listed, Then five recipe folders exist, each with both files | V-001 below prints `5` | Unmet | - |
| AC-002 | REQ-002 | Given each recipe, When it is filled with its sample parameters, Then it passes `bot-check.cjs` | `vt recipe-gate.vitest.ts WF-13` prints `1` | Unmet | - |
| AC-003 | REQ-003 | Given a recipe with an unknown frontmatter key, When the gate runs, Then the recipe fails and the failure names the recipe | `vt recipe-gate.vitest.ts "WF-13 unknown key"` prints `1` | Unmet | - |
| AC-004 | REQ-004 | Given the create route, When it is read, Then it names the recipe input and a step that prints commands | `rg -c 'recipe' .skilled/commands/bots/assets/bots-create-auto.yaml` prints at least `3`, and `rg -c -e '--recipe' $SK/command-metadata.json` prints `1` | Unmet | - |
| AC-005 | REQ-005 | Given one recorded authoring run from `commit-reviewer`, When it finishes, Then it writes a `BOT.md` that the checker passes and prints the `bots secret set` and schedule commands | `rg -c -e '^exit=0$' -e 'bots secret set' -e 'bots schedule install' $F/evidence/author-recipe-run.txt` prints at least `3` | Unmet | - |
| AC-006 | REQ-006 | Given the WF-12 prompt, When it is routed, Then it routes to create | V-006 below prints `1` | Unmet | - |
| AC-007 | REQ-007 | Given the advisor corpus, When it is read, Then it holds the new plain row and its baseline is recaptured | `rg -c '"expected_command":"/bots:create"' .skilled/skills/system-skill-advisor/runtime/scripts/routing-accuracy/command-prompts.jsonl` prints `4`, and `cd .skilled/skills/system-skill-advisor/runtime && npx vitest run tests/command-routing-slice.vitest.ts` exits 0 | Unmet | - |
| AC-008 | Gate | Given the phase diff, When it is listed, Then no file under `runtime/lib` or `bots.cjs` changed | V-RT below prints `0` | Unmet | - |
| AC-009 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 | Unmet | - |
| AC-010 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` | Unmet | - |
| AC-011 | Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Unmet | - |
| AC-012 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Unmet | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-001.** Every recipe folder holds a `recipe.json`, and the count prints `5`.

```bash
ls $SK/assets/recipes/*/recipe.json | rg -c .
```

**V-006.** The WF-12 prompt routes to the create mode, and the count prints `1`.

```bash
node .skilled/bin/compiled-route.cjs --hub system-skilled-bots --prompt "make a workflow that reviews code when a ClickUp task moves to code review" | rg -c '"workflowMode":"skilled-bot-creation"'
```

**V-RT.** No file under `runtime/lib` or `bots.cjs` changed in the phase diff, and the count prints `0`.

```bash
BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff --name-only "$BASE" HEAD -- $RT/lib $B | rg -c --include-zero .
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

**Closeable:** No

Nothing is built yet, so every `Unmet` row waits on the build.
<!-- /ANCHOR:closure -->
