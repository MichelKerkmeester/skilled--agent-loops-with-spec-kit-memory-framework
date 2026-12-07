# Deep Review Report — Visual Redesign (Lineage luna)

## 1. Executive Summary
- Overall verdict: FAIL.
- hasAdvisories: false.
- P0/P1/P2 counts used by the verdict: 0/7/2.
- Stop reason: maxIterationsReached after 10 iterations; convergence was telemetry only.
- Self-check outcomes: all seven active P1 findings were re-read and confirmed at P1:
  - R1-P1-001: Confirmed P1: the only check is a row-header count; it does not assert row fields or the VR-18/19 exceptions.
  - R2-P1-001: Confirmed P1: the optionless ApproveOnce branch has no visible-row check. The possible out-of-bound event-router guard would not resolve the VR-10 plan mismatch.
  - R3-P1-001: Confirmed P1: the target schedules parent and track edits in Phase 1b, while local completion criteria do not require them.
  - R3-P1-002: Confirmed P1: the approval requirement names an operator answer and Q row; AC-006 reads only the final marker.
  - R9-P1-001: Confirmed P1: build.py and human review are counterevidence, but the acceptance command still checks only file counts.
  - R9-P1-002: Confirmed P1: T021's operator instructions require device/grid/result; the acceptance command accepts any matching prefix.
  - R10-P1-001: Confirmed P1: a comprehensive single test is possible, but the acceptance threshold cannot distinguish it from only one of the three named VR-15 tests.
- Review scope: plan review of the 58-path pre-bound target; no build or test suite was run because implementation is not part of this design-review phase.
- Coverage limits: generated frame TXT/PNG files, the renderer implementation, mobile key routing, and live-device behavior were outside the declared review scope.
- Operator review focus (verbatim): Review the terminal redesign design package before the operator approves it. Cover: (1) every VR row is buildable against the bots-tui crate as it is, with the reads, files, tests and key limits it names; (2) the 58 target frames in design/mockups (read the .txt and open the PNGs) agree with visual-spec.md rules, sizes and each other; (3) the conversation text, approval, composer, status and footer read like Claude Code (research/claude-code-shapes.md) with Orca's sidebar, and nothing copies an Anthropic mark; (4) Orca citations against specs/system-skilled-bots/context/orca-main (MIT), lifted parts named for THIRD_PARTY_NOTICES; (5) the Orca phone terminal: grids, key bytes, taps, keyboard; (6) collisions with siblings 001 to 008 of 020 and the parent decisions; (7) acceptance rows and goal criteria can fail. No code is built yet, so judge the plan, not missing code.
- Terminal gates:
- evidence: pass — all-findings-cited (digest 94c73169956f195283ce761c1f990ef1995c70e9056de3e316f92810bfc1c5da).
- scope: pass — all-findings-in-scope (digest f40843b983a0e44b2afa49d1cfcbd1c8b93cf9ba0839363824e19e452985309d).
- coverage: fail — traceability-incomplete (digest dc8a9bfb0bc22820e43d3a14267c5c9863e1f4a60d4fdbcf47ed8ad478e32d64).
- The failed required coverage gate makes this verdict FAIL even though no active P0 is open.

