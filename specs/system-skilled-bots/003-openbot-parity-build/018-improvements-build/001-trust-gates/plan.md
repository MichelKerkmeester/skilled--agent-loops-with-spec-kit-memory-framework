---
title: "Implementation Plan: Phase 1: trust-gates"
description: "Built in five waves on Vibe `deepseek-flash` at max: W1 lands the gate, the label and the overlay with three workers, W2 writes the prompt contract with two, and W3 to W5 carry the tail verifies with one worker."
trigger_phrases:
  - "trust gates plan"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates"
    last_updated_at: "2026-11-29T18:40:56Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Start W1 once 017 has merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-plan-001"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: trust-gates

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript in the runtime under `$RT`, and Rust in the screen crate `$CR` |
| **Framework** | The bots runtime library and the `bots-tui` screen crate, both already in the repository |
| **Storage** | `links.json` under the bots state root, which holds the pending link codes and the lock that roster writes take |
| **Testing** | vitest in `$RT` and cargo in `$CR` |

### Overview
Three paths let someone other than the operator shape a run, or let an operator approve unread. `mayStartFromChat` gates every chat transport before it queues, `unlinkChannel` drops the pending link code and roster writes take the `links.json` lock. `REQUEST_UNTRUSTED_LABEL` wraps event-sourced request text, `renderEventFields` is the only way an event field reaches a prompt, and the approval overlay wraps to the panel width and scrolls with the `PgUp` and `PgDn` keys UI-04 adds to the `overlay` context.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Every unit in "Depends on" has merged into `system-skilled-bots`
- [ ] The Measured Behavior checks in spec.md have been re-run on the merged code and still show the gap
- [ ] `Base: <sha>` is written in implementation-summary.md

### Definition of Done
- [ ] Every row has a named test and every one of those tests passes, the `io_01_`, `ui_05_`, `ui_03_` and `ui_04_` crate tests included
- [ ] The runtime test suite and the type check pass
- [ ] The screen crate's format check, lint and tests pass
- [ ] Each write verb is refused `child-write-refused` inside a bot run
- [ ] The manual testing playbook validator passes with 58 scenarios and no violation
- [ ] One Fable medium review records a pass and no open failure
- [ ] Strict validation passes and no acceptance row reads `Unmet`
- [ ] Every acceptance row reads `Met`, or `Waived` against a decision record
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Transport-edge policy gate

### Key Components
- **`channel-link.ts`**: holds `mayStartFromChat`, the pending code drop in `unlinkChannel` and the roster lock.
- **`channel-telegram.ts`, `channel-slack.ts`, `channel-whatsapp.ts` and `channel-signal.ts`**: each calls the gate before its `enqueueFromCheckout(` call, and a refusal queues nothing and sends `M24`, or `M17` when the host has no roster.
- **`dispatch.ts`**: holds `REQUEST_UNTRUSTED_LABEL`, which wraps the request text of every queued request whose `source` is not `answer`.
- **`request-record.ts`**: holds `renderEventFields(fields, allowList)`, the only way an event field reaches a prompt.
- **`$CR/src/view/overlay.rs`**: draws the prompt's numbered list with its `❯` cursor and `Type an answer…` row, then wraps it to the panel width and scrolls it, rows UI-05, UI-03 and UI-04. It builds to the approved parity key map and interaction spec of `016.004`.
- **`$CR/src/keys.rs`**: the prompt keys `016.004`'s `design/key-map.md` lists for UI-05, UI-03 and UI-04. D6 is superseded, so this child adds keys.
- **`$CR/src/state.rs`**: the prompt's cursor and the row a digit or `Enter` picks.
- **`$CR/tests/answer_flow.rs`**: the `io_01_`, `ui_05_`, `ui_03_` and `ui_04_` tests.
- **The four runtime tests `channel-link`, `channel-conformance`, `dispatch` and `request-record`**: one named test per row, in `$RT/tests`.
- **`$P/contracts/prompt-sections.md`**: names `REQUEST_UNTRUSTED_LABEL`.

