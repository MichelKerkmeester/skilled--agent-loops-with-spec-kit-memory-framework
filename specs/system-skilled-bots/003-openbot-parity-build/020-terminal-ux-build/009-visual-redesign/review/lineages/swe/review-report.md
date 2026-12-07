# Review Report — 009-visual-redesign (lineage: swe)

## 1. Executive Summary

- Overall verdict: **PASS**
- hasAdvisories: **true** (9 active P2 findings)
- P0/P1/P2 counts the verdict used: **0 / 0 / 9**
- Self-check outcomes: the adversarial self-check confirmed **zero** P0/P1 findings — no adjudication rows were required. All 9 P2 severities were re-derived under the escalate-severity recovery iteration (iteration 9) and held at P2.
- Review scope summary: design-package review of `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign` — spec.md, plan.md, tasks.md, research.md, acceptance-criteria.md, decision-record.md, evidence/, design/ (58 frame files + 25 before PNGs + build pipeline), and read-only verification against `.skilled/crates/bots-tui` and `specs/system-skilled-bots/context/orca-main`.
- Operator review focus: "Review the terminal redesign design package before the operator approves it. Cover: (1) every VR row is buildable against the bots-tui crate as it is, with the reads, files, tests and key limits it names; (2) the 53 target frames in design/mockups (read the .txt and open the PNGs) agree with visual-spec.md rules, sizes and each other, and with the freshly recaptured before shots; (3) Orca fidelity and citations against specs/system-skilled-bots/context/orca-main (MIT, read only), lifted parts named for THIRD_PARTY_NOTICES; (4) the Orca mobile terminal: grids, key bytes, taps, keyboard, visibility; (5) sibling collisions + 020-parent decisions; (6) acceptance/goal criteria that can fail for the wrong reason; (7) Claude-Code-shape fidelity and no Anthropic marks."

CONVERGENCE REPORT
------------------
Stop reason: stuckRecovery
Total iterations: 9
Provisional verdict: PASS
hasAdvisories: true

Active findings at convergence:
  P0: 0    P1: 0    P2: 9

Dimension coverage: 4 / 4 (100%)
  Correctness:     covered
  Security:        covered
  Traceability:    covered
  Maintainability: covered

Required protocols covered: true (2/2: spec_code, checklist_evidence — both pass)
Stabilization passes: 4 (iterations 5, 7, 8, 9 produced zero new findings)

Composite Convergence Score: 0.75 / 0.60 threshold (last convergence_evaluated, iteration 9)
  coverageRatio:               0.00 (graph-side; see Audit Appendix note)
  evidenceDensityRatio:        1.00
  findingStabilityRatio:       1.00
  hotspotSaturationRatio:      1.00
  noveltyRatio:                0.00
  p0ResolutionRate:            1.00

Legal-stop gates (terminal-gates.cjs):
  evidence:   PASS (all-findings-cited)
  scope:      PASS (all-findings-in-scope)
  coverage:   PASS (coverage-complete)
  failed_required_gate_ids: []

Stop path: iteration-9 graph decision STOP_BLOCKED; stuck detector tripped (stuckCount 2 ≥ threshold 2). deep_review.recovery_started appended (seq 27, event-abcbb852); recovery iteration (escalate_severity_review, target correctness) found only verified-true claims and no P0/P1. All dimensions covered → legal exit to synthesis per the recovery contract.

## 2. Planning Trigger

`/speckit:plan` is **not required** to unblock this packet — the verdict is PASS and all open findings are advisory P2 doc-drift/precision items. A follow-up remediation pass may fold them into the packet's own Phase-1b update (which already exists as planned work and resolves R3-P2-007 by design).

```json
{
  "Planning Packet": {
    "triggered": false,
    "verdict": "PASS",
    "hasAdvisories": true,
    "activeFindings": ["R1-P2-001","R1-P2-002","R1-P2-003","R1-P2-004","R1-P2-005","R2-P2-006","R3-P2-007","R4-P2-008","R6-P2-009"],
    "remediationWorkstreams": ["doc-drift-shas","traceability-forward-refs","coverage-gaps","precision-fixes"],
    "specSeed": ["reconcile before-set provenance sha in limitations", "add REQ-016 verify binding", "amend spec:272 OSC claim to name the OSC 7501 responder"],
    "planSeed": ["update stale shas in plan.md/limitations", "allowlist build.py path fields", "append Phase-1b parent-registration row"],
    "findingClasses": "UNKNOWN",
    "affectedSurfacesSeed": "UNKNOWN",
    "fixCompletenessRequired": false
  }
}
```

