---
title: "Acceptance Criteria: Phase 7: composer-extras"
description: "The nine criteria this packet must satisfy before it may close, one row per requirement of the composer-extras child, each naming the command that proves it."
trigger_phrases:
  - "composer extras acceptance criteria"
  - "phase 7 composer criteria"
  - "queue a line acceptance"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras"
    last_updated_at: "2026-12-04T22:00:00Z"
    last_updated_by: "020-007-close"
    recent_action: "Marked AC-008 and AC-009 Met at the close"
    next_safe_action: "None, the packet is closed"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-007-ac"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 7: composer-extras

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-02
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Paste the helper block once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build
SK=.skilled/skills/system-skilled-bots; CR=.skilled/crates/bots-tui; B=.skilled/bin/bots.cjs
TS=$SK/skilled-bot-status/references/terminal-screen.md; UG=$SK/USER-GUIDE.md; TP=$SK/THIRD_PARTY_NOTICES.md
L=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh
ct() { out=$(cargo test --locked --manifest-path "$CR/Cargo.toml" "$1" 2>&1) && printf '%s\n' "$out" | rg -c 'test result: ok\. [1-9][0-9]* passed'; }
F=$N/007-composer-extras
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the fake CLI holding a send open and a second draft typed, When `Enter` runs, Then the draft is held as one queued line to the same bot and conversation, drawn dim under the working line, and nothing is sent. When the first send exits, Then the fake CLI reads the queued line on stdin as typed, with `Up` keeping only its approved meaning | `ct tx_06_` prints at least `1`: `tests/chat.rs` holds five `tx_06_` tests and `tests/pty_smoke.rs` the held-send case `tx_06_a_line_queued_during_a_held_send_goes_out_after_it`, all passing in the locked crate run (commit `d5214ff8d8d`) | Met | - |
| AC-002 | REQ-002 | Given `EDITOR` set to a script that appends a line and a draft in the composer, When `Ctrl+G` runs, Then the screen suspends the way `Ctrl+Z` does, the editor runs on a temporary file, the file comes back as the draft with that line and is deleted, and with neither `VISUAL` nor `EDITOR` set the status row says so, and `ct tx_15_` covers a file of mode `600` while the editor runs, no file after an editor that exits 1, and a planted `bots-ui-draft-<dead pid>-0.md` gone after start | `ct tx_15_` prints at least `1`: `src/external_editor.rs` holds four `tx_15_` tests, `tests/chat.rs` two and `tests/pty_smoke.rs` `tx_15_ctrl_g_edits_the_draft_in_editor_and_leaves_no_file`, which reads mode `-rw-------` while the editor runs, finds no draft after an editor that exits 1 and the planted dead-pid draft gone after start (commit `e6f7fcdbf73`). The suspend clause is held since the Z2 r1 fix: the same test sees the alternate screen, mouse capture and bracketed paste turned off before the editor writes, and a line typed on the terminal reaches an editor that reads it a second later, which fails when the screen leaves no mode or keeps reading keys | Met | - |
| AC-003 | REQ-003 | Given an `@` typed at a word start, When the operator types, Then a file list opens and narrows, and When `Enter` runs on the highlighted entry, Then its relative path is inserted as draft text with no attachment and no file content read, and the list holds at most 200 entries with every dot path left out, and the `tx_28_` test runs in a temporary directory it makes itself, where a `git ls-files` that exits non-zero shows `no files` and the screen stays up (PD-19) | `ct tx_28_` prints at least `1`: `tests/chat.rs` holds three `tx_28_` tests, the lister case in temporary folders it makes, a `.git` pointing nowhere giving no files (commit `e061e63c7d1`). The 200 cap was held on the walk only until the Z2 r1 fix, which adds a repository of 201 files whose listing stopped at 200. Under Q132 the cap moved to the matches shown (`3f51fd3e7ca`): the listing keeps every path and `tx_28_a_file_past_the_first_200_is_found_by_its_name` finds a file past the first 200 and holds the list at 200 matches | Met | - |
| AC-004 | REQ-004 | Given `001-key-map-delta/design/key-map.md`, When its last line is read, Then it reads `\| **Approved** \| Met \|`, so the three key-changing rows may build | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`, observed at the build head | Met | - |
| AC-005 | REQ-005 | Given the lifted `$CR/src/external_editor.rs`, When its header and `THIRD_PARTY_NOTICES.md` are read, Then the file keeps the Apache-2.0 notice, the Codex NOTICE lines and the Ratatui attribution lines, and the notices name the lifted source path and the pinned commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`, pointing at the Apache-2.0 text in the 008-vault section | `rg -c 'Apache-2.0' $CR/src/external_editor.rs` prints `1`, `rg -c 'OpenAI Codex' $CR/src/external_editor.rs` prints `2`, `rg -c 'codex-rs/tui/src/external_editor\.rs' $TP` prints at least `1` and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1`, observed after commit `e6f7fcdbf73`; `tests/notices.rs` checks the NOTICE line byte for byte | Met | - |
| AC-006 | REQ-006 | Given the crate, When the format check, the lint and the full test suite run through the suite lock, Then each exits 0 | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0: 1012 passed, 0 failed, 1 ignored on the build head (a first run hit `posix_openpt` in two pty tests and was rerun once), and 1020 passed, 0 failed, 1 ignored after the Z2 r1 fix round, again 1020 passed at the Z2 r2 re-check on `d21005937b1` | Met | - |
| AC-007 | REQ-007 | Given the manual testing playbook, When its validator runs, Then it prints `PASS` with `violations=0`, amended under Q130, since the scenarios lane raises the count (ADR-005) | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `violations=0`, observed `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58 ... violations=0 warnings=0`, exit 0, and `scenarios=88 ... violations=0` at the close on 2026-12-04 (the fixed count was amended under Q130) | Met | - |
| AC-008 | REQ-008 | Given the child's diff, When one medium-effort review reads it, Then it records a pass and no open fail, amended under Q127, so a `fable` or an `opus` row counts (ADR-005) | `rg -c '\| (fable\|opus) \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Observed 2026-12-04: the pass count prints `10` and the fail count prints nothing. Z2 r1 returned REVISE, the fix round landed and the Z2 r2 narrow re-check returned PASS with P0 0, P1 0 and P2 1, the P2 recorded `deferred`. The old `fable \| medium` wording was amended under Q127 | Met | - |
| AC-009 | REQ-009 | Given this folder, When strict validation runs, Then it prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Observed 2026-12-04: `RESULT: PASSED` and the count prints nothing | Met | - |
| AC-010 | REQ-010 | Given the child's diff, When `Cargo.toml` is compared with the `Base:` sha, Then it is unchanged, so the adapted port adds no dependency (PD-14) | `git diff <Base> -- $CR/Cargo.toml` prints nothing, where `<Base>` is the `Base:` sha in `implementation-summary.md`; observed empty against `7a7527a7b03` | Met | - |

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

Every row is Met. The review closed on the Z2 r2 narrow re-check with no P0 or P1 open (Q127), and strict validation passes with no `Unmet` row.
<!-- /ANCHOR:closure -->
