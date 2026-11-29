# Deep Review Report - vibe-1 Lineage

Lineage `vibe-1` of the phase 015 deep review over the OpenBot parity build. Session `fanout-vibe-1-1795942815799-kltu0c`, generation 1, lineageMode new. Ten iterations, stop reason `converged`, all three terminal gates passing.

## Executive Summary

The lineage reviewed two frontier nodes across all four canonical dimensions and dispositioned all 24 seeded rows phase 014 handed to the review.

- Findings: 19 open, P0 0, P1 12, P2 7.
- Seeded rows: 20 confirmed, 2 refuted (F011, F012), 2 deferred with reasons (F014, F020).
- Dimensions covered: correctness, security, traceability, maintainability — 4 of 4.
- Terminal gates: evidence pass, scope pass, coverage pass; no failed required gate.
- Verdict: CONDITIONAL. No P0 exists; twelve P1 findings remain open, so the surface is not release-ready until the fix pass lands.

The two refutations matter as much as the confirmations: seeded row F012 named seven test files as headerless and all seven carry a `// MODULE:` header, and seeded row F011 named a checker script and a battery row that do not exist anywhere in the repository.

## Planning Trigger

The fix pass is triggered. Twelve P1 findings need a fix worker each, and the seven P2 findings ride along as advisories that do not block the close.

The P1 set splits into three workstreams:

