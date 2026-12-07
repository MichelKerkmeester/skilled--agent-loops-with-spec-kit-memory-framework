---
title: "Acceptance Criteria: Phase 7: channel-health"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "channel health acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health"
    last_updated_at: "2026-12-01T00:30:00Z"
    last_updated_by: "018-007-unit-orchestrator"
    recent_action: "Marked every criterion met at the close"
    next_safe_action: "Re-review the round one fixes, then merge into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-007-channel-health"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 7: channel-health

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health`
**Level:** 3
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
F=$N/007-channel-health
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given no listener, When `bots channel list --json` runs, Then it reports `listener: down` | `vt cli-channel.vitest.ts IO-13` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:581` | Met | - |
| AC-002 | REQ-002 | Given the command `schedule install listen:telegram`, When it runs, Then it renders a plist with `KeepAlive`, and uninstall removes it | `vt installer.vitest.ts IO-13` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:1684` | Met | - |
| AC-003 | REQ-003 | Given the screen header, When it draws, Then it draws the listener state | `ct io_13_` prints at least `1` Observed at the close: `1`, pinned by `.skilled/crates/bots-tui/tests/render_keys.rs:409`, with the error colour at `.skilled/crates/bots-tui/tests/render_keys.rs:450` and the older payload at `.skilled/crates/bots-tui/src/model.rs:777` | Met | - |
| AC-004 | REQ-004 | Given a link completed from a group, When pairing returns, Then pairing returns the warning, and a direct chat's pairing returns none (operator decision Q048: a group stays refused before pairing, and each transport passes the group flag and sends a returned warning after M10) | `vt channel-link.vitest.ts IO-20` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts:526`, with the direct link on every transport at `.skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts:431` | Met | - |
| AC-005 | REQ-005 | Given a chat with one open prompt, When `bots channel list` runs, Then it prints a held line and a `held` count | `vt cli-channel.vitest.ts IO-10` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:629` | Met | - |
| AC-006 | REQ-006 | Given every transport, When a chat message is queued, Then the receipt is queued before the reply | `vt channel-conformance.vitest.ts IO-19` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts:380`, four transports | Met | - |
| AC-007 | REQ-007 | Given two refused answers, When the JSON is read, Then it holds that actor with count 2 and a last attempt time | `vt cli-channel.vitest.ts IO-35` prints `1` Observed at the close: `1`, pinned by `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:674` | Met | - |
| AC-008 | REQ: Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line Observed at the close: no `no test for` line, and the filtered run printed `1` (6 files and 32 tests passed), the row tests at `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts:580`, `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:1683`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts:525`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts:380` and `.skilled/crates/bots-tui/tests/render_keys.rs:409` | Met | - |
| AC-009 | REQ: Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 Observed at the close through `suite-lock.sh`: 60 files and 1032 tests passed, exit 0. `npm run typecheck` exit 0, the scripts at `.skilled/skills/system-skilled-bots/runtime/package.json:11` and `.skilled/skills/system-skilled-bots/runtime/package.json:12` | Met | - |
| AC-010 | REQ: Gate | Given the screen crate, When format, lint and tests run, Then all three pass | `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0 Observed at the close: fmt exit 0, clippy exit 0, and `cargo test` through `suite-lock.sh` 352 passed and 0 failed over 10 test results, exit 0, for the crate at `.skilled/crates/bots-tui/Cargo.toml:2` | Met | - |
| AC-011 | REQ: Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `2` Observed at the close: `2`, from the verb set at `.skilled/bin/bots.cjs:230` | Met | - |
| AC-012 | REQ: Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed at the close: `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58 categories=17 operator=52 routing_gold_excluded=6 violations=0 warnings=0` for the index at `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:14` | Met | - |
| AC-013 | REQ: Gate | Given the phase diff, When one Fable medium review reads it, or under Q049 one Opus high review, Then it records a pass and no open failure | V-S6 below prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing Observed at the close: V-S6 prints `12` and the fail count prints nothing, rows `evidence/review.md:7` to `evidence/review.md:18`. The pre-review rows read `fable \| medium` and the round one rows `opus \| high` under Q049 | Met | - |
| AC-014 | REQ: Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed at the close: `RESULT: PASSED` with 0 errors and 0 warnings, and the `Unmet` count prints nothing over the rows from `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health/acceptance-criteria.md:67` | Met | - |

Every row check and regression gate passed at the close, and each row's Verification cell records what was observed.

**V-S1.** Every row of this phase has a named test and the filtered vitest run passes, so it prints `1` and no `no test for` line.

```bash
rows_tested IO-13 IO-20 IO-10 IO-19 IO-35; (cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-13|IO-20|IO-10|IO-19|IO-35) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')
```

**V-S4.** Each write verb run inside a bot run marker is refused, so it prints `2`.

```bash
bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
```

**V-S6.** Checks that `evidence/review.md` holds at least one pass row from a Fable medium review or, under operator decision Q049, an Opus high review, and prints at least `1`.

```bash
rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $F/evidence/review.md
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

Every row reads `Met` with the evidence observed at the close. Round one on Opus high under Q049 returned 5 P2, each fixed in its own commit with its row in `evidence/review.md`. The re-review of those fixes is still to come.
<!-- /ANCHOR:closure -->
