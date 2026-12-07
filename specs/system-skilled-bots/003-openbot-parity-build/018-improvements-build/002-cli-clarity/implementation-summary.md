---
title: "Implementation Summary"
description: "Phase 2 names the one checker invariant in an install refusal, remembers the Skilled tree in a skilledTree key, tells a failed read from an empty list, teaches four empty states and gives a --json refusal one object on stderr. Three Fable medium review rounds ended in a pass."
trigger_phrases:
  - "cli clarity implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity"
    last_updated_at: "2026-11-30T12:30:00Z"
    last_updated_by: "018-002-unit-orchestrator"
    recent_action: "Closed the phase: every acceptance row Met, the third review round passed"
    next_safe_action: "Merge into system-skilled-bots, then set the 018 map row to Done"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-cli-clarity"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-cli-clarity |
| **Status** | Complete |
| **Completed** | 2026-11-30 |
| **Level** | 3 |

Base: bd3433033eecb576ba3edd9bc6aa927480fd0431

<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

An operator whose bot failed the checker read `checker-failed`, the tree had to be passed on every call, a failed read looked like an empty list and a `--json` failure was prose. After this phase each of those says what it is.

### Phase 2: cli-clarity

- **The named checker refusal.** When the checker fails this bot on exactly one invariant, `installSchedule` returns that id as the reason. The bot can be named as `bots/<id>/BOT.md` or by its bare id, and an id may hold a dot, a capital or an underscore. Every line of that one invariant joins into the detail with `; `. Two or more keep `checker-failed`, and the exit stays 4.
- **The remembered tree.** `bots/config.json` takes an optional `skilledTree` string, refused `skilledTree-invalid` when it is not a non-empty string. Every verb, `bots ui` included, takes the tree from the flag, then the key resolved against the checkout, then the default. `skilled-tree-refused` and `runner-unresolved` name the path tried and the fix.
- **Failed reads.** `bots routines` and `bots inbox` print `bots: read failed: <what>` for a definition, a routine state file, an item or a needs-you folder that does not read, and never their empty line beside it. A routine row built from a damaged state file shows `unknown` where the time the outcome was met would be.
- **Teaching lines.** The empty `routines`, `inbox`, `status` and `channel list` each print one line under the empty line. The routines and inbox lines copy the screen's pane copy.
- **The error object.** Under `--json` a refusal in `status`, `activity`, `routines`, `inbox`, `channel list`, `remember --list` or `chat --transcript` writes `{"version":1,"reason":...,"class":...,"detail":...}` on stderr and no prose line. The class comes from `REFUSAL_CAUSES`, and the exit code is the prose form's.
- **The ui fallback.** `ui-unavailable` and `ui-not-built` name `bots status`, `bots activity`, `bots inbox` and `bots routines`.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/bin/bots.cjs` | Modified | The tree resolution, the failed-read lines, the teaching lines, the error object and the ui key and fallback |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Modified | The named checker refusal and the path-and-fix details |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Modified | The `skilledTree` key |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Unchanged | `REFUSAL_CAUSES` already held every class the error object needs |
| `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts`, `repo-config.vitest.ts`, `cli-run.vitest.ts`, `cli-channel.vitest.ts`, `cli-ui.vitest.ts` | Modified | The row tests and the review regression tests |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-json-error.vitest.ts` | Created | The `IO-26 json refusal object` tests |
| `.skilled/skills/system-skilled-bots/runtime/tests/README.md` | Modified | The inventory row for the new test file |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md`, `refusals.md` | Modified | The error object section, the named checker refusal and the two refusal details |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/versioning.md`, `003-terminal-screen/002-architecture-and-contracts/design/contracts.md` | Modified | Surface sync of the changed lines |
| `.skilled/skills/system-skilled-bots/feature-catalog/` (three pages), `skilled-bot-status/references/status-and-inbox.md` | Modified | Surface sync of the changed lines and the key |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `assets/architecture-map.html` | Modified | The cli-clarity tags moved to built, and 68 citations re-pointed |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Every build task ran on a Vibe `deepseek-flash` worker, and none fell back to `cli-pi`. W1 built T001 and T002 (`62a17aae432`). W2 ran T003 as five sequential `bots.cjs` briefs beside the T004 and T005 test briefs, in four stages so each test landed after the code it reads. Three of its briefs had landed before an operator pause (`91bd6240918`, `15701b437f7`, `5a5af4057e7`), and the rest landed as `2d958851e1b`. W3 wrote both contracts (`d6ac441113a`). After 018.001 merged, Z1 ran seven page workers and Z5 two, in `6a295122689`. The first Fable medium review returned `revise` with 3 P1 and 8 P2. Z3 fixed them in ten commits from `224e04d1693` to `47ed69785d7`. The second round returned 1 P1 and 3 P2, fixed in `2ab9e0a9371` to `5109ddc3485`, and the third round passed with no finding. Each behavioural fix was shown to fail its test with the fix reverted, and `evidence/review.md` holds one row per finding.

### Deviations

