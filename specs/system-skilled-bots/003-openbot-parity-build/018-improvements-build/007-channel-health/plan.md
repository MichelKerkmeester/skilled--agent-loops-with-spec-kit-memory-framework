---
title: "Implementation Plan: Phase 7: channel-health"
description: "Built in three build waves and a three-wave tail on Vibe `deepseek-flash`, at most four workers at once: W1 lands the kept-alive job, the lease read, the link warning and the receipt call, W2 the status line and the CLI JSON, W3 the crate header, both `status.json` copies and the contracts, then Z5 and Z2 to Z4 keep the map current, review and close."
trigger_phrases:
  - "channel health plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 7: channel-health

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript in `.skilled/skills/system-skilled-bots/runtime/lib`, the Node CLI `.skilled/bin/bots.cjs` and the Rust crate `.skilled/crates/bots-tui` |
| **Framework** | vitest for the runtime, cargo for the crate |
| **Storage** | Files under the bots state root: the listen lease that listener health is read from, with no new store (D1) |
| **Testing** | vitest in `.skilled/skills/system-skilled-bots/runtime/tests`, cargo test in `.skilled/crates/bots-tui/tests` |

### Overview
Listeners that survive a reboot and say whether they are up, plus the small channel signals an operator lacks. `bots schedule install listen:<channel>` renders a kept-alive job through the existing plist renderer, and health is read from the listen lease with no new store, so `channel list`, `status` and the screen header print up-since or down. A group link prints one warning line, a queued chat message gets one receipt line before the run's reply, and `channel list --json` carries `held` and `notApprover` with `lastAttemptAt`.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] Each of IO-13, IO-20, IO-10, IO-19 and IO-35 has a named test and the filtered runtime run reports passing tests
- [ ] The runtime test suite and the type check pass
- [ ] The screen crate's format check, lint and tests pass
- [ ] Each write verb is refused `child-write-refused` inside a bot run marker
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] One Fable medium review records a pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Lease-backed listener health

### Key Components
- **`.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`**: renders a kept-alive job for `bots schedule install listen:<channel>` through the existing plist renderer (D1).
- **`.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts`**: the rendered plist holds `KeepAlive` (REQ-002).
- **`.skilled/skills/system-skilled-bots/runtime/lib/label.ts`**: `parseLabel` accepts the listener job's label as its own kind, so the installer reads it and the bot sweep skips it (D1).
- **`.skilled/skills/system-skilled-bots/runtime/lib/channel.ts`**: reads listener health from the listen lease and holds the text of the receipt line. Each transport queues it through `enqueueChannel` in `channel-queue.ts` (D1, D4).
- **`.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts`**: prints one warning line when a link completes from a group (D3).
- **The four chat transports `channel-slack.ts`, `channel-telegram.ts`, `channel-signal.ts` and `channel-whatsapp.ts`**: queue the receipt line before the run's reply, and send a typing action only where the platform has one (D4).
- **`.skilled/skills/system-skilled-bots/runtime/lib/status.ts`**: prints up-since or down (D2).
- **`.skilled/bin/bots.cjs`**: `channel list --json` carries `held` and `notApprover` with `lastAttemptAt` (D5).
- **`.skilled/crates/bots-tui/src/view/header.rs` and `model.rs`**: the model carries the listener state and the header draws it (REQ-003).
- **`status.json` in both fixture copies**: carries the additive listener state the header draws, and the two copies change in one commit (REQ-003).
- **The runtime tests `installer`, `channel-link`, `channel-conformance` and `cli-channel`, plus a crate test**: one named test per row, so each of REQ-001 to REQ-007 has a test whose top-level describe starts with its row id.
- **`specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` and `refusals.md`**: hold the additive fields and the unchanged rules (D3, D5).

