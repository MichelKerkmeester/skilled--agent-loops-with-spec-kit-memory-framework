---
title: "Implementation Plan: Phase 12: channel-messages"
description: "Built in three build waves on Vibe `deepseek-flash`: the shared channel shapes, then the three rows across three workers, then `channel list`, the contracts and the surface sync, with the other tail tasks after."
trigger_phrases:
  - "channel messages plan"
importance_tier: "normal"
contextType: "general"
packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages"
last_updated_by: "018-plan-writer"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 12: channel-messages

<!-- SPECKIT_LEVEL: 3 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript in the runtime under `$RT` and the Node CLI `$B` |
| **Framework** | None. The change is six channel modules in the runtime |
| **Storage** | None. No D row names a file under the bots state root |
| **Testing** | `vitest` with `npm run typecheck` for the runtime |

### Overview
A message's life in a chat becomes visible: the WhatsApp customer service window is tracked per linked chat, an answered prompt says so in place and one Slack thread holds a run. The last inbound instant is recorded per WhatsApp chat, so a send outside 24 hours ends `failed` with `whatsapp-window-closed` before any network call (D1). Slack and Telegram declare `edit: true` and rewrite a prompt on any answer, and the first Slack message's `ts` is carried as `thread_ts` on later messages of the run (D2, D3).
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit this child waits for by behaviour has merged into `system-skilled-bots`, and each file-order unit has merged before the task that writes its file
- [ ] The Measured Behavior checks in `spec.md` have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in `implementation-summary.md`

### Definition of Done
- [ ] Each of IO-28, IO-27 and IO-38 has a named test and every one passes
- [ ] The runtime test suite and type check pass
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
Channel adapters with shared shapes

### Key Components
- **`$RT/lib/channel.ts`**: Declares `edit: true` for Slack and Telegram, so a prompt is rewritten on any answer (D2)
- **`$RT/lib/channel-whatsapp.ts`**: Records the last inbound instant per chat, so a send outside 24 hours ends `failed` with `whatsapp-window-closed` (D1)
- **`$RT/lib/channel-slack.ts`**: Rewrites the prompt on any answer and carries the first `ts` as `thread_ts` (D2, D3)
- **`$RT/lib/channel-telegram.ts`**: Rewrites the prompt on any answer (D2)
- **`$RT/lib/channel-approval.ts`**: Rewrites the prompt in place on a terminal answer (D2)
- **`$RT/lib/channel-queue.ts`**: Ends a send outside 24 hours `failed` before any network call (D1)
- **`$B`**: Shows the closed window through `channel list` (REQ-002)
- **`$RT/tests/channel-transports.vitest.ts`**: Holds the `IO-28`, `IO-27`, `IO-38` and `IO-27 telegram` tests (REQ-001, REQ-003, REQ-004, REQ-005)
- **`$RT/tests/channel-conformance.vitest.ts`**: Holds the transports' agreement on the edit and thread shapes (D2, D3)
- **`$RT/tests/cli-channel.vitest.ts`**: Holds the `IO-28` test for `channel list` (REQ-002)
- **`$P/contracts/records.md` section 14**: Records the closed-window failure (D1)
- **`$P/contracts/refusals.md`**: Records the `whatsapp-window-closed` refusal (D1)