### Data Flow
An inbound chat line reaches a transport, which asks `mayStartFromChat` before it calls `enqueueFromCheckout(`, and a refusal queues nothing and sends `M24`, or `M17` when the host has no roster. A queued request whose `source` is not `answer` has its request text wrapped by `REQUEST_UNTRUSTED_LABEL` in `dispatch.ts`, and any event field it carries arrives through `renderEventFields` against the allow-list. The approval overlay then draws the question and its options wrapped to the panel width, and the `PgUp` and `PgDn` keys UI-04 adds to the `overlay` context scroll the rest into view.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `channel-link.ts` | Producer: `mayStartFromChat` decides whether a linked chat may start a run, `unlinkChannel` drops the pending code and roster writes take the `links.json` lock | update | REQ-001 and REQ-003: `vt channel-link.vitest.ts IO-02` prints `1` |
| The four chat transports | Producer: each calls the gate before `enqueueFromCheckout(` | update | REQ-002: `vt channel-conformance.vitest.ts IO-02` prints `1` |
| `channel-terminal.ts` | Consumer of `enqueueFromCheckout(`, not gated because its actor is the OS user | unchanged | REQ-002 covers the four chat transports only |
| `dispatch.ts` | Producer: `REQUEST_UNTRUSTED_LABEL` wraps the request text of every queued request whose `source` is not `answer` | update | REQ-004: `vt dispatch.vitest.ts WF-01` prints `1` |
| `request-record.ts` | Producer: `renderEventFields` is the only way an event field reaches a prompt | update | REQ-005: `vt request-record.vitest.ts WF-01` prints `1` |
| `$CR/src/view/overlay.rs`, `$CR/src/keys.rs` and `$CR/src/state.rs` | Producer: the prompt draws the numbered list, wraps to the panel width and scrolls with the keys of the parity key map | update | REQ-006: `ct io_01_` prints at least `1`. REQ-008 to REQ-010: `ct ui_05_`, `ct ui_03_` and `ct ui_04_` each print at least `1` |
| `$P/contracts/prompt-sections.md` | Consumer: the contract page that must name the label | update | REQ-007: `rg -c 'REQUEST_UNTRUSTED_LABEL' $P/contracts/prompt-sections.md` prints `1` |

Required inventories:
- Same-class producers: `rg -n 'enqueueFromCheckout\(' $RT/lib/channel-*.ts` lists the five call sites, and the four chat transports are the ones that take the gate.
- Consumers of changed symbols: `rg -n 'mayStartFromChat|REQUEST_UNTRUSTED_LABEL|renderEventFields' $RT/lib $RT/tests $P/contracts --glob '*.ts' --glob '*.md'`.
- Matrix axes: transport (Telegram, Slack, WhatsApp, Signal, terminal), actor (on the roster, off the roster), request source (`answer`, `clickup`), event field (on the allow-list, off it), question length (short, 400 characters) and panel width (80 by 24, wider). REQ-001 to REQ-006 and REQ-008 to REQ-010 carry the required rows.
- Algorithm invariant: no request is queued from a chat unless `mayStartFromChat` returns true, and no event field text reaches a prompt except through `renderEventFields` against the allow-list. Adversarial cases are an actor removed from the roster, an event field named like an allow-listed one and a 400-character question at 80 by 24.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

| Wave | Workers | Tasks | Verify |
|---|---|---|---|
| W1 | 3 | T001 gate, unlink, lock. T002 its tests. T003 label and `renderEventFields`. T004 their tests. T005 the prompt's list, typed-answer row, wrap and scroll. T006 their tests | REQ-001 to REQ-006 and REQ-008 to REQ-010 |
| W2 | 2 | T007 `prompt-sections.md`. Z1, which starts only after 018.015 has merged, because both write catalog, playbook and `runtime/lib/README.md` pages | REQ-007 |
| W3 to W5 | 1 | Z5, Z2, Z3, Z4 | Tail verifies |
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| REQ | Test file | Test name | Check |
|-----|-----------|-----------|-------|
| REQ-001 | `$RT/tests/channel-link.vitest.ts` | A top-level `describe('IO-02 ...')` | `vt channel-link.vitest.ts IO-02` prints `1` |
| REQ-002 | `$RT/tests/channel-conformance.vitest.ts` | A top-level `describe('IO-02 ...')` | `vt channel-conformance.vitest.ts IO-02` prints `1` |
| REQ-003 | `$RT/tests/channel-link.vitest.ts` | Top-level `describe('IO-02 unlink ...')` and `describe('IO-02 roster lock ...')` | `vt channel-link.vitest.ts "IO-02 unlink"` and `vt channel-link.vitest.ts "IO-02 roster lock"` each print `1` |
| REQ-004 | `$RT/tests/dispatch.vitest.ts` | A top-level `describe('WF-01 ...')` | `vt dispatch.vitest.ts WF-01` prints `1` |
| REQ-005 | `$RT/tests/request-record.vitest.ts` | A top-level `describe('WF-01 ...')` | `vt request-record.vitest.ts WF-01` prints `1` |
| REQ-006 | `$CR/tests/answer_flow.rs` | A Rust test named `io_01_...` | `ct io_01_` prints at least `1` |
| REQ-007 | `$P/contracts/prompt-sections.md` | No test, the contract page names the label | `rg -c 'REQUEST_UNTRUSTED_LABEL' $P/contracts/prompt-sections.md` prints `1` |
| REQ-008 | `$CR/tests/answer_flow.rs` | A Rust test named `ui_05_...` | `ct ui_05_` prints at least `1` |
| REQ-009 | `$CR/tests/answer_flow.rs` | A Rust test named `ui_03_...` | `ct ui_03_` prints at least `1` |
| REQ-010 | `$CR/tests/answer_flow.rs` | A Rust test named `ui_04_...` | `ct ui_04_` prints at least `1` |