### Data Flow
`bots schedule install listen:<channel>` renders a kept-alive job through `installer.ts` and `plist-render.ts`, and `channel.ts` reads listener health from the listen lease, so `status.ts`, `bots channel list` and the screen header print up-since or down. `channel-link.ts` prints one warning line when a link completes from a group, and the four chat transports queue the receipt line before the run's reply, with a typing action only where the platform has one. `bots.cjs` then carries `held` and `notApprover` with `lastAttemptAt` in `channel list --json`, and the crate's `model.rs` and `view/header.rs` draw the listener state from both `status.json` copies.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Producer: owns the kept-alive job for `schedule install listen:<channel>` | update | REQ-002: `vt installer.vitest.ts IO-13` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/plist-render.ts` | Producer: owns the rendered plist, which holds `KeepAlive` | update | REQ-002: `vt installer.vitest.ts IO-13` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/label.ts` | Producer: owns the listener label kind `parseLabel` accepts | update | REQ-002: `vt installer.vitest.ts IO-13` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel.ts` | Producer: owns the listen lease read and the receipt line | update | REQ-001: `vt cli-channel.vitest.ts IO-13` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts` | Producer: owns the group link warning | update | REQ-004: `vt channel-link.vitest.ts IO-20` prints `1` |
| The four chat transports `channel-slack.ts`, `channel-telegram.ts`, `channel-signal.ts` and `channel-whatsapp.ts` | Producer: own the receipt line before the reply | update | REQ-006: `vt channel-conformance.vitest.ts IO-19` prints `1` |
| `.skilled/skills/system-skilled-bots/runtime/lib/status.ts` | Producer: owns the up-since or down line | update | REQ-001: `vt cli-channel.vitest.ts IO-13` prints `1` |
| `.skilled/bin/bots.cjs` | Producer: owns `channel list --json` and its `held` and `notApprover` fields | update | REQ-001, REQ-005 and REQ-007: `vt cli-channel.vitest.ts IO-13`, `IO-10` and `IO-35` each print `1` |
| `.skilled/crates/bots-tui/src/view/header.rs` and `model.rs` | Producer: own the header line and the model field it draws | update | REQ-003: `ct io_13_` prints at least `1` |
| `bots channel list --json` | Consumer: prints the additive `listener`, `held` and `notApprover` fields | update | REQ-001, REQ-005 and REQ-007 |
| `.skilled/crates/bots-tui/tests/render_keys.rs` | Consumer: reads both `status.json` copies and asserts the header line | update | REQ-003: `ct io_13_` prints at least `1` |
| `status.json` in the crate fixtures and its packet copy | Consumer: feeds the crate test, and the CI design guard diffs the two copies | update | REQ-003, and the `diff` of the two copies prints nothing |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/cli-json.md` | Consumer: documents the `channel list --json` shape | update | REQ-001, REQ-005 and REQ-007: the page records `listener`, `held` and `notApprover` |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md` | Consumer: documents the refusal rules | unchanged | D3: no rule changes |
| The runtime tests `installer`, `channel-link`, `channel-conformance` and `cli-channel` | Consumer: observe every printed line and JSON field | update | REQ-001 to REQ-007 |

