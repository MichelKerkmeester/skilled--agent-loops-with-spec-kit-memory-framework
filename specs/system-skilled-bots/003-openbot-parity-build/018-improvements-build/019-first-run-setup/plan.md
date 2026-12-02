---
title: "Implementation Plan: Phase 19: first-run-setup"
description: "Built in eight waves, W1 to W4 for the build, W5 for the kept-current pass and W6 to W8 for the tail, on Vibe `deepseek-flash` at max, with a failed worker retried once there and then on `cli-pi` `deepseek-v4.1-flash-1017` at max."
trigger_phrases:
  - "first run setup plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/019-first-run-setup"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 19: first-run-setup

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript in the runtime under `.skilled/skills/system-skilled-bots/runtime` (`$RT`), the Node CLI `.skilled/bin/bots.cjs` (`$B`), the Node script `$SK/scripts/setup-bootstrap.cjs` and the Rust crate `.skilled/crates/bots-tui` (`$CR`) |
| **Framework** | None. The runtime library modules, the `bots.cjs` verb and the crate's `view` module |
| **Storage** | Files under the bots state root, which D4 creates at 0700, plus `bots/config.json` in the repo (D5) and `setup.json` at 0600 (REQ-006) |
| **Testing** | vitest in `$RT`, `cargo test` for the crate's `fs_09_` test and `node --test` for the doctor install contract test |
| **Skill and command files** | `$SK/scripts/setup-bootstrap.cjs`, `$SK/scripts/recipe-instantiate.cjs`, `$RT/lib/README.md` and the `/doctor:bots` and `/doctor:install` command files with their assets (D15) |

### Overview
One guided command puts skilled bots to work in a repo: dependencies, state, config, a first bot, the drain job, the screen and the channels. `bots setup` runs in two stages, so stage one needs no installed dependency and stage two loads the runtime and walks the steps, asking before each write. `--check` reads local state only and `--remove` reverses only what setup did, so the state root, the records and the secrets stay.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [x] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [x] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [x] Every one of the eleven rows has a named test, the runtime row tests pass and the screen's `fs_09_` test passes
- [x] The runtime tests and the type check pass
- [x] The screen crate's format check, lint and tests pass
- [x] All four setup shapes are refused `child-write-refused` inside a bot run
- [x] The manual testing playbook still passes with 58 scenarios and no violation, and the doctor install and bots routes carry step 6 and the check leg
- [x] One Fable medium review records a pass and no open failure
- [x] Strict validation passes and no acceptance row reads `Unmet`
- [x] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Two-stage guided setup

### Key Components
- **`$SK/scripts/setup-bootstrap.cjs`**: Stage one, which needs no installed dependency (D2, D3).
- **`$RT/lib/first-run-setup.ts`**: The setup steps and their record (D2, D12).
- **`$RT/tests/setup-bootstrap.vitest.ts`**: The FS-02 dependency and consent checks.
- **`$RT/tests/first-run-setup.vitest.ts`**: The FS-03 to FS-08 and FS-10 checks.
- **`$RT/tests/cli-setup.vitest.ts`**: The FS-01 no-tty and FS-09 check document, and the FS-11 install step and check leg.
- **`$B`**: The verb and the `ui` build offer (D1, D10).
- **`$RT/lib/host-tools.ts`**: The tool table, which gains a `cargo` row (D10).
- **`$RT/lib/setup-steps.ts`**: The step engine and the record, which gains the `first-run` scope (D12).
- **`$SK/scripts/recipe-instantiate.cjs`**: A single-recipe export, only if it lacks one (D6).
- **`$RT/tests/cli-ui.vitest.ts`**: The `bots ui` build offer at a tty (D10).
- **`$RT/lib/README.md`**: The new verb and the `first-run` scope.
- **`$CR/src/view/mod.rs`**: The first-run page naming `bots setup` (REQ-013).
- **`.skilled/commands/doctor/bots.md`, `install.md` and `_routes.yaml`**: The read-only check leg and step 6 (D15).
- **`.skilled/commands/doctor/assets/doctor-bots-auto.yaml`, `doctor-bots-confirm.yaml`, `doctor-bots-presentation.txt`, `doctor-install.yaml`, `doctor-install-presentation.txt` and `doctor-setup-presentation.txt`**: The doctor route assets (D15).
- **`.skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs`**: The step table (REQ-015).
- **`$P/contracts/refusals.md`, `cli-json.md` and `records.md`**: The `setup` refusals, the check document and the `first-run` scope (REQ-017).

