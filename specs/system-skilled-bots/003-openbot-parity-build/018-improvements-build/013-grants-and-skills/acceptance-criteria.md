---
title: "Acceptance Criteria: Phase 13: grants-and-skills"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "grants and skills acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills"
    last_updated_at: "2026-11-29T18:41:07Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-013-grants-and-skills"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 13: grants-and-skills

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/013-grants-and-skills`
**Level:** 3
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
F=$N/013-grants-and-skills
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given an approved skill proposal, When the approval lands, Then it leaves a skill file the loader reads within 16 KiB | `vt skill-proposal.vitest.ts IO-29` prints `1` | Unmet | - |
| AC-002 | REQ-002 | Given a draft over the byte budget, When it is approved, Then it is refused by name and writes nothing | `vt skill-proposal.vitest.ts "IO-29 budget"` prints `1` | Unmet | - |
| AC-003 | REQ-003 | Given the IO-31 decision record, When it is read, Then it quotes the answer and names the scope, the 24-hour cap and the orchestrator's defaults | `rg -c -i '^\| \*\*Scope\*\* \|' $F/decision-record.md` prints `1` | Unmet | - |
| AC-004 | REQ-004 | Given a one-hour `send` grant for one bot, When that bot's next `send` item arrives, Then it does not ask, and the item after expiry asks | `vt approval-ladder.vitest.ts IO-31` prints `1` | Unmet | - |
| AC-005 | REQ-005 | Given `--scope always`, When it runs with no `--expires`, Then it is refused `grant-expiry-required`, and `--expires 25` is refused `grant-expiry-over-cap` | `vt answer.vitest.ts "IO-31 expiry"` prints `1` | Unmet | - |
| AC-006 | REQ-006 | Given a live grant, When `bots grants list` runs, Then it prints the grant with its bot, kind and expiry, and after `bots grants revoke <grant-id>` the next item asks again | `vt approval-ladder.vitest.ts "IO-31 revoke"` prints `1` | Unmet | - |
| AC-007 | REQ-007 | Given a bot run marker, When `bots grants list` or `bots grants revoke` runs inside it, Then each is refused | V-007 below prints `4` | Unmet | - |
| AC-008 | REQ-008 | Given the numbered approval prompt, When the grant row is picked by cursor or digit, Then it names the kind, the bot and the expiry and opens a confirm line before it grants, and no letter key picks it | `ct io_31_` prints at least `1` | Unmet | - |
| AC-009 | REQ: Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line | Unmet | - |
| AC-010 | REQ: Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 | Unmet | - |
| AC-011 | REQ: Gate | Given the screen crate, When format, lint and tests run, Then all three pass | `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 | Unmet | - |
| AC-012 | REQ: Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `6` | Unmet | - |
| AC-013 | REQ: Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` | Unmet | - |
| AC-014 | REQ: Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Unmet | - |
| AC-015 | REQ: Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Unmet | - |
| AC-016 | REQ-009 | Given one decision item with a grant and one without, When each prompt opens and row 2 is picked on the first, Then the item without a grant draws no grant row and the other names the kind, the bot and the expiry and opens a confirm line before any approval is sent | `ct ui_30_` prints at least `1`. It fails today, because no `ui_30_` test exists | Unmet | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-007.** It checks that both grant verbs and the grant answer are refused inside a bot run before their own argument checks, malformed shapes included, and it prints `4`.

```bash
bash -c 'for v in "grants list" "grants revoke x" "grants revoke" "answer x yes --scope always"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
```

**V-S1.** It checks that each row of this phase has a named test and that every one passes, and it prints `1` with no `no test for` line.

```bash
rows_tested IO-29 IO-31 UI-30; (cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-29|IO-31) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')
```

**V-S4.** It checks that each write verb is refused inside a bot run, and it prints `6`.

```bash
bash -c 'for v in "run x" drain "grants list" "grants revoke x" "grants revoke" "answer x yes --scope always"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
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
