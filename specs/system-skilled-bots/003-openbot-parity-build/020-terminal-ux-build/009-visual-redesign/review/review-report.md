# Deep Review Report: 009-visual-redesign, design version 3

Fan-out review of the design package at `1abef0280c0`, generation 2, two lineages, synthesized on 2026-12-03 from `review/deep-review-findings-registry.json` as `fanout-merge.cjs` wrote it. The lineage folders under `review/lineages/` and the archive under `review-archive/20261202T223715Z` are kept as the runner left them.

## 1. Executive Summary

- **Overall verdict: FAIL.** `review-verdict.cjs` returned `FAIL` from the merged counts, because the `coverage` gate of lineage luna was still failing at its terminal stop. No P0 is open.
- **hasAdvisories:** false.
- **Counts the verdict used:** P0 0, P1 7, P2 11, search debt 3, failed gate `coverage`. These are the merged lineage counts, bound by the merge and passed to the verdict as the YAML's fan-out branch names.
- **Lineages:**

| Lineage | Executor | Iterations | Stop | Lineage verdict | Findings |
|---------|----------|-----------|------|-----------------|----------|
| luna | cli-codex `gpt-6-luna`, max, fast | 10 of 10 | maxIterationsReached | FAIL, `coverage` gate failing | 0 P0, 7 P1, 2 P2 |
| swe | cli-devin `swe-2-max` | 9 of 10 | stuckRecovery, after its own terminal gates passed at iteration 9 | PASS | 0 P0, 0 P1, 9 P2 |

- **The swe lineage counts as completed.** It stopped one pass early on its own convergence: its iteration 9 wrote `terminal_gates` with every gate passing and `synthesis_complete` with PASS. The runner records the early stop as a stop-policy failure (`orchestration-summary.json`, failure class `exit`, exit code 0), so the merge marks its nine findings `_untrusted` and lists the lineage under `untrusted_lineages`. The merge keeps them in `openFindings`, and this report counts and answers every one of them. The coordinator decided not to rerun swe, because a rerun starts the lineage from scratch after archiving it and would replace nine passes that found nothing new.
- **Self-check outcomes.** The adversarial self-check re-read all seven P1 against the files at `1abef0280c0` and confirmed each at P1. It downgraded none and called none a false positive, so it records no adjudication pair. On a fan-out root the merged counts stay the authority.
- **Review scope:** the whole spec folder, with the 58 frames, the crate sources the rows name, the Orca tree at pin `5c723d9c7a6f` and the sibling and parent specs as integration context. Four dimensions, all covered by both lineages.
- **Operator review focus:** Review the terminal redesign design package before the operator approves it. Cover: (1) every VR row is buildable against the bots-tui crate as it is, with the reads, files, tests and key limits it names; (2) the 58 target frames in design/mockups (read the .txt and open the PNGs) agree with visual-spec.md rules, sizes and each other; (3) the conversation text, approval, composer, status and footer read like Claude Code (research/claude-code-shapes.md) with Orca's sidebar, and nothing copies an Anthropic mark; (4) Orca citations against specs/system-skilled-bots/context/orca-main (MIT), lifted parts named for THIRD_PARTY_NOTICES; (5) the Orca phone terminal: grids, key bytes, taps, keyboard; (6) collisions with siblings 001 to 008 of 020 and the parent decisions; (7) acceptance rows and goal criteria can fail. No code is built yet, so judge the plan, not missing code.

## 2. Planning Trigger

`/speckit:plan` is not required. Every finding is a design-document or acceptance-oracle fix inside this unit, and one fix round answers all of them (section 4). The verdict is FAIL at the review commit. The fix round lands in a later commit that no review has read yet.