The plan unit recorded deviations 1 and 2. The build added 3 to 12.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 2 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 3 | Z1 also searched and edited the screen contract, section 9 of `003-terminal-screen/002-architecture-and-contracts/design/contracts.md`, which sits outside Z1's named search set. The coordinator ruled it in, because Z1 edits every page that quotes a changed line. Four rows changed: the unreadable item line, the unlistable folder line, the exit 4 refusal row and the exit 1 index row, the last because it too writes the error object under `--json` | The coordinator's ruling at HANDOFF SURFACE. The rows now read `bots: read failed: ...` and name the error object of `contracts/cli-json.md` section 5 |
| 4 | D5 says each teaching line is copied from the screen's pane copy. The screen has pane copy for routines and the inbox only, so the `status` and `channel list` lines are written in the same voice: `A bot appears here once it has run or its schedule is installed.` and `A channel appears here once a chat is linked with bots channel link <channel>.` | `.skilled/crates/bots-tui/src/view/panes.rs` holds no status or channel empty copy |
| 5 | T003 ran five code briefs, not six. The IO-04 CLI line needed no edit, because the CLI already prints the installer's reason through `describeRefusal`, so REQ-002 is met by its test alone | `vt cli-run.vitest.ts IO-04` prints `1` with no edit to the refusal path |
| 6 | D4 is applied to `bots inbox` as well as `bots routines`. Its unreadable item and unlistable folder lines read `bots: read failed: ...`, and an inbox with an unreadable item prints no empty line | D4 binds every failed read, and the inbox printed its empty line beside an unreadable item before |
| 7 | One old line stays quoted in the screen contract: the REQ-003 amendment recipe for packet 001 (section 13.1, inside a fenced block) still names `bots: item <id> did not read` | That fence records the text an earlier amendment told packet 001 to write. It is history, not a description of today's CLI |
| 8 | D2 now covers `bots ui` too. The screen verb loads no runtime, so it reads `skilledTree` from `bots/config.json` itself and uses a non-empty string, resolved against the checkout, when no flag is given | The Z2 review found `bots ui` ignored the key, and the coordinator ruled the fix in. Two `IO-05 ui reads the skilledTree key` cases in `cli-ui.vitest.ts` cover it |
| 9 | The `skilled-tree-missing` detail at `installer.ts:580` has no test | `checkRunFolder` refuses a missing tree first (`state-root.ts:528`), and a broken link fails `existsSync` the same way, so the `realpathSync` refusal after it is reached only if the tree vanishes between the two calls |
| 10 | The checker id class in the install refusal is `[A-Za-z0-9][A-Za-z0-9_.-]*`, one character wider than the `[A-Za-z0-9.-]` the second review ruling named | An inventory of every id the checker can print found `definition.spec_folder-invalid`, which `definition.ts` builds from the `spec_folder` key, and the real checker prints it for `spec_folder: 5`. Without the underscore a bot failing only that line would still be refused `checker-failed`. The case `names an invariant whose id holds an underscore` fails with the ruled class |
| 11 | T000, the record-keeping of Z3 and Z4 ran in the orchestrator, not on a worker. The orchestrator also wrote the citation map, the id inventory and the revert-proof scripts, and stopped one hung worker | T000 wrote one `Base:` line, and Z4 is the orchestrator's by tasks.md. `evidence/review.md`, this summary and the acceptance rows are records of what ran. The `ARCHITECTURE.md` re-point worker hung after its edit, which was checked byte for byte before it was stopped, because a second run of its script would have moved line 81 twice |
| 12 | CHK-021 names only the twelve paths of `spec.md` and the two architecture files, and the unit changed seven more, outside this folder. Surface sync inside Z1's search list (5): the three feature-catalog pages `foundations/repository-config-and-identity.md`, `routines/routine-layer.md` and `terminal-screen/terminal-screen.md`, `skilled-bot-status/references/status-and-inbox.md` and `contracts/versioning.md`. The screen contract `003-terminal-screen/002-architecture-and-contracts/design/contracts.md` (1), which deviation 3 records. The test inventory `runtime/tests/README.md` (1), which the review asked for as P2-9 | `git diff-tree --name-only` over the unit's own commits lists these seven beside the fourteen named paths and this folder |
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| One invariant names the refusal reason | Two or more keep `checker-failed`, exit codes do not change and the floor case is already named and stays |
| `skilledTree` is an optional config key | The order is the flag, the key, then today's resolution |
| The two refusals name the path and the fix | Both details name the path tried and the fix |
| A failed read prints its own line | It prints `bots: read failed: <what>` and never the empty-state line, and a row built from a damaged file shows `unknown` |
| Four empty states gain one teaching line | The line is copied from the screen's pane copy |
| A `--json` refusal writes one object to stderr | No prose line is written and the class comes from the runner's taxonomy |
| The two `ui` refusals name the CLI reads | Each gains one sentence naming `bots status`, `bots activity`, `bots inbox` and `bots routines` |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

Every check ran from the repository root on `5109ddc3485` with the helpers tasks.md defines.

