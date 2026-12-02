---
title: "Implementation Summary"
description: "Planned state of phase 19: nothing is built yet."
trigger_phrases:
  - "first run setup implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup"
    last_updated_at: "2026-11-29T20:36:28Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once Depends on has merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-019-first-run-setup"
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
| **Spec Folder** | 019-first-run-setup |
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 19: first-run-setup

One guided command puts skilled bots to work in a repo, from dependencies and state to a first bot, the drain job, the screen and the channels. A check form and an undo come with it, and Skilled's own install route points at it.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts`, `.skilled/skills/system-skilled-bots/runtime/tests/setup-bootstrap.vitest.ts`, `first-run-setup.vitest.ts`, `cli-setup.vitest.ts` | Planned | The dependency-free stage, the step engine and one named test per row |
| `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts`, `setup-steps.ts`, `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts`, `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Planned | The verb, the `ui` build offer, the `cargo` row, the `first-run` scope and the module index |
| `.skilled/crates/bots-tui/src/view/mod.rs` and its test, the mockup and its packet copy | Planned | The first-run page that names `bots setup` |
| `.skilled/commands/doctor/bots.md`, `install.md`, `_routes.yaml`, `assets/doctor-bots-auto.yaml`, `doctor-bots-confirm.yaml`, `doctor-bots-presentation.txt`, `doctor-install.yaml`, `doctor-install-presentation.txt`, `doctor-setup-presentation.txt`, `scripts/tests/doctor-install-contract.test.cjs` and the runtime mirrors | Planned | Step 6 of the install checklist, the read-only check leg and its contract test |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md`, `cli-json.md`, `records.md` | Planned | The refusal, the check document and the `first-run` scope |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

Base: 7df3d5a1474c38c53c4bfea4ccdb417a2f9d6645

T000 confirmed on that base that 017, 002, 005, 006, 009, 015 and 018 read `Complete` in the 018 phase map, and re-ran the Measured Behavior checks: `setup` is still an unknown verb, the child-write loop prints `2`, neither doctor line exists and `setup-bootstrap.cjs` is absent. One line reads differently from the capture: `setup --check` now prints `bots: unknown verb: setup` where it printed `bots: unknown option: --check`, so the gap still shows.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | The kept-current tail task is named Z5, not ZA | The setup plan says to adopt the id 001 to 014 use, and they use Z5 |
| 2 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines |
| 3 | Acceptance checks that need a shell pipe sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe |
| 4 | Measured behavior was captured at `d90d0bcfd1f`, after 017 merged | The plan's failing output was run at `ba5e43cfd1b`. Each line reads the same at both |
| 5 | The REQ-015 and REQ-016 checks join the playbook criterion | A child goal holds three to seven criteria, and S1 to S7 already make seven |
| 6 | A declined screen build, a declined `brew install rust` or a host with neither cargo nor brew skips the screen and the run goes on | The spec is silent. Coordinator ruling, ADR-002 in `plan.md` |
| 7 | The setup record's `undo` rule accepts `null` or an object with a string `kind`, where the round one decision said a string or `null` | `undo` is an object in the record, so a string rule would refuse every valid record |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| `setup` dispatches in `main` before `loadRuntime()`, as `ui` does | It uses 018's bar and `confirmChange` |
| Two stages, with `setup-bootstrap.cjs` first and no dependency | Stage one checks the Node range from the runtime's `engines`, `npm` on `PATH` and `tsx` resolvable from both runtime roots, and stage two loads the runtime and runs on 018's engine |
| `npm ci --prefix` on the deep-loop runtime, then the bots runtime, in the tree's real path | The consent text names that path, says so when it is outside the repo and says npm runs package install scripts |
| `ensureIdentityState` creates the state root at 0700 with no question | It is the tool's own owner-only state |
| Setup shows the exact JSON and asks | It writes `defaultIsolation: "worktree"`, `skilledTree` only when the tree is linked or the checkout is a linked worktree and `identity` only when no remote resolves (OD-8), and an existing key is kept and reported |
| A first bot only when no `bots/*/BOT.md` exists | It lists 005's recipes, defaults to `nightly-report`, asks each parameter and shows the file list before the yes, and with no gallery it copies `bot-template.txt` |
| `bot-check.cjs` runs through the installer's checker seam | `FAIL` lines print as written, and a failed check stops before any job |
| One yes covers `bots schedule install drain` and `bots enable drain` | A first install is held disabled (`installer.ts:1051`) |
| The commit trigger is offered only when a bot's trigger is `git-hook` | Per OD-6 it sets the key and prints `/doctor:git setup` |
| The screen builds with `cargo build --release --locked` after a yes | Per OD-2, missing cargo plans `brew install rust` and a vendored tree has no crate and reads `unavailable`. `bots ui` with no binary offers the same build at a tty and keeps `ui-not-built` at exit 4 without one |
| One question per channel, answered yes, no or later | Yes calls 018's `setupChannel`, and no records `skipped`, so the check stops counting it |
| The check reads local state only | The document's `next` is one command, and `/doctor:bots` renders the same document after the checker |
| `--remove` reverses setup in reverse order, only what setup did | A file goes only if its sha256 still matches what setup wrote, and the state root, records, memory and other secrets are never touched, with one manual line naming the state root |
| Setup never runs a bot and never enables a bot's schedule | OD-9, and it ends by printing the next commands |
| `/doctor:install` gains step 6 and `/doctor:bots --root <dir>` | `/doctor:bots` gains a read-only leg that runs `setup --check --json` and names `node .skilled/bin/bots.cjs setup`, and no doctor route runs setup |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | Partly run at the surface stop. The rows T005, T006, T007 and T010 own still fail, because those tasks wait for the surface set or the 018.013 merge |
| `vt` for FS-02, FS-02 consent, FS-03, FS-03 modes, FS-03 resume, FS-04, FS-05, FS-06, FS-07, FS-08, FS-10 and FS-11 | Each prints `1` |
| `rows_tested FS-03 FS-04 FS-05 FS-06 FS-07 FS-08 FS-10` | Prints nothing |
| `suite-lock.sh <runtime> npm test` | Exit 0, 67 files and 1270 tests pass after the pre-review fixes, against 64 files and 1167 tests on the base |
| `suite-lock.sh <runtime> npm run typecheck` | Exit 0 |
| Pre-review fixes | The pre-review, run on Fable at medium effort, found 3 P1 and 5 P2, each fixed in its own commit. Every code or test fix fails its test when the change is reverted, except the routine clause in the git-hook check, which repeats the trigger check because a routine holds one start |
| `node --test .skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs` | Exit 0, 17 pass |
| `bash .skilled/commands/doctor/scripts/route-validate.sh` | Exit 0, 32 routes and 11 warnings, the same as the base |
| `validate-playbook-package.cjs --package system-skilled-bots` | Exit 0, `scenarios=58` and `violations=0` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W33 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---

