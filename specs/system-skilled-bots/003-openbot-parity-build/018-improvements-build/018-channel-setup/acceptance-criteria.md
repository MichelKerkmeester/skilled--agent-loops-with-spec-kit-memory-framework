---
title: "Acceptance Criteria: Phase 18: channel-setup"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "channel setup acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup"
    last_updated_at: "2026-11-29T19:53:05Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-018-channel-setup"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 18: channel-setup

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup`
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
F=$N/018-channel-setup
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a bot run marker, When each of the five shapes of the verb, `--check` included, runs, Then each is refused `child-write-refused` before any argument check | V-001 below prints `5` | Unmet | - |
| AC-002 | REQ-002 | Given `AI_SESSION_CHILD=1`, When the verb runs through `runChannelVerb`, Then it is refused the same way | `vt cli-channel-setup.vitest.ts "CS-01 bar"` prints `1` | Unmet | - |
| AC-003 | REQ-003 | Given no tty, When the verb runs without `--check`, Then the plan prints, the exit is 4 and the state root is byte-identical | `vt cli-channel-setup.vitest.ts "CS-01 no tty"` prints `1` | Unmet | - |
| AC-004 | REQ-004 | Given a setup stopped after the secrets step, When it reruns, Then it asks for no stored secret and resumes at the probe | `vt channel-setup.vitest.ts "CS-02 resume"` prints `1` | Unmet | - |
| AC-005 | REQ-005 | Given a written setup record, When it is inspected, Then it is 0600, sits in the identity folder and holds no value | `vt setup-steps.vitest.ts CS-02` prints `1` | Unmet | - |
| AC-006 | REQ-006 | Given `signal-cli` missing, When any answer but `yes` is typed, Then no brew runs, and `yes` runs exactly `brew install signal-cli` | `vt channel-setup.vitest.ts CS-03` prints `1` | Unmet | - |
| AC-007 | REQ-007 | Given the shipped Slack manifest, When it is read, Then it holds Socket Mode, both scopes and the event, and the scope test passes | `rg -c -e 'socket_mode_enabled: true' -e 'chat:write' -e 'im:history' -e 'message.im' $SK/assets/channels/slack-app-manifest.yaml` prints `4` (no such file today), and `vt channel-setup.vitest.ts CS-04` prints `1` | Unmet | - |
| AC-008 | REQ-008 | Given each secret prompt, When the value is typed, Then it reaches `setSecret` from the echo-off prompt, and the generated verify token is stored under `-verify-token` | `vt channel-setup.vitest.ts CS-05` prints `1` | Unmet | - |
| AC-009 | REQ-009 | Given a rejected token or an unreachable daemon, When the probe runs, Then each prints one line naming what to fix | `vt channel-setup.vitest.ts CS-06` prints `1` | Unmet | - |
| AC-010 | REQ-010 | Given the link step, When it runs, Then the code line prints, a fake pairing ends the wait as linked and expiry exits 5 | `vt channel-setup.vitest.ts CS-07` prints `1` | Unmet | - |
| AC-011 | REQ-011 | Given a typed yes, When the jobs install, Then the launchd fake installs `listen:telegram` and `daemon:signal`, the Signal plist holds `127.0.0.1:8080` and no `-a`, and the tunnel plist holds `http://127.0.0.1:8787` and no `--token`. `--tunnel quick` and `--tunnel own` each print the warning line, and any answer but `yes` installs no job | `vt installer.vitest.ts CS-08` prints `1` | Unmet | - |
| AC-012 | REQ-012 | Given `--check`, When it runs, Then it prints one line per step, exits 1 with a step missing, makes zero fetch calls and `--json` parses | `vt cli-channel-setup.vitest.ts CS-09` prints `1` | Unmet | - |
| AC-013 | REQ-013 | Given a full fake setup, When `--remove` runs, Then it uninstalls the jobs, unlinks, forgets what setup stored and keeps a secret that was there before. A brew tool setup installed is removed only after its own yes, and any answer but `yes` changes nothing | `vt channel-setup.vitest.ts CS-10` prints `1` | Unmet | - |
| AC-014 | REQ-014 | Given planted values, When the suite runs with a global `fetch` that throws, Then no file outside `secrets/`, no plist, no spawn argv and no captured line but the one verify-token line holds a value, and the suite stays green | `vt channel-setup.vitest.ts CS-11` prints `1` | Unmet | - |
| AC-015 | REQ-015 | Given the three contracts, When they are searched, Then they hold the refusal, the check document and the record | `rg -c 'setup-needs-tty' $P/contracts/refusals.md`, `rg -c -F 'bots channel setup <channel> --check --json' $P/contracts/cli-json.md` and `rg -c 'setup\.json' $P/contracts/records.md` each print at least `1` | Unmet | - |
| AC-016 | Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line | Unmet | - |
| AC-017 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 | Unmet | - |
| AC-018 | Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `4` | Unmet | - |
| AC-019 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` | Unmet | - |
| AC-020 | Gate | Given the phase diff, When one Fable medium review, or an Opus high review under Q049, reads it, Then it records a pass and no open failure | `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing | Unmet | - |
| AC-021 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing | Unmet | - |
| AC-022 | Gate | Given the two setup modules, When they are searched for a wildcard bind, Then neither binds `0.0.0.0` | `ls $RT/lib/channel-setup.ts $RT/lib/setup-steps.ts` exits 0, and `rg -c '0\.0\.0\.0' $RT/lib/channel-setup.ts $RT/lib/setup-steps.ts` prints nothing | Unmet | - |

The row checks fail today, because each names code, a test or an evidence file the build has not written yet. The regression gates pass today and must still pass: the full runtime suite, the type check, the crate gate where this child has one, the playbook validator, and any child-write loop that holds only verbs that exist today.

**V-001.** Runs the five shapes of the verb, `--check` included, inside a bot run and expects each to be refused, so it prints `5`.

```bash
bash -c 'for v in "channel setup telegram" "channel setup telegram --check" "channel setup telegram --remove" "channel setup --bogus" "channel setup"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
```

**V-S1.** Looks for a named test per row and runs the filtered suite, so it prints `1` and no `no test for` line.

```bash
rows_tested CS-01 CS-02 CS-03 CS-04 CS-05 CS-06 CS-07 CS-08 CS-09 CS-10 CS-11; (cd $RT && NO_COLOR=1 npx vitest run -t "^(CS-01|CS-02|CS-03|CS-04|CS-05|CS-06|CS-07|CS-08|CS-09|CS-10|CS-11) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed')
```

**V-S4.** Runs each write verb inside a bot run and expects each to be refused, so it prints `4`.

```bash
bash -c 'for v in "run x" drain "channel setup telegram" "channel setup telegram --remove"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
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
