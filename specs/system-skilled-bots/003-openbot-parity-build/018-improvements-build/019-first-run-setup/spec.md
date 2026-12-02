---
title: "Feature Specification: Phase 19: first-run-setup"
description: "One guided command puts skilled bots to work in a repo, from dependencies and state to a first bot, the drain job, the screen and the channels, with a check form, an undo and a pointer from Skilled's own install route."
trigger_phrases:
  - "first run setup"
  - "phase 19 first run setup"
  - "one guided setup command"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core + level2-verify + level3-arch | v2.4 -->
# Feature Specification: Phase 19: first-run-setup

<!-- SPECKIT_LEVEL: 3 -->


---

## EXECUTIVE SUMMARY

An operator who wants skilled bots working in a repo has no single command to run: there is no verb, no start that needs no installed dependency, no identity or state root or `bots/config.json`, no first bot from a recipe, no drain job, no commit trigger offer, no terminal app build and no channel offers, and neither `/doctor:install` nor `/doctor:bots` reaches it. This phase adds `bots setup`, one guided command in two stages that writes the identity, the state root and `bots/config.json`, makes a first bot from a recipe, offers the drain job, the commit trigger, the screen build and each channel, and comes with `--check` and `--remove`. The first goal criterion proves that each of the eleven rows has a named test that passes, that the runtime row tests pass and that the screen's `fs_09_` test passes.

**Key Decisions**:
- D1: `setup` dispatched before `loadRuntime()`
- D2: Two stages, no dependency first
- D3: `npm ci --prefix` after consent
- D4: State root at 0700, no question
- D5: Config JSON shown, missing keys only
- D6: First bot from a recipe
- D7: Checker stops before any job
- D8: One yes for the drain job
- D9: Commit trigger offer for `git-hook`
- D10: Screen built after a yes
- D11: One question per channel
- D12: Check reads local state only
- D13: Remove reverses only setup's writes
- D14: Setup never runs a bot
- D15: Doctor routes point at setup

**Critical Dependencies**: `018.017` `017-architecture-map`, `018.002` `002-cli-clarity` and `018.015` `015-create-mode-rename`, all merged, and `018.005` `005-recipe-gallery`, `018.009` `009-screen-commands` and `018.018` `018-channel-setup`, whose recipes, first-run page and setup engine this child builds on. `018.006` `006-declared-workflows` is file order only on the doctor bots files

