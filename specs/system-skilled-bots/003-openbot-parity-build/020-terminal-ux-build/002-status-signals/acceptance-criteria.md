---
title: "Acceptance Criteria: Phase 2: status-signals"
description: "The ten criteria this packet must satisfy before it may close, one per requirement of the status-signal build, each with a runnable check, with every row Met once TX-01 was ported under Q113."
trigger_phrases:
  - "status signals acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals"
    last_updated_at: "2026-12-04T11:00:00Z"
    last_updated_by: "020-002-tx01"
    recent_action: "Marked AC-001, AC-007 and AC-009 Met after the TX-01 port (Q113)"
    next_safe_action: "The coordinator's narrow Fable re-review of the TX-01 commits"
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
F=$N/002-status-signals
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the screen under `--bell` on a terminal the lifted file supports, When a read raises the open count, Then one OSC 9 sequence naming the count is written, a second read at the same count writes nothing, tmux wraps the sequence and any other terminal falls back to BEL, and the test shows that a read that raises the open count writes one OSC 9 sequence and a second read at the same count writes nothing | `ct tx_01_` prints at least `1`. Observed at `b4e0a222e8a`: `ct tx_01_` prints `2`, the lib target with 1 passed and the end_to_end target with 4 passed: a rise writes one OSC 9 sequence naming the count, a level or lower count writes nothing, tmux wraps it, and a terminal off the allow-list or a piped stdout gets BEL. Built under Q113 (ADR-001, ADR-011). | Met | - |
| AC-002 | REQ-002 | Given a send or run is working, When two frames are drawn 250 ms apart, Then the working marker differs between them, and with nothing working the event source ticks once a second, and the test shows that two frames drawn 250 ms apart with a send out show different markers, and with nothing working the event source ticks at the idle tick | `ct tx_07_` prints at least `1`. Observed: `ct tx_07_` prints `8` in the lib target, `1` in the panes target and `1` in the render_keys target at `531ecf52c96`. The run half of the Given is not built, per ADR-004, which the operator ratified (Q114). | Met | - |
| AC-003 | REQ-003 | Given two Activity reads in which one row goes from working to done, When the status row is drawn, Then it names the bot and the outcome, and a tick five seconds later draws the working count again, and the test shows that two Activity reads in which one row goes from working to done draw the bot name and done on the status row, and a tick five seconds later draws the working count again | `ct tx_08_` prints at least `1`. Observed: `ct tx_08_` prints `1` in the lib target and `1` in the panes target at `9ce4856e822`. Under Q118 a failure leads the line when runs finish in one read (ADR-012): `ct tx_08_` prints `2` (lib 1 and panes 4 passed), among them the red-first `tx_08_a_failure_leads_the_line_when_a_done_run_reads_first`, which drew `✓ hello done +2` before the change. Under Q121 a failure holds the line for its five seconds (ADR-012): the red-first `tx_08_a_failure_holds_the_line_for_its_five_seconds` passes with the other four panes `tx_08_` tests. | Met | - |
| AC-004 | REQ-004 | Given stdout is not a terminal, When the screen draws, Then it draws as Mono and the frames carry no SGR colour or style sequence, while alternate-screen and cursor sequences stay allowed, and the test shows that with stdout not a terminal the screen writes no SGR sequence | `ct tx_23_` prints at least `1`. Observed: `ct tx_23_` prints `1` in the lib target, `1` in the end_to_end target and `1` in the pty_smoke target at `27f9df698bf`. The piped frames keep Mono's bold and dim, so the "no style sequence" half follows ADR-003, which the operator ratified (Q114). | Met | - |
| AC-005 | REQ-005 | Given the crate, When the format check, the lint and the full test run through the suite lock are run, Then all three exit 0 | `cargo fmt --check --manifest-path $CR/Cargo.toml` and `cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings` exit 0, and `bash $L "$PWD" cargo test --locked --manifest-path $CR/Cargo.toml` exits 0. Observed: `cargo fmt --check` and `cargo clippy --all-targets -D warnings` both exit 0, and the full crate suite through the suite lock exits 0 with 743 passed, 0 failed and 1 ignored across 13 binaries at `531ecf52c96` (742 before the close). After the TX-01 port at `b4e0a222e8a`: fmt and clippy exit 0, and the locked suite exits 0 with 816 passed, 0 failed and 1 ignored. | Met | - |
| AC-006 | REQ-006 | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`. Observed: the validator prints `PASS`, `scenarios=58` and `violations=0` at `531ecf52c96`. | Met | - |
| AC-007 | REQ-007 | Given the lifted OSC 9 module, When the notices file is read, Then it names the source path and the pinned commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc` and points at the Apache-2.0 text in the 008-vault section, and the module keeps its Apache-2.0 header and its attribution lines | `rg -c 'codex-rs/tui/src/notifications/osc\.rs' $TP` prints at least `1`, and `rg -c '7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc' $TP` prints at least `1`. Observed at `b4e0a222e8a`: each prints `1`, and the section points at the Apache-2.0 text in the 008-vault section. The module keeps its header: `rg -c 'Apache-2.0' $CR/src/notify_osc.rs` prints `1` and `rg -c 'OpenAI Codex' $CR/src/notify_osc.rs` prints `2`, with the Ratatui lines and the statement of changes beside them. Built under Q113 (ADR-001). | Met | - |
| AC-008 | REQ-008 | Given the child's diff, When one Fable 5.2 medium review reads it, Then it records a pass and no open fail, with no Opus stand-in | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Observed: Z2 round 2, a Fable 5.2 medium review of fix round 1, returned VERDICT pass (`review-020-002-z2-r2.md`). `evidence/review.md` holds 8 `\| fable \| medium \| pass \|` rows and no `\| fail \|` row. The N1 and N2 rows stay `open` for the coordinator's narrow re-review of their commits. | Met | - |
| AC-009 | REQ-009 | Given this folder, When strict validation runs, Then it prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Observed after the TX-01 port: strict validation prints `RESULT: PASSED`, and `rg -c '\| Unmet \|'` prints nothing (ADR-010's update). | Met | - |
| AC-010 | REQ-010 | Given the 019 harness case table, When `measure.mjs --report` runs on a `ui-idle` run, Then it prints that run's ready median beside 019.001's baseline ready median rather than against a fixed figure, and the compare is a harness report step, not a crate test | `node $P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case ui-idle --runs 3 --out $F/scratch --name tx21-run` and `--report` with the same `--out` and `--name` write `$F/scratch/tx21-run.md`, whose `ui-idle` ready row shows the run's median beside the `ui-idle` ready median of `$P/019-performance-audit/001-measure-and-audit/scratch/baseline.md`. The exact comparison command is set at T000 from the harness as 019.001 built it (PD-10, PD-16). Observed: `$F/scratch/tx21-run.md` shows `ui-idle` ready `104 ms` beside the baseline `88 ms` of `1c74b82d78d`, on run head `d40d66221c9`. | Met | - |
| AC-011 | REQ-011 | Given the child's diff, When `Cargo.toml` and `Cargo.lock` are compared with the `Base:` sha, Then no dependency changed and the adapted port adds none; only the `license` field may differ (operator Q117) | `git diff <Base> -- $CR/Cargo.toml \| grep '^[-+][^-+]' \| grep -v '^[-+]license = '` prints nothing and `git diff <Base> -- $CR/Cargo.lock` prints nothing, where `<Base>` is the `Base:` sha in `implementation-summary.md` (PD-14). Observed: against `2613b488f3e` the `Cargo.toml` filter prints nothing and the `Cargo.lock` diff prints nothing; the only changed manifest line is `license = "MIT AND Apache-2.0"`. | Met | - |
| AC-012 | REQ-012 | Given a `ui-idle` run of three before and after TX-07, When their medians are compared, Then each after median is at most its before median plus the noise margin, the larger max-minus-min spread of the two sets | `node $P/019-performance-audit/001-measure-and-audit/scratch/harness/measure.mjs --case ui-idle --runs 3 --out $F/scratch --name tx07-before` on the `Base:` head and the same with `--name tx07-after` after TX-07, each followed by `--report` with the same `--out` and `--name`. `measure.mjs` takes the suite lock around each run itself. Both medians and the margin go under `### Gates` in `implementation-summary.md`. Observed: `tx07-before` at `2613b488f3e` read cpu-pct median `0.1` and idle-wakeups median `8.41`, `tx07-after` at `9ce4856e822` read `0.1` and `8.4`, and each after median is within its before median plus the margin of `0.1` cpu-pct and `0.06` idle-wakeups (`0.1 <= 0.2`, `8.4 <= 8.47`). | Met | - |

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

**Closeable:** No, until the narrow Fable re-review of the TX-01 commits passes

Every row is Met with observed evidence. TX-01 was held under ADR-001 (question #18) and is now built from the copy the operator allowed under Q113, so AC-001, AC-007 and AC-009 are Met. ADR-002 to ADR-004 are ratified (Q114). The unit stays In Progress until the coordinator's narrow Fable re-review of the TX-01 commits, which D5 requires for every fix commit.
<!-- /ANCHOR:closure -->
