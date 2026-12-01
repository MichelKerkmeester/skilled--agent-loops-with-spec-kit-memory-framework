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
    recent_action: "Marked every criterion Met with the evidence observed at the close"
    next_safe_action: "Add the Fable medium re-review rows to evidence/review.md"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-018-channel-setup"
      parent_session_id: null
    completion_pct: 100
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
F=$N/018-channel-setup
```

A Verification cell holds no shell pipe and no alternation group. Inside a table cell a pipe is written `\|`, and `rg` reads `\|` as a literal pipe. A check that needs a pipe sits in a labelled fence under the table.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a bot run marker, When each of the five shapes of the verb, `--check` included, runs, Then each is refused `child-write-refused` before any argument check | V-001 below prints `5` Observed at the close: V-001 prints `5`. The bar is `setupBarRefusal` at `.skilled/bin/bots.cjs:1637`, called before `parseArgs` at `.skilled/bin/bots.cjs:2547` and `.skilled/bin/bots.cjs:1863` | Met | - |
| AC-002 | REQ-002 | Given `AI_SESSION_CHILD=1`, When the verb runs through `runChannelVerb`, Then it is refused the same way | `vt cli-channel-setup.vitest.ts "CS-01 bar"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel-setup.vitest.ts:240` | Met | - |
| AC-003 | REQ-003 | Given no tty, When the verb runs without `--check`, Then the plan prints, the exit is 4 and the state root is byte-identical | `vt cli-channel-setup.vitest.ts "CS-01 no tty"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel-setup.vitest.ts:294` | Met | - |
| AC-004 | REQ-004 | Given a setup stopped after the secrets step, When it reruns, Then it asks for no stored secret and resumes at the probe | `vt channel-setup.vitest.ts "CS-02 resume"` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:241` | Met | - |
| AC-005 | REQ-005 | Given a written setup record, When it is inspected, Then it is 0600, sits in the identity folder and holds no value | `vt setup-steps.vitest.ts CS-02` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/setup-steps.vitest.ts:88` | Met | - |
| AC-006 | REQ-006 | Given `signal-cli` missing, When any answer but `yes` is typed, Then no brew runs, and `yes` runs exactly `brew install signal-cli` | `vt channel-setup.vitest.ts CS-03` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:272` | Met | - |
| AC-007 | REQ-007 | Given the shipped Slack manifest, When it is read, Then it holds Socket Mode, both scopes and the event, and the scope test passes | `rg -c -e 'socket_mode_enabled: true' -e 'chat:write' -e 'im:history' -e 'message.im' $SK/assets/channels/slack-app-manifest.yaml` prints `4` (no such file today), and `vt channel-setup.vitest.ts CS-04` prints `1` Observed at the close: the manifest count prints `4` (`.skilled/skills/system-skilled-bots/assets/channels/slack-app-manifest.yaml:24`) and CS-04 prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:334` | Met | - |
| AC-008 | REQ-008 | Given each secret prompt, When the value is typed, Then it reaches `setSecret` from the echo-off prompt, and the generated verify token is stored under `-verify-token` | `vt channel-setup.vitest.ts CS-05` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:392` | Met | - |
| AC-009 | REQ-009 | Given a rejected token or an unreachable daemon, When the probe runs, Then each prints one line naming what to fix | `vt channel-setup.vitest.ts CS-06` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:486` | Met | - |
| AC-010 | REQ-010 | Given the link step, When it runs, Then the code line prints, a fake pairing ends the wait as linked and expiry exits 5 | `vt channel-setup.vitest.ts CS-07` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:543`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:612` and `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:946` | Met | - |
| AC-011 | REQ-011 | Given a typed yes, When the jobs install, Then the launchd fake installs `listen:telegram` and `daemon:signal`, the Signal plist holds `127.0.0.1:8080` and no `-a`, and the tunnel plist holds `http://127.0.0.1:8787` and no `--token`. `--tunnel quick` and `--tunnel own` each print the warning line, and any answer but `yes` installs no job | `vt installer.vitest.ts CS-08` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts:1780` | Met | - |
| AC-012 | REQ-012 | Given `--check`, When it runs, Then it prints one line per step, exits 1 with a step missing, makes zero fetch calls and `--json` parses | `vt cli-channel-setup.vitest.ts CS-09` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel-setup.vitest.ts:334`. The case stores the telegram token first, so a check that probed would reach the throwing fetch | Met | - |
| AC-013 | REQ-013 | Given a full fake setup, When `--remove` runs, Then it uninstalls the jobs, unlinks, forgets what setup stored and keeps a secret that was there before. A brew tool setup installed is removed only after its own yes, and any answer but `yes` changes nothing | `vt channel-setup.vitest.ts CS-10` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:1267` | Met | - |
| AC-014 | REQ-014 | Given planted values, When the suite runs with a global `fetch` that throws, Then no file outside `secrets/`, no plist, no spawn argv and no captured line but the one verify-token line holds a value, and the suite stays green | `vt channel-setup.vitest.ts CS-11` prints `1` Observed at the close: prints `1`, `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:1077` | Met | - |
| AC-015 | REQ-015 | Given the three contracts, When they are searched, Then they hold the refusal, the check document and the record | `rg -c 'setup-needs-tty' $P/contracts/refusals.md`, `rg -c -F 'bots channel setup <channel> --check --json' $P/contracts/cli-json.md` and `rg -c 'setup\.json' $P/contracts/records.md` each print at least `1` Observed at the close: prints `1`, `3` and `1`, at `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md:317`, `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md:142` and `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md:600` | Met | - |
| AC-016 | Gate | Given the rows of this phase, When their tests run, Then each row has a named test and every one passes | V-S1 below prints `1` and no `no test for` line Observed at the close: `rows_tested` prints nothing and the filtered run prints `1`, with the row describes from `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel-setup.vitest.ts:240` to `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts:1267` | Met | - |
| AC-017 | Gate | Given the runtime, When its whole test suite and type check run, Then both pass | `cd $RT && npm test && npm run typecheck` exits 0 Observed at the close: through `suite-lock.sh`, `npm test` exits 0 with 64 files and 1153 tests after the round two fixes, and `npm run typecheck` exits 0, the scripts at `.skilled/skills/system-skilled-bots/runtime/package.json:11-12` | Met | - |
| AC-018 | Gate | Given a bot run marker, When each write verb runs inside it, Then each is refused `child-write-refused` | V-S4 below prints `4` Observed at the close: V-S4 prints `4`. The setup forms are refused by `setupBarRefusal` at `.skilled/bin/bots.cjs:1637` | Met | - |
| AC-019 | Gate | Given the manual testing playbook, When its validator runs, Then it passes with 58 scenarios and no violation | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` Observed at the close: `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=58 categories=17 operator=52 routing_gold_excluded=6 violations=0 warnings=0`, for the package rooted at `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:1` | Met | - |
| AC-020 | Gate | Given the phase diff, When one Fable medium review, or an Opus high review under Q049, reads it, Then it records a pass and no open failure | V-S6 below prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing Observed at the close: V-S6 prints `33` and the fail count prints nothing, rows `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup/evidence/review.md:11` to `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup/evidence/review.md:60`. The pre-review and round one ran on Opus high under Q049 and round two on Fable medium, and the re-review of the round two fixes adds its rows when it runs | Met | - |
| AC-021 | Gate | Given this folder, When strict validation runs, Then it passes and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing Observed at the close: `RESULT: PASSED` with 0 errors and 0 warnings, and the `Unmet` count prints nothing, with the status at `specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup/spec.md:52` | Met | - |
| AC-022 | Gate | Given the two setup modules, When they are searched for a wildcard bind, Then neither binds `0.0.0.0` | `ls $RT/lib/channel-setup.ts $RT/lib/setup-steps.ts` exits 0, and `rg -c '0\.0\.0\.0' $RT/lib/channel-setup.ts $RT/lib/setup-steps.ts` prints nothing Observed at the close: `ls` exits 0 and the count prints nothing. The two loopback addresses sit at `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:46` and `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts:49` | Met | - |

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

Every row reads `Met` with the evidence observed at the close. The pre-review and round one ran on Opus high under Q049, and round two on Fable medium. Every finding is fixed in its own commit with its row in `evidence/review.md`. The re-review of the round two fixes is still to come.
<!-- /ANCHOR:closure -->
