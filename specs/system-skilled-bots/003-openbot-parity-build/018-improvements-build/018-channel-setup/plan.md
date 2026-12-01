---
title: "Implementation Plan: Phase 18: channel-setup"
description: "Built in eight waves, W1 to W5 for the build and W6 to W8 for the tail, on Vibe `deepseek-flash` at max, with a failed worker retried once there and then on `cli-pi` `deepseek-v4.1-flash-1017` at max."
trigger_phrases:
  - "channel setup plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 18: channel-setup

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript in the runtime under `.skilled/skills/system-skilled-bots/runtime` (`$RT`), and the Node CLI `.skilled/bin/bots.cjs` (`$B`) |
| **Framework** | None. The runtime library modules and the `bots.cjs` verb |
| **Storage** | Files under the bots state root. `setup.json` sits in the identity folder at 0600 (D2) |
| **Testing** | vitest in `$RT`, with fixtures in `$RT/tests/fixtures/channel-setup/` |
| **Skill assets** | `$SK/assets/channels/` holds the Slack manifest and the four step sheets (D7) |

### Overview
One command per channel takes an operator from nothing to a linked chat with a kept-alive listener. `bots channel setup <channel>` runs a step engine that re-checks every step from the top, applies only the first that fails and asks one typed yes before any brew install or launchd job. `--check` reads local state only and `--remove` reverses what setup did, so no secret leaves the vault.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [x] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [x] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [x] Every one of the eleven rows has a named test and the row tests pass
- [x] The runtime tests and the type check pass
- [x] All four write shapes are refused `child-write-refused` inside a bot run
- [x] The manual testing playbook validator passes with 58 scenarios and no violation
- [x] One Fable medium review, or an Opus high review under Q049, records a pass and no open failure
- [x] Strict validation passes and no acceptance row reads `Unmet`
- [x] The Slack manifest holds the four pinned strings and neither setup module binds `0.0.0.0`
- [x] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Step engine with per-channel tables

### Key Components
- **`$RT/lib/setup-steps.ts`**: The step engine, the record and the seams (D2, D3).
- **`$RT/lib/channel-setup.ts`**: One step table per channel and the exported `setupChannel` that the first-run channel step calls (D10).
- **`$RT/lib/host-tools.ts`**: The tool table and the brew plan (D6).
- **`$B`**: The bar before `parseArgs`, `confirmChange` and the no-tty exit (D1, D4, D5).
- **`$RT/lib/installer.ts`**: The listener, daemon and tunnel jobs (D12).
- **`$RT/lib/label.ts`**: The daemon and tunnel label kinds `parseLabel` accepts (D12).
- **`$RT/lib/plist-render.ts`**: The Signal and tunnel plists (D12).
- **`$RT/lib/state-root.ts`**: The identity folder the record sits in (D2).
- **`$SK/assets/channels/slack-app-manifest.yaml`**: Socket Mode, both scopes and the event (D7).
- **`$SK/assets/channels/telegram.md`, `slack.md`, `signal.md`, `whatsapp.md` and `README.md`**: The step sheets setup prints (D7).
- **`$RT/lib/README.md`**: The new modules and the record (Z1).
- **`$P/contracts/refusals.md`, `cli-json.md` and `records.md`**: The refusal, the check document and the record (REQ-015).
- **`$RT/tests/setup-steps.vitest.ts`, `channel-setup.vitest.ts`, `cli-channel-setup.vitest.ts` and `installer.vitest.ts`**: The row tests, with fixtures in `$RT/tests/fixtures/channel-setup/`.

