# Review Report — fanout-glm-1796339596530-y6lz3k

Lineage `glm` of the cycle-01 fan-out over the system-skilled-bots bots CLI front door and its runtime logic.

## 1. Executive Summary

- Overall verdict: **FAIL**
- hasAdvisories: false
- P0/P1/P2 counts: **0 / 0 / 4** — these are the counts the verdict used, read from the lineage findings registry (`deep-review-findings-registry.json`) after the final reducer pass.
- The verdict is FAIL with zero P0/P1 findings because two required quality gates were still failing at the terminal stop: `scope` (one open finding's primary file is the governing packet doc, outside the six declared review-scope files) and `coverage` (the dimension coverage completed on the final iteration, so the stabilization age is 0). Per the verdict contract, a required gate still failing at the stop forces FAIL regardless of finding severities. The gate results were computed by `terminal-gates.cjs` at the stop and recorded in the lineage state log (`deep_review.terminal_gates_recorded`, stopReason `maxIterationsReached`).
- Self-check outcomes: no active P0/P1 findings existed at any iteration, so the adversarial self-check had nothing to adjudicate and changed nothing (empty adjudication list).
- Review scope summary: six files — `.skilled/bin/bots.cjs`, runtime/lib `request-queue.ts`, `request-drain.ts`, `request-record.ts`, `first-run-setup.ts`, `setup-steps.ts` — across the correctness, security, traceability and maintainability dimensions over three iterations.
- Operator review focus: "Defects in the bots CLI and the runtime logic it calls: verb and option parsing in bots.cjs, the per-verb lazy module loading and the empty-drain fast path added this week, exit codes per outcome, request enqueue, claim and drain, and the first-run setup steps with their undo records. Report only defects you can tie to a file and line: wrong behavior, a missed error path, a race, a refusal that is silent or misleading, or a test that does not prove what it claims. Do not report style."

## 2. Planning Trigger

`/speckit:plan` is **required** for the remediation of the findings below, with one precondition: the governing packet (`specs/system-skilled-bots/004-continuous-improvement`) is an unfilled scaffold (finding GLM-I3-P2-004), so the packet's requirements and acceptance criteria must be authored before — or together with — planning the fixes.

```json
{
  "Planning Packet": {
    "triggered": true,
    "verdict": "FAIL",
    "hasAdvisories": false,
    "activeFindings": [
      "GLM-I1-P2-001",
      "GLM-I1-P2-002",
      "GLM-I3-P2-003",
      "GLM-I3-P2-004"
    ],
    "remediationWorkstreams": [
      "Normalize the malformed-request drain line's requestId to the bare id used by every other drain line (GLM-I1-P2-001)",
      "Split checkEnqueue's arity refusal into messages that name the real problem (GLM-I1-P2-002)",
      "Replace the channel-busy message-prefix coupling with a typed error cause (GLM-I3-P2-003)",
      "Author the governing packet's requirements and acceptance criteria before planning the fixes above (GLM-I3-P2-004)"
    ],
    "specSeed": [
      "The packet's spec.md, acceptance-criteria.md and tasks.md are template placeholders (REQ/AC cells unfilled, AC-001 Unmet); author them against the shipped bots CLI behavior this review verified",
      "The continuity packet_pointer names 'scaffold/004-continuous-improvement' while the folder is specs/system-skilled-bots/004-continuous-improvement"
    ],
    "planSeed": [
      "Fix request-drain.ts:384 to push name.replace(/\\.json$/, '') for the malformed line, matching lines 363 and 374",
      "Give checkEnqueue (bots.cjs:404) distinct refusals for 'needs a bot id' vs 'takes one bot id' (extra positionals)",
      "Introduce a typed cause (error.code or a lock-error class) on channel.ts:523 and match it in setup-steps.ts:258",
      "Fill the packet's REQ/AC rows so review findings have acceptance criteria to attach to"
    ],
    "findingClasses": {
      "GLM-I1-P2-001": "instance-only",
      "GLM-I1-P2-002": "instance-only",
      "GLM-I3-P2-003": "class-of-bug",
      "GLM-I3-P2-004": "cross-consumer"
    },
    "affectedSurfacesSeed": [
      "bots drain stdout parsing + bots status quarantine grouping (GLM-I1-P2-001)",
      "bots enqueue CLI refusal path (GLM-I1-P2-002)",
      "bots setup concurrent-run refusal path + channel lock messaging (GLM-I3-P2-003)",
      "speckit planning flow for this packet; review-to-remediation handoff (GLM-I3-P2-004)"
    ],
    "fixCompletenessRequired": true
  }
}
```

## 3. Active Finding Registry

| ID | Severity | Title | Dimension | File:line | Evidence | Impact | Fix recommendation | Disposition | findingClass | scopeProof | affectedSurfaceHints |
|----|----------|-------|-----------|-----------|----------|--------|--------------------|-------------|--------------|------------|----------------------|
| GLM-I1-P2-001 | P2 | Malformed-request drain line keeps the `.json` suffix in its requestId | correctness | .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts:384 | lines 363/374 strip the suffix, 384 alone keeps it; request-queue.ts:535 strips for quarantine grouping | One malformed entry carries two different names across `bots drain` stdout and `bots status` quarantine grouping; scripts joining them find no match | Push `name.replace(/\.json$/, '')` at 384 | open | instance-only | single push site; stripped at both sibling sites | bots drain stdout parsing; bots status quarantine grouping |
| GLM-I1-P2-002 | P2 | `enqueue` refuses extra positionals with a misleading "needs a bot id" message | correctness | .skilled/bin/bots.cjs:404 | one arity branch collapses both wrong-arity shapes into one message | `bots enqueue mybot -- --source cron` refuses naming the wrong problem, sending diagnosis after the id | Split the refusal: no id vs too many ids | open | instance-only | exactly one arity branch (bots.cjs:397-410) | bots enqueue CLI refusal path |
| GLM-I3-P2-003 | P2 | Setup lock refusal classified by matching another module's error message text | maintainability | .skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts:258 | producer builds prose at channel.ts:523; consumer matches with startsWith | A reword of the lock message silently converts the `setup-busy` refusal into an unhandled error path | Type the cause (error.code or lock-error class) on both sides | open | class-of-bug | one producer, one prose-matching consumer (grep of runtime/lib) | bots setup concurrent-run refusal path; channel lock messaging |
| GLM-I3-P2-004 | P2 | Governing spec packet is an unfilled scaffold, so review outcomes have no acceptance criteria to attach to | traceability | specs/system-skilled-bots/004-continuous-improvement/spec.md:83 | REQ/AC cells are `[YOUR_VALUE_HERE: …]` placeholders; AC-001 Unmet with no verification; `completion_pct: 0` | Remediation from this review has no testable requirement or acceptance row to land on; packet cannot close per its own rule | Author the packet's requirements and acceptance criteria; fix the continuity packet_pointer | open | cross-consumer | every governing doc in the packet is template text; no requirement names a reviewed file | speckit planning flow; review-to-remediation handoff |

## 4. Remediation Workstreams

1. **P0 first:** none.
2. **P1 next:** none.
3. **P2 advisories (advisory, non-blocking individually — the FAIL comes from the terminal gates):**
   - Packet-first workstream: author the governing packet's requirements/acceptance criteria (GLM-I3-P2-004), because the other three fixes need acceptance rows to land evidence on.
   - Drain-line id normalization (GLM-I1-P2-001) — one-line change plus a parsing test.
   - Enqueue refusal split (GLM-I1-P2-002) — message-only change plus CLI refusal tests.
   - Typed lock-error cause (GLM-I3-P2-003) — small cross-module change; keep the `setup-busy` refusal contract.

## 5. Spec Seed

- The packet governs the continuous-improvement loop for system-skilled-bots but its spec.md/acceptance-criteria.md/tasks.md/implementation-summary.md are all scaffold placeholders; author them against the shipped CLI behavior this review verified (parse/exit-code tables, queue invariants, setup undo records).
- The acceptance checklist must cover at least: drain line id format, enqueue refusal messages, setup-busy refusal robustness.
- Continuity metadata: `packet_pointer` names `scaffold/004-continuous-improvement`; the real folder is `specs/system-skilled-bots/004-continuous-improvement`.

## 6. Plan Seed

- Starter tasks for `/speckit:plan`:
  1. Author REQ/AC rows in the packet (unblocks everything else).
  2. request-drain.ts:384 — strip `.json` in the malformed line's requestId; add a drain-output test asserting the bare id.
  3. bots.cjs:404 — split the enqueue arity refusal into two messages; add CLI refusal tests for `enqueue bot extra` and `enqueue bot -- --opt x`.
  4. setup-steps.ts:258 + channel.ts:523 — introduce a typed lock-busy cause; keep the `setup-busy` refusal reason and its lock-file detail; add a concurrent-setup test.
  5. Re-run a focused review pass over the changed hunks after remediation.

## 7. Traceability Status

- Core protocols:
  - `spec_code` — **notApplicable** (applicable: false): the governing spec holds no filled requirement naming the reviewed target, so there is no spec claim to align. Evidence: specs/system-skilled-bots/004-continuous-improvement/spec.md:36, spec.md:83. The gap itself is finding GLM-I3-P2-004.
  - `checklist_evidence` — **notApplicable** (applicable: false): the acceptance checklist holds one placeholder row (AC-001, Unmet, no verification content). Evidence: acceptance-criteria.md:56, acceptance-criteria.md:82.
- Overlay protocols: `skill_agent`, `agent_cross_runtime`, `feature_catalog_code`, `playbook_capability` — not run; the declared review target contains no skill, agent-mirror, catalog or playbook surface, and no packet doc names one.
- Unresolved drift: the governing packet is an empty scaffold while the reviewed code is shipped implementation (finding GLM-I3-P2-004).
- AC_COVERAGE: exempt — the review target is a file list, not a spec folder.

## 8. Deferred Items

- The unreviewed remainder of bots.cjs within the declared scope: statusVerb internals beyond the module-load guard, activityVerb, runsVerb, routinesVerb, refreshVerb, inboxVerb, rememberVerb, the channel and intake verb bodies, scheduleVerb internals, and the screen/ui path. Iteration 3's budget could not cover them; they are the recommended scope of any successor review pass.
- `pruneSeenMarkers` and the seen-marker retention policy were read but not exercised against a real marker corpus.
- No registry `frontier` object exists (default depth mode); no frontier follow-ups to list.

## Dimension Expansion Map

- Completed pivots: 0; failed pivots: 0; audited overrides: 0.
- Swept: none recorded; pivot lineage: none yet; remaining frontier: none recorded.
- Breadth record only; it does not alter the verdict, the registry, or the self-check results above.

## 9. Search Ledger

- No v2 search-depth state was captured (the run carried no review-depth v2 contract), so: *No search-depth state captured (legacy v1 record)*.
- hasSearchDebt: false. Ruled-out candidates recorded in the strategy and deltas: fast-path state-root mismatch, claim double-dispatch race, intake low-port contract, setup child guard, grant-id traversal, FileUndo path escape, secret argv exposure, forged target.path redirect, SETUP_EXIT/EXIT_CODES drift.

## 10. Audit Appendix

- Convergence summary: three passes; the graph decision was STOP_BLOCKED on uncovered dimensions through pass 3 (expected — coverage completed on the final iteration); the stop decision was CONTINUE at every pass; stopPolicy `max-iterations` reached the cap; `stuckCount` reached 1 by pass 3 (two trailing low-ratio iterations), below the stuck threshold of 2.
- Coverage summary: correctness (iteration 1), security (iteration 2), traceability + maintainability (iteration 3) — 4/4 dimensions; core protocols recorded as notApplicable with evidence.
- Ruled-out claims: see §9 and the strategy's Ruled Out section; every claim carries its disproving citation.
- Sources reviewed: the six scope files (line-cited in iterations/iteration-001..003.md), plus packet docs and state-root.ts/channel.ts as context evidence for named call sites.

### Core Protocols

| Protocol | Status | Evidence |
|----------|--------|----------|
| `spec_code` | notApplicable | spec.md:36, spec.md:83 (unfilled scaffold; no requirement names the target) |
| `checklist_evidence` | notApplicable | acceptance-criteria.md:56, :82 (single placeholder row, Unmet) |

### Overlay Protocols

| Protocol | Status | Notes |
|----------|--------|-------|
| `skill_agent` | pending | no skill surface inside the declared file scope |
| `agent_cross_runtime` | pending | not run; no mirror inside declared scope |
| `feature_catalog_code` | pending | not run; no catalog in scope |
| `playbook_capability` | pending | not run; no playbook in scope |

---

Stop reason: **maxIterationsReached** (iteration cap 3). Terminal gate results at the stop: evidence pass, scope fail (`findings-out-of-scope`), coverage fail (`coverage-too-young`).
