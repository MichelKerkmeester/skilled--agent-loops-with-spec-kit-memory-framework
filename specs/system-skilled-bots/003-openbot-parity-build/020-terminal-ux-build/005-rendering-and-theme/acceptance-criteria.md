---
title: "Acceptance Criteria: Phase 5: rendering-and-theme"
description: "The criteria this packet must satisfy before it may be closed, one row per requirement of the rendering-and-theme child, each naming the command that proves it."
trigger_phrases:
  - "rendering and theme acceptance criteria"
  - "phase 5 rendering criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme"
    last_updated_at: "2026-12-04T18:00:00Z"
    last_updated_by: "020-005-close"
    recent_action: "Marked every criterion Met at the close batch head"
    next_safe_action: "The coordinator merges the close batch and runs its narrow Opus medium check"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-plan-005-ac"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 5: rendering-and-theme

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme`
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
F=$N/005-rendering-and-theme
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a fixture reply with a heading, a bullet list and a fenced block, When the Chat transcript draws it, Then no hash, asterisk or backtick is drawn, the block's lines keep their order and indentation and the text wraps to the pane | `ct tx_04_` prints at least `1`. It prints nothing today, because no `tx_04_` test exists. Met: `ct tx_04_` prints `2` (the lib and chat targets) at `8b37148a121`, four frame tests in `tests/chat.rs`, three red at the parent (TX-04 commit `b0e0c84cf3d`) | Met | - |
| AC-002 | REQ-002 | Given the light theme, When a frame is drawn, Then no cell draws in DarkGray, When the mono tests run, Then they pass unchanged, so every theme keeps each glyph and label meaning, and When `NO_COLOR=1` and `--theme light` are set, Then no cell carries a colour | `ct tx_17_` prints at least `1`, `ct tx_17_no_color_beats_theme` prints at least `1`, and `ct mono_` prints at least `1`. The first two print nothing today, because no `tx_17_` test exists. Met: `ct tx_17_` prints `2`, `ct tx_17_no_color_beats_theme` prints `1` and `ct mono_` prints `3` at `8b37148a121` (TX-17 commit `289d6874e08`) | Met | - |
| AC-003 | REQ-003 | Given a rust fenced block, When the Chat transcript draws it, Then its keywords and strings draw in two colours, and When `Alt+H` runs in `main` on the Chat tab, Then the same block draws in one colour | `ct tx_19_` prints at least `1`. It prints nothing today, because no `tx_19_` test exists. Met: `ct tx_19_` prints `2` at `8b37148a121`, red at the parent with "the keyword takes a colour" (TX-19 commit `e00850bc09f`) | Met | - |
| AC-004 | REQ-004 | Given `001-key-map-delta/design/key-map.md`, When its last line is read, Then it reads `\| **Approved** \| Met \|`, so TX-17 and TX-19 may write their keys | `rg -c '^\| \*\*Approved\*\* \| Met \|' $N/001-key-map-delta/design/key-map.md` prints `1`. Met: prints `1` at `8b37148a121` | Met | - |
| AC-005 | REQ-005 | Given the crate manifest, When the child's diff against `Base` is read, Then `Cargo.toml` is unchanged, so no dependency entered the crate | `BASE=$(sed -n 's/^Base: //p' $F/implementation-summary.md); test -n "$BASE" && git diff "$BASE"..HEAD -- $CR/Cargo.toml` prints nothing. Met: `git diff 241727126ba..HEAD -- $CR/Cargo.toml` prints nothing at `8b37148a121` | Met | - |
| AC-006 | REQ-006 | Given the crate, When the format check and the lint run and the full test suite runs through the suite lock, Then each exits 0 | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0. Met: fmt and clippy exit 0, and the locked suite exits 0 with 946 passed, 0 failed, 1 ignored at the close batch head (876 at the build's `8b37148a121`, 914 at Z2 round 2's `1d411c05a06`) | Met | - |
| AC-007 | REQ-007 | Given the manual testing playbook, When its validator runs, Then it prints `PASS` with `scenarios=58` and `violations=0`, so no scenario was added | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Met: `PASS`, `scenarios=58`, `violations=0` at `8b37148a121` | Met | - |
| AC-008 | REQ-008 | Given the child's diff, When one Fable 5.2 medium review reads it, Then it records a pass and no open fail. Amended under Q127 (no more Fable): a later review runs on Opus 5.5 medium, and either row counts | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` or the same with `opus` in place of `fable` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Met: the `fable` form prints `13` (the Z2 round 2 pass and the twelve round 1 rows it closed) and the second prints nothing. Z2 round 1 reads `revise`, closed by the fix round | Met | - |
| AC-009 | REQ-009 | Given this folder, When strict validation runs, Then it prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Met: `RESULT: PASSED` with 0 errors and 0 warnings at the close batch head, and the `rg` prints nothing | Met | - |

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

AC-001 to AC-009 are Met with the evidence in their rows. AC-008 rests on Z2 round 2, a Fable 5.2 medium pass, and its check accepts an Opus 5.5 medium row under Q127. The close batch's nine rows read `open` in `evidence/review.md` until the coordinator's narrow Opus medium check, which no criterion waits on.
<!-- /ANCHOR:closure -->
