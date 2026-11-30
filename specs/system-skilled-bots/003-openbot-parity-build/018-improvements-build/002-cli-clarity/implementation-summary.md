---
title: "Implementation Summary"
description: "Planned state of phase 2: nothing is built yet."
trigger_phrases:
  - "cli clarity implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/002-cli-clarity"
    last_updated_at: "2026-11-29T18:40:57Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once 018.017 and Depends on have merged"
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
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |

Base: bd3433033eecb576ba3edd9bc6aa927480fd0431

<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 2: cli-clarity

This phase makes a checker refusal name its invariant, turns a `--json` failure into one object, remembers the Skilled tree and lets the CLI tell a failed read from an empty list. Refusals name themselves and reach scripts, the tree is remembered and reads tell failure from empty.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/bin/bots.cjs` | Planned | Refusal lines, empty states and the JSON error |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Planned | Refusal reason and tree resolution |
| `.skilled/skills/system-skilled-bots/runtime/lib/repo-config.ts` | Planned | The `skilledTree` key |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Planned | The error class reads the existing `REFUSAL_CAUSES` export |
| `.skilled/skills/system-skilled-bots/runtime/tests/` | Planned | Row tests, including new `cli-json-error.vitest.ts` |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Planned | The error object section |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Planned | The new refusal details |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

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

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | Not run. Each fails today, because nothing is built. |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W21 bound of 3 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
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
<!-- /ANCHOR:limitations -->

---