```json
{
  "planningPacket": true,
  "triggered": false,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": {"P0": 0, "P1": 7, "P2": 11},
  "remediationWorkstreams": [
    {"id": "WS-1", "severity": "P1", "title": "Make the acceptance oracles fail when their requirement fails", "findings": ["R9-P1-001", "R1-P1-001", "R3-P1-002", "R10-P1-001", "R9-P1-002", "R3-P1-001"]},
    {"id": "WS-2", "severity": "P1", "title": "Decide the approve guard of OX-06", "findings": ["R2-P1-001"]},
    {"id": "WS-3", "severity": "P2", "title": "Notices, key rail and task coverage", "findings": ["R2-P2-001", "R8-P2-001", "R4-P2-008"]},
    {"id": "WS-4", "severity": "P2", "title": "Doc drift and forward references", "findings": ["R3-P2-007", "R6-P2-009", "R1-P2-003", "R1-P2-004", "R1-P2-002", "R1-P2-001", "R1-P2-005"]},
    {"id": "WS-5", "severity": "P2", "title": "Harden the mockup build", "findings": ["R2-P2-006"]}
  ],
  "specSeed": ["AC-003, AC-005, AC-006, AC-016, AC-017 and AC-020 checks that fail on the cases the findings name", "REQ-022 and AC-022 for the Phase 1b parent amendments", "DV-42 for the approve guard"],
  "planSeed": ["Apply the fix sheet per file", "Add build.py --check and the field allowlist", "Re-render the changed frames and refresh compare.html"],
  "findingClasses": ["correctness", "traceability", "security", "UNKNOWN"],
  "affectedSurfacesSeed": ["acceptance-criteria.md", "spec.md", "tasks.md", "plan.md", "goal.md", "implementation-summary.md", "design/visual-spec.md", "design/mockups/build.py", ".skilled/crates/bots-tui/src/state.rs (read only)"],
  "fixCompletenessRequired": true,
  "untrustedLineages": ["swe"],
  "notes": "findingClass is null in the registry for the swe findings and three luna findings, so the class list carries UNKNOWN for them"
}
```

## 3. Active Finding Registry

Disposition is what the fix round at the next commit did. Every finding was checked against the files before it was fixed.

| ID | Sev | Title | Dimension | File:line | Evidence checked | Fix | Disposition |
|----|-----|-------|-----------|-----------|------------------|-----|-------------|
| R9-P1-001 | P1 | AC-003 does not prove the required render output | correctness | `acceptance-criteria.md:68` | True: the cell counts 58 `.ans` and 58 `.png` names only | `build.py --check` rebuilds every `.ans` and `.txt` in memory, compares them with the files and checks each PNG is cols x 18 by rows x 36. AC-003 and REQ-003 require `checked=58 stale=0` | Fixed |
| R1-P1-001 | P1 | AC-005 can clear without checking the build-row conditions | correctness | `acceptance-criteria.md:70` | True: it counts 19 row heads | AC-005 also requires a `vr_NN_` name in each test-bearing row, VR-18 `DECLINED` and no `vr_19_` | Fixed |
| R3-P1-002 | P1 | AC-006 does not prove the operator approval | traceability | `acceptance-criteria.md:71` | True: `tail -n 1` sees only the marker | The approval record gains an `Answer` row. AC-006 and REQ-006 require its Q id to exist in the 003 decision record before the `Met` line counts | Fixed |
| R10-P1-001 | P1 | AC-017 can pass with one VR-15 test | correctness | `acceptance-criteria.md:82` | True: `ct vr_15_` passes on any one test | AC-017 runs each of the three named tests | Fixed |
| R9-P1-002 | P1 | AC-020 can pass without a real-phone check | correctness | `acceptance-criteria.md:85` | True: it counts a line prefix anywhere | AC-020, REQ-020 and the goal read the line under `### Gates` in the form device, portrait grid, landscape grid, result. T021 states the form | Fixed |
| R3-P1-001 | P1 | Phase 1b parent updates are absent from the completion oracle | traceability | `spec.md:168` | True: no row checks the parent phase map, PD-1, the 002 wait, row 20 or Q075 to Q078 | REQ-022 and AC-022 check each, the goal gains a criterion and T009 names it | Fixed |
| R2-P1-001 | P1 | VR-10 omits the guard against approving an unseen question | security | `.skilled/crates/bots-tui/src/state.rs:3004` | True: the `ApproveOnce` arm checks no visibility, while `Pick` checks `row_shown`. OX-06 assigned a guard to VR-10 and no row carried it | The guard changes what `y` does, and this unit changes no behaviour (spec.md, Out of Scope). DV-42 and section 11.3 name it as the fifth item for 020.001, VR-10 says so, and the operator may fold it into VR-10 at the approval | Carried to 020.001 and the operator's approval |
| R2-P2-001 | P2 | AC-016 does not verify the MIT permission notice | security | `acceptance-criteria.md:81` | True | AC-016 and REQ-016 also require `Permission is hereby granted` inside the Orca section | Fixed |
| R8-P2-001 | P2 | VR-16 omits the Ctrl+L redraw | correctness | `spec.md:137` | True: section 11.3 lists `Ctrl L` as the redraw and VR-16 does not feed `0c` | `0c` added to VR-16, plan.md and T116 | Fixed |
| R2-P2-006 | P2 | build.py uses frame fields as path parts with no allowlist | security | `design/mockups/build.py:363` | True: `id`, `name` and `before` reach `os.path.join` unchecked | `parse_fields` refuses an id, name or before outside a fixed pattern | Fixed |
| R3-P2-007 | P2 | Q075 to Q078 are cited before they exist, with no marker | traceability | `spec.md:40` | True: `rg '^### Q07[5-8]'` finds nothing in the 003 decision record | spec.md states under its Decisions that the Q ids point forward until Phase 1b, and AC-022 checks them | Fixed |
| R4-P2-008 | P2 | REQ-016 has no owning task check | correctness | `tasks.md:78` | True | T101's Verify runs the REQ-016 checks | Fixed |
| R6-P2-009 | P2 | Section 11.1 says 52 is the only OSC handler, missing 7501 | correctness | `design/visual-spec.md:272` | True: `query-reply.ts:69-79` answers OSC 7501 and `terminal-init.ts:57` attaches it | Reworded with both citations | Fixed |
| R1-P2-003 | P2 | Task order differs from the build order with no marker | correctness | `tasks.md:85` | True | One line before T101 gives the build order by task id | Fixed |
| R1-P2-004 | P2 | The before-set provenance in the limitations names a stale sha | correctness | `implementation-summary.md:160` | True: all 25 `design/mockups/before/` PNGs are byte-identical to `captures/before/emulated/`, whose `run-meta.txt` reads `f34615e45da` | Limitation 1 names `f34615e45da` | Fixed |
| R1-P2-002 | P2 | The suite-lock path is machine-local and `$L` is never used | correctness | `tasks.md:36` | True: `$L` is defined in two helper blocks and used nowhere | AC-012 runs the crate suite through `bash "$L"` and says the lock is the build machine's, outside the repository. The path stays machine-local, because the unit brief fixes it there | Fixed |
| R1-P2-001 | P2 | The Definition of Ready pins a stale base | correctness | `plan.md:42` | True: the summary records `Base: ce58a78e8d9` | plan.md names `ce58a78e8d9` | Fixed |
| R1-P2-005 | P2 | Two done tasks carry the old REQ-005 count | correctness | `tasks.md:60` | True: T004 and T014 say `18`, the check prints `19` | Both say `18` with the note that VR-19 made it `19` | Fixed |