---
<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 3 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-29 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/018-improvements-build` |
| **Phase** | 19 of 19 |
| **Predecessor** | `018-channel-setup` |
| **Successor** | None |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 19** of the 018 improvements build, a phase parent with nineteen themed children.

**Scope Boundary**: One guided command puts skilled bots to work in a repo: dependencies, state, config, a first bot, the drain job, the screen and the channels. A check form and an undo come with it, and Skilled's own install route points at it. The rows are FS-01 to FS-11.

**Dependencies**:
- `018.017` `017-architecture-map`, in wave W19: the architecture map, which builds first and shows every connection this child adds.
- `018.002` `002-cli-clarity`, in wave W21: the `skilledTree` config key the config step writes.
- `018.005` `005-recipe-gallery`, in wave W21: the recipes the first-bot step lists.
- `018.006` `006-declared-workflows`: file order only, on `.skilled/commands/doctor/bots.md`, `doctor-bots-presentation.txt`, `.skilled/bin/bots.cjs`, the three contract pages and `lib/README.md`. It merges before `018.018`, which this child waits for, so no task parks on it.
- `018.009` `009-screen-commands`, in wave W26: the screen's first-run page that names the command.
- `018.015` `015-create-mode-rename`, in wave W20.
- `018.018` `018-channel-setup`, in wave W32: `setupChannel`, which the channel step calls.

**Deliverables**:
- New: `.skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts` and the tests `setup-bootstrap.vitest.ts`, `first-run-setup.vitest.ts` and `cli-setup.vitest.ts`.
- Modified runtime: `.skilled/bin/bots.cjs` (the verb and the `ui` build offer), `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts` (a `cargo` row), `setup-steps.ts` (the `first-run` scope), `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs` only if it lacks a single-recipe export, `cli-ui.vitest.ts` and `.skilled/skills/system-skilled-bots/runtime/lib/README.md`.
- Crate: `.skilled/crates/bots-tui/src/view/mod.rs`, one test, and a mockup with its packet copy if a frame changes.
- Doctor commands: `.skilled/commands/doctor/bots.md`, `install.md`, `_routes.yaml`, and under `assets/`: `doctor-bots-auto.yaml`, `doctor-bots-confirm.yaml`, `doctor-bots-presentation.txt`, `doctor-install.yaml`, `doctor-install-presentation.txt`, `doctor-setup-presentation.txt`. Plus `scripts/tests/doctor-install-contract.test.cjs` and the runtime mirrors.
- Contracts: `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md`, `cli-json.md` and `records.md`.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
An operator who wants skilled bots working in a repo has no single command to run. There is no verb, no start that needs no installed dependency, no identity or state root or `bots/config.json`, no first bot from a recipe, no drain job, no commit trigger offer, no terminal app build and no channel offers. There is no `--check` and no `--remove`, and neither `/doctor:install` nor `/doctor:bots` reaches the command.

### Purpose
One guided command puts skilled bots to work in a repo, from dependencies and state to a first bot, the drain job, the screen and the channels, with a check form, an undo and a pointer from Skilled's own install route.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-11-29 at `d90d0bcfd1f`, from the repository root.

```text
$ SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs setup 2>&1 | head -1
bots: unknown verb: setup
$ node .skilled/bin/bots.cjs setup --check 2>&1 | head -1
bots: unknown option: --check
$ bash -c 'for v in "run x" drain setup "setup --remove"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'
2
$ rg -c -F '6) /doctor:bots --root <dir>' .skilled/commands/doctor/assets/doctor-install-presentation.txt
$ rg -c -F 'bots.cjs setup --check --json' .skilled/commands/doctor/_routes.yaml
$ ls .skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs
ls: .skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs: No such file or directory
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- FS-01: The verb, the bar and the no-tty exit
- FS-02: A start that needs no installed dependency
- FS-03: Identity, the state root and `bots/config.json`
- FS-04: A first bot from a recipe, then the checker
- FS-05: The drain job
- FS-06: The commit trigger offer
- FS-07: The terminal app build
- FS-08: The channel offers
- FS-09: `--check`, and the screen's first-run page naming the command
- FS-10: `--remove`
- FS-11: Reach from `/doctor:install` and `/doctor:bots`

### Rows

| Row | Opportunity | Value | Cost | Rank |
|-----|-------------|-------|------|------|
| FS-01 | The verb, the bar and the no-tty exit | - | - | - |
| FS-02 | A start that needs no installed dependency | - | - | - |
| FS-03 | Identity, the state root and `bots/config.json` | - | - | - |
| FS-04 | A first bot from a recipe, then the checker | - | - | - |
| FS-05 | The drain job | - | - | - |
| FS-06 | The commit trigger offer | - | - | - |
| FS-07 | The terminal app build | - | - | - |
| FS-08 | The channel offers | - | - | - |
| FS-09 | `--check`, and the screen's first-run page naming the command | - | - | - |
| FS-10 | `--remove` | - | - | - |
| FS-11 | Reach from `/doctor:install` and `/doctor:bots` | - | - | - |

### Decisions