Whole-gate checks:
- Rows tested: `rows_tested IO-02 WF-01` prints nothing, the vitest filter prints `1` and `ct io_01_`, `ct ui_05_`, `ct ui_03_` and `ct ui_04_` each print at least `1`.
- Runtime suite and type check: `cd $RT && npm test && npm run typecheck` exits 0.
- Screen crate: `cargo fmt --check --manifest-path $CR/Cargo.toml && cargo clippy --locked --manifest-path $CR/Cargo.toml --all-targets -- -D warnings && cargo test --locked --manifest-path $CR/Cargo.toml` exits 0.
- Child-write bar: `bash -c 'for v in "run x" drain; do SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs $v 2>&1 | head -1; done' | rg -c '^bots: child-write-refused'` prints `2`.
- Playbook: `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0`.
- Review: `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing.
- Strict validation: `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED`, and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| 017 merged | Internal | Yellow | Supplies the merged 017 state, where the two guides exist. The child cannot start until it merges |
| 018.017 merged | Internal | Yellow | The architecture map, which builds first and shows every connection this child adds. The child cannot start until it merges |
| 016.004 | Internal | Green | The approved Claude Code parity key map and interaction spec, which this child's screen work follows. The child cannot start until the map is approved. Met: 016.004 merged as `7abc37ddf0d`, and its key map reads Approved by an AUTO-DECISION the operator confirmed on 2026-11-30 ("Confirm as is") |
| `npm` in `$RT` | Tool | Green | The runtime tests and the type check cannot run |
| `cargo` | Tool | Green | The crate's format check, lint and `io_01_` test cannot run |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: A row test fails after merge, the gate refuses a chat line from an actor still on the roster, or the overlay drops a word at 80 by 24.
- **Procedure**: Revert this child's commits in reverse order, newest first. A refusal queues nothing, a revert of the prompt's crate code restores today's key map and the label changes prompt text only, so no stored record or roster file needs repair.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
017 ──► 018.017 (W19) ──► 018.001 (W20) ──► 018.003, 018.006, 018.007, 018.010, 018.013 ──► 018.016
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| 017 | 016, which merged before it | 018.001 and every later 018 child |
| 018.001 (this child) | 018.017, 016.004 approved and 017 merged | 018.003, 018.006, 018.007, 018.010, 018.013 and 018.018 |
| 018.003 | 018.017, 018.001 and 016.004 approved | 018.004 |
| 018.006 | 018.017, 018.001, 018.002 and 018.005 | 018.004, 018.010, 018.011 and 018.019 |
| 018.007 | 018.017, 018.001, 018.002 and 018.004 | 018.008, 018.009, 018.010, 018.012 and 018.018 |
| 018.010 | 018.017, 018.001, 018.006, 018.007, 018.008 and 018.009 | 018.011 and 018.014 |
| 018.013 | 018.017, 018.001, 018.008, 018.009, 018.012 and 016.004 approved | 018.014 and 018.018 |
| 018.016 | 018.001 to 018.015 and 018.017 to 018.019, each merged, and 017 | None |
<!-- /ANCHOR:phase-deps -->

---