### Data Flow
`bots.cjs` dispatches `setup` in `main` before `loadRuntime()`, as `ui` is (D1), so stage one runs `setup-bootstrap.cjs` with no installed dependency and names the Node range, `npm` and `tsx` (D2). After consent it runs the two `npm ci --prefix` calls (D3), then stage two loads the runtime and `first-run-setup.ts` creates the state root at 0700 (D4), writes `bots/config.json` (D5), lands a first bot from a recipe and runs the checker (D6, D7). One yes installs and enables the drain job (D8), the commit trigger is offered only for a `git-hook` bot (D9), the screen is built after a yes (D10) and each channel gets one question (D11). `--check` reads local state only (D12) and `--remove` reverses only what setup did (D13), while setup never runs a bot (D14) and the doctor routes point at it (D15).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$B` | Owns the verb, the bar and the `ui` build offer | update | REQ-001, REQ-002 and REQ-010 |
| `$SK/scripts/setup-bootstrap.cjs` | Owns stage one, which needs no installed dependency | update | REQ-003 and REQ-004 |
| `$RT/lib/first-run-setup.ts` | Owns the setup steps and their record | update | REQ-005 to REQ-009, REQ-011 and REQ-014 |
| `$RT/lib/host-tools.ts` | Owns the tool table, which gains a `cargo` row | update | REQ-010 |
| `$RT/lib/setup-steps.ts` | Owns the step engine and the record, which gains the `first-run` scope | update | REQ-012 |
| `$SK/scripts/recipe-instantiate.cjs` | Owns the single-recipe export the first-bot step calls | update | REQ-007 |
| `$CR/src/view/mod.rs` | Owns the screen's first-run page | update | REQ-013 |
| `.skilled/commands/doctor/_routes.yaml` | Owns the bots route's check leg | update | REQ-016 |
| `.skilled/commands/doctor/assets/doctor-install-presentation.txt` | Owns the install checklist's step 6 line | update | REQ-015 |
| `.skilled/commands/doctor/assets/doctor-bots-presentation.txt` | Names `node .skilled/bin/bots.cjs setup` | update | REQ-016 |
| `$P/contracts/refusals.md` | Reads the `setup` refusals | update | REQ-017 |
| `$P/contracts/cli-json.md` | Reads the `setup --check --json` document | update | REQ-017 |
| `$P/contracts/records.md` | Reads the `first-run` scope | update | REQ-017 |
| `$RT/lib/README.md` | Reads the new verb and the `first-run` scope | update | Z1 |
| `$RT/tests/cli-ui.vitest.ts` | Reads the `bots ui` build offer | update | REQ-010 |
| `018.018`'s `setupChannel` | The channel step calls it and does not change it | unchanged | REQ-011 |
| `018.009`'s first-run page | The screen page this child fills with the command name | unchanged | REQ-013 |
| The existing `drain` job (`installer.ts:88`) | The job D8 installs and enables | unchanged | REQ-008 |

Required inventories:
- Same-class producers: `rg -n 'setup-needs-tty|setup-step-failed|setup-waiting|child-write-refused' $B $RT/lib/first-run-setup.ts $RT/lib/setup-steps.ts`.
- Consumers of changed symbols: `rg -n 'setupChannel|ensureIdentityState|parseRepoConfig|confirmChange|bot-check' $B $RT/lib --glob '*.ts' --glob '*.js' --glob '*.md'`.
- Matrix axes: the eleven rows (FS-01 to FS-11) against the six step states (`done`, `missing`, `manual`, `skipped`, `failed`, `unavailable`), and the three verb shapes (`--check`, `--remove`, plain) against a tty and no tty.
- Algorithm invariant: setup writes only what it recorded, so `--remove` deletes a file only when its sha256 still matches what setup wrote and never touches the state root, records, memory or other secrets. Adversarial cases: an edited `BOT.md`, a file setup did not write, a rerun after the config step and a vendored tree with no crate (REQ-006, REQ-010, REQ-014).
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 read and record: 005's instantiate exports, 002's `skilledTree` key, 009's first-run page, 018's engine exports, the doctor contract test's step table | `ls $F/scratch/surface.md` exits 0 |
| W2 | 3 | T002 `setup-bootstrap.cjs` and its test. T003 `first-run-setup.ts`, five sequential briefs. T004 its tests, plus the `cargo` row | REQ-003 to REQ-009, REQ-011, REQ-014 |
| W3 | 3 | T005 `bots.cjs`: the verb, usage, the `ui` offer. T006 `cli-setup` and `cli-ui` tests. T007 the crate line and its test | REQ-001, REQ-002, REQ-010, REQ-012, REQ-013 |
| W4 | 4 | T008 the `/doctor:bots` files and `_routes.yaml`. T009 the `/doctor:install` files, the contract test and the `/doctor:setup` row. T010 contracts and `lib/README.md`. Z1, which also covers the doctor skill's README and playbook pages and the mirrors | REQ-015 to REQ-017 |
| W5 | 1 | Z5 | The 017 loops print nothing |
| W6 to W8 | 1 | Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Every row test is a vitest test in `$RT/tests/` whose top-level `describe` starts with the row id, except REQ-013, which is a Rust test named `fs_09_...` in `$CR/tests`.

### Per requirement
- **REQ-001** (FS-01): the `$B` bar loop over four shapes, `bash -c 'for v in setup "setup --check" "setup --remove" "setup --bogus"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `4`.
- **REQ-002** (FS-01): `$RT/tests/cli-setup.vitest.ts`, `describe('FS-01 no tty ...')`.
- **REQ-003** (FS-02): `$RT/tests/setup-bootstrap.vitest.ts`, `describe('FS-02 ...')`.
- **REQ-004** (FS-02): `$RT/tests/setup-bootstrap.vitest.ts`, `describe('FS-02 consent ...')`.
- **REQ-005** (FS-03): `$RT/tests/first-run-setup.vitest.ts`, `describe('FS-03 ...')`.
- **REQ-006** (FS-03): `$RT/tests/first-run-setup.vitest.ts`, `describe('FS-03 modes ...')` and `describe('FS-03 resume ...')`.
- **REQ-007** (FS-04): `$RT/tests/first-run-setup.vitest.ts`, `describe('FS-04 ...')`.
- **REQ-008** (FS-05): `$RT/tests/first-run-setup.vitest.ts`, `describe('FS-05 ...')`.
- **REQ-009** (FS-06): `$RT/tests/first-run-setup.vitest.ts`, `describe('FS-06 ...')`.
- **REQ-010** (FS-07): `$RT/tests/first-run-setup.vitest.ts`, `describe('FS-07 ...')` and `$RT/tests/cli-ui.vitest.ts`, `describe('FS-07 ...')`.
- **REQ-011** (FS-08): `$RT/tests/first-run-setup.vitest.ts`, `describe('FS-08 ...')`.
- **REQ-012** (FS-09): `$RT/tests/cli-setup.vitest.ts`, `describe('FS-09 ...')`.
- **REQ-013** (FS-09): a Rust test in `$CR/tests` named `fs_09_...`, which `ct fs_09_` runs.
- **REQ-014** (FS-10): `$RT/tests/first-run-setup.vitest.ts`, `describe('FS-10 ...')`.
- **REQ-015** (FS-11): `rg -c -F '6) /doctor:bots --root <dir>' .skilled/commands/doctor/assets/doctor-install-presentation.txt` prints `1`, and `node --test .skilled/commands/doctor/scripts/tests/doctor-install-contract.test.cjs` exits 0, and `vt cli-setup.vitest.ts FS-11` prints `1`.
- **REQ-016** (FS-11): `rg -c -F 'bots.cjs setup --check --json' .skilled/commands/doctor/_routes.yaml` prints `1`, and `rg -c -F 'node .skilled/bin/bots.cjs setup' .skilled/commands/doctor/assets/doctor-bots-presentation.txt` prints at least `1`.
- **REQ-017** (FS-09): `rg -c -F 'bots setup --check --json' $P/contracts/cli-json.md` and `rg -c 'first-run' $P/contracts/records.md` each print at least `1`.