## 2. Planning Trigger
- /speckit:plan is required because the verdict is FAIL.
- Planning Packet:
```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "activeFindings": [
    {
      "id": "R1-P1-001",
      "severity": "P1",
      "title": "AC-005 can clear without checking the stated build-row conditions",
      "dimension": "correctness",
      "file": "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70",
      "evidenceRefs": [
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:197",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:138",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:139",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:140"
      ],
      "case": "19 row headers remain while row details or the VR-18 decline status are missing; AC-005 still prints 19.",
      "disposition": "active",
      "findingClass": "correctness",
      "scopeProof": "The acceptance check, governing requirement, and affected VR rows are inside the declared target.",
      "affectedSurfaceHints": [
        "acceptance closure",
        "VR row completeness",
        "test-bearing row set",
        "declined VR-18",
        "file-only VR-19"
      ]
    },
    {
      "id": "R10-P1-001",
      "severity": "P1",
      "title": "AC-017 can pass with only one VR-15 test",
      "dimension": "correctness",
      "file": "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:82",
      "evidenceRefs": [
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:82",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:136",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:209",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:92",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:288",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:293"
      ],
      "case": "Only vr_15_portrait_keeps_the_selected_row_in_the_bottom_rows exists and passes while the landscape and resize tests are absent; ct vr_15_ still finds one test and AC-017 passes.",
      "disposition": "active",
      "findingClass": "correctness",
      "scopeProof": "AC-017, REQ-017, the VR-15 test list, the task verifier, and the phone-grid rules are in the pre-bound target.",
      "affectedSurfaceHints": [
        "AC-017",
        "REQ-017",
        "VR-15",
        "portrait bottom 16 rows",
        "landscape 92x12",
        "resize redraw",
        "phone grid tests"
      ]
    },
    {
      "id": "R2-P1-001",
      "severity": "P1",
      "title": "VR-10 omits the known guard against approving an unseen question",
      "dimension": "security",
      "file": ".skilled/crates/bots-tui/src/state.rs:3004",
      "evidenceRefs": [
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:109",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:131",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:240",
        ".skilled/crates/bots-tui/src/state.rs:3004",
        ".skilled/crates/bots-tui/src/state.rs:3010",
        ".skilled/crates/bots-tui/src/view/overlay.rs:177"
      ],
      "case": "A five-line approval question at the 24x8 floor exceeds the visible panel rows; dispatching ApproveOnce before the last line appears still creates the answer because the branch has no visibility guard.",
      "disposition": "active",
      "findingClass": "security",
      "scopeProof": "OX-06, the VR-10 requirement, terminal-floor rules, and the existing answer handler are all in the declared review target; the Orca license/source checkout is supporting context only.",
      "affectedSurfaceHints": [
        "approval overlay",
        "optionless approval action",
        "24x8 floor",
        "phone use",
        "VR-10",
        "answer-flow tests"
      ]
    },
    {
      "id": "R3-P1-001",
      "severity": "P1",
      "title": "Phase 1b parent updates are absent from the completion oracle",
      "dimension": "traceability",
      "file": "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168",
      "evidenceRefs": [
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:169",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:48",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:66",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:72",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:80",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:86",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:106",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md:50",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md:75"
      ],
      "case": "Every local acceptance row is marked Met and strict validation passes, but the parent still lists only children 001–008 and keeps 020.002 first; the new child has no authoritative place in the phase order.",
      "disposition": "active",
      "findingClass": "traceability",
      "scopeProof": "The planned parent edits and local closure gates are in the target; parent goal/spec and decision rows are named integration context.",
      "affectedSurfaceHints": [
        "phase map",
        "child binding",
        "PD-1 crate order",
        "002 wait",
        "shared-file ownership",
        "Q075–Q078",
        "Phase 3 gate"
      ]
    },
    {
      "id": "R3-P1-002",
      "severity": "P1",
      "title": "AC-006 does not prove the operator approval it requires",
      "dimension": "traceability",
      "file": "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:71",
      "evidenceRefs": [
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:71",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:198",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:53",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:169"
      ],
      "case": "The coordinator changes the final line to `| **Approved** | Met |` without an operator answer or Q row; AC-006 still passes because `tail -n 1` sees only the marker.",
      "disposition": "active",
      "findingClass": "traceability",
      "scopeProof": "AC-006, REQ-006, D8, and the planned decision-record updates are all target packet requirements.",
      "affectedSurfaceHints": [
        "AskUserQuestion handoff",
        "visual-spec approval row",
        "Q075–Q078",
        "Phase 3 entry gate"
      ]
    },
    {
      "id": "R9-P1-001",
      "severity": "P1",
      "title": "AC-003 does not prove the required render output",
      "dimension": "correctness",
      "file": "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:68",
      "evidenceRefs": [
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:68",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:195",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:412",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:69",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:68",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:59",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/plan.md:62"
      ],
      "case": "The folder contains 58 ANSI files and 58 old or manually substituted PNGs with incorrect content or dimensions; AC-003 still passes because it only counts filenames.",
      "disposition": "active",
      "findingClass": "correctness",
      "scopeProof": "AC-003, REQ-003, the visual-spec render contract, and the goal's mockup comparison check are all within the pre-bound target; the renderer implementation and generated raster files are excluded.",
      "affectedSurfaceHints": [
        "AC-003",
        "REQ-003",
        "58 rendered mockups",
        "operator approval",
        "SF Mono Medium 15",
        "frame pixel dimensions"
      ]
    },
    {
      "id": "R9-P1-002",
      "severity": "P1",
      "title": "AC-020 can pass without a real-phone check",
      "dimension": "correctness",
      "file": "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:85",
      "evidenceRefs": [
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:85",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:212",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:72",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:97",
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/plan.md:164"
      ],
      "case": "A draft contains the line Phone check: pending outside the Gates section with no device, grid, or result; the prefix count is 1 and both the acceptance and goal checks pass.",
      "disposition": "active",
      "findingClass": "correctness",
      "scopeProof": "AC-020, REQ-020, the goal criterion, and T021's operator phone-check instructions are in the pre-bound target.",
      "affectedSurfaceHints": [
        "AC-020",
        "REQ-020",
        "T021",
        "real-phone review",
        "device and grid evidence",
        "operator release gate"
      ]
    },
    {
      "id": "R2-P2-001",
      "severity": "P2",
      "title": "AC-016 does not verify the Orca MIT permission notice",
      "dimension": "security",
      "file": "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:81",
      "evidenceRefs": [
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:81"
      ],
      "case": "The Orca notice contains its heading and Copyright (c) 2026 Lovecast Inc. but omits the MIT permission notice; both current AC-016 grep checks pass.",
      "disposition": "active",
      "findingClass": "security",
      "scopeProof": "AC-016 and REQ-016 are inside the target; the MIT license and notice-file convention are explicitly named integration evidence for this design.",
      "affectedSurfaceHints": [
        "AC-016",
        "REQ-016",
        "VR-01",
        "Orca section in THIRD_PARTY_NOTICES.md"
      ]
    },
    {
      "id": "R8-P2-001",
      "severity": "P2",
      "title": "VR-16 omits the named Ctrl+L redraw action",
      "dimension": "correctness",
      "file": "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137",
      "evidenceRefs": [
        "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137"
      ],
      "case": "An implementation that drops or misroutes Ctrl+L can still pass the listed VR-16 sequences because the planned byte matrix never asserts the redraw action.",
      "disposition": "active",
      "findingClass": "correctness",
      "scopeProof": "The action matrix, VR-16 planned byte list, and REQ-018 are all within the target packet; no input-router path is needed to establish that the planned test case is absent.",
      "affectedSurfaceHints": [
        "VR-16",
        "REQ-018",
        "phone key-rail test",
        "Ctrl+L redraw"
      ]
    }
  ],
  "remediationWorkstreams": [
    {
      "id": "WS-01",
      "priority": "P1",
      "title": "Make acceptance checks prove the complete visual and phone-grid artifacts",
      "findingIds": [
        "R1-P1-001",
        "R9-P1-001",
        "R10-P1-001"
      ],
      "actions": [
        "Check VR row fields and exception semantics rather than counting row headers.",
        "Tie each mockup PNG to the current frame and verify the specified renderer settings and pixel dimensions.",
        "Require the complete VR-15 portrait, landscape, and resize case set or an equivalent assertion matrix."
      ]
    },
    {
      "id": "WS-02",
      "priority": "P1",
      "title": "Make operator approval and real-phone evidence explicit closure gates",
      "findingIds": [
        "R3-P1-002",
        "R9-P1-002"
      ],
      "actions": [
        "Require the operator answer and its Q-row record before the visual approval marker can be Met.",
        "Require a non-pending Phone check entry under Gates with device, grid, and result."
      ]
    },
    {
      "id": "WS-03",
      "priority": "P1",
      "title": "Reconcile the safety assignment and parent phase closure",
      "findingIds": [
        "R2-P1-001",
        "R3-P1-001"
      ],
      "actions": [
        "Resolve the OX-06 approval guard against VR-10's behavior-change exclusion and assign an owned acceptance check.",
        "Make local closure prove the Phase 1b parent/track edits and decisions that bind 009 before 020.002."
      ]
    },
    {
      "id": "WS-04",
      "priority": "P2",
      "title": "Close the notice and phone-key advisories",
      "findingIds": [
        "R2-P2-001",
        "R8-P2-001"
      ],
      "actions": [
        "Check that the Orca notice carries the MIT permission text as well as its heading and copyright.",
        "Add the named Ctrl+L redraw action to the VR-16 exact-byte case list."
      ]
    }
  ],
  "specSeed": [
    "Update acceptance-criteria.md so AC-003, AC-005, AC-006, AC-017, and AC-020 test the evidence stated in their Given/When/Then clauses.",
    "Reconcile the VR-10 OX-06 responsibility with the no-behavior-change boundary and make the owning check explicit.",
    "Add local completion evidence for the 020 parent and track Phase 1b edits before Phase 3 opens.",
    "Add the Orca MIT permission text and the Ctrl+L case to the existing notice and VR-16 contracts."
  ],
  "planSeed": [
    "Add executable checks for row contents, current frame-to-PNG provenance, per-frame PNG dimensions, all required VR-15 cases, operator approval evidence, and real-phone results.",
    "Schedule and verify the parent/track Phase 1b updates and Q075–Q078 before Phase 3.",
    "Reconcile OX-06 with VR-10's scope and assign a test-bearing owner.",
    "Update the Orca notice and VR-16 key-sequence plan, then rerun the relevant gates."
  ],
  "findingClasses": [
    "correctness",
    "security",
    "traceability"
  ],
  "affectedSurfacesSeed": [
    "002 wait",
    "24x8 floor",
    "58 rendered mockups",
    "AC-003",
    "AC-016",
    "AC-017",
    "AC-020",
    "AskUserQuestion handoff",
    "Ctrl+L redraw",
    "Orca section in THIRD_PARTY_NOTICES.md",
    "PD-1 crate order",
    "Phase 3 entry gate",
    "Phase 3 gate",
    "Q075–Q078",
    "REQ-003",
    "REQ-016",
    "REQ-017",
    "REQ-018",
    "REQ-020",
    "SF Mono Medium 15",
    "T021",
    "VR row completeness",
    "VR-01",
    "VR-10",
    "VR-15",
    "VR-16",
    "acceptance closure",
    "answer-flow tests",
    "approval overlay",
    "child binding",
    "declined VR-18",
    "device and grid evidence",
    "file-only VR-19",
    "frame pixel dimensions",
    "landscape 92x12",
    "operator approval",
    "operator release gate",
    "optionless approval action",
    "phase map",
    "phone grid tests",
    "phone key-rail test",
    "phone use",
    "portrait bottom 16 rows",
    "real-phone review",
    "resize redraw",
    "shared-file ownership",
    "test-bearing row set",
    "visual-spec approval row"
  ],
  "fixCompletenessRequired": true
}
```