## 3. Active Finding Registry

| ID | Sev | Dimension | File:line | Finding | Disposition |
|----|-----|-----------|-----------|---------|-------------|
| R1-P2-001 | P2 | correctness | plan.md:42 | Definition-of-Ready pin is a stale base sha (`5642c84f779`; live base `ce58a78e8d9`) | advisory — update sha |
| R1-P2-002 | P2 | correctness | tasks.md:36 | Crate-gate harness path is machine-local (`$L` suite-lock); gate only runnable on coordinator checkout | advisory — document machine-local requirement |
| R1-P2-003 | P2 | correctness | tasks.md T114 vs spec §16 | Task numbering diverges from mandated build order (VR-14 lands after VR-13 by id); wave row tasks.md:122 binds spec order, so execution is safe | advisory — cosmetic |
| R1-P2-004 | P2 | correctness | implementation-summary limitations | Before-set provenance names `5fef2225ede`; the packet's before PNGs are byte-identical to the `f34615e45da` retake | advisory — update sha |
| R1-P2-005 | P2 | correctness | tasks.md T-rows | Two completed tasks carry a stale REQ-005 verify count (53 vs 58 frames) | advisory — update counts |
| R2-P2-006 | P2 | security | design/mockups/build.py | Frame `id`/`name`/`before` go into `os.path.join` unvalidated — traversal-shaped write if frame input is ever machine-generated | advisory — add allowlist |
| R3-P2-007 | P2 | traceability | spec.md:103, decision-record.md | D-row/spec citations of Q075–Q078 and ninth-child parent registration are forward references pending Phase 1b (by design, named in spec:103) | advisory — resolves on Phase 1b |
| R4-P2-008 | P2 | correctness | spec.md REQ-016 | REQ-016 (Orca notices section) has no task verify line or CHK row; T101 implements it under REQ-008's tag; only AC-016 backstops | advisory — add verify binding |
| R6-P2-009 | P2 | correctness | visual-spec.md:272 | "the only OSC handler it registers is 52" misses the OSC 7501 responder wired via terminal-init.ts (`attachProgramStatusQueryReplies`, query-reply.ts:69+). Design conclusion holds — bots-tui writes only OSC 2 | advisory — amend claim |

## 4. Remediation Workstreams

- **W1 doc-drift-shas** (R1-P2-001, R1-P2-004, R1-P2-005): sweep plan.md/tasks.md/implementation-summary.md for stale shas and frame counts; update to `ce58a78e8d9` base / `f34615e45da` before-set / 58 frames.
- **W2 traceability-forward-refs** (R3-P2-007): lands automatically with Phase 1b's parent-registration and decision-record Q075–Q078 rows.
- **W3 coverage-gaps** (R4-P2-008): add REQ-016 to T101's verify tag or a CHK row.
- **W4 precision-fixes** (R2-P2-006, R6-P2-009): allowlist frame path fields in build.py; amend visual-spec.md:272 to acknowledge the OSC 7501 responder.
- **W5 machine-locality** (R1-P2-002): document that CHK-006's suite lock requires the coordinator checkout.

## 5. Spec Seed

- Amend visual-spec.md §11 OSC claim: Orca registers OSC 52 *and* an OSC 7501 program-status responder (terminal-init.ts → query-reply.ts:69); bots-tui's design remains correct because it emits only OSC 2.
- Add REQ-016 to the verify surface (T101 verify list or CHK-0NN row).
- Reconcile limitations prose with `captures/before/run-meta.txt` (Head: `f34615e45da`).
- Update Definition-of-Ready pin to `ce58a78e8d9` and the two stale REQ-005 "53" counts to 58.

## 6. Plan Seed

- `sweep-shas`: update plan.md:42, limitation text, REQ-005 verify counts.
- `build-py-allowlist`: validate frame `id`/`name`/`before` against `^[A-Za-z0-9._-]+$` before path join.
- `req-016-verify`: extend T101's REQ list or add CHK row.
- `phase-1b-rows`: parent shared-files row for 009 + decision-record Q075–Q078 (already planned Phase 1b work).