### Whole-gate checks
- **S1** with the eleven rows, plus `ct fs_09_`: `rows_tested FS-01 FS-02 FS-03 FS-04 FS-05 FS-06 FS-07 FS-08 FS-09 FS-10 FS-11` prints nothing, and the vitest filter over the eleven row ids prints `1`.
- **S2**: `cd $RT && npm test && npm run typecheck` exits 0.
- **S3**: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` on `$CR/Cargo.toml` exit 0.
- **S4** with `setup` and `"setup --remove"` added to the loop, which prints `4` and prints `2` today.
- **S5**: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- **S6**: the review holds at least one `| fable | medium | pass |` row and no `| fail |` row.
- **S7**: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`.
- **REQ-015 and REQ-016's checks** join the playbook criterion, because a child goal holds three to seven criteria and S1 to S7 already make seven.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Unit | Supplies | Wave |
|------|----------|------|
| `018.017` `017-architecture-map` | The architecture map, which builds first and shows every connection this child adds | W19 |
| `018.002` `002-cli-clarity` | The `skilledTree` config key the config step writes | W21 |
| `018.005` `005-recipe-gallery` | The recipes the first-bot step lists | W21 |
| `018.006` `006-declared-workflows` | File order only, on `.skilled/commands/doctor/bots.md`, `doctor-bots-presentation.txt`, `.skilled/bin/bots.cjs`, the three contract pages and `lib/README.md`. It merges before 018.018, which this child waits for, so nothing parks | W22 |
| `018.009` `009-screen-commands` | The screen's first-run page that names the command | W26 |
| `018.015` `015-create-mode-rename` | The merged create mode rename | W20 |
| `018.018` `018-channel-setup` | `setupChannel`, which the channel step calls | W32 |