1. **Runtime behaviour** — V1-P1-001 (install refusal reason), V1-P1-002 (checker passes an unparseable apps config), V1-P1-003 (exit 3 covers every non-zero child exit).
2. **Documentation drift** — V1-P1-004, V1-P1-005, V1-P1-006 (the lib README's count, table and two rows), V1-P1-012 (the crate mockup's placeholder chat pane).
3. **Coverage and routing** — V1-P1-007, V1-P1-008, V1-P1-009, V1-P1-010 (four scenarios the playbook lacks), V1-P1-011 (the router's literal keyword lists).

## Active Finding Registry

| Id | Severity | Dimension | File | Title |
|----|----------|-----------|------|-------|
| V1-P1-001 | P1 | correctness | `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | Install refusal for a sub-floor cron is reported as `checker-failed`, not the documented `routine-floor-15-minutes` |
| V1-P1-002 | P1 | correctness | `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | The definition checker passes a bot that declares `apps` when `.utcp_config.json` does not parse |
| V1-P1-003 | P1 | security | `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | `bots run` exits 3 for any non-zero audited-runner exit, not only the recursion guard |
| V1-P1-004 | P1 | traceability | `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Module count and FILES table stale: 32 stated, 50 present, `apps.ts` and `contract.ts` missing |
| V1-P1-005 | P1 | traceability | `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | The `delivery.ts` row says one channel, the module declares five |
| V1-P1-006 | P1 | traceability | `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | The `runner.ts` row drops two steps from the fixed order it claims to state |
| V1-P1-007 | P1 | traceability | `.skilled/bin/bots.cjs` | No scenario covers `bots schedule install --full-access` |
| V1-P1-008 | P1 | traceability | `.skilled/bin/bots.cjs` | No scenario covers `bots channel unlink` |
| V1-P1-009 | P1 | traceability | `.skilled/bin/bots.cjs` | No scenario covers `bots chat --conversation` |
| V1-P1-010 | P1 | traceability | `manual-testing-playbook/terminal-screen/banner-and-overlay.md` | No scenario drives the screen's display surface |
| V1-P1-011 | P1 | correctness | `.skilled/skills/system-skilled-bots/hub-router.json` | The router's keyword lists are literal phrases, so the probe phrasings match nothing |
| V1-P1-012 | P1 | correctness | `.skilled/crates/bots-tui/design/mockups.md` | The mockup still draws the chat pane as a placeholder for a shipped phase |
| V1-P2-001 | P2 | correctness | `contracts/records.md` | The secret name grammar is cited at `definition.ts:88`, which is `LOCAL_ONLY`; the grammar is at `:104` |
| V1-P2-002 | P2 | correctness | `contracts/records.md` | The state-root citations point at folder-creation and roster lines |
| V1-P2-003 | P2 | correctness | `runtime/lib/run-record.ts` | `validateRunRecord` does not check `posture.apps` |
| V1-P2-004 | P2 | security | `runtime/lib/secrets.ts` | `readSecretsIndex` accepts and re-persists a `value` key |
| V1-P2-005 | P2 | security | `008-vault/design/leak-checks.md` | The verification table quotes three stale line numbers and one stale call-site count |
| V1-P2-006 | P2 | maintainability | `contracts/records.md` | Three section headers name a backticked lowercase filename instead of an ALL-CAPS name |
| V1-P2-007 | P2 | maintainability | `runtime/lib/secrets.ts` | Two module headers carry a parenthetical description inside the module name |

## Remediation Workstreams

**Workstream A — runtime behaviour.** V1-P1-001 and V1-P1-002 are the same defect read from two ends: the checker reports `checker-failed` where the contract names a specific reason, and it passes a bot whose apps config does not parse. Fixing the checker's refusal mapping closes both. V1-P1-003 is separate: `runner.ts:1673` sets `recursionGuard` from `outcome.runnerExit !== 0`, so any non-zero child exit becomes exit 3. The fix narrows the flag to the guard's own code and lets a failed run exit 1.

**Workstream B — documentation drift.** V1-P1-004, V1-P1-005 and V1-P1-006 are three rows of one file and one fix pass. V1-P1-012 is a design document that still specifies a placeholder the build replaced.

**Workstream C — coverage and routing.** V1-P1-007 through V1-P1-010 are four scenarios the playbook lacks; each needs a scenario file and an index row. V1-P1-011 is a router change: the keyword lists need the natural phrasings the probes used, or a matching stage that tolerates word order.

**Advisories.** The seven P2 findings do not block the close. V1-P2-001, V1-P2-002 and V1-P2-006 are one edit pass over `contracts/records.md`; V1-P2-003 and V1-P2-004 are one-line validator and reader changes; V1-P2-005 and V1-P2-007 are citation and header corrections.

## Spec Seed

The review found no conflict between the phase 015 spec and the code. The spec's own decisions held: D2's dimension mapping covered all four canonical ids, D3's stop rule was satisfied by convergence rather than the iteration ceiling, and D4's read-only boundary held — this lineage wrote only inside its own directory.

Two spec-level observations for the next packet:

- The phase spec's `maxIterations` of 7 in its prose and the config's 24 disagree. The run stopped at 10 on convergence, so neither bound was reached, but a future run should state one number.
- The seeded-findings contract (D8) worked as designed: 24 rows became 24 dispositions rather than 24 rediscoveries.

## Plan Seed

The fix pass should run in the three workstreams above, in that order, because Workstream A changes behaviour the other two describe.

1. Fix the checker's refusal mapping and the exit-code condition; re-run `runner.vitest.ts` and `bot-check` fixtures.
2. Rewrite the three README rows and the mockup's state 4; no test depends on them.
3. Add the four scenarios and their index rows; widen the router's keyword lists.
4. Sweep the seven P2 advisories in one pass.
5. Re-run the 013 scenarios whose owning phase a fix touched, per D9.

## Traceability Status

| Protocol | Status | Evidence |
|----------|--------|----------|
| `spec_code` | pass | `contracts/versioning.md` rule 3's ten state files all carry `schemaVersion: 1`; rule 4's needs-you exemption and the memory exception both hold. The check is complete over the rule's own enumeration. |
| `checklist_evidence` | notApplicable | No iteration reviewed a phase checklist; the review read code, contracts and scenarios. |

Dimension coverage: correctness, security, traceability and maintainability each covered on both bound nodes — 4 of 4.

Seeded-row disposition: F001, F002, F003, F004, F005, F006, F007, F008, F009, F010, F013, F015, F016, F017, F018, F019, F021, F022, F023 and F024 confirmed; F011 and F012 refuted; F014 and F020 deferred.

## Deferred Items

- **Seeded row F014** (the crate does not follow two Rust rules). The row does not name which two, and the crate's own Skilled Rust style pass landed after the row was filed (commit `e1aecb9f6be`), so the row may already be stale. Confirming it needs the Rust checklist loaded and a rule-by-rule read of the crate.
- **Seeded row F020** (the shipped trigger index is stale). Proving staleness means rebuilding the index from the corpus and diffing it, and a rebuild writes outside this lineage's write surface.
- **V1-P1-010 at medium confidence.** The crate's render tests do draw frames; the finding rests on the distinction between a frame being drawn and a payload row being drawn. A fix worker should confirm the distinction before writing the scenario.

## Audit Appendix

- Iterations: 10 (`iterations/iteration-001.md` through `iteration-010.md`), each with a matching `deltas/iter-NNN.jsonl`.
- State: `deep-review-state.jsonl` is the gateway's projection of the ledger; every iteration record and the terminal-gates row went through `append-mode-event.cjs` and returned exit 0 with a receipt.
- Reducer: `reduce-state.cjs` ran after every iteration; final `openFindingsCount` 19, `searchDebtCount` 0, `corruptionCount` 0, `convergenceScore` 1.
- Terminal gates: `terminal-gates.cjs` returned evidence pass, scope pass, coverage pass, `failed_required_gate_ids` empty; the row is in the ledger as `deep-review.ledger.terminal-gates-recorded`.
- Frontier: nodes F-1-001 and F-1-006, both depth 1 of 3, both closed across all four dimensions. One `frontier_proposal` was filed under F-1-001 and pruned by admission.
- Write containment: every file this lineage wrote lives under `specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/lineages/vibe-1`. No review target, config, registry, reducer output, command, skill, agent or mirror file was modified.

Review verdict: CONDITIONAL