## 3. Active Finding Registry
### P0 Findings
None.
### P1 Findings
### R1-P1-001 — P1 — AC-005 can clear without checking the stated build-row conditions
- Dimension: correctness.
- File: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70.
- Evidence: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:197; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:138; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:139; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:140.
- Impact / case: 19 row headers remain while row details or the VR-18 decline status are missing; AC-005 still prints 19..
- Fix recommendation: UNKNOWN (no structured fix recommendation was captured).
- Disposition: active.
- Finding class: correctness.
- Scope proof: The acceptance check, governing requirement, and affected VR rows are inside the declared target..
- Affected surface hints: acceptance closure; VR row completeness; test-bearing row set; declined VR-18; file-only VR-19.

### R10-P1-001 — P1 — AC-017 can pass with only one VR-15 test
- Dimension: correctness.
- File: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:82.
- Evidence: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:82; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:136; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:209; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:92; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:288; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:293.
- Impact / case: Only vr_15_portrait_keeps_the_selected_row_in_the_bottom_rows exists and passes while the landscape and resize tests are absent; ct vr_15_ still finds one test and AC-017 passes..
- Fix recommendation: UNKNOWN (no structured fix recommendation was captured).
- Disposition: active.
- Finding class: correctness.
- Scope proof: AC-017, REQ-017, the VR-15 test list, the task verifier, and the phone-grid rules are in the pre-bound target..
- Affected surface hints: AC-017; REQ-017; VR-15; portrait bottom 16 rows; landscape 92x12; resize redraw; phone grid tests.

### R2-P1-001 — P1 — VR-10 omits the known guard against approving an unseen question
- Dimension: security.
- File: .skilled/crates/bots-tui/src/state.rs:3004.
- Evidence: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:109; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:131; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:240; .skilled/crates/bots-tui/src/state.rs:3004; .skilled/crates/bots-tui/src/state.rs:3010; .skilled/crates/bots-tui/src/view/overlay.rs:177.
- Impact / case: A five-line approval question at the 24x8 floor exceeds the visible panel rows; dispatching ApproveOnce before the last line appears still creates the answer because the branch has no visibility guard..
- Fix recommendation: UNKNOWN (no structured fix recommendation was captured).
- Disposition: active.
- Finding class: security.
- Scope proof: OX-06, the VR-10 requirement, terminal-floor rules, and the existing answer handler are all in the declared review target; the Orca license/source checkout is supporting context only..
- Affected surface hints: approval overlay; optionless approval action; 24x8 floor; phone use; VR-10; answer-flow tests.

### R3-P1-001 — P1 — Phase 1b parent updates are absent from the completion oracle
- Dimension: traceability.
- File: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168.
- Evidence: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:169; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:48; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:66; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:72; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:80; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:86; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:106; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md:50; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md:75.
- Impact / case: Every local acceptance row is marked Met and strict validation passes, but the parent still lists only children 001–008 and keeps 020.002 first; the new child has no authoritative place in the phase order..
- Fix recommendation: UNKNOWN (no structured fix recommendation was captured).
- Disposition: active.
- Finding class: traceability.
- Scope proof: The planned parent edits and local closure gates are in the target; parent goal/spec and decision rows are named integration context..
- Affected surface hints: phase map; child binding; PD-1 crate order; 002 wait; shared-file ownership; Q075–Q078; Phase 3 gate.

### R3-P1-002 — P1 — AC-006 does not prove the operator approval it requires
- Dimension: traceability.
- File: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:71.
- Evidence: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:71; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:198; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:53; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:169.
- Impact / case: The coordinator changes the final line to `| **Approved** | Met |` without an operator answer or Q row; AC-006 still passes because `tail -n 1` sees only the marker..
- Fix recommendation: UNKNOWN (no structured fix recommendation was captured).
- Disposition: active.
- Finding class: traceability.
- Scope proof: AC-006, REQ-006, D8, and the planned decision-record updates are all target packet requirements..
- Affected surface hints: AskUserQuestion handoff; visual-spec approval row; Q075–Q078; Phase 3 entry gate.

### R9-P1-001 — P1 — AC-003 does not prove the required render output
- Dimension: correctness.
- File: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:68.
- Evidence: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:68; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:195; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:412; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:69; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:68; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:59; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/plan.md:62.
- Impact / case: The folder contains 58 ANSI files and 58 old or manually substituted PNGs with incorrect content or dimensions; AC-003 still passes because it only counts filenames..
- Fix recommendation: UNKNOWN (no structured fix recommendation was captured).
- Disposition: active.
- Finding class: correctness.
- Scope proof: AC-003, REQ-003, the visual-spec render contract, and the goal's mockup comparison check are all within the pre-bound target; the renderer implementation and generated raster files are excluded..
- Affected surface hints: AC-003; REQ-003; 58 rendered mockups; operator approval; SF Mono Medium 15; frame pixel dimensions.

