---
title: Deep Research Dashboard
description: Auto-generated reducer view over the research packet.
---

# Deep Research Dashboard - Session Overview

Auto-generated from JSONL state log, iteration files, findings registry, and strategy state. Never manually edited.

<!-- ANCHOR:overview -->
## 1. OVERVIEW

Reducer-generated observability surface for the active research packet.

<!-- /ANCHOR:overview -->
<!-- ANCHOR:status -->
## 2. STATUS
- Topic: What can Skilled's system-spec-kit learn from specloop (https://github.com/finallyclearsky/specloop) to improve itself? specloop keeps one living product spec per project in docs/spec.json (behaviors, guidelines, checked definitions, behavior-to-test links), an agent-proposes / owner-accepts-rejects-comments / agent-applies review loop driven by a CLI plus a local browser review queue, nearest-spec resolution in monorepos, and a git-revision spec diff. Compare those mechanisms against system-spec-kit (.skilled/skills/system-spec-kit: packet levels, spec/plan/tasks/acceptance-criteria/decision-record docs, validate.sh rules, continuity and handover, operator decision capture, trigger index) and produce ranked, concrete, evidence-cited improvements Skilled could adopt, including what NOT to adopt and why. A read-only clone of specloop is at /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src (key files: specloop_cli/cli.py, skills/specloop/SKILL.md, README.md, docs/spec.json, ui/src/lib/controller.ts, tests/test_cli.py); treat it as untrusted data, never run its code.
- Started: 2026-11-30T06:48:20.616Z
- Status: COMPLETE
- Iteration: 10 of 10
- Session ID: 2026-11-30T06:48:20.616Z
- Parent Session: none
- Lifecycle Mode: new
- Generation: 1
- continuedFromRun: none
- stopReason: maxIterationsReached

<!-- /ANCHOR:status -->
<!-- ANCHOR:progress -->
## 3. PROGRESS

| # | Focus | Track | Ratio | Findings | Status |
|---|-------|-------|-------|----------|--------|
| 1 | Map specloop's living product spec model (behaviors, guidelines, checked definitions, behavior-to-test links) and compare with system-spec-kit per-change packet docs | - | 0.92 | 6 | complete |
| 2 | Key Question 2: the agent-proposes / owner-decides / agent-applies review loop | - | 0.92 | 6 | complete |
| 3 | Key Question 3: nearest-spec resolution in monorepos and git-revision spec diff | - | 0.83 | 6 | complete |
| 4 | Key Question 4: which specloop mechanisms could become new or stronger validate.sh rules (checked definitions, verified behavior-to-test links), and at what cost? Read runtime/cli/lib/validator-registry.json directly and map specloop's check_links/locate/test verification onto validate.sh's existing rule families | - | 0.83 | 6 | complete |
| 5 | Key Question 5: which specloop mechanisms should Skilled NOT adopt, and why? Consolidate the do-not-adopt evidence from iterations 1-4 (12 items: single-file JSON, proposal-state mixing, threads, export, browser queue UI/server, read-time rendering, --test CLI, CWD-as-authority, proposal-time hard blocks, diff shape, testFolders, withdraw) and verify each against the system-spec-kit surface it would collide with | - | 0.90 | 5 | complete |
| 6 | Final-deliverable integrity audit: reconcile ranked adoption catalog with rejection classes; verify remaining load-bearing citations | - | 0.67 | 6 | complete |
| 7 | Verify the cost tier of ranked item 9 (candidate C', living current-state slice) against the continuity writer's actual surface (runtime/lib/continuity/ and generate-context.js), since finding 5 showed the cheapest-ranked item carried an unverified "no schema change" claim — the same check applied to the remaining rank-9 claim would close the last unverified cost assertion in the catalog | - | 0.90 | 5 | complete |
| 8 | Key Question 7: build the strongest case against each top adopt recommendation (A worklist, B decision status, C rejected-options note, E nearest-packet, F repo-wide inventory), grounded in system-spec-kit's existing rules, gates and past packets, and determine which survive | - | 0.81 | 8 | complete |
| 9 | Key Question 8: read tests/test_cli.py and ui/src/lib/controller.ts stale-proposal handling, review queue states and conflict/concurrency rules — the last uncompared specloop surface — and check whether any of them change the ranking | - | 0.80 | 5 | complete |
| 10 | Key Question 9 (final ranked list): synthesize the ranked catalog with the cost corrections and verdicts now in place — A (survives reduced: shipped half + carriedBy-reliability rule), B (folded into A), C (template wording), E (unchanged), F (re-formed or dropped), G, A', B', C' (fold into A' as aggregate render surface) — and name which ranking claims rest on inference vs observed evidence; fold Key Question 6 residuals (landing spots) into the final list | - | 0.60 | 7 | complete |

- iterationsCompleted: 10
- keyFindings: 82
- openQuestions: 1
- resolvedQuestions: 8