### Data Flow
`bots.cjs` runs `setupBarRefusal` before `parseArgs` (D1), then `confirmChange` asks one typed yes before any brew install or launchd job (D4). `channel-setup.ts` supplies the step table, `setup-steps.ts` re-checks each step from the top and writes `setup.json` at 0600 (D2, D3), and `host-tools.ts` plans the brew install (D6). Secrets reach `setSecret` from the echo-off prompt (D8), the probe names the failure (D10), the link wait ends on a link or on expiry (D11) and `installer.ts` with `plist-render.ts` installs the jobs (D12).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$B` | Owns the bar, the verb, `confirmChange` and the no-tty exit | update | REQ-001, REQ-002 and REQ-003 |
| `$RT/lib/setup-steps.ts` | Owns the step engine, the record and the seams | update | REQ-005 |
| `$RT/lib/channel-setup.ts` | Owns the one step table per channel | update | REQ-004, REQ-006, REQ-008 to REQ-010, REQ-013 and REQ-014 |
| `$RT/lib/host-tools.ts` | Owns the tool table and the brew plan | update | REQ-006 |
| `$RT/lib/installer.ts` | Owns the listener, daemon and tunnel jobs | update | REQ-011 |
| `$RT/lib/label.ts` | Owns the daemon and tunnel label kinds `parseLabel` accepts | update | REQ-011 |
| `$RT/lib/plist-render.ts` | Owns the Signal and tunnel plists | update | REQ-011 |
| `$RT/lib/state-root.ts` | Owns the identity folder the record sits in | update | REQ-005 |
| `$SK/assets/channels/slack-app-manifest.yaml` | Owns the shipped Slack manifest | update | REQ-007 |
| The channel transport's `probe()` | Names the failure setup prints | unchanged | REQ-009 |
| The `listen:<channel>` job from 007 | The kept-alive listener setup installs | unchanged | REQ-011 |
| `$P/contracts/refusals.md` | Reads the `setup-needs-tty` refusal | update | REQ-015 |
| `$P/contracts/cli-json.md` | Reads the `--check --json` document | update | REQ-015 |
| `$P/contracts/records.md` | Reads the `setup.json` record | update | REQ-015 |
| `$RT/lib/README.md` | Reads the new modules and the record | update | Z1 |
| `$RT/tests/installer.vitest.ts` | Reads the jobs | update | REQ-011 |

Required inventories:
- Same-class producers: `rg -n 'setup-needs-tty|setup-waiting|setup-step-failed|child-write-refused' $B $RT/lib/setup-steps.ts $RT/lib/channel-setup.ts`.
- Consumers of changed symbols: `rg -n 'setupBarRefusal|confirmChange|writeStateFile|setSecret|startLink|readLinks|unlinkChannel|forgetSecret' $B $RT/lib --glob '*.ts' --glob '*.js' --glob '*.md'`.
- Matrix axes: the four channels (`telegram`, `slack`, `signal`, `whatsapp`) against the six step states (`done`, `missing`, `manual`, `skipped`, `failed`, `unavailable`), and the three verb shapes (`--check`, `--remove`, plain) against a tty and no tty.
- Algorithm invariant: no secret value leaves the vault. Adversarial cases: a planted value in a plist, in a spawn argv, in a captured line and in any file outside `secrets/`, plus a global `fetch` that throws (REQ-014).
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 read 007's job functions and the provider docs; record one row per channel with its URLs in `decision-record.md` | T001's verify prints `4` |
| W2 | 4 | T002 `setup-steps.ts`, `state-root.ts` and tests. T003 `host-tools.ts`. T004 the six asset files. T005 `installer.ts` and `plist-render.ts` service jobs with tests | REQ-005, REQ-007, REQ-011 |
| W3 | 2 | T006 `channel-setup.ts`, four sequential briefs, one per channel. T007 fixtures and `channel-setup.vitest.ts` | REQ-004, REQ-006, REQ-008 to REQ-010, REQ-013, REQ-014 |
| W4 | 2 | T008 `bots.cjs`: the bar, parsing, the verb, `confirmChange`, usage. T009 `cli-channel-setup.vitest.ts` | REQ-001 to REQ-003, REQ-012 |
| W5 | 3 | T010 contracts and `lib/README.md`. Z1. Z5 | REQ-015 |
| W6 to W8 | 1 | Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Every row test is a vitest test in `$RT/tests/` whose top-level `describe` starts with the row id. No Rust test is needed, because the crate is not in this child's Files list.

### Per requirement
- **REQ-001** (CS-01): the `$B` bar loop over five shapes, `--check` included, `bash -c 'for v in "channel setup telegram" "channel setup telegram --check" "channel setup telegram --remove" "channel setup --bogus" "channel setup"; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `5`.
- **REQ-002** (CS-01): `$RT/tests/cli-channel-setup.vitest.ts`, `describe('CS-01 bar ...')`.
- **REQ-003** (CS-01): `$RT/tests/cli-channel-setup.vitest.ts`, `describe('CS-01 no tty ...')`.
- **REQ-004** (CS-02): `$RT/tests/channel-setup.vitest.ts`, `describe('CS-02 resume ...')`.
- **REQ-005** (CS-02): `$RT/tests/setup-steps.vitest.ts`, `describe('CS-02 ...')`.
- **REQ-006** (CS-03): `$RT/tests/channel-setup.vitest.ts`, `describe('CS-03 ...')`.
- **REQ-007** (CS-04): `$RT/tests/channel-setup.vitest.ts`, `describe('CS-04 ...')`, plus the four-string `rg` over `$SK/assets/channels/slack-app-manifest.yaml`.
- **REQ-008** (CS-05): `$RT/tests/channel-setup.vitest.ts`, `describe('CS-05 ...')`.
- **REQ-009** (CS-06): `$RT/tests/channel-setup.vitest.ts`, `describe('CS-06 ...')`.
- **REQ-010** (CS-07): `$RT/tests/channel-setup.vitest.ts`, `describe('CS-07 ...')`.
- **REQ-011** (CS-08): `$RT/tests/installer.vitest.ts`, `describe('CS-08 ...')`.
- **REQ-012** (CS-09): `$RT/tests/cli-channel-setup.vitest.ts`, `describe('CS-09 ...')`.
- **REQ-013** (CS-10): `$RT/tests/channel-setup.vitest.ts`, `describe('CS-10 ...')`.
- **REQ-014** (CS-11): `$RT/tests/channel-setup.vitest.ts`, `describe('CS-11 ...')`.
- **REQ-015** (CS-09): the three contract checks, `rg -c 'setup-needs-tty' $P/contracts/refusals.md`, `rg -c -F 'bots channel setup <channel> --check --json' $P/contracts/cli-json.md` and `rg -c 'setup\.json' $P/contracts/records.md`, each printing at least `1`.

