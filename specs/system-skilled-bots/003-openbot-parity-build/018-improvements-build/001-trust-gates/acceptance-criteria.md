---
title: "Acceptance Criteria: Phase 1: trust-gates"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "trust gates acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates"
    last_updated_at: "2026-11-30T09:34:15Z"
    last_updated_by: "018-001-unit-orchestrator"
    recent_action: "Marked every acceptance row Met after the review rounds"
    next_safe_action: "Merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-001-trust-gates"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 1: trust-gates

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates`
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
F=$N/001-trust-gates
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a chat line from an actor removed from the roster, When it arrives, Then no request is queued and the reply is `M24`, or `M17` when the host has no roster | `vt channel-link.vitest.ts IO-02` prints `1`. Evidence: `.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts:286` | Met | - |
| AC-002 | REQ-002 | Given every transport that queues a chat run, When it queues one, Then it calls the gate | `vt channel-conformance.vitest.ts IO-02` prints `1`. Evidence: `.skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts:277` | Met | - |
| AC-003 | REQ-003 | Given a channel with a pending link code and two roster writes at once, When the channel is unlinked and both writes run, Then the pending code is dropped and both writes land | `vt channel-link.vitest.ts "IO-02 unlink"` and `vt channel-link.vitest.ts "IO-02 roster lock"` each print `1`. Evidence: `.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts:441` and `.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts:474` | Met | - |
| AC-004 | REQ-004 | Given a queued request with source `clickup` and one with source `answer`, When their prompts are composed, Then the `clickup` prompt holds the label around the request text and the `answer` prompt does not | `vt dispatch.vitest.ts WF-01` prints `1`. Evidence: `.skilled/skills/system-skilled-bots/runtime/tests/dispatch.vitest.ts:626` | Met | - |
| AC-005 | REQ-005 | Given a field off the allow-list, When the text is rendered, Then the field never appears in it | `vt request-record.vitest.ts WF-01` prints `1`. Evidence: `.skilled/skills/system-skilled-bots/runtime/tests/request-record.vitest.ts:48` | Met | - |
| AC-006 | REQ-006 | Given a 400-character question at 80 by 24, When the overlay draws it, Then every word is drawn, long options wrap and the last option is reachable | `ct io_01_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/answer_flow/prompt_list.rs:277` | Met | - |
| AC-007 | REQ-007 | Given the prompt contract, When it is read, Then it names the label | `rg -c 'REQUEST_UNTRUSTED_LABEL' $P/contracts/prompt-sections.md` prints `1`. Evidence: `specs/system-skilled-bots/003-openbot-parity-build/contracts/prompt-sections.md:158` | Met | - |
| AC-008 | Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line. Evidence: `implementation-summary.md:130` | Met | - |
| AC-009 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0. Evidence: `implementation-summary.md:131` | Met | - |
| AC-010 | Gate | Given the screen crate, When format, lint and tests run, Then all three pass | `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0. Evidence: `implementation-summary.md:132` | Met | - |
| AC-011 | Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `2`. Evidence: `implementation-summary.md:133` | Met | - |
| AC-012 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Evidence: `implementation-summary.md:134` | Met | - |
| AC-013 | Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Evidence: `evidence/review.md:28` | Met | - |
| AC-014 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Evidence: `implementation-summary.md:136` | Met | - |
| AC-015 | REQ-008 | Given an item in the inbox, When `Enter` is pressed twice and then a digit is pressed on a shown row, Then the first `Enter` opens the prompt, the second sends no answer and the digit picks the row at that position | `ct ui_05_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/answer_flow/prompt_list.rs:52` and `.skilled/crates/bots-tui/tests/answer_flow/prompt_list.rs:109` | Met | - |
| AC-016 | REQ-009 | Given a choice item at 80 by 24, When `t` is pressed and a line is typed and sent, Then the footer drew `t type` and the line is sent with scope once | `ct ui_03_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/answer_flow/prompt_list.rs:133` | Met | - |
| AC-017 | REQ-010 | Given a 400-character question with twelve options at 80 by 24, When `PgDn` is pressed and the cursor moves to the last option, Then every word is drawn, the hidden lines are counted and the last option can be picked | `ct ui_04_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/answer_flow/prompt_list.rs:168`, `.skilled/crates/bots-tui/tests/answer_flow/prompt_list.rs:215` and `.skilled/crates/bots-tui/tests/answer_flow/prompt_list.rs:253` | Met | - |

Each row was observed on `f49e759b007`, and `implementation-summary.md` section Verification lists the output of every check.

**V-S1.** Checks that each row of this phase has a named test and that every one passes, and prints `1` with no `no test for` line.

```bash
rows_tested IO-02 WF-01; (cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-02|WF-01) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')
```

**V-S4.** Checks that each write verb is refused inside a bot run marker, and prints `2`.

```bash
bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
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

Every row is `Met`. The first Fable medium review returned `revise` with 3 P1 and 8 P2. Every finding is fixed in its own commit from `133df971b40` to `ec64f31de93`, except P2-10, which `implementation-summary.md` records. The second round passed with one new P2, fixed in `f49e759b007`. `evidence/review.md` holds one row per finding.
<!-- /ANCHOR:closure -->
