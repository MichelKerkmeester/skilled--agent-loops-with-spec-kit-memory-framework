---
title: "Acceptance Criteria: Phase 2: status-signals"
description: "The ten criteria this packet must satisfy before it may close, one per requirement of the status-signal build, each with a runnable check and every row Unmet because nothing is built yet."
trigger_phrases:
  - "status signals acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals"
    last_updated_at: "2026-12-02T02:30:34Z"
    last_updated_by: "020-plan"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-status-signals"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 2: status-signals

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals`
**Level:** 2
**Status:** Draft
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
F=$N/002-status-signals
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the screen under `--bell` on a terminal the lifted file supports, When a read raises the open count, Then one OSC 9 sequence naming the count is written, a second read at the same count writes nothing, tmux wraps the sequence and any other terminal falls back to BEL | `ct tx_01_` prints at least `1`. It prints nothing today, because no `tx_01_` test exists | Unmet | - |
| AC-002 | REQ-002 | Given a send or run is working, When two frames are drawn 250 ms apart, Then the working marker differs between them, and with nothing working the event source ticks once a second | `ct tx_07_` prints at least `1`. It prints nothing today, because no `tx_07_` test exists | Unmet | - |
| AC-003 | REQ-003 | Given two Activity reads in which one row goes from working to done, When the status row is drawn, Then it names the bot and the outcome, and a tick five seconds later draws the working count again | `ct tx_08_` prints at least `1`. It prints nothing today, because no `tx_08_` test exists | Unmet | - |
| AC-004 | REQ-004 | Given stdout is not a terminal, When the screen draws, Then it draws as Mono and the frames carry no SGR colour or style sequence, while alternate-screen and cursor sequences stay allowed | `ct tx_23_` prints at least `1`. It prints nothing today, because no `tx_23_` test exists | Unmet | - |
| AC-005 | REQ-005 | Given the crate, When the format check, the lint and the full test run through the suite lock are run, Then all three exit 0 | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 | Unmet | - |
| AC-006 | REQ-006 | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` | Unmet | - |
| AC-007 | REQ-007 | Given the lifted OSC 9 module, When the notices file is read, Then it names the source path and the module keeps its Apache-2.0 header and its attribution lines | `rg -c 'codex-rs/tui/src/notifications/osc\.rs' $TP` prints at least `1`. It prints nothing today, because the notices file does not name the path yet | Unmet | - |
| AC-008 | REQ-008 | Given the child's diff, When one Fable 5.2 medium review reads it, Then it records a pass and no open fail, with no Opus stand-in | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Both exit 2 today, because `evidence/review.md` does not exist yet | Unmet | - |
| AC-009 | REQ-009 | Given this folder, When strict validation runs, Then it prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Unmet | - |
| AC-010 | REQ-010 | Given the 019 harness case table, When the `ui-idle` case runs a second time, Then it reports its ready metric beside 019.001's baseline ready median rather than against a fixed figure | `rg -c 'ui-idle' $P/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json` prints at least `1` once 019.001 has merged, and exits 2 with `No such file or directory` today. The exact comparison command is written into the TX-21 task at T000 from the harness as 019.001 built it (PD-10) | Unmet | - |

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

Every row is Unmet. Nothing is built yet.
<!-- /ANCHOR:closure -->