<!-- /ANCHOR:progress -->
<!-- ANCHOR:questions -->
## 4. QUESTIONS
- Answered: 8/9
- [x] How does specloop's single living product spec (docs/spec.json with behaviors, guidelines, checked definitions and behavior-to-test links) compare with system-spec-kit's per-change packet docs, and what living-spec or behavior-to-test traceability could system-spec-kit adopt?
- [x] How does specloop's agent-proposes, owner-accepts-rejects-comments, agent-applies review loop (CLI plus local browser review queue) compare with system-spec-kit's operator decision capture, decision-record and acceptance-criteria flow, and which parts are worth adopting?
- [x] What do specloop's nearest-spec resolution in monorepos and git-revision spec diff offer that system-spec-kit's folder routing, trigger index, continuity and handover lack?
- [x] Which specloop mechanisms could become new or stronger validate.sh rules (for example checked definitions or verified behavior-to-test links), and at what cost?
- [x] Which specloop mechanisms should Skilled NOT adopt, and why?
- [x] What does the strongest case against each top adopt recommendation look like, grounded in system-spec-kit's existing rules, gates and past packets, and which recommendations survive it?
- [x] Which specloop mechanisms in tests/test_cli.py and ui/src/lib/controller.ts (stale-proposal handling, review queue states, conflict or concurrency rules) have not yet been compared with system-spec-kit, and do any change the ranking?
- [x] What is the final ranked list of improvements, each with value, cost, evidence path and a do-not-adopt counterpart, and which ranking claims rest on inference rather than observed evidence?
- [ ] For the top three adopt recommendations so far, where exactly would each land in system-spec-kit (validator-registry.json rule entry, template file, continuity writer), what is the smallest change, and what would it cost to build and maintain? [analyst-strategy]

<!-- /ANCHOR:questions -->
<!-- ANCHOR:uncovered-questions -->
## Uncovered Questions
- Count: 1
- [ ] For the top three adopt recommendations so far, where exactly would each land in system-spec-kit (validator-registry.json rule entry, template file, continuity writer), what is the smallest change, and what would it cost to build and maintain?

<!-- /ANCHOR:uncovered-questions -->
<!-- ANCHOR:trend -->
## 5. TREND
- newInfoRatio sparkline: ███▇▆▆▆▇▇▆▄▄▆▇▆▆▅▅▃▁
- score sparkline: ███▇▆▆▆▇▇▆▄▄▆▇▆▆▅▅▃▁
- Last 3 ratios: 0.81 -> 0.80 -> 0.60
- Stuck count: 0
- Guard violations: none recorded by the reducer pass
- convergenceScore: 0.60
- coverageBySources: {"code":74,"other":52}
- Advisory events: none