| D | Decision |
|---|---|
| D1 | `setup` is dispatched in `main` before `loadRuntime()`, as `ui` is. It uses 018's bar and `confirmChange` |
| D2 | **Two stages.** Stage one is `setup-bootstrap.cjs` and needs no dependency: the Node range from the runtime's `engines`, `npm` on `PATH`, and `tsx` resolvable from both runtime roots. Stage two loads the runtime and runs on 018's engine |
| D3 | **Dependencies.** `npm ci --prefix` on the deep-loop runtime, then the bots runtime, in the tree's real path. The consent text names that path, says so when it is outside the repo, and says npm runs package install scripts |
| D4 | **State root.** `ensureIdentityState` creates it at 0700 with no question, because it is the tool's own owner-only state |
| D5 | **Config.** Setup shows the exact JSON and asks. It writes `defaultIsolation: "worktree"` (the template's own value, `bot-template.txt:29`), `skilledTree` only when the tree is linked or the checkout is a linked worktree, and `identity` only when no remote resolves (Q041, OD-8). An existing file gains only missing keys; an existing key is kept and reported |
| D6 | **First bot.** Only when no `bots/*/BOT.md` exists. It lists 005's recipes, defaults to `nightly-report`, asks each parameter, and shows the file list before the yes. With no gallery it copies `bot-template.txt` |
| D7 | **Checker.** `bot-check.cjs` runs through the installer's checker seam. `FAIL` lines print as written, and a failed check stops before any job |
| D8 | **Drain job.** One yes covers `bots schedule install drain` and `bots enable drain`, because a first install is held disabled (`installer.ts:1051`) |
| D9 | **Commit trigger.** Offered only when a bot's trigger is `git-hook`. Per OD-6 it sets the key and prints `/doctor:git setup` |
| D10 | **Screen.** Per OD-2: `cargo build --release --locked` after a yes. Missing cargo plans `brew install rust`. A vendored tree has no crate and reads `unavailable`. `bots ui` with no binary offers the same build at a tty and keeps `ui-not-built` at exit 4 without one. Inside a bot run the offer is skipped, and `bots ui` with no binary exits 4 with `ui-not-built` |
| D11 | **Channels.** One question per channel: yes, no or later. Yes calls 018's `setupChannel`. No records `skipped`, so the check stops counting it |
| D12 | **Check.** Local reads only. The document's `next` is one command. `/doctor:bots` renders the same document after the checker |
| D13 | **Remove.** Reverse order, only what setup did. A file goes only if its sha256 still matches what setup wrote. The state root, records, memory and other secrets are never touched; one manual line names the state root. A brew tool setup installed (`rust`) is uninstalled only after its own typed yes, and a tool that was there before setup is never removed (Q041, OD-5) |
| D14 | Setup never runs a bot and never enables a bot's schedule (OD-9). It ends by printing the next commands |
| D15 | **Reach.** `/doctor:install` gains step 6, `/doctor:bots --root <dir>`. `/doctor:bots` gains a read-only leg that runs `setup --check --json` and names `node .skilled/bin/bots.cjs setup`. No doctor route runs setup |

### Names

| Surface | Name | Owner |
|---|---|---|
| Verbs | `bots channel setup <channel> [--check [--json]] [--remove] [--secret <name>] [--tunnel quick\|named\|own] [--hostname <host>]` and `bots setup [--check [--json]] [--remove]` | 018, 019 |
| Job ids | `daemon:signal`, `tunnel:whatsapp` (beside 007's `listen:<channel>`) | 018 |
| Record | `setup.json`, scopes `channel:<name>` and `first-run` | 018 owns the shape, 019 adds one scope |
| Step states | `done`, `missing`, `manual`, `skipped`, `failed`, `unavailable` | 018 |
| Refusals | `child-write-refused: setup runs no write inside a bot run` (exit 2), `setup-needs-tty` (exit 4), `setup-step-failed` (exit 1), `setup-waiting` (exit 5) | 018 |
| Check document | `{"version":1,"scope","steps":[{"id","state","by","detail"}],"next"}` | 018 |

### Out of Scope
- Any change that lets a bot run start, queue, schedule or answer a run of any bot, which 018's D3 bars
- Rows the other eighteen 018 children own
- Local reads only, per D12
- The state root, records, memory and other secrets are never touched, per D13
- Setup never runs a bot and never enables a bot's schedule (OD-9), per D14
- No doctor route runs setup, per D15

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/scripts/setup-bootstrap.cjs` | Create | Stage one, which needs no installed dependency (D2) |
| `.skilled/skills/system-skilled-bots/runtime/lib/first-run-setup.ts` | Create | The setup steps and their record (D2, D12) |
| `.skilled/skills/system-skilled-bots/runtime/tests/setup-bootstrap.vitest.ts` | Create | The FS-02 dependency and consent checks |
| `.skilled/skills/system-skilled-bots/runtime/tests/first-run-setup.vitest.ts` | Create | The FS-03 to FS-08 and FS-10 checks |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-setup.vitest.ts` | Create | The FS-01 no-tty and FS-09 check document, and the FS-11 install step and check leg |
| `.skilled/bin/bots.cjs` | Modify | The verb and the `ui` build offer (D1, D10) |
| `.skilled/skills/system-skilled-bots/runtime/lib/host-tools.ts` | Modify | A `cargo` row (D10) |
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` | Modify | The `first-run` scope (D12) |
| `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs` | Modify | A single-recipe export, only if it lacks one (D6) |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | Modify | The `bots ui` build offer at a tty (D10) |
| `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Modify | The new verb and the `first-run` scope |
| `.skilled/crates/bots-tui/src/view/mod.rs` | Modify | The first-run page naming `bots setup` (REQ-013) |
| `.skilled/crates/bots-tui/tests/`, one test, and a mockup with its packet copy | Modify | The `fs_09_` test, and the mockup only if a frame changes |
| `.skilled/commands/doctor/bots.md` | Modify | The read-only check leg (D15) |
| `.skilled/commands/doctor/install.md` | Modify | Step 6 (D15) |
| `.skilled/commands/doctor/_routes.yaml` | Modify | The check leg naming the command (REQ-016) |
| `.skilled/commands/doctor/assets/doctor-bots-auto.yaml` | Modify | The bots route's auto assets (D15) |
| `.skilled/commands/doctor/assets/doctor-bots-confirm.yaml` | Modify | The bots route's confirm assets (D15) |
| `.skilled/commands/doctor/assets/doctor-bots-presentation.txt` | Modify | Names `node .skilled/bin/bots.cjs setup` (REQ-016) |
| `.skilled/commands/doctor/assets/doctor-install.yaml` | Modify | Step 6 (D15) |
| `.skilled/commands/doctor/assets/doctor-install-presentation.txt` | Modify | The step 6 line (REQ-015) |
| `.skilled/commands/doctor/assets/doctor-setup-presentation.txt` | Modify | The setup row (D15) |
| `.skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs` | Modify | The step table (REQ-015) |
| The prompt-mirror copies of the doctor commands | Modify | The runtime mirrors (D15) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Modify | The `setup` refusals (REQ-017) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Modify | `bots setup --check --json` (REQ-017) |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md` | Modify | The `first-run` scope (REQ-017) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `assets/architecture-map.html` | Modify | Only when Z5 finds a connection this child changed |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Row | Requirement | Acceptance check |
|----|-----|-------------|------------------|
| REQ-001 | FS-01 | Four shapes are refused inside a bot run before any argument check | V-001 in `acceptance-criteria.md` prints `4` (prints nothing today) |
| REQ-002 | FS-01 | With no tty every pending command prints, the exit is 4, and the repo and state root are unchanged | `vt cli-setup.vitest.ts "FS-01 no tty"` prints `1` |
| REQ-003 | FS-02 | With `tsx` unresolvable, `setup --check` reports `missing deps` with both `npm ci` commands and never prints `Cannot find module` | `vt setup-bootstrap.vitest.ts FS-02` prints `1` |
| REQ-004 | FS-02 | A yes runs exactly the two `npm ci --prefix` calls in order, and anything else runs none | `vt setup-bootstrap.vitest.ts "FS-02 consent"` prints `1` |
| REQ-005 | FS-03 | A fresh repo gets a config that `parseRepoConfig` accepts. An existing key is kept. A linked worktree gains `skilledTree`. A repo whose origin resolves gets no `identity` key, a repo with no remote gets one, and any answer but `yes` writes no config | `vt first-run-setup.vitest.ts FS-03` prints `1` |
| REQ-006 | FS-03 | State folders are 0700 and `setup.json` is 0600. A rerun after the config step writes nothing twice | `vt first-run-setup.vitest.ts "FS-03 modes"` prints `1` and `vt first-run-setup.vitest.ts "FS-03 resume"` prints `1` |
| REQ-007 | FS-04 | With no bot, the chosen recipe lands and the checker passes. With a bot, the step reads `done` by `found` and nothing is written. Any answer but `yes` writes no bot | `vt first-run-setup.vitest.ts FS-04` prints `1` |
| REQ-008 | FS-05 | A yes sends install then enable to the launchd fake. A no sends nothing. No bot run starts and no bot's schedule is enabled (D14) | `vt first-run-setup.vitest.ts FS-05` prints `1` |
| REQ-009 | FS-06 | The offer appears only with a `git-hook` bot, and no test ever sees a hook installer spawn. After a yes the key is set and `/doctor:git setup` is printed (OD-6) | `vt first-run-setup.vitest.ts FS-06` prints `1` |
| REQ-010 | FS-07 | A yes spawns one cargo build with `--release --locked`. A vendored tree reads `unavailable`. `bots ui` offers the build at a tty. Any answer but `yes` spawns no build. Inside a bot run `bots ui` offers nothing and exits 4 with `ui-not-built` | `vt first-run-setup.vitest.ts FS-07` prints `1` and `vt cli-ui.vitest.ts FS-07` prints `1` |
| REQ-011 | FS-08 | A yes for telegram calls `setupChannel` once. A no records `skipped` | `vt first-run-setup.vitest.ts FS-08` prints `1` |
| REQ-012 | FS-09 | `--check --json` parses, lists every step and gives one `next`. A full fake setup exits 0 with `next` null | `vt cli-setup.vitest.ts FS-09` prints `1` |
| REQ-013 | FS-09 | The screen's first-run page names `bots setup` | `ct fs_09_` prints at least `1` |
| REQ-014 | FS-10 | Remove uninstalls the drain job, deletes unchanged files, keeps an edited `BOT.md` and says so, and leaves the state root. A brew tool setup installed is removed only after its own yes, and any answer but `yes` changes nothing | `vt first-run-setup.vitest.ts FS-10` prints `1` |
| REQ-015 | FS-11 | The install checklist has step 6 and its contract test passes | `rg -c -F '6) /doctor:bots --root <dir>' .skilled/commands/doctor/assets/doctor-install-presentation.txt` prints `1` (prints nothing today), and `node --test .skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs` exits 0, and `vt cli-setup.vitest.ts FS-11` prints `1` |
| REQ-016 | FS-11 | The bots route runs the check leg and names the command | `rg -c -F 'bots.cjs setup --check --json' .skilled/commands/doctor/_routes.yaml` prints `1` (prints nothing today), and `rg -c -F 'node .skilled/bin/bots.cjs setup' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1` |
| REQ-017 | FS-09 | The contracts hold the verb and the scope | `rg -c -F 'bots setup --check --json' $P/contracts/cli-json.md` prints at least `1` and `rg -c 'first-run' $P/contracts/records.md` prints at least `1` |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: Every one of the eleven rows has a named test, the runtime row tests pass and the screen's `fs_09_` test passes.
- **SC-002**: The runtime tests and the type check pass.
- **SC-003**: The screen crate's format check, lint and tests pass.
- **SC-004**: All four setup shapes are refused `child-write-refused` inside a bot run.
- **SC-005**: The manual testing playbook still passes with 58 scenarios and no violation, and the doctor install and bots routes carry step 6 and the check leg.
- **SC-006**: One Fable medium review records a pass and no open failure.
- **SC-007**: Strict validation passes and no acceptance row reads `Unmet`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | `018.017` `017-architecture-map`, wave W19: the architecture map that shows every connection this child adds | W33 cannot start | W33 waits for W19 to merge |
| Dependency | `018.002` `002-cli-clarity`, wave W21: the `skilledTree` config key the config step writes | W33 cannot start | W33 waits for W21 to merge |
| Dependency | `018.005` `005-recipe-gallery`, wave W21: the recipes the first-bot step lists | W33 cannot start | W33 waits for W21 to merge |
| Dependency | `018.006` `006-declared-workflows` | File order only, on `.skilled/commands/doctor/bots.md`, `doctor-bots-presentation.txt`, `.skilled/bin/bots.cjs`, the three contract pages and `lib/README.md`. One owner writes at a time | It merges before 018.018, which this child waits for, so nothing parks |
| Dependency | `018.009` `009-screen-commands`, wave W26: the screen's first-run page that names the command | W33 cannot start | W33 waits for W26 to merge |
| Dependency | `018.015` `015-create-mode-rename`, wave W20 | W33 cannot start | W33 waits for W20 to merge |
| Dependency | `018.018` `018-channel-setup`, wave W32: `setupChannel`, which the channel step calls | W33 cannot start | W33 waits for W32 to merge |
| Risk | The CI design guard | Med | `.github/workflows/bots-runtime.yml:180-189` diffs the crate fixtures against their packet copies, so both copies change in one commit |
| Risk | Runtime mirrors and compiled routes | Med | Run the four prompt-mirror `--check` scripts, `node .skilled/bin/compiled-route-sync.cjs --check` and `derive-command-bridges.cjs --check` after each |
| Risk | A Vibe worker invents a line or flag | High | Z2 and each child's row tests. Briefs name the exact REQ text |
| Risk | CLI usage checks run before the child bar | Med | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |
<!-- /ANCHOR:risks -->

---


## 7. NON-FUNCTIONAL REQUIREMENTS

### Performance
- **NFR-P01**: `setup --check` does local reads only, so it makes no network call (D12).

### Security
- **NFR-S01**: The state root is created at 0700 and `setup.json` at 0600, and the dependency consent text names the tree's real path and says npm runs package install scripts (D3, D4, REQ-006).

### Reliability
- **NFR-R01**: `--remove` deletes a file only when its sha256 still matches what setup wrote, and a failed check stops before any job (D7, D13).

---

## 8. EDGE CASES

- Empty input: with no `bots/*/BOT.md`, the first-bot step lists the recipes and lands the chosen one (REQ-007).
- Maximum input: a full fake setup lists every step in one `--check --json` document, exits 0 and gives `next` null (REQ-012).
- Failure path: with `tsx` unresolvable, `setup --check` reports `missing deps` with both `npm ci` commands and never prints `Cannot find module` (REQ-003).

---

## 9. COMPLEXITY ASSESSMENT

| Dimension | Score | Triggers |
|-----------|-------|----------|
| Scope | 25/25 | Files: 27, LOC: about 2,400, Systems: 4 |
| Risk | 22/25 | Auth: Y, API: N, Breaking: N, D rows: 15 |
| Research | 4/20 | W1 reads 005's exports, 002's key, 009's page, 018's engine and the doctor contract test first, all in the repository |
| Multi-Agent | 12/15 | Workstreams: 4, Waves: 8 |
| Coordination | 13/15 | Dependencies: 7 |
| **Total** | **76/100** | **Level 3** |

---

## 10. RISK MATRIX

| Risk ID | Description | Impact | Likelihood | Mitigation |
|---------|-------------|--------|------------|------------|
| R-001 | The CI design guard | M | M | `.github/workflows/bots-runtime.yml:180-189` diffs the crate fixtures against their packet copies, so both copies change in one commit |
| R-002 | Runtime mirrors and compiled routes | M | M | Run the four prompt-mirror `--check` scripts, `node .skilled/bin/compiled-route-sync.cjs --check` and `derive-command-bridges.cjs --check` after each |
| R-003 | A Vibe worker invents a line or flag | H | M | Z2 and each child's row tests. Briefs name the exact REQ text |
| R-004 | CLI usage checks run before the child bar | M | L | `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs enqueue x` prints `bots: enqueue needs --source` first today, so a new write verb checks the bar first |

---

## 11. USER STORIES

### US-001: The verb and the no-tty exit (Priority: P1)

**As an** operator, **I want** `bots setup` to be a real verb that is refused inside a bot run and exits 4 with no tty, **so that** skilled bots are at work in a repo after one command.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-002: A start with no installed dependency (Priority: P1)

**As an** operator, **I want** the first stage to run with no installed dependency and to name both `npm ci` commands before it runs them, **so that** a repo needs little operator effort.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-003: Identity, state root and config (Priority: P1)

**As an** operator, **I want** the identity, the state root at 0700 and a `bots/config.json` that keeps every key I already set, **so that** skilled bots are at work in a repo after one command.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-004: A first bot from a recipe (Priority: P1)

**As an** operator, **I want** a first bot made from a recipe and then checked, **so that** skilled bots are at work in a repo after one command.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-005: The drain job (Priority: P1)

**As an** operator, **I want** one yes to install and enable the drain job, **so that** skilled bots are at work in a repo after one command.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-006: The commit trigger offer (Priority: P1)

**As an** operator, **I want** the commit trigger offered only when a bot's trigger is `git-hook`, **so that** a repo needs little operator effort.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-007: The terminal app build (Priority: P1)

**As an** operator, **I want** the terminal app built after a yes, **so that** skilled bots are at work in a repo after one command.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-008: The channel offers (Priority: P1)

**As an** operator, **I want** one question per channel with yes, no or later, **so that** a repo needs little operator effort.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-009: Check form and first-run page (Priority: P1)

**As an** operator, **I want** `setup --check --json` to list every step with one `next` command and the screen's first-run page to name the command, **so that** skilled bots are at work in a repo after one command.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-010: The remove form (Priority: P1)

**As an** operator, **I want** `setup --remove` to reverse only what setup did and to leave the state root, **so that** a repo needs little operator effort.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

### US-011: Reach from the doctor routes (Priority: P1)

**As an** operator, **I want** `/doctor:install` and `/doctor:bots` to point at `bots setup`, **so that** skilled bots are at work in a repo after one command.

**Acceptance criteria:** see `acceptance-criteria.md` (rows referencing this story).

---

<!-- ANCHOR:questions -->
## 12. OPEN QUESTIONS

None block the plan.
<!-- /ANCHOR:questions -->

---

## RELATED DOCUMENTS

- **Implementation Plan**: See `plan.md`
- **Task Breakdown**: See `tasks.md`
- **Verification Checklist**: See `tasks.md`
- **Parent Spec**: See `../spec.md`
- **Goal**: See `goal.md`

---