Untrusted mark: R2-P2-006, R3-P2-007, R4-P2-008, R6-P2-009, R1-P2-003, R1-P2-004, R1-P2-002, R1-P2-001 and R1-P2-005 came from swe only and carry `_untrusted` in the merged registry because of the runner status above. Each was checked against the files as true and answered like the rest.

## 4. Remediation Workstreams

1. **P1, WS-1:** acceptance oracles (six findings). Done in the fix round.
2. **P1, WS-2:** the approve guard. Carried as DV-42: it is a key-behaviour change, owned by 020.001 or by the operator's approval of VR-10.
3. **P2 advisories:** WS-3 notices, key rail and task coverage. WS-4 doc drift and forward references. WS-5 build hardening. All done in the fix round.

The same round also answers the eight P2 and the list of what is left over in the Fable 5.2 medium re-read (`.skilled/skills/.state/openbot-build/review-020-009-v3-r2.md`). Its rows are `v3r2-1` to `v3r2-8` and `v3r2-left` in `evidence/review.md`.

## 5. Spec Seed

- AC-003, AC-005, AC-006, AC-012, AC-016, AC-017 and AC-020 hold the stronger checks, mirrored in REQ-003 to REQ-020 of spec.md.
- REQ-022 and AC-022 check the Phase 1b parent amendments.
- DV-42 to DV-46 record the approve guard, the turn facts, the paths, the Routines detail and the folded ask.

## 6. Plan Seed

- Run the fix sheet per file, one worker per file.
- Add the allowlist and `--check` to `build.py`, then rebuild and confirm the unchanged frames come out byte-identical.
- Re-read the fix round in a narrow review before the operator's approval.

## 7. Traceability Status

Core protocols, merged from the lineages:

| Protocol | Status | Evidence | Drift left after the fix round |
|----------|--------|----------|--------------------------------|
| `checklist_evidence` | fail (hard), luna | AC-003, AC-005, AC-006, AC-016, AC-017 and AC-020 proof gaps (`acceptance-criteria.md:68-85`) | None. Each row now fails on the case its finding names |
| `spec_code` | partial (hard), luna | VR-15 names three tests while AC-017 checked one, and the test bodies are not built | The three tests are checked one by one. The bodies are Phase 3 work |

