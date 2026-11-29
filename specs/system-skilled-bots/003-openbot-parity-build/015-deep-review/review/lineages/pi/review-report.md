# Review Report - OpenBot parity build

- Lineage: `pi` (session `fanout-pi-1795942815799-kltu0c`, generation 1, lineageMode new)
- Review target: `specs/system-skilled-bots/003-openbot-parity-build` (spec folder, 380 in-scope files)
- Loop: 12 iterations, stop reason `converged` (detail `all_dimensions_clean`), expansive frontier drained with all three nodes answered
- Operator review focus (verbatim): Review the built OpenBot parity code and docs as one artifact: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. Before iteration 1 read specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/seeded-findings.json: its 24 rows are findings already filed by phases 013 and 014. Confirm or refute each one you reach with file:line evidence and cite its F id rather than re-deriving it. The review target is read-only: never edit a file outside your own lineage folder. Report every finding with path:line.

## 1. Executive Summary

**Overall verdict: PASS**

- `hasAdvisories`: true
- Active findings: **P0 0, P1 0, P2 19** — these are the counts the verdict used (`review-verdict.cjs`, registry + state log, no failed required gate, search debt 0)
- Terminal gates at the stop: evidence **pass** (all findings cited), scope **pass** (all findings in reviewed scope), coverage **pass** (every configured dimension covered)
- Adversarial self-check: no P0 or P1 candidate this run survived to synthesis, so the Referee changed nothing and recorded no adjudication pair. The three candidates that looked like P1s were refuted against code before being written (iteration 1's wrong-item answer, iteration 3's run-id traversal, iteration 9's choice-word answer)
- Seeded intake: 24 seeded rows (filed by phases 013 and 014). **13 rows reached and all 13 confirmed**, collapsed into 10 findings because three pairs name the same line: F003+F007, F004+F008, F005+F010. The confirmed set is F003, F004, F005, F006, F007, F008, F009, F010, F011, F021, F022, F023, F024. None was refuted. The remaining 11 seeded rows (F001, F002, F012, F013, F014, F015, F016, F017, F018, F019, F020) sit outside the three frontier nodes this lineage ran and stay unreached, not disproved
- Review scope summary: three nodes reviewed across all four dimensions — the request pipeline (`answer.ts`, `request-drain.ts`, `request-queue.ts`, `request-record.ts`, `conversation.ts`, `skill-proposal.ts`), the docs set (`lib/README.md`, the skill docs, the feature catalog, the bot template, the manual testing playbook, the TUI design docs), and the five chat adapters
- What the review found: no correctness, security or traceability defect in the request pipeline or the channel answer path; the active work is documentation that has drifted from the code it describes (a stale module count, a one-channel delivery row, a stale run order, two missing table rows, a stale mockup state, state-root paths named as repo paths, four capabilities with no scenario, an upgrade note that confuses a name with a value) and two structural duplications that make the next change expensive

## 2. Planning Trigger

**`/speckit:plan` is not required for this verdict.** The run closed PASS with advisories only: no active P0 or P1, no failed required gate, no search debt. The advisories are documentation and structural debt, suitable for a follow-up changelog pass or a small remediation plan; where a `/speckit:plan` is taken next, the seeds below are the starting set.

```json
{
  "triggered": false,
  "reviewDidNotRun": false,
  "verdict": "PASS",
  "hasAdvisories": true,
  "activeFindings": {
    "P0": 0,
    "P1": 0,
    "P2": 19,
    "ids": ["R1-P2-001", "R1-P2-002", "R2-P2-001", "R2-P2-002", "R2-P2-003", "R2-P2-004", "R2-P2-005", "R2-P2-006", "R2-P2-007", "R2-P2-008", "R2-P2-009", "R2-P2-010", "R2-P2-011", "R2-P2-012", "R5-P2-001", "R6-P2-001", "R6-P2-002", "R8-P2-001", "R12-P2-001"]
  },
  "remediationWorkstreams": [
    {"id": "W1", "name": "Documentation truth", "findings": ["R2-P2-001", "R2-P2-002", "R2-P2-003", "R2-P2-004", "R2-P2-005", "R2-P2-006", "R2-P2-007", "R2-P2-012", "R8-P2-001"], "shape": "One edit pass over lib/README.md, mockups.md and bots-author/references/bot-definition.md so every count, row and instruction matches the code."},
    {"id": "W2", "name": "Playbook coverage", "findings": ["R2-P2-008", "R2-P2-009", "R2-P2-010", "R2-P2-011"], "shape": "Four new scenarios: schedule install --full-access, channel unlink, chat --conversation, and the terminal screen's ASCII/mono/contract-mismatch surfaces."},
    {"id": "W3", "name": "Contract headers and structure", "findings": ["R1-P2-001", "R1-P2-002", "R5-P2-001", "R6-P2-001", "R6-P2-002", "R12-P2-001"], "code": true, "shape": "Correct the queue/drain headers, complete the answer refusal list, consolidate the resume-id write and the adapter answer block, and give readQuarantineReasons a caller or a guard."}
  ],
  "specSeed": "Record in the parity spec that the documentation pass is authoritative for counts and inventories, and that the playbook is the coverage contract for shipped verbs.",
  "planSeed": "W1 and W3 touch code and docs in one pass; W2 adds four scenarios; all three are advisory and none blocks a release.",
  "findingClasses": ["documentation", "traceability", "maintainability"],
  "affectedSurfacesSeed": ["runtime/lib/README.md", "manual-testing-playbook", "chats-tui design docs", "bots-author reference", "request pipeline modules", "chat adapters"],
  "fixCompletenessRequired": false
}
```

## 3. Active Finding Registry

All 19 are active (`status: active`), first seen in the iteration named by the id prefix (`R<iteration>-P2-NNN`), each with `file:line` evidence in its iteration narrative.

| ID | Severity | Title | Dimension | File:line | Disposition |
|----|----------|-------|-----------|-----------|-------------|
| R1-P2-001 | P2 | A chat transcript loses an earlier unanswered message's no-reply marker as soon as any later bot reply lands | correctness | `runtime/lib/conversation.ts:369` | active |
| R1-P2-002 | P2 | `answerItem`'s documented refusal list omits two refusals the function actually returns | traceability | `runtime/lib/answer.ts:264` | active |
| R2-P2-001 | P2 | F003 and F007 confirmed: the module inventory's opening count is stale by 18 modules | documentation | `runtime/lib/README.md:15` | active |
| R2-P2-002 | P2 | F004 and F008 confirmed: the FILES table lists 48 of the 50 modules | documentation | `runtime/lib/README.md:45` | active |
| R2-P2-003 | P2 | The module inventory's 49th row is the ambient declaration, so the table reads one module fuller than it is | documentation | `runtime/lib/README.md:97` | active |
| R2-P2-004 | P2 | F005 and F010 confirmed: the `delivery.ts` row states a single channel the module does not have | documentation | `runtime/lib/README.md:74` | active |
| R2-P2-005 | P2 | F009 confirmed: the `runner.ts` row drops two steps from the fixed order it claims to state | documentation | `runtime/lib/README.md:69` | active |
| R2-P2-006 | P2 | F006 confirmed: the mockup state index still calls the Chat tab a placeholder the crate no longer draws | documentation | `crates/bots-tui/design/mockups.md:50` | active |
| R2-P2-007 | P2 | F011 confirmed: two state-root-relative paths are named in a README whose reference checker resolves repository paths | traceability | `runtime/lib/README.md:80` | active |
| R2-P2-008 | P2 | F021 confirmed: no scenario covers the one flag that keeps a definition's full-access sandbox | traceability | `manual-testing-playbook/manual-testing-playbook.md:1` | active |
| R2-P2-009 | P2 | F022 confirmed: no scenario covers `bots channel unlink` | traceability | `manual-testing-playbook/manual-testing-playbook.md:1` | active |
| R2-P2-010 | P2 | F023 confirmed: no scenario covers `bots chat --conversation <name>` | traceability | `manual-testing-playbook/manual-testing-playbook.md:1` | active |
| R2-P2-011 | P2 | F024 confirmed: the terminal screen's display surface has no scenario | traceability | `manual-testing-playbook/manual-testing-playbook.md:1` | active |
| R2-P2-012 | P2 | The `answer.ts` responsibility row states one third of what the module does | documentation | `runtime/lib/README.md:81` | active |
| R5-P2-001 | P2 | Two pipeline headers promise every refusal is quarantined, while the routing table retries two causes and stops the pass on two more | traceability | `runtime/lib/request-drain.ts:8` | active |
| R6-P2-001 | P2 | The resume-id write and the generation stamp are copied three times inside one function | maintainability | `runtime/lib/answer.ts:375` | active |
| R6-P2-002 | P2 | `readQuarantineReasons` is exported with no caller and parses every reason file without a guard | maintainability | `runtime/lib/request-queue.ts:351` | active |
| R8-P2-001 | P2 | The vault upgrade note tells an operator to rename the secret's value where it means the vault entry's name | maintainability | `bots-author/references/bot-definition.md:56` | active |
| R12-P2-001 | P2 | The answer call block is copied into every chat adapter | maintainability | `runtime/lib/channel-telegram.ts:490` | active |

Per-finding fields (`findingClass`, `scopeProof`, `affectedSurfaceHints`, `description`, `contentHash`) live in `deep-review-findings-registry.json`; the narrative evidence and the fix recommendation for each are in `iterations/iteration-NNN.md`.

## 4. Remediation Workstreams

**P0:** none.

**P1:** none.

**P2 advisories, in suggested order:**

1. **W1 - Documentation truth (9 findings).** Start with `runtime/lib/README.md`: the count on line 15, the two missing module rows and the declaration row (45, 97), the `delivery.ts` and `runner.ts` rows (74, 69), the two state-root paths (80, 84) and the `answer.ts` row (81). Then the mockup state index (`mockups.md:50`) and the vault upgrade note (`bot-definition.md:56`).
2. **W2 - Playbook coverage (4 findings).** Add four scenarios: `bots schedule install --full-access`, `bots channel unlink`, `bots chat --conversation <name>`, and the terminal screen's `--ascii`/`NO_COLOR`/`ui-contract-mismatch` surfaces.
3. **W3 - Contract headers and structure (6 findings).** Correct the queue and drain headers (`request-drain.ts:8`, `request-queue.ts:9`), complete the `answer.ts` refusal list, consolidate the resume-id write (`answer.ts:375-431`), give `readQuarantineReasons` a caller or a guard, and extract one shared answer-call helper for the five adapters.

## 5. Spec Seed

- State that the module inventory and the FILES table are the folder's authoritative map, and that a count in prose must be reconciled against `ls` before the packet closes.
- Record that a channel's capabilities (buttons versus numbered replies) are decided by `CAPABILITY_MATRIX` alone, so a doc naming an answer grammar must cite the matrix.
- Record that the manual testing playbook is the coverage contract for every shipped verb, and that a verb with no scenario is a parity gap rather than a nice-to-have.
- Note the seeded intake rule: a row confirming an earlier phase's finding keeps the original F id and the calibrated severity, so a later reader can see which phase first filed it.

## 6. Plan Seed

- Task 1: rewrite the five `runtime/lib/README.md` rows and the two counts; add `apps.ts` and `contract.ts` rows; move the `better-sqlite3.d.ts` note into the packages paragraph.
- Task 2: update `mockups.md` state 4 and its frame heading to the chat pane the crate draws.
- Task 3: reword the vault upgrade note to rename the entry and keep the value unchanged.
- Task 4: add the four playbook scenarios, each with a scenario contract in the same shape as its siblings.
- Task 5: correct the queue and drain headers to the three real outcomes plus the stop-the-pass causes.
- Task 6: extract the adapter answer-call helper and the resume-id writer, then re-run the channel and answer test suites.

## 7. Traceability Status

**Core protocols**

- `spec_code` - **pass** at the terminal stop. Every module header and doc row that makes a behavioural claim was checked against the code that enforces it; the eight drifts found are recorded as findings, and the rest of the claims held (request key derivation, conversation skip-and-count, proposal pin, posture enforcement, refusal lists).
- `checklist_evidence` - **notApplicable** for every iteration that considered it: no checklist row covers `runtime/lib` module internals, the bot template comments or the channel adapters, so there was nothing to map. Recorded as not applicable rather than pending, per the protocol.

**Overlay protocols**

- `feature_catalog_code` - **partial then pass.** The catalog's command surface matches the verb table, and the vault's storage claims hold; the one partial is the delivery row, where the `lib` README and the catalog disagree and the catalog is right (finding R2-P2-004).
- `playbook_capability` - **fail at iteration 2, then confirmed by absence.** Four shipped capabilities have no scenario (R2-P2-008 through R2-P2-011). The playbook's own index and files agree (58/58), so the gap is coverage, not drift.
- `skill_agent` - **notApplicable** this run: no agent definition is in the reviewed scope; the runtime mirrors are read-only packaging surfaces.
- `agent_cross_runtime` - **notApplicable** for the same reason.

**AC_COVERAGE:** exempt. The target is the parent parity packet's child `015-deep-review`, whose `checklist.md` does not exist, so the advisory signal does not apply.

**Resource Map Coverage Gate:** not applicable, `resource-map.md` is absent from the spec folder; the lineage emitted its own `resource-map.md` from the deltas at synthesis.

## 8. Deferred Items

- **Frontier nodes closed this run (all answered, none blocked or exhausted):** F-1-003 (request pipeline), F-1-008 (docs set), F-2-009 (chat adapters, the depth-2 node this lineage proposed from iteration 1's evidence). Every one has all four dimensions covered; nothing is deferred from them.
- **Seeded rows not reached (11):** F001 and F002 (routine floor refusal surfaced as `checker-failed`), F012 (test module headers), F013 (`bot-check.cjs` preflight for an unparsable `.utcp_config.json`), F014 (crate Rust style), F015 and F019 (hub router vocabulary and word order), F016, F017, F018 (routing probes), F020 (stale trigger index). Each is a real row from phase 013 or 014 that sits outside the three nodes this lineage ran. They are follow-up review work, not disproved findings.
- **Recorded, not raised:** the six-digit link code is per channel, so a leaked code binds the first chat that sends it (inherent to pairing codes); a group chat answers as the actor that linked it (the documented model); the hub docs name nine of the nineteen verbs only in their mode references (the layering the docs describe); the catalog and the reference files restate the same claims by design (the index-and-detail layering).
- **Watch items for the next pass:** the `delivered` predicate in each adapter is a linear scan of the queue folder; `appendMemoryEntry` tolerates two racing appends leaving one line over the bound by design.

## Dimension Expansion Map

- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Swept directions: none
- Remaining frontier: none, the frontier drained with three answered nodes
- Frontier proposals admitted: one. F-2-009 was proposed in iteration 1 from the evidence that every chat adapter reaches the roster with the actor its link recorded, and it was reviewed to completion over iterations 9-12.

## 9. Search Ledger

- `searchCoverage`: required bug classes for this run were the frontier nodes' own questions; all three are answered, so `deferred` and `blocked` are empty and `graphCoverageMode` is `graph` (389 seed nodes, 380 seed edges plus per-iteration coverage projections).
- `candidateCoverage`: every configured dimension is covered in every node; no required bug class is uncovered.
- `searchDebt`: **0** at the stop. The two frontier rows that carried debt at init were lifted when their nodes answered.
- `ruledOutCandidates`: 15 directions were ruled out across the run with the code that refuted each, recorded per iteration (for example the choice-word answer, the run-id traversal, the memory-cap retry, the lockout reset, the vault file default, the `--mono` flag).
- `cleanSearchProof`: the three terminal gates are the proof at the stop (evidence all-findings-cited, scope all-findings-in-scope, coverage coverage-complete), each with its digest in the `deep_review.terminal_gates_recorded` event.

## 10. Audit Appendix

**Convergence summary**

| Iteration | Node | Dimension | Findings | P0/P1/P2 |
|---|---|---|---|---|
| 1 | F-1-003 | correctness | 2 | 0/0/2 |
| 2 | F-1-008 | correctness | 12 | 0/0/12 |
| 3 | F-1-003 | security | 0 | 0/0/0 |
| 4 | F-1-008 | security | 0 | 0/0/0 |
| 5 | F-1-003 | traceability | 1 | 0/0/1 |
| 6 | F-1-003 | maintainability | 2 | 0/0/2 |
| 7 | F-1-008 | traceability | 0 | 0/0/0 |
| 8 | F-1-008 | maintainability | 1 | 0/0/1 |
| 9 | F-2-009 | correctness | 0 | 0/0/0 |
| 10 | F-2-009 | security | 0 | 0/0/0 |
| 11 | F-2-009 | traceability | 0 | 0/0/0 |
| 12 | F-2-009 | maintainability | 1 | 0/0/1 |

Stop: `converged` / `all_dimensions_clean`, weighted stop score 0.45, graph decision `STOP_ALLOWED` with all five graph signals at 1.0, no blocked gates, frontier drained (3 answered, 0 open or active).

**Coverage summary:** correctness, security, traceability and maintainability each covered on all three nodes; the dimension-coverage gate passed; coverage age satisfied.

**Ruled-out claims (15):** recorded in each iteration's `## Ruled Out` and as `ruled_out` delta rows; each names the code that refuted it.

**Sources reviewed:** 12 iteration narratives with their deltas (`iterations/iteration-001.md` through `iteration-012.md`, `deltas/iter-001.jsonl` through `iter-012.jsonl`), the findings registry, the strategy, the dashboard, and the state log rebuilt from the ledger by the append gateway.

**Cross-reference appendix**

- Core Protocols: `spec_code` pass, `checklist_evidence` notApplicable.
- Overlay Protocols: `feature_catalog_code` partial (one row, R2-P2-004), `playbook_capability` fail by absence of four scenarios, `skill_agent` notApplicable, `agent_cross_runtime` notApplicable.
