---
title: "Acceptance Criteria: Phase 3: screen-fixes"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "screen fixes acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes"
    last_updated_at: "2026-11-29T18:40:58Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-screen-fixes"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 3: screen-fixes

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes`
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
F=$N/003-screen-fixes
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the picker open, When the status rows are reordered, Then the highlighted bot is still the one chosen | `ct io_06_f107` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/chat.rs:80` | Met | - |
| AC-002 | REQ-002 | Given a send in flight, When the composer and the picker are used, Then the send stays bound, the composer places the cursor and the picker windows | `ct io_06_f106` prints at least `1`, `ct io_06_f110` prints at least `1`, `ct io_06_f112` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/chat.rs:99`, `.skilled/crates/bots-tui/tests/chat.rs:219`, `.skilled/crates/bots-tui/tests/chat.rs:165` | Met | - |
| AC-003 | REQ-003 | Given an answer that timed out, When the screen draws it, Then it shows the exact `bots answer` command to re-run | `ct io_16_f105` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/answer_flow.rs:65` | Met | - |
| AC-004 | REQ-004 | Given the screen cases F030, F109 and F108, When each is drawn, Then each behaves as its finding requires | `ct io_16_f030` prints at least `1`, `ct io_16_f109` prints at least `1`, `ct io_16_f108` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/answer_flow.rs:202`, `.skilled/crates/bots-tui/tests/answer_flow.rs:285`, `.skilled/crates/bots-tui/tests/answer_flow.rs:219` | Met | - |
| AC-005 | REQ-005 | Given `--ascii`, When the screen draws, Then every byte is below 0x80 and no frame part hides between 24 by 8 and 80 by 24 | `ct io_32_f114` prints at least `1`, `ct io_32_f113` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/panes.rs:118`, `.skilled/crates/bots-tui/tests/panes.rs:161` | Met | - |
| AC-006 | REQ-006 | Given the README, When its flags table is read, Then it lists all six flags, `--bell` among them | V-006 below prints `6`. Evidence: `.skilled/crates/bots-tui/README.md:115`, the `--bell` row. V-006 prints `6` | Met | - |
| AC-007 | REQ-007 | Given `channel-whatsapp.ts`, When it is read, Then the stale comment is gone | `rg -c 'This build sends nothing' $RT/lib/channel-whatsapp.ts` prints nothing. Evidence: `.skilled/skills/system-skilled-bots/runtime/lib/channel-whatsapp.ts`, the rg prints nothing | Met | - |
| AC-008 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0. Evidence: 58 test files and 885 tests passed, typecheck exit 0 | Met | - |
| AC-009 | Gate | Given the screen crate, When format, lint and tests run, Then all three pass | `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0. Evidence: fmt and clippy exit 0, cargo test lib 158, answer_flow 35, chat 61, cli_client 9, end_to_end 4, panes 56 with 1 ignored, pty_smoke 3, render_keys 22, 0 failed | Met | - |
| AC-010 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Evidence: `PASS package=system-skilled-bots` with `scenarios=58` and `violations=0` | Met | - |
| AC-011 | Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Evidence: `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/003-screen-fixes/evidence/review.md`, the round 3 row reads pass and no row reads fail | Met | - |
| AC-012 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Evidence: `RESULT: PASSED` at close and no row reads Unmet | Met | - |
| AC-013 | REQ-008 | Given a choice item and a decision item at 80 by 24, When each prompt opens, Then the choice item is titled `Question` and the decision item `Approval` | `ct ui_21_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/src/view/overlay.rs:506` | Met | - |
| AC-014 | REQ-009 | Given the Chat tab in typing mode at 80 by 24, When the composer draws with and without `--ascii`, Then it sits between two rules titled with the bot id and under `--ascii` every byte is below 0x80 | `ct ui_25_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/panes.rs:243`, `.skilled/crates/bots-tui/tests/panes.rs:288` | Met | - |
| AC-015 | REQ-010 | Given a 200-character draft at 80 by 24, When the composer draws it, Then its first and its last word are both drawn in at most 5 rows | `ct ui_06_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/chat/flow.rs:421`, `.skilled/crates/bots-tui/tests/chat/flow.rs:447` | Met | - |
| AC-016 | REQ-011 | Given typing mode with an empty draft, When one character is typed, Then the hint `Enter sends` drawn before it is gone | `ct ui_22_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/chat.rs:326` | Met | - |
| AC-017 | REQ-012 | Given typing mode at 80 by 24 with the draft `hi`, When the frame draws, Then the terminal cursor sits one cell after the `i` | `ct ui_01_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/chat.rs:282` | Met | - |
| AC-018 | REQ-013 | Given two working rows and no error at 80 by 24, When the status row draws and a read then fails, Then it first names `2 working` and then draws the error line | `ct ui_29_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/render_keys.rs:475` | Met | - |
| AC-019 | REQ-014 | Given a draft holding one zero-width space, When `Enter` sends it, Then the sent text lacks that character and the status row names one removed character | `ct ui_13_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/chat/flow.rs:525` | Met | - |
| AC-020 | REQ-015 | Given a send in flight at 80 by 24, When three ticks pass with and without `--ascii`, Then the working line reads `3s` and under `--ascii` every byte is below 0x80 | `ct ui_12_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/chat/flow.rs:697` | Met | - |
| AC-021 | REQ-016 | Given ten messages and the window paged up once at 80 by 24, When the transcript draws, Then its last row names the count of newer messages below the window | `ct ui_11_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/chat/flow.rs:922` | Met | - |
| AC-022 | REQ-017 | Given a fresh start and a transcript of two human messages, When `Up` is pressed in typing mode, Then the newer message is in the draft | `ct ui_14_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/chat/flow.rs:878` | Met | - |
| AC-023 | REQ-018 | Given the menu opened on Activity, When its entries draw and the filter `zzz` is typed, Then `Enter open` is not listed and the one line `Nothing matches zzz.` is drawn | `ct ui_08_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/render_keys.rs:656` | Met | - |
| AC-024 | REQ-019 | Given the menu with eight entries at 80 by 24, When it opens, Then it draws more than 4 entries and the count `1 of 8` | `ct ui_23_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/render_keys.rs:693` | Met | - |
| AC-025 | REQ-020 | Given the Chat tab at 30 columns, When the footer draws, Then its line 2 still holds `Ctrl+D exit` | `ct ui_24_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/render_keys.rs:313` | Met | - |
| AC-026 | REQ-021 | Given `NO_COLOR` set to a value that is not empty and no flag, When the binary starts, Then every cell is drawn in the reset colour | `ct ui_28_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/cli_client.rs:214` | Met | - |
| AC-027 | REQ-022 | Given `--bell` and an open count of 1, When a read raises it to 2 and the next read stays at 2, Then one bell byte 0x07 is written and the second read writes none | `ct ui_10_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/end_to_end.rs:173` | Met | - |
| AC-028 | REQ-023 | Given the pty test and one open item, When a read lands and the screen exits, Then the title holds `1` and exit restores the saved title | `ct ui_16_` prints at least `1`. Evidence: `.skilled/crates/bots-tui/tests/pty_smoke.rs:476` | Met | - |

The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-006.** The README flags table lists all six flags, `--bell` among them, and it prints `6`.

```bash
rg -c '^\| `--(repo|skilled-tree|mono|ascii|version|bell)' $CR/README.md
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

Every row is `Met` at close.
<!-- /ANCHOR:closure -->