### Whole-gate checks
- **S1** with the eleven rows: `rows_tested CS-01 CS-02 CS-03 CS-04 CS-05 CS-06 CS-07 CS-08 CS-09 CS-10 CS-11` prints nothing, and the vitest filter over the eleven row ids prints `1`.
- **S2**: `cd $RT && npm test && npm run typecheck` exits 0.
- **S4** with `"channel setup telegram"` and `"channel setup telegram --remove"` added to the loop, which prints `4` and prints `2` today.
- **S5**: the playbook validator prints `PASS` with `scenarios=58` and `violations=0`.
- **S6**: the review holds at least one `| fable | medium | pass |` row, or an `| opus | high | pass |` row under Q049, and no `| fail |` row. The check is `rg -c '\| (fable \| medium|opus \| high) \| pass \|$' $F/evidence/review.md`.
- **S7**: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`.
- **REQ-007's `rg`** prints `4`, and `rg -c '0\.0\.0\.0' $RT/lib/channel-setup.ts $RT/lib/setup-steps.ts` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Unit | Supplies | Wave |
|------|----------|------|
| `018.017` `017-architecture-map` | The architecture map, which builds first and shows every connection this child adds | W19 |
| `018.001` `001-trust-gates` | The merged trust gates | W20 |
| `018.002` `002-cli-clarity` | The merged CLI surface | W21 |
| `018.007` `007-channel-health` | The `listen:<channel>` job that D12 reuses | W24 |
| `018.012` `012-channel-messages` | No gate. This child builds ahead of it and passes it `.skilled/bin/bots.cjs`, `contracts/records.md` and `contracts/refusals.md` | W29 |
| `018.013` `013-grants-and-skills` | No gate. This child builds ahead of it and passes it `.skilled/bin/bots.cjs`, `state-root.ts`, `contracts/records.md` and `contracts/refusals.md` | W30 |
| `018.014` `014-trigger-extensions` | No gate. This child builds ahead of it and passes it `installer.ts`, `state-root.ts` and `contracts/records.md` | W31 |

| Tool | Where | Why |
|------|-------|-----|
| `npm` | `$RT` | `npm test` and `npm run typecheck` |
| `npx vitest` | `$RT` | The row tests |
| `node` | Repository root | `$B` and the playbook validator |
| `rg` | Repository root | The manifest and contract checks |
| `brew` | The operator's shell | The `signal-cli` and `cloudflared` installs (D6) |

No `cargo`. The crate is not in this child's Files list.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A row test fails after merge, `--check` writes or calls a provider, or a planted value appears outside `secrets/` (REQ-014).
- **Procedure**: Revert this child's commits in reverse order. The verb is new, so no caller breaks. `setup.json` is a new record that nothing else reads, and the three contract sections are additive. The manifest and the four step sheets are new files, so the revert deletes them. The `installer.ts` and `plist-render.ts` changes add job kinds beside 007's `listen:<channel>` job, so the revert leaves that job in place.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.017 ──► 018.001 ──► 018.007 ──► 018.012 ──► 018.013 ──► 018.014 ──► 018.018 ──► 018.019
        └─► 018.002 ──┘
```