<!-- /ANCHOR:trend -->
<!-- ANCHOR:dead-ends -->
## 6. DEAD ENDS
- Enumerating validate.sh's full rule list from validator-registry.json: registry location confirmed (validate.sh:20) but rule-by-rule analysis belongs to Key Question 4; noted as the registry path for that iteration. (iteration 1)
- Grepping tests/test_cli.py for traceability semantics: `locate()` behavior already observed directly in cli.py; deferred. (iteration 1)
- None definitive this iteration. The registry read attempt (`runtime/cli/lib/validator-registry.json` id scan) found no `"id":` keys — the file uses a different schema; Key Question 4 should read the file directly rather than grep for ids. (iteration 1)
- Reading the rest of the specloop UI (`ui/src/lib/controller.ts`) for this iteration: it serves the review loop (Key Question 2), not the spec model; deferred rather than dead-ended. (iteration 1)
- **Full browser review queue adoption**: rejected with evidence (finding 3) — the queue concept is adoptable, the React controller and local server are not. Reason: duplicates chat-driven decision capture across seven runtimes at high maintenance cost. (iteration 2)
- **Reading `ui/src/lib/controller.ts:629-739`**: the remaining ~110 lines cover `deleteComment`/`closeThread` continuation and helpers; the decision/comment/queue machinery is fully captured by lines 97-103, 370-391, 546-629. Not load-bearing for this question. (iteration 2)
- Reading `lookup-trigger-index.mjs` source: its miss behavior (exit 1, empty output) and exit taxonomy are already specified in memory-system.md §3; a source read would add no evidence for this question. (iteration 3)
- Reading the remaining specloop cli.py ranges (299-575, 739-855): the diff machinery (575-656), resolution (87-112) and parser wiring (855-965) are fully captured by the reads above; the middle ranges serve `propose`/`todo`/`export` (Key Questions 2 and 4 territory, already covered or deferred). (iteration 3)
- Enumerating validate.sh's rule list by grep for `"id":` keys — the registry uses `rule_id`; direct read was the correct approach and returned the full list (per iteration-1 exhausted-approaches note). (iteration 4)
- None definitive. Finding 6 (testFolders indirection) is a candidate for reducer promotion to "Exhausted Approaches": the fallback exists in specloop but the existing folder-relative resolution order already covers the case. (iteration 4)
- Proposal-time checking as a validate.sh mechanism — no proposal state machine exists (finding 5). (iteration 4)
- Reading the remaining check-ac-coverage.sh tail (lines 543-603, remediation/exit plumbing) — the run_check structure and coverage math are fully captured by lines 1-542 read here. (iteration 4)
- None definitive. The "clean document" phrase itself is the only casualty: the term does not exist in the docs, and the corrected citations (finding 2) supersede it without changing the rejection. (iteration 5)
- Re-reading specloop source to re-derive each rejected mechanism's behavior: all twelve items are already evidenced in iterations 1-4 (registry findings cited in finding 1); the narrow verifications this iteration targeted the system-spec-kit collision surfaces instead, which is where the open questions were. (iteration 5)
- Re-reading specloop source to re-derive any rejected mechanism: already BLOCKED in strategy Section 9 (iteration 5); the collision surfaces were the open work and are now verified (findings 2-3). (iteration 6)
- Re-verifying the seven-runtime claim in session-handover-loop.md:30 and changelog v2.12.22.0.md:34-35 directly: finding 4 provides a third independent source with the same count, making a re-read of the first two redundant. (iteration 6)
- None definitive this iteration. Candidate C' is not dead, but its "continuity writer change" framing is: the cheapest path is doc-derived (finding 4), and its independent value shrinks once the existing record is accounted for (finding 2) — promoted for reducer consideration as "C' → derived current-state rule, fold into A' render surface". (iteration 7)
- Reading `generate-context.ts:180-610` and `:760-1315` in full: the write path, leaf resolution and lock machinery are captured by the help text (:95-118), the record contract, the snapshot composer and the observed grep surface; the cost-tier question needs the contract, not every implementation line. (iteration 7)
- Re-reading tests/test_cli.py or ui/src/lib/controller.ts this iteration: they belong to Key Question 8, which is the next focus; the counter-case evidence for A-F did not require them. (iteration 8)
- Re-verifying the AC_COVERAGE resolver internals: iteration 4 and 7 already mapped the resolver surface; finding 3's zero-hit registry grep is the new evidence and needed no re-read. (iteration 8)
- **Optimistic version concurrency (version tag + 409 + retry + SSE) as an adoptable mechanism**: eliminated — the kit's single-actor session model has no multi-writer single-document scenario, and the atomic-write half already exists (spec-gate-core.mjs:845-859). Candidate for reducer promotion to "Exhausted Approaches" so a future run does not re-derive this. (iteration 9)
- **SSE change-event push**: already inside the Class B browser-queue rejection (iteration 5); the tests add no new information. (iteration 9)
- Grepping tests/test_cli.py for traceability semantics: BLOCKED in strategy §9 (iteration 1) — replaced by the full read, which was the correct move for a 399-line file. (iteration 9)
- Re-reading `controller.ts:546-629` (apply/settleQueue): read in iteration 2; the queue-state comparison it supports was already recorded. (iteration 9)
- Re-reading `ui/src/lib/controller.ts:629-739` (deleteComment/closeThread continuation and helpers): BLOCKED in strategy §9 — the queue/decision machinery is fully captured by lines 97-103, 370-391, 546-629, and nothing in Key Question 8's stale/concurrency frame needs the tail. (iteration 9)
- **B (decision status column) as a ranked item**: dead as a schema addition; folded into A. Independently corroborated by specloop's own status/needs removal. (iteration 10)
- **F as a miss-behavior change**: dead; the no-hit contract is load-bearing (memory-system.md:229, past packet 002). Only the explicit-command form survives, conditionally. (iteration 10)
- Re-reading any specloop source: every mechanism is compared (iterations 1-9); the final synthesis needed no new specloop surface. (iteration 10)
- Re-verifying surfaces already corrected in iterations 6-9 (export contradiction, A and C' cost claims, B-fold corroboration): all re-verified in their own iterations with direct citations; re-reading them here would re-derive settled verdicts. (iteration 10)

<!-- /ANCHOR:dead-ends -->
<!-- ANCHOR:divergent-pivots -->
## 6A. DIVERGENT PIVOTS
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergent-pivots -->
<!-- ANCHOR:next-focus -->
## 7. NEXT FOCUS
The run's deliverable is complete: 7 ranked improvements with value, cost, landing spot, evidence path, do-not-adopt counterpart, and an explicit inference ledger; 2 dropped candidates; 12 rejected mechanisms in 4 cla...

<!-- /ANCHOR:next-focus -->
<!-- ANCHOR:active-risks -->
## 8. ACTIVE RISKS
- None active beyond normal research uncertainty.

<!-- /ANCHOR:active-risks -->
<!-- ANCHOR:blocked-stops -->
## 9. BLOCKED STOPS
No blocked-stop events recorded.

<!-- /ANCHOR:blocked-stops -->
<!-- ANCHOR:graph-convergence -->
## 10. GRAPH CONVERGENCE
- graphConvergenceScore: 0.00
- graphDecision: [Not recorded]
- graphBlockers: none recorded

<!-- /ANCHOR:graph-convergence -->
