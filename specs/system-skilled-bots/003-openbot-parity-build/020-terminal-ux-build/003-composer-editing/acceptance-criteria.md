---
title: "Acceptance Criteria: Phase 3: composer-editing"
description: "The criteria this packet must satisfy before it may be closed, one row per requirement of the composer-editing child, each naming the command that proves it."
trigger_phrases:
  - "composer editing acceptance criteria"
  - "phase 3 composer criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing"
    last_updated_at: "2026-12-04T08:30:00Z"
    last_updated_by: "020-003-tx10"
    recent_action: "TX-10 ported under Q113; AC-002, AC-007, AC-012 and AC-011 Met"
    next_safe_action: "The coordinator runs the narrow Fable re-review of the TX-10 round"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-003-ac"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 3: composer-editing

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing`
**Level:** 2
**Status:** Draft
**Date:** 2026-12-02
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Export the variables once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/003-composer-editing
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the draft `run the report` with the caret at its end, When `Ctrl+W` runs, Then the draft reads `run the `, and When `Alt+B` then `Ctrl+K` run, Then it reads `run `. With the caret after `run`, `Ctrl+K` leaves `run` and `Ctrl+Y` puts ` the report` back, and with the caret before `report`, `Alt+D` leaves `run the `. With Option not sent as Meta, Option+B and Option+F insert ∫ and ƒ as draft text, and `Ctrl+U` keeps its clear-draft action | `ct tx_02_` prints at least `1`, and `rg -c 'Ctrl\+U clear' $CR/src/keys.rs` prints `1`. Observed at `19841ba7239`: `ct tx_02_` printed `2` (chat 3 and answer flow 1 passed) and `rg -c 'Ctrl\+U clear'` printed `1` | Met | - |
| AC-002 | REQ-002 | Given a burst of forty character events arriving in one tick, When the burst reaches the composer, Then it inserts as one draft edit, with the thresholds of the lifted file | `ct tx_10_` prints at least `1`. Observed at `b3eef457f74`: `ct tx_10_` printed `2` (lib 6 passed, pty_smoke 1 passed). Red first, five of the six lib tests failed against a feed that handed each key straight to the reducer (ADR-001, ADR-008). Observed in the TX-10 fix round at `1410aa72e22`: `ct tx_10_` printed `2` (lib 13 passed, pty_smoke 1 passed) | Met | - |
| AC-003 | REQ-003 | Given the pty smoke run, When the enhanced `Shift+Enter` sequence arrives while typing, Then it adds a line feed and sends nothing, and When the guard exits, Then it pops the keyboard enhancement flags | `ct tx_11_` prints at least `1`. Observed at `19841ba7239`: `ct tx_11_` printed `2` (pty 1 and chat 2 passed) | Met | - |
| AC-004 | REQ-004 | Given no stash and the draft `run triage`, When `Ctrl+S` runs, Then the composer empties and the composer frame title draws the dim `stash` mark, and When `Ctrl+S` runs again, Then the text returns and the mark drops | `ct tx_13_` prints at least `1`. Observed at `19841ba7239`: `ct tx_13_` printed `1` (2 passed). The mark draws in the dim `composer_rule` role in `src/components/composer.rs` (ADR-004) | Met | - |
| AC-005 | REQ-005 | Given a 30-line bracketed paste, When it arrives, Then the composer draws one chip naming 30 lines, and When the draft is sent, Then the fake CLI receives all 30 lines, and When `Backspace` runs with the caret just after the chip, Then the whole chip is removed | `ct tx_27_` prints at least `1`. Observed at `19841ba7239`: `ct tx_27_` printed `1` (2 passed). The fake CLI logged the first line and 29 more. Fix round 1 at `39db9e8b300`: `tx_27_` in the chat target passes 6, four of them holding the chip on the stash, `Ctrl+W`, caret and `Ctrl+U` paths (ADR-006) | Met | - |
| AC-006 | REQ-006 | Given `001-key-map-delta/design/key-map.md`, When its last line is read, Then it reads `\| **Approved** \| Met \|`, so the four key-changing rows may build | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`. Observed: the check printed `1` | Met | - |
| AC-007 | REQ-007 | Given the lifted `$CR/src/paste_burst.rs`, When its header and `THIRD_PARTY_NOTICES.md` are read, Then the file keeps the Codex NOTICE lines, and the notices name the lifted source path and the pinned commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, pointing at the Apache-2.0 text in the 008-vault section | `rg -c 'OpenAI Codex' $CR/src/paste_burst.rs` prints at least `1`, `rg -c 'Copyright 2025 OpenAI' $CR/src/paste_burst.rs` prints at least `1`, `rg -c 'codex-rs/tui/src/bottom_pane/paste_burst\.rs' $TP` prints at least `1`, and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1`. Observed at `b3eef457f74`: the four checks printed `2`, `2`, `1` and `2`. Observed in the TX-10 fix round at `791e0a04134`: `2`, `1`, `1` and `2`, since the NOTICE quote now carries its two U+00A0 and the plain-space count is the licence header's line; `tests/notices.rs` holds the byte-for-byte quote | Met | - |
| AC-008 | REQ-008 | Given the crate, When the format check, the lint and the full test suite run through the suite lock, Then each exits 0 | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0. Observed at `19841ba7239`: fmt exit 0, clippy exit 0, the locked suite exit 0 with 755 passed and 0 failed. Fix round 1 at `39db9e8b300`: fmt exit 0, clippy exit 0, the locked suite exit 0 with 760 passed, 0 failed and 1 ignored. TX-10 round at `b3eef457f74`: fmt exit 0, clippy exit 0, the locked suite exit 0 with 831 passed, 0 failed and 1 ignored | Met | - |
| AC-009 | REQ-009 | Given the manual testing playbook, When its validator runs, Then it prints `PASS` with `scenarios=58` and `violations=0` | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Observed: `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58` with `violations=0` | Met | - |
| AC-010 | REQ-010 | Given the child's diff, When one Fable 5.2 medium review reads it, Then it records a pass and no open fail, with no Opus stand-in | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Observed at the close: the first printed `8` (the build row, the seven `z2-` rows and the round 2 row, Z2 round 2 VERDICT pass 0/0/2) and the second printed nothing | Met | - |
| AC-011 | REQ-011 | Given this folder, When strict validation runs, Then it prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Observed in the TX-10 round: strict validation prints `RESULT: PASSED`, and `rg -c '\| Unmet \|'` prints nothing, since AC-002, AC-007 and AC-012 turned Met with TX-10 (ADR-007) | Met | - |
| AC-012 | REQ-012 | Given the child's diff, When `Cargo.toml` and `Cargo.lock` are compared with the `Base:` sha, Then no dependency changed, so the adapted port adds none (PD-14); only the `license` field may differ (operator Q117) | `git diff <Base> -- $CR/Cargo.toml \| grep '^[-+][^-+]' \| grep -v '^[-+]license = '` prints nothing and `git diff <Base> -- $CR/Cargo.lock` prints nothing, where `<Base>` is the `Base:` sha in `implementation-summary.md`. Observed at `b3eef457f74` against `6a2cd6c9b1f`: the filter printed nothing and the lock diff printed 0 lines. The one changed line is `license = "MIT AND Apache-2.0"`, which came with the merged 020.002 fix round (Q117) | Met | - |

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

**Closeable:** Yes, on the coordinator's narrow Fable re-review of the TX-10 round

All twelve rows are Met. The operator allowed the one read of the pinned Codex file (Q113), so TX-10 was ported and AC-002, AC-007 and AC-012 turned Met, and AC-011 with them (ADR-001, ADR-007). AC-012 reads the dependency freeze as the operator amended it: only the `license` field may differ (Q117). The TX-10 round and its row 0 wait on the coordinator's narrow Fable re-review, recorded as `open` rows in `evidence/review.md`.
<!-- /ANCHOR:closure -->
