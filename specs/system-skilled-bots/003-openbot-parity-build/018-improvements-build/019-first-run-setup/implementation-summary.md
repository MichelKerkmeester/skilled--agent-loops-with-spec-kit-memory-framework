---
title: "Implementation Summary"
description: "One guided command, its check form, its undo and its reach from the doctor routes, built and reviewed."
trigger_phrases:
  - "first run setup implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup"
    last_updated_at: "2026-12-02T12:00:00Z"
    last_updated_by: "018-019-orchestrator"
    recent_action: "Closed the unit after the round two review passed"
    next_safe_action: "Merge the unit"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-019-first-run-setup"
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
| **Spec Folder** | 019-first-run-setup |
| **Status** | Complete |
| **Completed** | 2026-12-02 |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

`bots setup` runs two stages. `setup-bootstrap.cjs` checks Node, npm and the runtime dependencies with no dependency of its own. `first-run-setup.ts` then walks the state root, the repo config, a first bot, the checker, the drain job, the commit trigger, the screen and the channels on the shared setup engine. `--check` reads local state only and `--remove` reverses only what setup did.

### Phase 19: first-run-setup

One guided command puts skilled bots to work in a repo, from dependencies and state to a first bot, the drain job, the screen and the channels. A check form and an undo come with it, and Skilled's own install route points at it.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs`, `runtime/lib/first-run-setup.ts` | Created | The dependency-free stage and the first-run steps |
| `.skilled/bin/bots.cjs`, `runtime/lib/setup-steps.ts`, `host-tools.ts`, `channel-setup.ts`, `runtime/lib/README.md` | Modified | The verb, the `ui` build offer, the `first-run` scope and its inner shape rule, the `cargo` row, the held-job reading and the module index |
| `runtime/tests/setup-bootstrap.vitest.ts`, `first-run-setup.vitest.ts`, `cli-setup.vitest.ts` | Created | The named row tests |
| `runtime/tests/cli-ui.vitest.ts`, `setup-steps.vitest.ts`, `installer.vitest.ts` | Modified | The `ui` offer, the shape rule and the held job |
| `.skilled/crates/bots-tui/src/view/panes.rs`, `tests/panes/first_run.rs` and two crate README files | Modified | The first-run page that names `bots setup` and its `fs_09_` test |
| `.skilled/commands/doctor/bots.md`, `install.md`, `_routes.yaml`, `assets/doctor-bots-auto.yaml`, `doctor-bots-confirm.yaml`, `doctor-bots-presentation.txt`, `doctor-install.yaml`, `doctor-install-presentation.txt`, `doctor-setup-presentation.txt` and `scripts/tests/doctor-install-contract.test.cjs` | Modified | Step 6 of the install checklist, the read-only check leg and its contract test. No runtime mirror file changed |
| `feature-catalog/foundations/first-run-setup.md` | Created | The catalog page of the verb |
| `SKILL.md`, `README.md`, `ARCHITECTURE.md`, `assets/architecture-map.html`, the feature catalog index, two reference pages and the doctor skill's playbook pages | Modified | The pages that name the verb, the architecture edges and the moved citations |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md`, `cli-json.md`, `records.md`, `answer-seam.md`, `versioning.md` | Modified | The refusals, the check document, the `first-run` scope and moved citations |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Vibe workers wrote the code, the tests and the pages, at most four at once and never two on one file. The orchestrator made two one-line hand edits, the `answers: ['yes']` list of one test and one clause in `refusals.md`, and four corrections to the closing docs. The unit took the main line by three merges, `6ea1189a742`, `811950ffaf9` and `ce58a78e8d9`. The round one review of `4a3d927be12` returned revise with 1 P1 and 5 P2, and the round two review of `d3da5446e3d` returned pass with one P2 for this document. Both ran on Fable 5.2 medium. No host action ran for real at any point: every `brew`, `launchctl`, network and keychain call sits behind a seam that tests replace.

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
| 8 | The crate line and its test changed `src/view/panes.rs` and `tests/panes/first_run.rs`, where the plan named `src/view/mod.rs` | The first-run page is drawn in `panes.rs`. Commit `107514fc927` |
| 9 | The setup record, not the job file, decides whether setup owns a held drain job | The spec is silent on a run killed between the install and the enable. Coordinator ruling, ADR-003 in `plan.md`. Commit `ce0d96d705f` |
| 10 | Commit `31406d572b0` carries two compiled-route manifests the turn did not stage | Inferred, the commit hook regenerated them. Accepted by the coordinator |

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
| Acceptance rows and goal criteria | All 24 rows read `Met` and all seven goal criteria hold |
| `suite-lock.sh <runtime> npm test` | Exit 0 on `d3da5446e3d`, 71 files and 1573 tests. The base had 64 files and 1167 tests, and the merges added part of the difference |
| `npm run typecheck` | Exit 0 |
| `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` through `suite-lock.sh` | Exit 0 each, 10 suites and 467 tests |
| Row tests `FS-01` to `FS-11` | `rows_tested` prints nothing, 127 tests pass and `ct fs_09_` prints `1` |
| Child bar loops | `4` and `4` |
| `node --test .skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs` | Exit 0 |
| `validate-playbook-package.cjs --package system-skilled-bots` | Exit 0, `PASS` with `scenarios=58` and `violations=0` |
| Pre-review fixes | The pre-review, run on Fable at medium effort, found 3 P1 and 5 P2, each fixed in its own commit. Every code or test fix fails its test when the change is reverted, except the routine clause in the git-hook check, which repeats the trigger check because a routine holds one start |
| Review round one and two | `evidence/review.md` holds the rows, each fix pinned to its commit |
| `validate.sh <unit> --strict` | `RESULT: PASSED`, 0 errors and 0 warnings |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A kill between the drain install and the record write leaves a held job setup does not own.** When `SIGKILL` lands after the job install returns and before the record entry is written, the rerun reads `job:drain` as done by `found` with the row text `installed, not enabled`, prints `setup done` and leaves the drain not loaded, and `--remove` leaves the job file. `bots enable drain` finishes it. Read from code, not run. Accepted: the window is two synchronous calls in one process and the outcome is the safe side, since nothing of the operator's is removed and nothing is enabled without a yes. An intent entry written before the install would only move the window, because a kill after it and before the install, followed by an operator's own install, would make setup adopt and later uninstall a job it never wrote.
2. **No host action has run for real.** `brew`, `launchctl`, network and keychain calls are covered by fakes only, so a first run on an operator's machine is the first real proof.
3. **The Level 3 sizing was inferred and the diff is larger than it.** The plan's row estimates were about 90, 300 and 800 lines with tests. The unit's diff outside `specs/` is 40 files with 5793 added and 166 removed lines, of which 3369 added lines are tests, so Level 3 stands.
4. **The bound of four Vibe workers at once was never measured.** The unit did not record the elapsed time of a wave, so the plan's allocation holds as a rule, not as a result.
<!-- /ANCHOR:limitations -->

---