### Data Flow
`channel-whatsapp.ts` records the last inbound instant per chat, and `channel-queue.ts` ends a send outside 24 hours `failed` with `whatsapp-window-closed` before any network call (D1). `channel.ts` declares `edit: true` for Slack and Telegram, so `channel-slack.ts`, `channel-telegram.ts` and `channel-approval.ts` rewrite a prompt on any answer, a terminal answer included (D2). `channel-slack.ts` stores the first message's `ts` per run and carries it as `thread_ts` on later messages of that run (D3). `$B` reads the closed window through `channel list`, and the two contract pages record the failure and the refusal (REQ-002).
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `$RT/lib/channel-whatsapp.ts` | Owns the last inbound instant per chat | update | REQ-001 `vt channel-transports.vitest.ts IO-28` |
| `$RT/lib/channel-queue.ts` | Owns the send, which ends `failed` before any network call | update | REQ-001 `vt channel-transports.vitest.ts IO-28` |
| `$RT/lib/channel.ts` | Owns the transport declarations, which gain `edit: true` for Slack and Telegram | update | REQ-003 `vt channel-transports.vitest.ts IO-27` |
| `$RT/lib/channel-slack.ts` | Owns the Slack post, the prompt rewrite and the `thread_ts` | update | REQ-003 `vt channel-transports.vitest.ts IO-27` and REQ-004 `vt channel-transports.vitest.ts IO-38` |
| `$RT/lib/channel-telegram.ts` | Owns the Telegram prompt rewrite | update | REQ-003 `vt channel-transports.vitest.ts IO-27` |
| `$RT/lib/channel-approval.ts` | Owns the prompt rewrite on a terminal answer | update | REQ-003 `vt channel-transports.vitest.ts IO-27` |
| `$B` | Reads the closed window through `channel list` | update | REQ-002 `vt cli-channel.vitest.ts IO-28` |
| `$P/contracts/records.md` section 14 | Reads the closed-window failure | update | REQ-001 `vt channel-transports.vitest.ts IO-28` |
| `$P/contracts/refusals.md` | Reads the `whatsapp-window-closed` refusal | update | REQ-001 `vt channel-transports.vitest.ts IO-28` |
| `$RT/tests/channel-conformance.vitest.ts` | Reads the edit and thread shapes and checks the transports agree | update | REQ-003 `vt channel-transports.vitest.ts IO-27` and REQ-004 `vt channel-transports.vitest.ts IO-38` |