## 7. Traceability Status

Required core protocols (2/2 executed, 2/2 pass):

| Protocol | Status | Evidence |
|----------|--------|----------|
| spec_code | pass | `git show` verifies fs_09 added at merge `5fef2225ede` and absent at base; state.rs:974 Activity-gating and state.rs:3023 cursor-None-Enter verified; all 10 cited shas resolve to git objects |
| checklist_evidence | pass | zero Anthropic marks in any rendered `.txt`/`.ans`; frame role letters decode to spec roles exactly (`t5`=`38;5;16;48;5;153` = "16 on 153 indexed tier" per visual-spec:76; `w`=`#be8104` working hue per v2-6) |

AC_COVERAGE: **advisory** — REQ-016 lacks a task/CHK verify binding (R4-P2-008); AC-016 backstops it. 9/9 remaining REQ rows have coverage. Unresolved drift: none beyond the findings above.

## Resource Map Coverage Gate

- `Entries touched`: resource-map emitted at `review/lineages/swe/resource-map.md`; frame/build/crate paths iterated over in applied reports are on the map.
- `Entries not touched`: packet docs not read in depth (none load-bearing beyond findings) — labeled `expected-by-scope`.
- `Implementation paths absent from resource-map`: none observed.

## 8. Deferred Items

- All 9 P2 findings are advisory follow-ups; none block the verdict or the packet's own Phase 1b.
- Graph-side `dimensionCoverage` instrumentation: seeded coverage graph carried SLICE/FILE nodes only, so the graph convergence signal read 0% while ledger coverage was 4/4 — an instrumentation gap in this runner's graph upsert, not a review gap. Recorded in Audit Appendix; follow-up: upsert DIMENSION nodes with COVERS edges on future swe runs.

## Dimension Expansion Map

- divergence.started/completed/failed/overrides: all empty — no divergent pivots ran on this lineage.
- saturatedDirections: none recorded.
- Council artifact references: none.
- selected review directions: correctness → security → traceability → maintainability → frames-vs-spec → orca-mobile → siblings → acceptance-gates → recovery/escalate-severity.
- remaining frontier: none (all four dimensions covered; recovery pass exhausted).

## 9. Search Ledger

- searchCoverage: no required bug classes (empty).
- candidateCoverage / ruledOutCandidates / cleanSearchProof: empty.
- searchDebt: none. hasSearchDebt: false.
- 29 ruled-out hypotheses are recorded in the iteration deltas (`ruled_out` rows) rather than the search ledger.

## 10. Audit Appendix

- Convergence summary: stop reason `stuckRecovery` after 9/10 iterations; last composite score 0.75; stuck detector fired at two consecutive zero-new-finding iterations (7–8); recovery iteration 9 (escalate_severity_review) re-verified all load-bearing premises with git-object and code-path evidence and found no P0/P1 — legal exit per the recovery contract.
- Coverage summary: 4/4 dimensions; 2/2 required protocols pass; 58/58 frames id↔name↔size matched to the spec M-table; 25/25 before PNGs byte-identical to the retake set; 53/53 Orca citations resolve in-range.
- Ruled-out claims (29 total, recorded in deltas/): VR-14 lastRun premise verified true then ruled out as a finding (bot-row shape differs); M29 `▀`-band hex pairs are mascot pixel-art, not tile drift; "three items" review.md row is historical (v3-17 added the fourth); Enter-no-cursor, Activity gating, Tab-free, fs_09 merge, no Anthropic marks — all verified true premises.
- Sources reviewed: packet docs (spec/plan/tasks/research/AC/decision-record/evidence/limitations/implementation-summary/goal), 58 frame `.txt` + sampled `.ans`/PNG renders, design/mockups/build.py + render_sfmono.py, `.skilled/crates/bots-tui` (theme.rs, state.rs, keys.rs, app.rs, cli.rs, model.rs, pty_smoke.rs, tests), orca-main (mouse-input-encoding.ts, terminal-init.ts, query-reply.ts, state.rs), research/claude-code-shapes.md, sibling specs 020.001–008 + 020 parent.
- Instrumentation note: graph-convergence `dimensionCoverage` read 0 throughout (DIMENSION nodes were never upserted); ledger/reducer coverage (4/4) is the authoritative signal used by this report and the terminal gates.

Review verdict: PASS