### R9-P1-002 — P1 — AC-020 can pass without a real-phone check
- Dimension: correctness.
- File: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:85.
- Evidence: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:85; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:212; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:72; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:97; specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/plan.md:164.
- Impact / case: A draft contains the line Phone check: pending outside the Gates section with no device, grid, or result; the prefix count is 1 and both the acceptance and goal checks pass..
- Fix recommendation: UNKNOWN (no structured fix recommendation was captured).
- Disposition: active.
- Finding class: correctness.
- Scope proof: AC-020, REQ-020, the goal criterion, and T021's operator phone-check instructions are in the pre-bound target..
- Affected surface hints: AC-020; REQ-020; T021; real-phone review; device and grid evidence; operator release gate.

### P2 Findings
### R2-P2-001 — P2 — AC-016 does not verify the Orca MIT permission notice
- Dimension: security.
- File: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:81.
- Evidence: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:81.
- Impact / case: The Orca notice contains its heading and Copyright (c) 2026 Lovecast Inc. but omits the MIT permission notice; both current AC-016 grep checks pass..
- Fix recommendation: UNKNOWN (no structured fix recommendation was captured).
- Disposition: active.
- Finding class: security.
- Scope proof: AC-016 and REQ-016 are inside the target; the MIT license and notice-file convention are explicitly named integration evidence for this design..
- Affected surface hints: AC-016; REQ-016; VR-01; Orca section in THIRD_PARTY_NOTICES.md.

### R8-P2-001 — P2 — VR-16 omits the named Ctrl+L redraw action
- Dimension: correctness.
- File: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137.
- Evidence: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137.
- Impact / case: An implementation that drops or misroutes Ctrl+L can still pass the listed VR-16 sequences because the planned byte matrix never asserts the redraw action..
- Fix recommendation: UNKNOWN (no structured fix recommendation was captured).
- Disposition: active.
- Finding class: correctness.
- Scope proof: The action matrix, VR-16 planned byte list, and REQ-018 are all within the target packet; no input-router path is needed to establish that the planned test case is absent..
- Affected surface hints: VR-16; REQ-018; phone key-rail test; Ctrl+L redraw.


## 4. Remediation Workstreams
### P0
None.
### P1
- WS-01: Acceptance proof for rows, mockup provenance/dimensions, and complete VR-15 grid tests; findings R1-P1-001, R9-P1-001, R10-P1-001.
- WS-02: Operator approval and real-phone evidence as durable gates; findings R3-P1-002, R9-P1-002.
- WS-03: OX-06 safety ownership and Phase 1b parent closure; findings R2-P1-001, R3-P1-001.
### P2 Advisories
- WS-04: Complete Orca MIT notice and VR-16 Ctrl+L test case; findings R2-P2-001, R8-P2-001.

## 5. Spec Seed
- Update acceptance-criteria.md so AC-003, AC-005, AC-006, AC-017, and AC-020 test the evidence stated in their Given/When/Then clauses.
- Reconcile the VR-10 OX-06 responsibility with the no-behavior-change boundary and make the owning check explicit.
- Add local completion evidence for the 020 parent and track Phase 1b edits before Phase 3 opens.
- Add the Orca MIT permission text and the Ctrl+L case to the existing notice and VR-16 contracts.

## 6. Plan Seed
- Add executable checks for row contents, current frame-to-PNG provenance, per-frame PNG dimensions, all required VR-15 cases, operator approval evidence, and real-phone results.
- Schedule and verify the parent/track Phase 1b updates and Q075–Q078 before Phase 3.
- Reconcile OX-06 with VR-10's scope and assign a test-bearing owner.
- Update the Orca notice and VR-16 key-sequence plan, then rerun the relevant gates.

## 7. Traceability Status
### Core Protocols
- spec_code — partial (hard). VR-15 names portrait, landscape, and resize tests, while AC-017 requires only one matching test; the VR-16 Ctrl+L action is also absent from its named case list. Evidence: spec.md:136-137; acceptance-criteria.md:82-83.
- checklist_evidence — fail (hard). Active proof gaps include AC-003, AC-005, AC-006, AC-016, AC-017, and AC-020. Evidence: acceptance-criteria.md:68,70-71,81-82,85; spec.md:195,197-198,209,212.
### Overlay Protocols
- skill_agent — notApplicable: the review target is a UI redesign plan and does not change a skill or agent contract.
- agent_cross_runtime — notApplicable: no cross-runtime agent behavior is in the reviewed change.
- feature_catalog_code — notApplicable: no feature-catalog surface is in the target.
- playbook_capability — blocked: REQ-013 references a playbook validator, but the playbook package and validator were outside the bound review list.
- AC_COVERAGE — advisory-shortfall: 0/21 acceptance rows are Met; target floor/status details were not available from a strict validation run.

## Resource Map Coverage Gate
- Entries touched: 0 (there are no applied T-*.md reports).
- Entries not touched: .skilled/crates/bots-tui/src/state.rs; the target acceptance-criteria.md; the target spec.md — all expected-by-scope because this packet has not entered implementation.
- Implementation paths absent from resource-map: none (there are no applied reports with target_files).

## 8. Deferred Items
- SL-010: phone byte/action routing — blocked; mobile routing implementation is outside the bound scope.
- SL-019: status-payload lastRun provenance — blocked; the payload producer is outside the bound scope.
- SL-023: frame text/raster agreement — blocked; generated TXT/PNG files and renderer implementation are outside the bound scope.
- Live Orca phone keyboard/tap behavior and operator phone check remain unverified until T021 is performed.

## Dimension Expansion Map
- Saturated directions: [].
- Completed pivots: [].
- Failed pivots: [].
- Audited overrides: [].
- Council artifact references: none recorded.
- Selected review directions: see reducer-owned searchCoverage.covered; no separate pivot-direction selection was recorded.
- Remaining frontier: [].