Required inventories:
- Same-class producers: `rg -n 'edit: false' $RT/lib/*.ts` names every transport declaration that gains `edit: true` (D2), and `rg -n 'whatsapp-window-closed' $RT/lib` names every place the refusal is raised (D1).
- Consumers of changed symbols: `rg -n -e thread_ts -e "chat\.update" $RT/lib` names every reader of the thread and edit shapes (D2, D3), and `rg -n 'channel list' $B $P/contracts/records.md $P/contracts/refusals.md` names every page that quotes the closed window (REQ-002).
- Matrix axes: the transport (WhatsApp, Slack, Telegram), the answer (an open answer, a terminal answer), the window (inside 24 hours, outside 24 hours) and the post (the first post of a run, a later post). The required rows are REQ-001 to REQ-005.
- Algorithm invariant: a send outside 24 hours ends `failed` with `whatsapp-window-closed` before any network call. A prompt is rewritten on any answer, a terminal answer included. The first Slack `ts` is carried as `thread_ts` on later messages of the run. The adversarial cases are the last inbound 25 hours ago, a terminal answer and a run whose first post is its only post.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 1 | T001 `channel.ts` and `channel-queue.ts` shared shapes for all three rows | `npm run typecheck` exits 0 |
| W2 | 3 | T002 `channel-whatsapp.ts`. T003 `channel-slack.ts`, two briefs. T004 `channel-telegram.ts` and `channel-approval.ts` | REQ-001, REQ-003, REQ-004, REQ-005 |
| W3 | 2 | T005 `bots.cjs` and the `cli-channel` test. T006 contracts and Z1 | REQ-002 |
| W4 to W6 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$RT/tests/channel-transports.vitest.ts` | `describe('IO-28 ...')` | `vt channel-transports.vitest.ts IO-28` |
| REQ-002 | `$RT/tests/cli-channel.vitest.ts` | `describe('IO-28 ...')` | `vt cli-channel.vitest.ts IO-28` |
| REQ-003 | `$RT/tests/channel-transports.vitest.ts` | `describe('IO-27 ...')` | `vt channel-transports.vitest.ts IO-27` |
| REQ-004 | `$RT/tests/channel-transports.vitest.ts` | `describe('IO-38 ...')` | `vt channel-transports.vitest.ts IO-38` |
| REQ-005 | `$RT/tests/channel-transports.vitest.ts` | `describe('IO-27 telegram ...')` | `vt channel-transports.vitest.ts "IO-27 telegram"` |

The whole-gate checks the goal names, run from the repository root:

- `for r in IO-28 IO-27 IO-38; do rg -q -e "describe\\('$r " -e "fn $(printf '%s' "$r" | tr 'A-Z-' 'a-z_')_" .skilled/skills/system-skilled-bots/runtime/tests .skilled/crates/bots-tui/tests .skilled/crates/bots-tui/src || echo "no test for $r"; done` prints nothing, and `cd .skilled/skills/system-skilled-bots/runtime && NO_COLOR=1 npx vitest run -t "^(IO-28|IO-27|IO-38) " 2>&1 | rg -c 'Tests +[1-9][0-9]* passed'` prints `1`.
- `cd .skilled/skills/system-skilled-bots/runtime && npm test && npm run typecheck` exits 0.
- `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages/evidence/review.md` prints nothing.
- `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 018.017 (`017-architecture-map`), which supplies the architecture map and needs 017 merged | Internal | Yellow | This child cannot start, because 018.017 must merge into `system-skilled-bots` first |
| 018.007 (`007-channel-health`), which supplies the channel health work and needs 018.001, 018.002 and 018.004 | Internal | Yellow | File order on `channel.ts`, the Slack, Telegram and WhatsApp transports, `channel-conformance.vitest.ts` and `cli-channel.vitest.ts`, which this child's first waves write, so it opens once this unit has merged |
| 018.008 (`008-record-provenance`), which supplies the record provenance work and needs 018.004 and 018.007 | Internal | Yellow | File order on the Slack, Telegram and WhatsApp transports, which this child's first waves write, so it opens once this unit has merged |
| 018.011 (`011-declared-chain`), which supplies the declared chain work and needs 018.006, 018.008 and 018.010 | Internal | Yellow | File order only, on `.skilled/bin/bots.cjs`, `contracts/records.md` and `contracts/refusals.md`. This child's edits there wait for its merge, which parks T005 and T006 |
| `npm` in `$RT` | Internal | Green | The runtime tests and the type check cannot run |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A REQ check that fails after merge, or a prompt that no longer says it was answered.
- **Procedure**: Revert this child's commits in reverse order, newest first. The revert is safe because a send outside 24 hours ends `failed` with `whatsapp-window-closed` before any network call, so the refusal writes nothing (D1), and no template fallback is built, so there is no fallback path to unwind (D1). The `edit: true` declaration and the `thread_ts` carry are read by the transports and the two contract pages, so reverting them restores the current `edit: false` declarations and the separate messages.
<!-- /ANCHOR:rollback -->


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
018.017, 018.007, 018.008, 018.011 ──► 018.012 ──► 018.013, 018.016
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 018.017 | 017 merged, and 016.004 merged with its `design/interaction-spec.md` and `design/key-map.md` | Every other 018 child |
| 018.007 | 018.017, 018.001, 018.002 and 018.004 | 018.008, 018.009, 018.010, 018.012 and 018.018 |
| 018.008 | 018.017, 018.004 and 018.007 | 018.009, 018.010, 018.011, 018.012 and 018.013 |
| 018.011 | 018.017, 018.006, 018.008 and 018.010 | 018.012 and 018.014 |
| 018.012 (this child) | 018.017, 018.007, 018.008 and 018.011 | 018.013 and 018.018 |
<!-- /ANCHOR:phase-deps -->


---

<!-- ANCHOR:dependency-graph -->
## L3: DEPENDENCY GRAPH

```
W1 channel.ts and channel-queue.ts shared shapes
  │
  ▼
W2 channel-whatsapp.ts, channel-slack.ts, channel-telegram.ts and channel-approval.ts
  │
  ▼
W3 bots.cjs, the cli-channel test, the contracts and Z1
  │
  ▼
Z5 the map kept current, then Z2 review
  │
  ▼
Z3 fix commits
  │
  ▼
Z4 gates
```