`018.007` also needs `018.004`, which this child does not depend on directly.

| Phase | Depends On | Blocks |
|-------|------------|--------|
| `018.017` `017-architecture-map` | `017` merged, and `016.004` merged with its `design/interaction-spec.md` and `design/key-map.md` | Every other 018 child |
| `018.001` `001-trust-gates` | `018.017`, `017` merged and `016.004` approved | `018.003`, `018.006`, `018.007`, `018.010`, `018.013` and `018.018` |
| `018.002` `002-cli-clarity` | `018.017` and `017` merged | `018.004`, `018.006`, `018.007`, `018.018` and `018.019` |
| `018.007` `007-channel-health` | `018.017`, `018.001`, `018.002` and `018.004` | `018.008`, `018.009`, `018.010`, `018.012` and `018.018` |
| `018.012` `012-channel-messages` | `018.017`, `018.007`, `018.008` and `018.011` | `018.013` and `018.018` |
| `018.013` `013-grants-and-skills` | `018.017`, `018.001`, `018.008`, `018.009`, `018.012` and `016.004` approved | `018.014` and `018.018` |
| `018.014` `014-trigger-extensions` | `018.017`, `018.010`, `018.011` and `018.013` | `018.018` |
| `018.019` `019-first-run-setup` | `018.017`, `018.002`, `018.005`, `018.006`, `018.009`, `018.015` and `018.018` | `018.016` |
| `018.016` `016-guide-refresh` | `018.001` to `018.015` and `018.017` to `018.019`, each merged, and 017 | None |
<!-- /ANCHOR:phase-deps -->

---


---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
W1 T001 ──► W2 T002-T005 ──► W3 T006-T007 ──► W4 T008-T009 ──► W5 T010, Z1, Z5 ──► Z2 ──► Z3 ──► Z4
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| T001 research | None | One row per channel with its URLs in `decision-record.md` | T002 to T005 |
| T002 to T005 build | T001 | `setup-steps.ts`, `state-root.ts`, `host-tools.ts`, the six asset files and the service jobs | T006, T007 |
| T006 and T007 | T002 to T005 | `channel-setup.ts`, the fixtures and `channel-setup.vitest.ts` | T008, T009 |
| T008 and T009 | T006 and T007 | The `bots.cjs` verb and `cli-channel-setup.vitest.ts` | T010, Z1, Z5 |
| T010, Z1 and Z5 | T008 and T009 | The contracts, `lib/README.md`, the surface sync and the architecture map | Z2 |
| Z2 to Z4 | T010, Z1 and Z5 | The review, the fix commits and the close | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **W1 research** - one wave - CRITICAL
2. **W2 build** - one wave - CRITICAL
3. **W3 channel tables** - one wave - CRITICAL
4. **W4 the verb** - one wave - CRITICAL
5. **W5 contracts and surface sync** - one wave - CRITICAL
6. **Z2 review** - one wave - CRITICAL
7. **Z3 fix commits** - one wave - CRITICAL
8. **Z4 close** - one wave - CRITICAL

**Total Critical Path**: eight waves

**Parallel Opportunities**:
- T002, T003, T004 and T005 share W2, four workers
- T006 and T007 share W3, two workers
- T008 and T009 share W4, two workers
- T010, Z1 and Z5 share W5, three workers
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` and W1's four channel rows are in `decision-record.md` | W1 |
| M2 | The last build wave verified | W5's REQ-015 contract checks each print at least `1` | W5 |
| M3 | The tail done | S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W8 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: The bar runs before argument checks

**Status**: Accepted

**Context**: An operator has no one command that takes a channel from nothing to a linked chat. `bots channel setup telegram` prints `bots: unknown channel verb: setup` and `--remove` prints `bots: unknown option: --remove`, and a bot run refuses only the two shapes it already knows.

**Decision**: `setupBarRefusal(argv, env)` runs in `main` and in `runChannelVerb` before `parseArgs`. It scans the leading words leniently and refuses every form, `--check` included. An unknown option that swallows the verb still ends in a usage refusal with nothing run.

**Consequences**:
- No form of the verb runs inside a bot run, `--check` included.
- An unknown option that swallows the verb still ends in a usage refusal with nothing run.
- The bar runs in `main`, so every `bots.cjs` call pays one scan of the leading words.

**Alternatives Rejected**:
- None recorded in the 018 plan.

---