| Tool | Where | Why |
|------|-------|-----|
| `npm` | `$RT` | `npm test`, `npm run typecheck` and the two `npm ci --prefix` calls (D3) |
| `npx vitest` | `$RT` | The row tests |
| `node` | Repository root | `$B`, the playbook validator and the doctor install contract test |
| `rg` | Repository root | The doctor route and contract checks |
| `cargo` | `$CR` | `cargo fmt`, `cargo clippy`, `cargo test` and the `cargo build --release --locked` D10 offers |
| `brew` | The operator's shell | The `brew install rust` plan D10 prints when cargo is missing |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A row test fails after merge, `--check` writes or calls a provider, `--remove` deletes a file whose sha256 no longer matches or a planted value appears outside `secrets/`.
- **Procedure**: Revert this child's commits in reverse order. The verb is new, so no caller breaks, and a refused shape writes nothing, so the bar leaves no state behind. The `first-run` scope is one new scope in `setup.json`, whose shape 018 owns, so the revert leaves 018's scopes in place. The `cargo` row in `host-tools.ts` is additive, and the doctor step 6 and the check leg are additive lines, so the revert restores the five-step checklist and the route without the leg. The crate change is one page in `view/mod.rs`, and the mockup copy changes in the same commit, so the revert takes both.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.017 ──┬─► 018.002 ──┐
          ├─► 018.005 ──┤
          ├─► 018.006 ──┼─► 018.019 ──► 018.016
          ├─► 018.009 ──┤
          ├─► 018.015 ──┤
          └─► 018.018 ──┘
```

`018.005` also needs `018.015`, and `018.006` also needs `018.001`, which this child does not depend on directly.

| Phase | Depends On | Blocks |
|-------|------------|--------|
| `018.017` `017-architecture-map` | 017 merged, and 016.004 merged with its `design/interaction-spec.md` and `design/key-map.md` | Every other 018 child |
| `018.002` `002-cli-clarity` | `018.017` and 017 merged | `018.004`, `018.006`, `018.007`, `018.018` and `018.019` |
| `018.005` `005-recipe-gallery` | `018.017`, 017 merged and `018.015` | `018.006` and `018.019` |
| `018.006` `006-declared-workflows` | `018.017`, `018.001`, `018.002` and `018.005` | `018.004`, `018.010`, `018.011` and `018.019` |
| `018.009` `009-screen-commands` | `018.017`, `018.007` and `018.008`. It needs the parity key map approved (Q042) | `018.010`, `018.013` and `018.019` |
| `018.015` `015-create-mode-rename` | `018.017` and 017 merged | `018.005`, `018.019` and `018.016` |
| `018.018` `018-channel-setup` | `018.017`, `018.001`, `018.002`, `018.007`, `018.012`, `018.013` and `018.014` | `018.019` |
| `018.019` `019-first-run-setup` | `018.017`, `018.002`, `018.005`, `018.006`, `018.009`, `018.015` and `018.018` | `018.016` |
| `018.016` `016-guide-refresh` | `018.001` to `018.015` and `018.017` to `018.019`, each merged, and 017 | None |
<!-- /ANCHOR:phase-deps -->

---


---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
W1 T001 ──► W2 T002-T004 ──► W3 T005-T007 ──► W4 T008-T010, Z1 ──► W5 Z5 ──► Z2 ──► Z3 ──► Z4
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| T001 read and record | None | One row per surface in `$F/scratch/surface.md` | T002 to T004 |
| T002 to T004 build | T001 | `setup-bootstrap.cjs`, `first-run-setup.ts`, their tests and the `cargo` row | T005 to T007 |
| T005 to T007 the verb and the crate | T002 to T004 | The `bots.cjs` verb and the `ui` offer, the `cli-setup` and `cli-ui` tests, the crate line and its test | T008 to T010, Z1 |
| T008 to T010, Z1 | T005 to T007 | The doctor files, the contracts, `lib/README.md` and the surface sync | Z5 |
| Z5 | T008 to T010, Z1 | The architecture map's link lines moved from `[planned: 019-first-run-setup]` to `[built: 019-first-run-setup]` | Z2 |
| Z2 to Z4 | Z5 | The review, the fix commits and the close | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **W1 read and record** - one wave - CRITICAL
2. **W2 build** - one wave - CRITICAL
3. **W3 the verb and the crate** - one wave - CRITICAL
4. **W4 doctor routes, contracts and surface sync** - one wave - CRITICAL
5. **W5 Z5, kept current** - one wave - CRITICAL
6. **Z2 review** - one wave - CRITICAL
7. **Z3 fix commits** - one wave - CRITICAL
8. **Z4 close** - one wave - CRITICAL

**Total Critical Path**: eight waves

**Parallel Opportunities**:
- T002, T003 and T004 share W2, three workers
- T005, T006 and T007 share W3, three workers
- T008, T009, T010 and Z1 share W4, four workers
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` and W1's surface rows are in `$F/scratch/surface.md` | W1 |
| M2 | The last build wave verified | W4's REQ-015 to REQ-017 checks each print at least `1` | W4 |
| M3 | The tail done | S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W8 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: The verb is dispatched before the runtime loads