Required inventories:
- Same-class producers: `rg -n 'listenLeaseFile|KeepAlive|listener|listenerSince|held|notApprover' .skilled/skills/system-skilled-bots/runtime/lib .skilled/bin/bots.cjs`.
- Consumers of changed symbols: `rg -n 'listener|listenerSince|held|notApprover|lastAttemptAt' .skilled/crates/bots-tui/src .skilled/crates/bots-tui/tests specs/system-skilled-bots/003-openbot-parity-build/contracts --glob '*.rs' --glob '*.json' --glob '*.md'`.
- Matrix axes: the listener state (up, down), the link kind (a group, a direct chat), the held count (none, one open prompt), the refused-answer count (none, two) and the transport (Slack, Telegram, terminal, WhatsApp). The required rows are REQ-001 to REQ-007.
- Algorithm invariant: health is read from the listen lease and no new store is added (D1), and the receipt line is queued before the run's reply on every transport (D4). The adversarial cases are a stale lease, a group link that completes with no warning and a transport with no typing action.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 4 | T001 `installer.ts` and `plist-render.ts`. T002 `channel.ts` lease read and receipt line. T003 `channel-link.ts` warning. T004 the four transports' receipt call | REQ-002, REQ-004, REQ-006 |
| W2 | 2 | T005 `status.ts` and `bots.cjs`, four briefs. T006 `cli-channel` tests | REQ-001, REQ-005, REQ-007 |
| W3 | 3 | T007 crate header and both `status.json` copies. T008 contracts. Z1 | REQ-003 |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts` | A top-level `describe('IO-13 ...')` | `vt cli-channel.vitest.ts IO-13` prints `1` |
| REQ-002 | `.skilled/skills/system-skilled-bots/runtime/tests/installer.vitest.ts` | A top-level `describe('IO-13 ...')` | `vt installer.vitest.ts IO-13` prints `1` |
| REQ-003 | `.skilled/crates/bots-tui/tests/render_keys.rs` | A Rust test named `io_13_...` | `ct io_13_` prints at least `1` |
| REQ-004 | `.skilled/skills/system-skilled-bots/runtime/tests/channel-link.vitest.ts` | A top-level `describe('IO-20 ...')` | `vt channel-link.vitest.ts IO-20` prints `1` |
| REQ-005 | `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts` | A top-level `describe('IO-10 ...')` | `vt cli-channel.vitest.ts IO-10` prints `1` |
| REQ-006 | `.skilled/skills/system-skilled-bots/runtime/tests/channel-conformance.vitest.ts` | A top-level `describe('IO-19 ...')` | `vt channel-conformance.vitest.ts IO-19` prints `1` |
| REQ-007 | `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel.vitest.ts` | A top-level `describe('IO-35 ...')` | `vt cli-channel.vitest.ts IO-35` prints `1` |

Whole-gate checks the goal names:

- `for r in IO-13 IO-20 IO-10 IO-19 IO-35; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(IO-13|IO-20|IO-10|IO-19|IO-35) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- `cargo fmt --check --manifest-path .skilled/crates/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` exits 0.
- `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

Each unit merges into `system-skilled-bots` before W24, in file order.

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 018.017 | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds |
| 018.001 | Internal | Yellow | Supplies the gate call sites in `channel-link.ts` and the four chat transports that this child then edits, so the link warning and the receipt call land on the gated code |
| 018.002 | Internal | Yellow | Supplies the `--json` error object and the CLI read lines in `bots.cjs` that the additive `held` and `notApprover` fields join |
| 018.004 | Internal | Yellow | File order only, on `status.ts`, the crate's `model.rs`, `.skilled/bin/bots.cjs` and `contracts/cli-json.md`. This child's edits there wait for its merge, which parks T005, T006, T007 and T008 |
| `npm` in `.skilled/skills/system-skilled-bots/runtime` | External | Green | The runtime tests and the type check cannot run |
| `cargo` | External | Green | The crate's format check, lint and `io_13_` test cannot run |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A REQ check that fails after merge, a listener that reports up with no lease, or a transport that sends the reply before the receipt line.
- **Procedure**: Revert this child's commits in reverse order, newest first, so the contracts, the crate and both `status.json` copies come back before the runtime modules they describe. The revert is safe because `held` and `notApprover` are additive under 018 D6, which keeps `PAYLOAD_CONTRACT` at 1 and `schemaVersion` at `'2'`, and D1 adds no store, so health is read from the listen lease and a revert leaves the lease untouched. D3 changes no rule, so no refusal rule needs repair.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.017 ──┐
018.001 ──┤
018.002 ──┼──► 018.007 ──► 018.008, 018.009, 018.010, 018.012 ──► 018.016
018.004 ──┘
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 018.001 | 018.017, 017 merged and 016.004 approved | 018.003, 018.006, 018.007, 018.010, 018.013 and 018.018 |
| 018.002 | 018.017 and 017 merged | 018.004, 018.006, 018.007, 018.018 and 018.019 |
| 018.004 | 018.017, 018.002, 018.003 and 018.006 | 018.007 and 018.008 |
| 018.007 (this child) | 018.017, 018.001, 018.002 and 018.004 | 018.008, 018.009, 018.010, 018.012 and 018.018 |
<!-- /ANCHOR:phase-deps -->

---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
┌────┐   ┌────┐   ┌────────────────────┐   ┌───────┐   ┌────┐   ┌────┐
│ W1 │──►│ W2 │──►│ W3 with Z1         │──►│ Z5 Z2 │──►│ Z3 │──►│ Z4 │
└────┘   └────┘   └────────────────────┘   └───────┘   └────┘   └────┘
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| Wave 1: T001 to T004 | 018.017, 018.001, 018.002 and 018.004 merged | The kept-alive job, the lease read, the receipt line and the group link warning | Wave 2 |
| Wave 2: T005 and T006 | Wave 1 | The up-since or down line, the `held` and `notApprover` fields and the `cli-channel` tests | Wave 3 |
| Wave 3: T007, T008 and Z1 | Wave 2 | The crate header, both `status.json` copies, the contracts and the surface sync | Z5 |
| Z5: the map kept current | Wave 3 | `ARCHITECTURE.md` and `assets/architecture-map.html` with this child's connections moved to built | Z2 |
| Z2: the Fable review | Z5 | `evidence/review.md` | Z3 |
| Z3: the fix commits | Z2 | One commit per finding, each with a test that fails when the fix is reverted | Z4 |
| Z4: the gates | Z3 | The acceptance rows, `implementation-summary.md` and the 018 map status | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **W1: the kept-alive job, the lease read, the receipt line and the link warning** - one wave - CRITICAL
2. **W2: the status line, the CLI JSON and the `cli-channel` tests** - one wave - CRITICAL
3. **W3: the crate header, both `status.json` copies, the contracts and Z1** - one wave - CRITICAL
4. **Z5 then Z2: the map kept current and the Fable review** - one wave - CRITICAL
5. **Z3: the fix commits** - one wave - CRITICAL
6. **Z4: the gates** - one wave - CRITICAL

**Total Critical Path**: 6 waves

**Parallel Opportunities**:
- T001, T002, T003 and T004 share W1
- T005 and T006 share W2
- T007, T008 and Z1 share W3
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` | W1 |
| M2 | The last build wave verified | REQ-003: `ct io_13_` prints at least `1` | W3 |
| M3 | The tail done | S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/007-channel-health --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W6 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: A kept-alive job read from the listen lease

**Status**: Accepted

**Context**: A channel listener dies with the machine it runs on, and nothing says whether it is up. The theme is listeners that survive a reboot and say whether they are up, plus the small channel signals an operator lacks.

**Decision**: `bots schedule install listen:<channel>` renders a kept-alive job through the existing plist renderer. No new store: health is read from the listen lease.

**Consequences**:
- A listener survives a reboot, because the rendered plist holds `KeepAlive` (REQ-002)
- Health is read from the listen lease, so no new store is added and no second source of truth exists
- Rules out a new health store, and rules out a listener that reports up with no lease

**Alternatives Considered**:
- None recorded in the 018 plan.

---