### Dependency Matrix

| Component | Depends On | Produces | Blocks |
|-----------|------------|----------|--------|
| Wave 1: `channel.ts` and `channel-queue.ts` shared shapes | 018.017, 018.007, 018.008 and 018.011 merged | The shared shapes for all three rows | Wave 2 |
| Wave 2: `channel-whatsapp.ts`, `channel-slack.ts`, `channel-telegram.ts` and `channel-approval.ts` | Wave 1 | The WhatsApp window, the in-place prompt rewrite and the Slack thread | Wave 3 |
| Wave 3: `bots.cjs`, the `cli-channel` test, the contracts and Z1 | Wave 2 | `channel list` showing the closed window, the two contract pages and every page that quotes a changed line | Z5 |
| Z5: the map kept current | Wave 3 | `ARCHITECTURE.md` and `assets/architecture-map.html` with this child's connections moved to built | Z2 |
| Z2: the Fable review | Z5 | `evidence/review.md` | Z3 |
| Z3: the fix commits | Z2 | One commit per finding, each with a test that fails when the fix is reverted | Z4 |
| Z4: the gates | Z3 | The acceptance rows, `implementation-summary.md` and the 018 map status | None |
<!-- /ANCHOR:dependency-graph -->

---

<!-- ANCHOR:critical-path -->
## L3: CRITICAL PATH

1. **W1: `channel.ts` and `channel-queue.ts` shared shapes** - one wave - CRITICAL
2. **W2: `channel-whatsapp.ts`, `channel-slack.ts`, `channel-telegram.ts` and `channel-approval.ts`** - one wave - CRITICAL
3. **W3: `bots.cjs`, the `cli-channel` test, the contracts and Z1** - one wave - CRITICAL
4. **W4: Z5 then Z2, the map kept current and the Fable review** - one wave - CRITICAL
5. **W5: Z3, the fix commits** - one wave - CRITICAL
6. **W6: Z4, the gates** - one wave - CRITICAL

**Total Critical Path**: 6 waves

**Parallel Opportunities**:
- T002, T003 and T004 share W2, the wave with three workers
- T005 and T006 share W3, the wave with two workers
<!-- /ANCHOR:critical-path -->

---

<!-- ANCHOR:milestones -->
## L3: MILESTONES

| Milestone | Description | Success Criteria | Target |
|-----------|-------------|------------------|--------|
| M1 | Setup done | `Base: <sha>` is written in `implementation-summary.md` | W1 |
| M2 | The last build wave verified | REQ-001 to REQ-005: `vt channel-transports.vitest.ts IO-28`, `vt channel-transports.vitest.ts IO-27`, `vt channel-transports.vitest.ts IO-38`, `vt channel-transports.vitest.ts "IO-27 telegram"` and `vt cli-channel.vitest.ts IO-28` each print `1` | W3 |
| M3 | The tail done | S7: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/012-channel-messages --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet` | W6 |
<!-- /ANCHOR:milestones -->

---

## L3: ARCHITECTURE DECISION RECORD

### ADR-001: The WhatsApp window is checked before any network call

**Status**: Accepted

**Context**: A message's life in a chat is invisible today. An operator cannot see the WhatsApp customer service window per linked chat, so a send outside it fails without a named refusal, and the runtime declares `edit: false` for every transport, so an answered prompt stays as it was.

**Decision**: The last inbound instant is recorded per WhatsApp chat. A send outside 24 hours ends `failed` with `whatsapp-window-closed` before any network call. A template fallback is not built.

**Consequences**:
- It rules out a send that reaches the network outside 24 hours, so the refusal costs no round trip.
- It rules out a template fallback, so a closed window is a named refusal and not a second message shape.

**Alternatives Considered**:
- None recorded in the 018 plan.

---