swe recorded both protocols as pass at iteration 3 (`lineages/swe/iterations/iteration-003.md:66-67`). The merge keeps the strongest restriction, so the merged status is luna's.

Overlay protocols: none applied.

`AC_COVERAGE`: advisory-shortfall. The packet is in its design phase, every acceptance row reads `Unmet` by design until Phase 3, and the signal does not change the verdict.

Resource maps: the fan-out root emits none. Each lineage wrote its own, at `review/lineages/luna/resource-map.md` and `review/lineages/swe/resource-map.md`.

## 8. Deferred Items

- **Search debt SL-010** (`phone_byte_action_mismatch`, blocked): the routing of the phone's bytes in `src/event.rs` was outside the bound scope. VR-16's pseudo-terminal test proves it in Phase 3.
- **Search debt SL-023** (`frame_text_raster_mismatch`, blocked): the renderer and the generated rasters were outside luna's scope. `build.py --check` now proves the text and the PNG size of all 58 frames. The pixels follow from one deterministic renderer: a rebuild of the 26 unchanged frames came out byte-identical.
- **Search debt SL-019** (`status_payload_field_provenance`, blocked): luna could not see the status producer. swe confirmed the fixture's `lastRun` holds `dispatchedAt`, `exitReason` and `exitClass` (`lineages/swe/iterations/iteration-001.md`, Confirmed-Clean), and the Fable re-read cites `runtime/lib/status.ts:126`.
- **Carried by the Fable re-read:** the footer keeps two rows of key hints until 020.001, the approval opens with no chosen reply and the light band waits for 005. The 256-colour light mark measures 4.36 against the 4.5 of its truecolor pair, which the re-read did not chase.
- No registry `frontier` object exists, so no frontier node is listed.

## Dimension Expansion Map

Both lineages report empty `divergence` state: no saturated direction, no pivot, no override and no remaining frontier. Breadth came from the four canonical dimensions in each lineage.

## 9. Search Ledger

- **Required bug classes:** `acceptance_oracle_gap`, `approval_visibility_guard`, `brand_copy_boundary`, `conversation_shape_drift`, `cross_packet_decision_collision`, `frame_text_raster_mismatch`, `phone_byte_action_mismatch`, `source_citation_drift` and `third_party_license_notice`.
- **Covered:** `acceptance_oracle_gap`, `acceptance_render_provenance`, `approval_visibility_guard`, `brand_copy_boundary`, `conversation_shape_alignment`, `cross_packet_decision_collision`, `phone_action_test_coverage`, `phone_check_oracle_content`, `phone_grid_layout`, `phone_grid_test_coverage_oracle`, `source_citation_drift` and `third_party_license_notice`.
- **Ruled out:** `brand_copy_boundary`, `capture_harness_order`, `missing_ox_citation`, `phone_key_map_scope_collision` and `stale_orca_source_path`.
- **Deferred:** `conversation_shape_drift` and `phone_byte_action_mismatch`.
- **Blocked:** `frame_text_raster_mismatch`, `phone_byte_action_mismatch` and `status_payload_field_provenance`.
- **hasSearchDebt:** true, three entries (section 8). The verdict counts them. A P1 and the failed gate already make it FAIL, so the debt alone does not decide it.
- **Graph coverage mode:** `graphless_fallback`.
- **Ruled-out candidates:** 18 in luna (SL-002, SL-007, SL-008, SL-014, SL-015, SL-017, SL-018, SL-020 to SL-022, SL-024 to SL-030 and SL-032), among them a clean brand scan of the frames, every Orca path at the pin and the phone frame grids.

## 10. Audit Appendix

- **Convergence:** luna ran its full 10 passes and stopped on its cap, with a convergence score of 0.86. swe converged at 1.0 and stopped itself at pass 9. 19 passes in all.
- **Coverage:** correctness, security, traceability and maintainability, each covered in both lineages.
- **Ruled-out claims from swe:** the `lastRun` premise of VR-14 is true, routine `LastRun` fields are live, `build.py` escapes every value it puts in HTML and runs the renderer with list arguments, and the pty shim quotes its paths.
- **Timestamp anomaly:** luna's state log holds one row with the placeholder `TIMESTAMP_PLACEHOLDER` (`orchestration-summary.json`). It does not change a count.
- **Sources reviewed:** the spec folder at `1abef0280c0`, the crate `src/` and `tests/`, the runtime files the rows cite and the Orca tree at pin `5c723d9c7a6f`.

### Core Protocols

`checklist_evidence` and `spec_code`, as in section 7.

### Overlay Protocols

None.