## 9. Search Ledger
- hasSearchDebt: true; the verdict already includes the three blocked search items.
- searchCoverage:
```json
{
  "requiredBugClasses": [
    "approval_visibility_guard",
    "third_party_license_notice",
    "brand_copy_boundary",
    "source_citation_drift",
    "frame_text_raster_mismatch",
    "phone_byte_action_mismatch",
    "cross_packet_decision_collision",
    "conversation_shape_drift",
    "acceptance_oracle_gap"
  ],
  "covered": [
    "approval_visibility_guard",
    "third_party_license_notice",
    "brand_copy_boundary",
    "source_citation_drift",
    "cross_packet_decision_collision",
    "acceptance_oracle_gap",
    "phone_grid_layout",
    "conversation_shape_alignment",
    "phone_action_test_coverage",
    "acceptance_render_provenance",
    "phone_check_oracle_content",
    "phone_grid_test_coverage_oracle"
  ],
  "ruledOut": [
    "brand_copy_boundary",
    "stale_orca_source_path",
    "missing_ox_citation",
    "phone_key_map_scope_collision",
    "capture_harness_order"
  ],
  "deferred": [
    "conversation_shape_drift",
    "phone_byte_action_mismatch"
  ],
  "blocked": [
    "frame_text_raster_mismatch",
    "phone_byte_action_mismatch",
    "status_payload_field_provenance"
  ],
  "graphCoverageMode": "graphless_fallback"
}
```
- candidateCoverage:
```json
{
  "covered": [
    "acceptance_oracle_gap",
    "acceptance_render_provenance",
    "approval_visibility_guard",
    "brand_copy_boundary",
    "conversation_shape_alignment",
    "cross_packet_decision_collision",
    "phone_action_test_coverage",
    "phone_check_acceptance_oracle",
    "phone_check_oracle_content",
    "phone_grid_layout",
    "phone_grid_test_coverage_oracle",
    "phone_redraw_action_test_coverage",
    "source_citation_drift",
    "third_party_license_notice"
  ],
  "ruledOut": [
    "brand_copy_boundary",
    "capture_harness_order",
    "composer_hint_hierarchy",
    "conversation_turn_shape_alignment",
    "frame_grid_geometry",
    "frame_index_metadata_consistency",
    "layout_geometry",
    "missing_ox_citation",
    "orca_sidebar_conversation_separation",
    "permission_selection_shape",
    "phone_byte_test_seam",
    "phone_frame_grid_visibility",
    "phone_key_map_scope_collision",
    "phone_keyboard_bottom_rows",
    "phone_landscape_approval_fit",
    "phone_printable_key_coverage",
    "row_commit_wave",
    "shared_view_file_change_coordination",
    "source_citation_drift",
    "stale_orca_source_path"
  ],
  "deferred": [],
  "blocked": [
    "frame_text_raster_mismatch",
    "phone_byte_action_mismatch",
    "status_payload_field_provenance"
  ],
  "byBugClass": {
    "acceptance_oracle_gap": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        1,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "layout_geometry": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        1
      ]
    },
    "brand_license_boundary": {
      "covered": false,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        1
      ]
    },
    "cross_packet_decision_collision": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "conversation_shape_drift": {
      "covered": false,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "frame_text_raster_mismatch": {
      "covered": false,
      "ruledOut": false,
      "deferred": false,
      "blocked": true,
      "iterations": [
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "phone_byte_action_mismatch": {
      "covered": false,
      "ruledOut": false,
      "deferred": false,
      "blocked": true,
      "iterations": [
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "approval_visibility_guard": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "third_party_license_notice": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "brand_copy_boundary": {
      "covered": true,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "source_citation_drift": {
      "covered": true,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "stale_orca_source_path": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "missing_ox_citation": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "acceptance_oracle_gap_followup": {
      "covered": false,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        2
      ]
    },
    "phone_key_map_scope_collision": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "capture_harness_order": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "acceptance_oracle_gate_recheck": {
      "covered": false,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        3,
        4,
        5,
        6,
        7,
        8
      ]
    },
    "status_payload_field_provenance": {
      "covered": false,
      "ruledOut": false,
      "deferred": false,
      "blocked": true,
      "iterations": [
        4,
        5,
        6,
        7,
        8,
        9,
        10
      ]
    },
    "shared_view_file_change_coordination": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        4
      ]
    },
    "phone_byte_test_seam": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        4
      ]
    },
    "row_commit_wave": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        4
      ]
    },
    "frame_grid_geometry": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        5
      ]
    },
    "frame_index_metadata_consistency": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        5
      ]
    },
    "phone_grid_layout": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        6,
        7,
        8,
        9,
        10
      ]
    },
    "phone_frame_grid_visibility": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        6
      ]
    },
    "phone_keyboard_bottom_rows": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        6
      ]
    },
    "phone_landscape_approval_fit": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        6
      ]
    },
    "conversation_shape_alignment": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        7,
        8,
        9,
        10
      ]
    },
    "conversation_turn_shape_alignment": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        7
      ]
    },
    "composer_hint_hierarchy": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        7
      ]
    },
    "permission_selection_shape": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        7
      ]
    },
    "orca_sidebar_conversation_separation": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        7
      ]
    },
    "phone_action_test_coverage": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        8,
        9,
        10
      ]
    },
    "phone_redraw_action_test_coverage": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        8
      ]
    },
    "phone_printable_key_coverage": {
      "covered": false,
      "ruledOut": true,
      "deferred": false,
      "blocked": false,
      "iterations": [
        8
      ]
    },
    "acceptance_render_provenance": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        9,
        10
      ]
    },
    "phone_check_oracle_content": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        9,
        10
      ]
    },
    "phone_check_acceptance_oracle": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        9
      ]
    },
    "phone_grid_test_coverage_oracle": {
      "covered": true,
      "ruledOut": false,
      "deferred": false,
      "blocked": false,
      "iterations": [
        10
      ]
    }
  }
}
```
- searchDebt:
```json
[
  {
    "iteration": 2,
    "id": "SL-010",
    "dimension": "security",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/review-scope-files.txt:1"
    ],
    "bugClass": "phone_byte_action_mismatch",
    "disposition": "blocked",
    "rationale": "The phone test intent is clear, but actual byte routing is unverified.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/review-scope-files.txt:1"
    ],
    "reason": "src/event.rs is outside the pre-bound scope."
  },
  {
    "iteration": 4,
    "id": "SL-019",
    "dimension": "maintainability",
    "targetRefs": [
      ".skilled/crates/bots-tui/src/model.rs:22",
      ".skilled/crates/bots-tui/src/model.rs:45",
      ".skilled/crates/bots-tui/src/model.rs:195",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:135"
    ],
    "bugClass": "status_payload_field_provenance",
    "disposition": "blocked",
    "rationale": "The model surface does not show the claimed fields, but the producer that could establish the raw payload contract is not in the review boundary.",
    "evidenceRefs": [
      ".skilled/crates/bots-tui/src/model.rs:22",
      ".skilled/crates/bots-tui/src/model.rs:45",
      ".skilled/crates/bots-tui/src/model.rs:195",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:135"
    ],
    "reason": "Cannot confirm whether the external status payload contains lastRun/dispatchedAt/exitReason/exitClass without its producer path."
  },
  {
    "iteration": 5,
    "id": "SL-023",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:412",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/review-scope-files.txt:8"
    ],
    "bugClass": "frame_text_raster_mismatch",
    "disposition": "blocked",
    "rationale": "The requested raster and generated-text comparison cannot be confirmed from the bound sources.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:412",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/review-scope-files.txt:8"
    ],
    "reason": "M01–M58 generated .txt/.png outputs and renderer implementation are absent from review scope."
  }
]
```
- ruledOutCandidates:
```json
[
  {
    "iteration": 1,
    "id": "SL-002",
    "dimension": "correctness",
    "targetRefs": [
      ".skilled/crates/bots-tui/src/state.rs:857",
      ".skilled/crates/bots-tui/src/view/mod.rs:91",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:123"
    ],
    "bugClass": "layout_geometry",
    "disposition": "ruled_out",
    "rationale": "The current code exposes the exact body and band producers named by the plan.",
    "evidenceRefs": [
      ".skilled/crates/bots-tui/src/state.rs:857",
      ".skilled/crates/bots-tui/src/view/mod.rs:91"
    ],
    "reason": "Direct reads confirmed a localized, buildable geometry change with an existing test surface."
  },
  {
    "iteration": 2,
    "id": "SL-007",
    "dimension": "security",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:483",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181"
    ],
    "bugClass": "source_citation_drift",
    "disposition": "ruled_out",
    "rationale": "The local Orca tree is at the pinned full hash and no cited path or OX row was missing.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:17",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:483",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181"
    ],
    "reason": "Verified all source paths and used OX identifiers against the target's pinned references."
  },
  {
    "iteration": 2,
    "id": "SL-008",
    "dimension": "security",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:493",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:13"
    ],
    "bugClass": "brand_copy_boundary",
    "disposition": "ruled_out",
    "rationale": "Direct text-frame scan found no brand strings in the displayed frame content.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:493",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:13"
    ],
    "reason": "The product string does not appear in the 58 text-frame blocks; raster marks remain unchecked."
  },
  {
    "iteration": 3,
    "id": "SL-014",
    "dimension": "traceability",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:46",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:47",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:47"
    ],
    "bugClass": "phone_key_map_scope_collision",
    "disposition": "ruled_out",
    "rationale": "The key-map approval boundary and the target no-key rule agree.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:46",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:47",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:47"
    ],
    "reason": "Any phone key changes are explicitly reserved for child 001."
  },
  {
    "iteration": 3,
    "id": "SL-015",
    "dimension": "traceability",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:183",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:206",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168"
    ],
    "bugClass": "capture_harness_order",
    "disposition": "ruled_out",
    "rationale": "The output is shared intentionally and the harness is reusable after the redesigned build.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:183",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:206"
    ],
    "reason": "008 owns the capture harness; target REQ-014 calls it after the planned 009-before-002 build sequence."
  },
  {
    "iteration": 4,
    "id": "SL-017",
    "dimension": "maintainability",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:122",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:135",
      ".skilled/crates/bots-tui/src/view/mod.rs:13",
      ".skilled/crates/bots-tui/src/state.rs:857"
    ],
    "bugClass": "shared_view_file_change_coordination",
    "disposition": "ruled_out",
    "rationale": "The row map uses existing extension points and names the new view module explicitly.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:122",
      ".skilled/crates/bots-tui/src/theme.rs:104",
      ".skilled/crates/bots-tui/src/view/mod.rs:13",
      ".skilled/crates/bots-tui/src/state.rs:857"
    ],
    "reason": "No additional renderer or test framework is required by the mapped rows."
  },
  {
    "iteration": 4,
    "id": "SL-018",
    "dimension": "maintainability",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137",
      ".skilled/crates/bots-tui/tests/pty_smoke.rs:196"
    ],
    "bugClass": "phone_byte_test_seam",
    "disposition": "ruled_out",
    "rationale": "The existing PTY test harness already accepts raw byte input.",
    "evidenceRefs": [
      ".skilled/crates/bots-tui/tests/pty_smoke.rs:196",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137"
    ],
    "reason": "VR-16 can add a test-only case using the current writer without adding a harness or dependency."
  },
  {
    "iteration": 4,
    "id": "SL-020",
    "dimension": "maintainability",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:151",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:122"
    ],
    "bugClass": "row_commit_wave",
    "disposition": "ruled_out",
    "rationale": "The shared-file group is explicitly described as one commit in the execution order and task wave.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:122"
    ],
    "reason": "The specific VR-02–04 exception is repeated with its shared-file rationale; no active commit-plan ambiguity remains."
  },
  {
    "iteration": 5,
    "id": "SL-021",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:105"
    ],
    "bugClass": "frame_grid_geometry",
    "disposition": "ruled_out",
    "rationale": "The declared source grids and row counts are internally consistent.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2347"
    ],
    "reason": "No text-grid geometry mismatch was observed in the scoped frame source; renderer cell-width behavior is not established by this check."
  },
  {
    "iteration": 5,
    "id": "SL-022",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:416"
    ],
    "bugClass": "frame_index_metadata_consistency",
    "disposition": "ruled_out",
    "rationale": "The index and frame headers agree for IDs, names, and terminal dimensions.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:416"
    ],
    "reason": "No frame-index metadata mismatch was observed."
  },
  {
    "iteration": 6,
    "id": "SL-024",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:109",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1630",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1900"
    ],
    "bugClass": "phone_frame_grid_visibility",
    "disposition": "ruled_out",
    "rationale": "The sampled phone frame grids and layout placements match the design rules.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:109",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1630",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1900"
    ],
    "reason": "No phone portrait/landscape grid mismatch was observed in the scoped source."
  },
  {
    "iteration": 6,
    "id": "SL-025",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:262",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2101",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2126"
    ],
    "bugClass": "phone_keyboard_bottom_rows",
    "disposition": "ruled_out",
    "rationale": "The sampled keyboard-open frames preserve their required interaction content in the visible bottom rows.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:262",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2101",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2126"
    ],
    "reason": "No missing composer/ask/reply content was observed in M52 or M53."
  },
  {
    "iteration": 6,
    "id": "SL-026",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1984",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:136"
    ],
    "bugClass": "phone_landscape_approval_fit",
    "disposition": "ruled_out",
    "rationale": "The compact approval frame matches the documented title-drop and reply visibility behavior.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1984",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:136"
    ],
    "reason": "M47 contains all three reply rows after dropping the separate title."
  },
  {
    "iteration": 7,
    "id": "SL-027",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:26",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:205",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2151"
    ],
    "bugClass": "conversation_turn_shape_alignment",
    "disposition": "ruled_out",
    "rationale": "The selected conversation samples match the named reference grammar.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:26",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:205",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2151"
    ],
    "reason": "No text-level operator/reply/metadata mismatch was observed in M05/M54/M57."
  },
  {
    "iteration": 7,
    "id": "SL-028",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:34",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:506",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:719"
    ],
    "bugClass": "composer_hint_hierarchy",
    "disposition": "ruled_out",
    "rationale": "The sampled prompt and hint layouts match the named unframed reference pattern.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:34",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:35",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:506",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:719"
    ],
    "reason": "No composer/hint hierarchy mismatch was observed in M12/M17."
  },
  {
    "iteration": 7,
    "id": "SL-029",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:36",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:37",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:254",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1046"
    ],
    "bugClass": "permission_selection_shape",
    "disposition": "ruled_out",
    "rationale": "Approval text layout aligns with CC-11/12 while the open-state selection difference is an explicit frozen-key decision.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:36",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:37",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:254",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1046"
    ],
    "reason": "No unframed permission hierarchy defect was observed; no-preselection is named in the design decision."
  },
  {
    "iteration": 7,
    "id": "SL-030",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:553",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2249"
    ],
    "bugClass": "orca_sidebar_conversation_separation",
    "disposition": "ruled_out",
    "rationale": "The frame vocabulary and separate sidebar preserve Orca identity while applying the requested conversation layout.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:553",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2249"
    ],
    "reason": "No text-level sidebar/conversation collision was observed."
  },
  {
    "iteration": 8,
    "id": "SL-032",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:310",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137"
    ],
    "bugClass": "phone_printable_key_coverage",
    "disposition": "ruled_out",
    "rationale": "The generic typed-text wording could cover ordinary printable symbols and evidence does not establish omission.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:311",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137"
    ],
    "reason": "No additional printable-key coverage finding is raised."
  }
]
```
- cleanSearchProof:
```json
[
  {
    "iteration": 1,
    "id": "SL-002",
    "dimension": "correctness",
    "targetRefs": [
      ".skilled/crates/bots-tui/src/state.rs:857",
      ".skilled/crates/bots-tui/src/view/mod.rs:91",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:123"
    ],
    "bugClass": "layout_geometry",
    "disposition": "ruled_out",
    "rationale": "The current code exposes the exact body and band producers named by the plan.",
    "evidenceRefs": [
      ".skilled/crates/bots-tui/src/state.rs:857",
      ".skilled/crates/bots-tui/src/view/mod.rs:91"
    ],
    "proof": "Direct reads confirmed a localized, buildable geometry change with an existing test surface."
  },
  {
    "iteration": 2,
    "id": "SL-007",
    "dimension": "security",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:483",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181"
    ],
    "bugClass": "source_citation_drift",
    "disposition": "ruled_out",
    "rationale": "The local Orca tree is at the pinned full hash and no cited path or OX row was missing.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:17",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:483",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181"
    ],
    "proof": "Verified all source paths and used OX identifiers against the target's pinned references."
  },
  {
    "iteration": 2,
    "id": "SL-008",
    "dimension": "security",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:493",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:13"
    ],
    "bugClass": "brand_copy_boundary",
    "disposition": "ruled_out",
    "rationale": "Direct text-frame scan found no brand strings in the displayed frame content.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:493",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:13"
    ],
    "proof": "The product string does not appear in the 58 text-frame blocks; raster marks remain unchecked."
  },
  {
    "iteration": 3,
    "id": "SL-014",
    "dimension": "traceability",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:46",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:47",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:47"
    ],
    "bugClass": "phone_key_map_scope_collision",
    "disposition": "ruled_out",
    "rationale": "The key-map approval boundary and the target no-key rule agree.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:46",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md:47",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:47"
    ],
    "proof": "Any phone key changes are explicitly reserved for child 001."
  },
  {
    "iteration": 3,
    "id": "SL-015",
    "dimension": "traceability",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:183",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:206",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:168"
    ],
    "bugClass": "capture_harness_order",
    "disposition": "ruled_out",
    "rationale": "The output is shared intentionally and the harness is reusable after the redesigned build.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:183",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:206"
    ],
    "proof": "008 owns the capture harness; target REQ-014 calls it after the planned 009-before-002 build sequence."
  },
  {
    "iteration": 4,
    "id": "SL-017",
    "dimension": "maintainability",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:122",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:135",
      ".skilled/crates/bots-tui/src/view/mod.rs:13",
      ".skilled/crates/bots-tui/src/state.rs:857"
    ],
    "bugClass": "shared_view_file_change_coordination",
    "disposition": "ruled_out",
    "rationale": "The row map uses existing extension points and names the new view module explicitly.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:122",
      ".skilled/crates/bots-tui/src/theme.rs:104",
      ".skilled/crates/bots-tui/src/view/mod.rs:13",
      ".skilled/crates/bots-tui/src/state.rs:857"
    ],
    "proof": "No additional renderer or test framework is required by the mapped rows."
  },
  {
    "iteration": 4,
    "id": "SL-018",
    "dimension": "maintainability",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137",
      ".skilled/crates/bots-tui/tests/pty_smoke.rs:196"
    ],
    "bugClass": "phone_byte_test_seam",
    "disposition": "ruled_out",
    "rationale": "The existing PTY test harness already accepts raw byte input.",
    "evidenceRefs": [
      ".skilled/crates/bots-tui/tests/pty_smoke.rs:196",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137"
    ],
    "proof": "VR-16 can add a test-only case using the current writer without adding a harness or dependency."
  },
  {
    "iteration": 4,
    "id": "SL-020",
    "dimension": "maintainability",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:151",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:122"
    ],
    "bugClass": "row_commit_wave",
    "disposition": "ruled_out",
    "rationale": "The shared-file group is explicitly described as one commit in the execution order and task wave.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:118",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:122"
    ],
    "proof": "The specific VR-02–04 exception is repeated with its shared-file rationale; no active commit-plan ambiguity remains."
  },
  {
    "iteration": 5,
    "id": "SL-021",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:105"
    ],
    "bugClass": "frame_grid_geometry",
    "disposition": "ruled_out",
    "rationale": "The declared source grids and row counts are internally consistent.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2347"
    ],
    "proof": "No text-grid geometry mismatch was observed in the scoped frame source; renderer cell-width behavior is not established by this check."
  },
  {
    "iteration": 5,
    "id": "SL-022",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:416"
    ],
    "bugClass": "frame_index_metadata_consistency",
    "disposition": "ruled_out",
    "rationale": "The index and frame headers agree for IDs, names, and terminal dimensions.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:9",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:416"
    ],
    "proof": "No frame-index metadata mismatch was observed."
  },
  {
    "iteration": 6,
    "id": "SL-024",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:109",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1630",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1900"
    ],
    "bugClass": "phone_frame_grid_visibility",
    "disposition": "ruled_out",
    "rationale": "The sampled phone frame grids and layout placements match the design rules.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:109",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1630",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1900"
    ],
    "proof": "No phone portrait/landscape grid mismatch was observed in the scoped source."
  },
  {
    "iteration": 6,
    "id": "SL-025",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:262",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2101",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2126"
    ],
    "bugClass": "phone_keyboard_bottom_rows",
    "disposition": "ruled_out",
    "rationale": "The sampled keyboard-open frames preserve their required interaction content in the visible bottom rows.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:262",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2101",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2126"
    ],
    "proof": "No missing composer/ask/reply content was observed in M52 or M53."
  },
  {
    "iteration": 6,
    "id": "SL-026",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1984",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:136"
    ],
    "bugClass": "phone_landscape_approval_fit",
    "disposition": "ruled_out",
    "rationale": "The compact approval frame matches the documented title-drop and reply visibility behavior.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1984",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:136"
    ],
    "proof": "M47 contains all three reply rows after dropping the separate title."
  },
  {
    "iteration": 7,
    "id": "SL-027",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:26",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:205",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2151"
    ],
    "bugClass": "conversation_turn_shape_alignment",
    "disposition": "ruled_out",
    "rationale": "The selected conversation samples match the named reference grammar.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:26",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:205",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2151"
    ],
    "proof": "No text-level operator/reply/metadata mismatch was observed in M05/M54/M57."
  },
  {
    "iteration": 7,
    "id": "SL-028",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:34",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:506",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:719"
    ],
    "bugClass": "composer_hint_hierarchy",
    "disposition": "ruled_out",
    "rationale": "The sampled prompt and hint layouts match the named unframed reference pattern.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:34",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:35",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:506",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:719"
    ],
    "proof": "No composer/hint hierarchy mismatch was observed in M12/M17."
  },
  {
    "iteration": 7,
    "id": "SL-029",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:36",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:37",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:254",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1046"
    ],
    "bugClass": "permission_selection_shape",
    "disposition": "ruled_out",
    "rationale": "Approval text layout aligns with CC-11/12 while the open-state selection difference is an explicit frozen-key decision.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:36",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:37",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:254",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:1046"
    ],
    "proof": "No unframed permission hierarchy defect was observed; no-preselection is named in the design decision."
  },
  {
    "iteration": 7,
    "id": "SL-030",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:553",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2249"
    ],
    "bugClass": "orca_sidebar_conversation_separation",
    "disposition": "ruled_out",
    "rationale": "The frame vocabulary and separate sidebar preserve Orca identity while applying the requested conversation layout.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:553",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:2249"
    ],
    "proof": "No text-level sidebar/conversation collision was observed."
  },
  {
    "iteration": 8,
    "id": "SL-032",
    "dimension": "correctness",
    "targetRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:310",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137"
    ],
    "bugClass": "phone_printable_key_coverage",
    "disposition": "ruled_out",
    "rationale": "The generic typed-text wording could cover ordinary printable symbols and evidence does not establish omission.",
    "evidenceRefs": [
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:311",
      "specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137"
    ],
    "proof": "No additional printable-key coverage finding is raised."
  }
]
```