**Status**: Accepted

**Context**: An operator who wants skilled bots working in a repo has no single command to run. `bots setup` prints `bots: unknown verb: setup` and `setup --check` prints `bots: unknown option: --check`, and a bot run refuses only the two shapes it already knows.

**Decision**: `setup` is dispatched in `main` before `loadRuntime()`, as `ui` is. It uses 018's bar and `confirmChange`.

**Consequences**:
- No form of the verb reaches `loadRuntime()` before the bar has run, so all four shapes are refused before any argument check (REQ-001).
- Stage one can run with no installed dependency, because the dispatch happens before `loadRuntime()` (D2).
- The bar and `confirmChange` are 018's, so this child adds no second refusal path.

**Alternatives Rejected**:
- None recorded in the 018 plan.

### ADR-002: The terminal screen is optional in a first run

**Status**: Accepted by the coordinator on 2026-12-02, after the round one review. The spec is silent on a declined screen.

**Context**: Any answer but `yes` to the screen build, a declined `brew install rust` or a host with neither cargo nor brew stopped the run, so the channel questions of D11 were never asked and the check named `bots setup` for good.

**Decision**: Each of the three records the step `skipped` with its reason, and the run goes on to the channel questions. A rerun and `--check` honour the recorded skip, which counts as settled like `unavailable`, and the screen row still names the one command that builds it later.

**Consequences**:
- A brew install that succeeds and leaves no cargo on `PATH` still fails the screen step, because nobody declined it.
- A recorded skip stays until the binary exists, so an operator builds the screen later with the printed command or through `bots ui`.

**Alternatives Rejected**:
- A typed `no` skips and any other answer waits: the build asks one yes, and every other answer is already a no.

### ADR-003: The setup record decides who owns a held drain job

**Status**: Accepted by the coordinator on 2026-12-02, after the round one review. The spec is silent on a run killed between the drain install and its enable.

**Context**: A first install is held disabled, so a run killed after the install and before the enable left a held job. The fix for the review's observation read every held job as the operator's own, so the rerun reported it found and never enabled it, and `--remove` left it.

**Decision**: The step writes its record entry, with `by: setup` and the job undo, after the install and before the enable. A held job belongs to setup only when an entry of that shape exists and is not finished. A held job with no entry is the operator's and reads found. A refused enable that takes the install back clears the undo, and a record that cannot be written takes the install back.

**Consequences**:
- The rerun enables a job setup installed and never finished, with only the enable call planned and after its own yes.
- A drain the operator disabled after setup finished stays disabled.
- A kill in the gap between the install and the record write leaves a held job with no entry, and the rerun reads it as found. Accepted as a documented limit.

**Alternatives Rejected**:
- An intent entry written before the install: a kill after it and before the install, followed by an operator's own install, would make setup adopt and later uninstall a job it never wrote.

---
