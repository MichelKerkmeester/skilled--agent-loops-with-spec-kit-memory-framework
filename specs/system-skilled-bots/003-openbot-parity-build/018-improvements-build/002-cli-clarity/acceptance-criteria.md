---
title: "Acceptance Criteria: Phase 2: cli-clarity"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "cli clarity acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity"
    last_updated_at: "2026-11-29T18:40:57Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-cli-clarity"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 2: cli-clarity

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity`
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
F=$N/002-cli-clarity
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a checker stub returning one `FAIL: apps-unknown-server:` line for this bot, When the checker runs, Then the reason is `apps-unknown-server` and two lines give `checker-failed` | `vt installer.vitest.ts IO-04` prints `1` | Unmet | - |
| AC-002 | REQ-002 | Given a checker refusal named `apps-unknown-server`, When the CLI prints it, Then the line starts `bots: apps-unknown-server` and the exit code is unchanged | `vt cli-run.vitest.ts IO-04` prints `1` | Unmet | - |
| AC-003 | REQ-003 | Given the repository config, When `skilledTree` is set, Then the config accepts it and refuses a non-string | `vt repo-config.vitest.ts IO-05` prints `1` | Unmet | - |
| AC-004 | REQ-004 | Given the `skilledTree` key set, When `schedule install <id>` runs from a linked worktree with no flag, Then it resolves the primary tree and exits 0, and the flag wins over the key | `vt installer.vitest.ts IO-05` prints `1` | Unmet | - |
| AC-005 | REQ-005 | Given a damaged state file, When a read runs, Then it prints the failed-read line and not `bots: no routines` | `vt cli-run.vitest.ts IO-17` prints `1` | Unmet | - |
| AC-006 | REQ-006 | Given the four empty states, When they print, Then each prints a teaching line | `vt cli-run.vitest.ts IO-09` and `vt cli-channel.vitest.ts IO-09` each print `1` | Unmet | - |
| AC-007 | REQ-007 | Given a refusing verb under `--json`, When it fails, Then it leaves one parseable object whose `reason` equals the prose reason, with the same exit code | `vt cli-json-error.vitest.ts IO-26` prints `1` | Unmet | - |
| AC-008 | REQ-008 | Given `bots ui` with no binary, When it runs, Then it prints the build command and the four reads, and exits 4 | `vt cli-ui.vitest.ts IO-07` prints `1` | Unmet | - |
| AC-009 | REQ-009 | Given the CLI JSON contract, When it is read, Then it holds the error object | `rg -c -i '^## .*error object' $P/contracts/cli-json.md` prints `1` | Unmet | - |
| AC-010 | Gate | Given the repository config module, When it is searched, Then it names the `skilledTree` key | `rg -c "'skilledTree'" $RT/lib/repo-config.ts` prints at least `1` | Unmet | - |
| AC-011 | Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line | Unmet | - |
| AC-012 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 | Unmet | - |
| AC-013 | Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `2` | Unmet | - |
| AC-014 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` | Unmet | - |
| AC-015 | Gate | Given the phase diff, When one Fable medium review reads it, Then it records a pass and no open failure | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Unmet | - |
| AC-016 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Unmet | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-S1.** Every row of this phase has a named test and the filtered vitest run passes, so it prints `1` and no `no test for` line.

```bash
rows_tested IO-04 IO-05 IO-17 IO-09 IO-26 IO-07; (cd $RT && NO_COLOR=1 npx vitest run -t "^(IO-04|IO-05|IO-17|IO-09|IO-26|IO-07) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')
```

**V-S4.** Each write verb run inside a bot run marker is refused, so it prints `2`.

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

**Closeable:** No

Nothing is built yet, so every `Unmet` row waits on the build.
<!-- /ANCHOR:closure -->