## 10. Audit Appendix
### Convergence Summary
- Iterations: 10 of 10; convergence threshold: 0.1; weighted convergence score: 0.8648648648648649.
- Dimensions covered: 4/4 (1.00).
- Active findings: P0=0, P1=7, P2=2; search debt=3.
- Release readiness: in-progress.
- State integrity note: Iteration 9's staged claimedTimestamp remained TIMESTAMP_PLACEHOLDER; the gateway projected its own authoritative timestamp and retained the claimed value for audit. No state projection was edited directly.
### Coverage Summary
- Evidence gate passed; scope gate passed; coverage gate failed with traceability-incomplete.
- The required implementation and live-device checks are deferred; this report reviews the plan only.
### Ruled-Out Claims
- No actual rendered PNG was established to be wrong; the finding is limited to the acceptance oracle's missing provenance/dimension check.
- No actual operator phone-check bypass was established; AC-020's prefix count cannot prove the real-device check.
- A single VR-15 test could be comprehensive; AC-017 still does not require the complete planned case matrix.
### Sources Reviewed
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:36
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md:78
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:123
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:137
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:197
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:138
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:139
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:140
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:70
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md:66
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:117
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:269
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:3
- .skilled/crates/bots-tui/src/state.rs:857
- .skilled/crates/bots-tui/src/view/mod.rs:91
- .skilled/crates/bots-tui/src/view/footer.rs:112
- .skilled/crates/bots-tui/tests/panes.rs:292
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:109
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:131
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:152
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md:208
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md:81
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:17
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:240
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:314
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:325
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:345
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:483
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:493
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md:13
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/research.md:181
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md:493
- .skilled/crates/bots-tui/src/state.rs:3004
- .skilled/crates/bots-tui/src/state.rs:3010
- .skilled/crates/bots-tui/src/view/overlay.rs:177
- specs/system-skilled-bots/context/orca-main/LICENSE:12
- .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md:5
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/spec.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/goal.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/acceptance-criteria.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/goal.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md
- specs/system-skilled-bots/003-openbot-parity-build/decision-record.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/goal.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/002-status-signals/spec.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/003-composer-editing/spec.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/004-navigation-and-help/spec.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/006-history-and-search/spec.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/007-composer-extras/spec.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/goal.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/review-scope-files.txt
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/deep-review-strategy.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/tasks.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md
- .skilled/crates/bots-tui/src/theme.rs
- .skilled/crates/bots-tui/src/model.rs
- .skilled/crates/bots-tui/src/state.rs
- .skilled/crates/bots-tui/src/view/mod.rs
- .skilled/crates/bots-tui/src/view/panes.rs
- .skilled/crates/bots-tui/tests/panes/wide.rs
- .skilled/crates/bots-tui/tests/panes/support.rs
- .skilled/crates/bots-tui/tests/pty_smoke.rs
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/frames.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/research/claude-code-shapes.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/plan.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/implementation-summary.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/steer.md
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/deep-review-config.json
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/deep-review-state.jsonl
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/deep-review-findings-registry.json
- specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/review/lineages/luna/resource-map.md

### Core Protocols
- spec_code — partial; see Traceability Status.
- checklist_evidence — fail; see Traceability Status.
### Overlay Protocols
- skill_agent — notApplicable.
- agent_cross_runtime — notApplicable.
- feature_catalog_code — notApplicable.
- playbook_capability — blocked by the pre-bound scope.