| Check | Result |
|-------|--------|
| `vt installer.vitest.ts IO-04`, `vt cli-run.vitest.ts IO-04` | Each printed `1` (AC-001, AC-002) |
| `vt repo-config.vitest.ts IO-05`, `vt installer.vitest.ts IO-05` | Each printed `1` (AC-003, AC-004) |
| `vt cli-run.vitest.ts IO-17` | Printed `1` (AC-005) |
| `vt cli-run.vitest.ts IO-09`, `vt cli-channel.vitest.ts IO-09` | Each printed `1` (AC-006) |
| `vt cli-json-error.vitest.ts IO-26`, `vt cli-ui.vitest.ts IO-07` | Each printed `1` (AC-007, AC-008) |
| `rg -c -i '^## .*error object' $P/contracts/cli-json.md` and `rg -c "'skilledTree'" $RT/lib/repo-config.ts` | Printed `1`, then `3` (AC-009, AC-010) |
| V-S1: `rows_tested IO-04 IO-05 IO-17 IO-09 IO-26 IO-07` and the filtered vitest run | Printed nothing, then `1` (AC-011) |
| `cd $RT && npm test && npm run typecheck` | `Test Files 58 passed (58)`, `Tests 884 passed (884)`, exit 0, against 57 files and 841 tests at the resume and 867 after 018.001 merged (AC-012) |
| V-S4 child-write loop | Printed `2` (AC-013) |
| `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` | `PASS ... scenarios=58 ... violations=0` (AC-014) |
| `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` and `rg -c '\| fail \|$' $F/evidence/review.md` | Printed `1`, then nothing (AC-015) |
| `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` | `RESULT: PASSED` with 0 warnings, then nothing (AC-016) |
| `node .skilled/hooks/goal/bin/goal.cjs packet $F` and `check-goal.cjs $F` | `packet_durable_chars=3436`, then `RESULT: PASSED (5/5 checks)` |
| Revert proofs | Each review fix's test failed with its fix reverted or the review's mutation applied, and passed once the file was restored and matched by `cmp`. `evidence/review.md` names each one |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing held.** The plan estimated about 750 lines. The unit's own commits added 802 lines and removed 119 outside this folder, 679 and 41 of them in code and tests.
2. **The wave's elapsed time was not measured.** W2 ran as up to three Vibe workers at once in four stages, and an operator pause split the unit, so no wall-clock figure for the wave stands on its own.
3. **The screen shows a refused `--json` read as raw JSON.** The terminal screen draws the first stderr line of a failed read as text (`.skilled/crates/bots-tui/src/cli.rs:631`), so a refusal now reaches its status row as the error object, for example `bots: status --json exited 4: {"version":1,"reason":"config-invalid",...}`. The plan keeps the crate unchanged in this phase and accepts this.
4. **The key can steer one run folder write before approval.** In `runner.ts`, `resolveRunFolder` runs before `checkApproval`. So after `skilledTree` is added to `bots/config.json`, a hand-typed `bots drain` with no flag quarantines the request as `definition-drifted` and starts no child, yet leaves a run folder holding `ledger` and `observability.jsonl` in the keyed tree. That folder is the runtime's own evidence in a git-ignored path, and `stateRoot` already steers `ensureIdentityState` the same way. This phase does not own `runner.ts`. A later unit that does can move the non-manual `checkApproval` call above `resolveRunFolder`.
5. **Handed to 018.003 (screen fixes).** The crate's stand-in CLI `.skilled/crates/bots-tui/tests/fixtures/bots:153` still prints `bots: item 20261124T090000Z-0badf00d did not read`, and `.skilled/crates/bots-tui/src/cli.rs:823` asserts that line. Both become `bots: read failed: item 20261124T090000Z-0badf00d` in 018.003's Z1, because this phase keeps the crate unchanged. The screen treats the line as opaque text, so nothing breaks meanwhile.
6. **Handed to 016-guide-refresh.** The 018 spec gives both guides to that child, so these seven places describe the old output until it lands:
   - `INSTALL-GUIDE.md:301` says the tree path is not in `bots/config.json` and that `skilled-tree-refused` names the reason and never the path it tried, and it quotes the two old refusal lines.
   - `INSTALL-GUIDE.md:414` gives only the `--skilled-tree` flag as the fix, not the `skilledTree` key.
   - `INSTALL-GUIDE.md:222` quotes `ui-not-built` without the sentence naming the four reads.
   - `INSTALL-GUIDE.md:267` calls the empty inbox "that one line", with no teaching line.
   - `USER-GUIDE.md:699` quotes a `ui` refusal without the sentence naming the four reads.
   - `USER-GUIDE.md:916` and `USER-GUIDE.md:917` quote the two `ui` refusals without that sentence.
   - `USER-GUIDE.md:985` gives the empty `channel list` line with no teaching line.
7. **Two duplicate-id cases predate this unit.** The checker prints `duplicate-id` as `bots/<id>/BOT.md reuses id ...`, with no colon after the path, so it never counts as this bot's own line and the install refusal stays `checker-failed`. And the skills line names a bot by its parsed id, so a second folder that reuses this bot's id and fails a skill check would read as this bot's own. That second case is inferred from `scripts/bot-check.cjs:275` and was not reproduced. Both need a duplicate id in the checkout, and neither depends on the id class this unit widened.
<!-- /ANCHOR:limitations -->

---


