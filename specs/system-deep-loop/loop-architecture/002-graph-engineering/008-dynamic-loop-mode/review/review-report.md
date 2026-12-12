---
title: "Deep Review Report: /deep:loop dynamic loop mode"
description: "Synthesis of a 10-iteration deep review of the /deep:loop dynamic loop mode. Verdict FAIL on failed scope and coverage gates, with 4 active P1 and 23 active P2 findings."
---

# Deep Review Report: /deep:loop dynamic loop mode

- Session: `2026-12-11T05:00:06Z`, generation 1, lineageMode `new`, parent session none
- Spec folder: `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode`
- Executor: native (`@deep-review` LEAF), 10 of 10 iterations, stop policy `max-iterations`

<!-- ANCHOR:executive-summary -->
## 1. Executive Summary

- **Overall verdict: FAIL**
- **hasAdvisories: false**
- **Counts the verdict used:** P0 = 0, P1 = 4, P2 = 23. These are the active counts from the reducer-owned findings registry (`findingsBySeverity`), and they are the counts the verdict was derived from.
- **Why FAIL:** no P0 is active. FAIL comes from two failed required gates at the terminal stop, `failed_required_gate_ids: ["coverage", "scope"]`.
  - `scope` failed with reason `findings-out-of-scope`. Three active findings cite files outside the 33-file `reviewScopeFiles` list: R5-P1-001 cites `.dsh/SYNC.md`, R4-P2-001 cites the packet `spec.md`, and R5-P2-002 cites the feature catalog entry `feature-catalog/loop-mode/loop-mode.md`.
  - `coverage` failed with reason `traceability-incomplete`. In the reducer's final traceability record, the `spec_code` core protocol and the `feature_catalog_code` overlay are partial and the `agent_cross_runtime` overlay fails.
  - The `evidence` gate passed (`all-findings-cited`).
- **Stop reason:** `maxIterationsReached` after 10 iterations. A stuck-recovery pivot ran at iteration 9 (strategy `change-granularity`, target dimension maintainability) and found R9-P1-001.
- **Release readiness state:** `in-progress`.
- **Self-check outcomes** (single native executor, so the counts above already reflect every outcome below):

| Finding | Self-check outcome | Basis |
|---|---|---|
| R10-P1-001 | Adjudicated `none` (not a separate finding) | Iteration 10 recheck record restating R1-P1-001 |
| R10-P1-002 | Adjudicated `none` (not a separate finding) | Iteration 10 recheck record restating R2-P1-001 |
| R10-P1-003 | Adjudicated `none` (not a separate finding) | Iteration 10 recheck record restating R5-P1-001 |
| R10-P1-004 | Adjudicated `none` (not a separate finding) | Iteration 10 recheck record restating R9-P1-001 |
| R1-P1-001 | Confirmed P1 | Reproduced from the final state in iterations 7 and 10 (`status` prints `items_done 2, items_total 3, stop done`) |
| R2-P1-001 | Confirmed P1 | Cap matrix rerun through both tools in iterations 7 and 10 |
| R5-P1-001 | Confirmed P1 | dsh and Vibe `--check` rerun in iterations 7 and 10, exit 1 each |
| R9-P1-001 | Confirmed P1 | Live `compiled-route.cjs --hub system-deep-loop` rerun in iteration 10, hub-only prompts still route to `loop` |
| R3-P2-001 | Weighed at P1, downgraded to P2 (iteration 3), kept at P2 (iteration 8) | Documented trusted-caller model at SKILL.md:65, and `--exit` is equally self-reported |
| R3-P2-003 | Kept at P2 (iteration 8) | The packet author already controls the executed verify cells, so the symlink grants no new capability |
| R6-P2-006 | Kept at P2 (iteration 7) | Refines R2-P1-001, the lint under-checks but the runner stays the stricter gate |
| R3-P2-004, R6-P2-001, R6-P2-004 | Kept at P2 (iteration 7) | Every error path fails closed into BLOCKED (deep-loop.yaml:38, :61) |

- **Review scope summary:** 33 files covering the deep-loop packet (`loop.cjs` runner, `loop-contract.md`, tests, SKILL.md, ROUTER.md, README, changelog), the `/deep:loop` command and workflow YAML with the claude, codex, cursor and pi mirrors, the four loop-mode playbook scenarios and the playbook index, the hub routing and registry wiring (`mode-registry.json`, `hub-router.json`, `command-metadata.json`, `leaf-manifest.json`, `description.json`), the mode-classification catalog entry, the v2.3.0.0 and v2.3.0.1 hub changelogs, the system-deep-loop canary fixture, and the goal Loop-row lint with its tests and authoring standards. Dimensions: correctness, security, traceability, maintainability, all four covered. Severity threshold P2.

<!-- /ANCHOR:executive-summary -->
<!-- ANCHOR:planning-trigger -->
## 2. Planning Trigger

`/speckit:plan` is **required**. Four P1 findings are open, and two required gates failed.

Planning Packet:

```json
{
  "triggered": true,
  "verdict": "FAIL",
  "hasAdvisories": false,
  "failedRequiredGateIds": ["coverage", "scope"],
  "releaseReadinessState": "in-progress",
  "stopReason": "maxIterationsReached",
  "activeFindings": [
    {"id": "R1-P1-001", "severity": "P1", "dimension": "correctness", "title": "Rotation stop ignores non-repeat items that depend on a repeat item; status reports done while a declared item never ran", "file": ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", "line": 625, "findingClass": "state-transition/completion-gate gap", "scopeProof": "probe: publish after inspect, repeat inspect over src, tests; status done items_done 2/3", "affectedSurfaceHints": [".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:625-636", ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:685-700", ".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:106-112", ".skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs"]},
    {"id": "R2-P1-001", "severity": "P1", "dimension": "correctness", "title": "Runner and goal lint accept different Loop-row cap wording in both directions", "file": ".skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs", "line": 70, "findingClass": "cross-tool contract parity gap", "scopeProof": "probe: 'Cap: 3 rounds' check ok / lint loop_cap exit 1; 'at most 3 re-runs', 'Round cap 3', 'at most twenty rounds', 'Round 3 is the last' lint clean / check exit 1", "affectedSurfaceHints": [".skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:68-75", ".skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:316", ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:12", ".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:20", ".skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md:56", ".skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs:359"]},
    {"id": "R5-P1-001", "severity": "P1", "dimension": "traceability", "title": "/deep:loop has no prompt stub in the dsh and Vibe runtime mirrors; both mirror drift checks fail", "file": ".dsh/SYNC.md", "line": 38, "findingClass": "runtime-mirror parity drift", "scopeProof": "command doc in review target; mirror trees named in dimension binding", "affectedSurfaceHints": [".dsh/prompts/deep-loop.md", ".vibe/prompts/deep-loop.md"]},
    {"id": "R9-P1-001", "severity": "P1", "dimension": "correctness", "title": "loop-aliases keyword deep-loop matches the hub's own name; hub-only prompts route to loop instead of defer", "file": ".skilled/skills/system-deep-loop/hub-router.json", "line": 45, "findingClass": "routing contract violation", "scopeProof": "hub-router.json and canary-cases.v1.json are in the 33-file scope", "affectedSurfaceHints": ["hub-router.json loop-aliases", "canary-cases.v1.json hub-identity defer case", "compiled routing artifacts"]},
    {"id": "R1-P2-001", "severity": "P2", "dimension": "correctness", "title": "check accepts duplicate repeat ids and areas the contract says must appear once", "file": ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", "line": 180, "findingClass": "validation gap", "scopeProof": "probe repeat: inspect, inspect over src, src -> ok true; one record -> done 2/4", "affectedSurfaceHints": [".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:180-188", ".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:32"]},
    {"id": "R1-P2-002", "severity": "P2", "dimension": "correctness", "title": "Contract field table says findings on every rotation record; runner writes null for failed, repaired and non-repeat rows", "file": ".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md", "line": 80, "findingClass": "documentation drift", "scopeProof": "loop.cjs:734-738, 787-791 vs contract 80 and 96; test 644", "affectedSurfaceHints": [".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:80", ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:787-791"]},
    {"id": "R1-P2-003", "severity": "P2", "dimension": "correctness", "title": "deep-loop SKILL.md states old per-shape after rules removed by the shape-rule consolidation", "file": ".skilled/skills/system-deep-loop/deep-loop/SKILL.md", "line": 52, "findingClass": "documentation drift", "scopeProof": "SKILL.md:52 vs contract 34, loop.cjs 370-374, tests 275/290", "affectedSurfaceHints": [".skilled/skills/system-deep-loop/deep-loop/SKILL.md:52"]},
    {"id": "R2-P2-001", "severity": "P2", "dimension": "correctness", "title": "finding_counts asks for a failed row with a note but record template has no --note slot and failed rule covers only nonzero verify", "file": ".skilled/commands/deep/assets/deep-loop.yaml", "line": 52, "findingClass": "workflow-instruction gap", "scopeProof": "direct read deep-loop.yaml:52-60 vs loop.cjs:404-459, 734-797", "affectedSurfaceHints": [".skilled/commands/deep/assets/deep-loop.yaml:53", ".skilled/commands/deep/assets/deep-loop.yaml:54", ".skilled/commands/deep/assets/deep-loop.yaml:59", ".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:96"]},
    {"id": "R3-P2-001", "severity": "P2", "dimension": "security", "title": "record --status verified accepts any --verify-cmd; item closes on a command other than its declared or repaired verify", "file": ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", "line": 739, "findingClass": "integrity gap in evidence gate", "scopeProof": "only verified guard is loop.cjs:739-740; no reader of verify.cmd or repair.new_cmd", "affectedSurfaceHints": [".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", ".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md", ".skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/verified-record-guard.md"]},
    {"id": "R3-P2-002", "severity": "P2", "dimension": "security", "title": "approved loop.md/goal.md not pinned; every runner call re-reads them so an executor can rewrite verify or cap mid-loop", "file": ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", "line": 752, "findingClass": "approval-to-execution trust gap", "scopeProof": "checkPacket is the only reader and runs per call; rows carry no contract digest", "affectedSurfaceHints": [".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", ".skilled/commands/deep/assets/deep-loop.yaml", ".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md"]},
    {"id": "R3-P2-003", "severity": "P2", "dimension": "security", "title": "dangling symlinked loop-state.jsonl creates the target outside the packet", "file": ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", "line": 813, "findingClass": "write-outside-boundary hardening", "scopeProof": "state path built at loop.cjs:487 without lstat/realpath; appends at 520-522 and 813-814", "affectedSurfaceHints": [".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs"]},
    {"id": "R3-P2-004", "severity": "P2", "dimension": "security", "title": "git-fallback binding uses unresolved path while git branch uses realpath; same packet via two paths refused", "file": ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", "line": 478, "findingClass": "path canonicalisation inconsistency", "scopeProof": "resolveBinding loop.cjs:464-484 is sole producer of binding values", "affectedSurfaceHints": [".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs"]},
    {"id": "R3-P2-005", "severity": "P2", "dimension": "security", "title": "{spec_folder} interpolated unquoted into all four runner commands; quoting_rule omits it", "file": ".skilled/commands/deep/assets/deep-loop.yaml", "line": 53, "findingClass": "shell-quoting gap in command template", "scopeProof": "deep-loop.yaml:13,35,53,69 are the only shell sinks for spec_folder", "affectedSurfaceHints": [".skilled/commands/deep/assets/deep-loop.yaml", ".skilled/commands/deep/loop.md"]},
    {"id": "R4-P2-001", "severity": "P2", "dimension": "correctness", "title": "Parent phase map and child spec status still read Pending/Draft for shipped phases", "file": "specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/spec.md", "line": 94, "findingClass": "completion-metadata drift", "scopeProof": "status rows of parent and child spec.md only", "affectedSurfaceHints": ["parent spec.md phase map", "child spec.md Status rows 001-006"]},
    {"id": "R4-P2-002", "severity": "P2", "dimension": "correctness", "title": "Contract record synopsis omits --p0/--p1/--fixed the runner requires for verified rotation repeat records", "file": ".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md", "line": 96, "findingClass": "documentation drift", "scopeProof": "loop.cjs:404 accepts and loop.cjs:733-737 enforces the flags", "affectedSurfaceHints": ["loop-contract.md Record work synopsis"]},
    {"id": "R4-P2-003", "severity": "P2", "dimension": "correctness", "title": "Playbook coverage note names hub version 2.3.0.0 after 2.3.0.1 scenario changes", "file": ".skilled/skills/system-deep-loop/manual-testing-playbook/manual-testing-playbook.md", "line": 36, "findingClass": "documentation drift", "scopeProof": "single line; SKILL.md:3 is 2.3.0.1", "affectedSurfaceHints": ["manual-testing-playbook.md coverage note"]},
    {"id": "R5-P2-001", "severity": "P2", "dimension": "traceability", "title": "LM-004 closes inspect with --verify-cmd true instead of its declared verify, encoding R3-P2-001 behavior as expected", "file": ".skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/rotation-stop-status.md", "line": 88, "findingClass": "playbook coupling on open defect", "scopeProof": "playbook file in review target", "affectedSurfaceHints": ["rotation-stop-status.md:88,91"]},
    {"id": "R5-P2-002", "severity": "P2", "dimension": "traceability", "title": "Loop-mode catalog entry omits deep-loop.yaml, the workflow that owns dispatch and verification rules", "file": ".skilled/skills/system-deep-loop/feature-catalog/loop-mode/loop-mode.md", "line": 34, "findingClass": "descriptive catalog drift", "scopeProof": "catalog entry and YAML are review-target surfaces", "affectedSurfaceHints": ["feature-catalog/loop-mode/loop-mode.md Implementation table"]},
    {"id": "R6-P2-001", "severity": "P2", "dimension": "correctness", "title": "Runner catch-all discards the error; I/O failures and code bugs read as a contract refusal (exit 1)", "file": ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", "line": 813, "findingClass": "error-handling consistency", "scopeProof": "UNKNOWN", "affectedSurfaceHints": "UNKNOWN"},
    {"id": "R6-P2-002", "severity": "P2", "dimension": "correctness", "title": "check has its own hand-rolled arg parser and error mapping beside parseRunnerArgs", "file": ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", "line": 828, "findingClass": "duplication", "scopeProof": "UNKNOWN", "affectedSurfaceHints": "UNKNOWN"},
    {"id": "R6-P2-003", "severity": "P2", "dimension": "correctness", "title": "getStatus progress count has two branches computing the same value", "file": ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", "line": 651, "findingClass": "dead code", "scopeProof": "UNKNOWN", "affectedSurfaceHints": "UNKNOWN"},
    {"id": "R6-P2-004", "severity": "P2", "dimension": "correctness", "title": "Runner tests never exercise error paths (invalid JSON, integer validation, catch-all) or the non-git binding", "file": ".skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs", "line": 59, "findingClass": "test coverage gap", "scopeProof": "UNKNOWN", "affectedSurfaceHints": "UNKNOWN"},
    {"id": "R6-P2-005", "severity": "P2", "dimension": "correctness", "title": "step_report asks the AI to derive open items status never prints; prose rule diverges from runner per-area rule", "file": ".skilled/commands/deep/assets/deep-loop.yaml", "line": 75, "findingClass": "duplicated logic / doc-code drift", "scopeProof": "UNKNOWN", "affectedSurfaceHints": "UNKNOWN"},
    {"id": "R6-P2-006", "severity": "P2", "dimension": "maintainability", "title": "Loop-row patterns copied between runner and goal lint with comment-only coupling; shape token already diverged", "file": ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs", "line": 13, "findingClass": "cross-file duplication", "refines": "R2-P1-001", "scopeProof": "UNKNOWN", "affectedSurfaceHints": "UNKNOWN"},
    {"id": "R6-P2-007", "severity": "P2", "dimension": "correctness", "title": "deep-loop SKILL.md run cycle (status after every record) differs from deep-loop.yaml (loop on next.stop)", "file": ".skilled/skills/system-deep-loop/deep-loop/SKILL.md", "line": 59, "findingClass": "doc drift", "scopeProof": "UNKNOWN", "affectedSurfaceHints": "UNKNOWN"},
    {"id": "R7-P2-001", "severity": "P2", "dimension": "correctness", "title": "State-binding refusal has no documented repair; a moved or re-created worktree blocks the loop permanently", "file": ".skilled/commands/deep/assets/deep-loop.yaml", "line": 38, "findingClass": "workflow-instruction gap", "scopeProof": "copied-packet probe: status exit 1 'bound to a different packet or worktree'; grep finds no rebind/repair text in deep-loop packet, command, workflow or loop-mode playbook", "affectedSurfaceHints": [".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:100", ".skilled/commands/deep/assets/deep-loop.yaml:38", ".skilled/skills/system-deep-loop/deep-loop/SKILL.md:106"]},
    {"id": "R8-P2-001", "severity": "P2", "dimension": "correctness", "title": "No workflow step carries out the declared no-progress exit and status prints no finding counts; capped or no_progress close reports zero open work while findings remain open", "file": ".skilled/commands/deep/assets/deep-loop.yaml", "line": 75, "findingClass": "workflow-instruction gap", "scopeProof": "probe pD: rotation cap 1, inspect p1=2, repair p1=1 fixed=1 -> status capped items_done 2/2 with no counts; grep finds no close-time step for the no-progress exit", "affectedSurfaceHints": [".skilled/commands/deep/assets/deep-loop.yaml:70-75", ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:661-670", ".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md:104"]}
  ],
  "remediationWorkstreams": [
    {"id": "WS-1", "priority": "P1", "title": "Rotation completion gate covers trailing non-repeat items", "findings": ["R1-P1-001"]},
    {"id": "WS-2", "priority": "P1", "title": "One Loop-row grammar shared by runner and goal lint", "findings": ["R2-P1-001", "R6-P2-006"]},
    {"id": "WS-3", "priority": "P1", "title": "Regenerate dsh and Vibe prompt stubs for /deep:loop", "findings": ["R5-P1-001"]},
    {"id": "WS-4", "priority": "P1", "title": "Hub-identity prompts defer instead of routing to loop", "findings": ["R9-P1-001"]},
    {"id": "ADV-A", "priority": "P2", "title": "Runner hardening and test coverage", "findings": ["R1-P2-001", "R3-P2-001", "R3-P2-002", "R3-P2-003", "R3-P2-004", "R6-P2-001", "R6-P2-002", "R6-P2-003", "R6-P2-004"]},
    {"id": "ADV-B", "priority": "P2", "title": "Workflow YAML instruction gaps", "findings": ["R2-P2-001", "R3-P2-005", "R6-P2-005", "R7-P2-001", "R8-P2-001"]},
    {"id": "ADV-C", "priority": "P2", "title": "Documentation, playbook and catalog drift", "findings": ["R1-P2-002", "R1-P2-003", "R4-P2-001", "R4-P2-002", "R4-P2-003", "R5-P2-001", "R5-P2-002", "R6-P2-007"]}
  ],
  "specSeed": [
    "loop-contract.md states that in a rotation, done, no_progress and capped also require every non-repeat item to be verified, or check rejects non-repeat rotation items whose after names a repeat item",
    "One Loop-row cap grammar is named once and both loop.cjs check and lint-goal-criteria.cjs implement it, with authoring-standards.md and loop-contract.md quoting the same rule",
    "Every .skilled/commands/**/*.md command has a generated prompt stub in each generated mirror tree (.dsh/prompts, .vibe/prompts), and the sync --check gates pass",
    "A prompt that names only the system-deep-loop hub scores zero modes and defers, and the canary fixture pins that case",
    "The workflow close step carries out the goal's declared no-progress exit and reports open findings from the last round"
  ],
  "planSeed": [
    "Fix getStatus rotation branch so a non-repeat item left unverified blocks done, and add a loop.test.cjs case for a non-repeat item after the final repeat item",
    "Extract the Loop-row patterns into one shared module or add a parity test that runs the same row matrix through both tools",
    "Run sync-prompts-dsh.cjs and sync-prompts-vibe.cjs, then rerun both with --check and require exit 0",
    "Drop or narrow the bare deep-loop keyword in hub-router.json loop-aliases, rebuild the compiled routing artifacts and add a hub-identity defer case to canary-cases.v1.json",
    "Rerun the R1 probe, the R2 cap matrix, the dsh and Vibe --check and the hub-only router prompts as closure evidence",
    "Rerun /deep:review with a scope that includes .dsh/SYNC.md, the packet spec.md and feature-catalog/loop-mode/loop-mode.md so the scope gate can pass"
  ],
  "findingClasses": {
    "state-transition/completion-gate gap": ["R1-P1-001"],
    "cross-tool contract parity gap": ["R2-P1-001"],
    "runtime-mirror parity drift": ["R5-P1-001"],
    "routing contract violation": ["R9-P1-001"],
    "validation gap": ["R1-P2-001"],
    "documentation drift": ["R1-P2-002", "R1-P2-003", "R4-P2-002", "R4-P2-003"],
    "doc drift": ["R6-P2-007"],
    "workflow-instruction gap": ["R2-P2-001", "R7-P2-001", "R8-P2-001"],
    "integrity gap in evidence gate": ["R3-P2-001"],
    "approval-to-execution trust gap": ["R3-P2-002"],
    "write-outside-boundary hardening": ["R3-P2-003"],
    "path canonicalisation inconsistency": ["R3-P2-004"],
    "shell-quoting gap in command template": ["R3-P2-005"],
    "completion-metadata drift": ["R4-P2-001"],
    "playbook coupling on open defect": ["R5-P2-001"],
    "descriptive catalog drift": ["R5-P2-002"],
    "error-handling consistency": ["R6-P2-001"],
    "duplication": ["R6-P2-002"],
    "dead code": ["R6-P2-003"],
    "test coverage gap": ["R6-P2-004"],
    "duplicated logic / doc-code drift": ["R6-P2-005"],
    "cross-file duplication": ["R6-P2-006"]
  },
  "affectedSurfacesSeed": [
    ".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs",
    ".skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs",
    ".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md",
    ".skilled/skills/system-deep-loop/deep-loop/SKILL.md",
    ".skilled/commands/deep/assets/deep-loop.yaml",
    ".skilled/commands/deep/loop.md",
    ".skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs",
    ".skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs",
    ".skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md",
    ".skilled/skills/system-deep-loop/hub-router.json",
    ".skilled/bin/lib/compiled-routing/009-parent-hub-rollout/002-system-deep-loop/fixtures/canary-cases.v1.json",
    ".skilled/skills/system-deep-loop/manual-testing-playbook/manual-testing-playbook.md",
    ".skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/rotation-stop-status.md",
    ".skilled/skills/system-deep-loop/manual-testing-playbook/loop-mode/verified-record-guard.md",
    ".skilled/skills/system-deep-loop/feature-catalog/loop-mode/loop-mode.md",
    ".dsh/prompts/deep-loop.md",
    ".vibe/prompts/deep-loop.md",
    "specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/spec.md"
  ],
  "fixCompletenessRequired": true
}
```

<!-- /ANCHOR:planning-trigger -->
<!-- ANCHOR:active-finding-registry -->
## 3. Active Finding Registry

Every finding below has disposition `active`. Source: `deep-review-findings-registry.json` `openFindings` for ID, severity, title, dimension and file:line, and `deltas/iter-*.jsonl` `findingDetails` for findingClass, scopeProof and affectedSurfaceHints. Evidence, impact and fix are condensed from the iteration file that raised each finding. Where `findingDetails` carries no scopeProof or affectedSurfaceHints, the field reads UNKNOWN.

### P0

None.

### P1

#### R1-P1-001 Rotation stop ignores a non-repeat item that depends on a repeat item

- Severity: P1. Dimension: correctness. Location: `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs:625`
- Evidence: `getStatus` decides `done`, `no_progress` and `capped` in a rotation from `completedRounds` and `roundFindings` alone (loop.cjs:625-636) and never checks that non-repeat items are verified. `getReadyItems` reads a non-repeat item's repeat dependency in `currentArea` (loop.cjs:685-700), so a dependency on the last repeat item is never done in the area being read. Probe (iterations 1, 7 and 10): rows `inspect` (repeat over `src, tests`) and `publish | inspect | ... | yes`, two clean verified records, then `status` printed `{"round":2,"items_done":2,"items_total":3,"stop":"done"}` and `next` printed `ready: []`. `publish` was never offered.
- Impact: a loop can close `done` with a declared, mutating item never run. The child-loop verify `grep -q '"stop":"done"'` (loop-contract.md:114) would pass a parent row on it.
- Fix recommendation: make the rotation stop branch require every non-repeat item to be verified (or read the dependency across areas), or make `check` reject non-repeat rotation items whose `after` names a repeat item and say so in the contract. Add a test for the trailing-item case.
- Disposition: active. findingClass: state-transition/completion-gate gap
- scopeProof: probe: publish after inspect, repeat inspect over src, tests. status done items_done 2/3
- affectedSurfaceHints: loop.cjs:625-636, loop.cjs:685-700, loop-contract.md:106-112, loop.test.cjs
- Downgrade trigger: `check` rejects such tables, or the contract states rotation done intentionally ignores trailing items.

#### R2-P1-001 Runner and goal lint accept different Loop-row cap wording in both directions

- Severity: P1. Dimension: correctness. Location: `.skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs:70`
- Evidence: the runner reads any number before `rounds|rotations|cycles|passes|generations` (`CAP_PATTERN`, loop.cjs:12, applied at :128), which loop-contract.md:20 states. The lint requires a qualifier or one of a few fixed phrases (lint-goal-criteria.cjs:70-75), accepts extra units (`re-runs`, `re-reviews`, :69) and number words (:68) the runner rejects, and scans any line of the Decisions or Completion sections (:316). authoring-standards.md:56 states the runner's rule. Probe matrix rerun in iterations 7 and 10: `Cap: 3 rounds` passes check and fails the lint, `Cap: at most 3 re-runs` and `Round cap 3` pass the lint and fail check, `Cap: at most 3 rotations` passes both.
- Impact: a goal written to the documented rule cannot pass both gates. Every mismatch fails loudly, so the cost is a fix cycle, not a silent wrong result.
- Fix recommendation: unify the cap grammar in one shared module or name one required form in both docs, and add a parity test that runs the same row matrix through both tools.
- Disposition: active. findingClass: cross-tool contract parity gap
- scopeProof: probe: 'Cap: 3 rounds' check ok / lint loop_cap exit 1. 'at most 3 re-runs', 'Round cap 3', 'at most twenty rounds', 'Round 3 is the last' lint clean / check exit 1
- affectedSurfaceHints: lint-goal-criteria.cjs:68-75, lint-goal-criteria.cjs:316, loop.cjs:12, loop-contract.md:20, authoring-standards.md:56, lint-goal-criteria.test.cjs:359
- Downgrade trigger: both docs name one shared cap form as required, or the two patterns are unified.

#### R5-P1-001 /deep:loop has no prompt stub in the dsh and Vibe runtime mirrors

- Severity: P1. Dimension: traceability. Location: `.dsh/SYNC.md:38` (outside the 33-file scope, one of the three findings behind the scope gate failure)
- Evidence: `.dsh/prompts/` and `.vibe/prompts/` hold `deep-research.md` and `deep-review.md` but no `deep-loop.md`. `sync-prompts-dsh.cjs --check` prints `MISSING .dsh/prompts/deep-loop.md` with exit 1, and `sync-prompts-vibe.cjs --check` prints `MISSING .vibe/prompts/deep-loop.md` with exit 1 (iterations 5, 7 and 10). Codex and pi checks pass, claude and cursor are symlinks, opencode is byte-identical. `.dsh/SYNC.md:63` says to run the generator when a command file is added.
- Impact: a dsh or Vibe session asked to run `/deep-loop` finds no prompt stub, and the documented prompt drift gate exits 1.
- Fix recommendation: run `sync-prompts-dsh.cjs` and `sync-prompts-vibe.cjs`, then rerun both with `--check` and require exit 0.
- Disposition: active. findingClass: runtime-mirror parity drift
- scopeProof: command doc in review target, mirror trees named in dimension binding
- affectedSurfaceHints: `.dsh/prompts/deep-loop.md`, `.vibe/prompts/deep-loop.md`
- Downgrade trigger: evidence that the stubs are regenerated by a release step and the drift check is not a merge gate.

#### R9-P1-001 Hub-only prompts route to the loop mode instead of deferring

- Severity: P1. Dimension: correctness. Location: `.skilled/skills/system-deep-loop/hub-router.json:45`
- Evidence: hub-router.json:18 says a prompt naming only the hub scores zero modes and defers. The scorer folds hyphens and matches substrings, so the loop keyword `deep-loop` is a substring of four of the five `hub-identity` keywords (hub-router.json:48). The live `compiled-route.cjs --hub system-deep-loop` returned `action route, workflowMode loop` for "use the system-deep-loop skill" and "which deep loop workflow fits this task" (iterations 9 and 10). The canary fixture has no hub-identity case.
- Impact: the default front door routes hub-only prompts to a mode marked `mutatesWorkspace: true`. Harm is bounded because `/deep:loop` still asks setup questions before any mutation.
- Fix recommendation: drop or narrow the bare `deep-loop` keyword in `loop-aliases`, rebuild the compiled routing artifacts, and add a hub-identity defer case to `canary-cases.v1.json`.
- Disposition: active. findingClass: routing contract violation
- scopeProof: hub-router.json and canary-cases.v1.json are in the 33-file scope
- affectedSurfaceHints: hub-router.json loop-aliases, canary-cases.v1.json hub-identity defer case, compiled routing artifacts
- Downgrade trigger: the hub contract makes loop the hub-name default, or a later routing stage is shown to defer these prompts.

### P2

| ID | Title | Dimension | File:line | Evidence | Impact | Fix recommendation | findingClass | scopeProof | affectedSurfaceHints |
|---|---|---|---|---|---|---|---|---|---|
| R1-P2-001 | `check` accepts duplicate repeat ids and areas | correctness | `deep-loop/scripts/loop.cjs:180` | `parseRepeatLine` never rejects duplicates (loop.cjs:180-188), contract line 32 says each must appear once | `repeat: inspect, inspect over src, src` passes check and reaches `done` after one record | Reject duplicate ids and areas in `parseRepeatLine` and add a test | validation gap | probe repeat: inspect, inspect over src, src gives ok true, one record gives done 2/4 | loop.cjs:180-188, loop-contract.md:32 |
| R1-P2-002 | Contract field table says `findings` is on every rotation record | correctness | `deep-loop/references/loop-contract.md:80` | Runner writes `null` unless count flags were passed (loop.cjs:787-791), test 644 accepts it, contract line 96 states the narrower rule | A consumer parsing `loop-state.jsonl` from the table meets unexpected nulls | Align the field table with line 96 | documentation drift | loop.cjs:734-738, 787-791 vs contract 80 and 96, test 644 | loop-contract.md:80, loop.cjs:787-791 |
| R1-P2-003 | SKILL.md still states old per-shape `after` rules | correctness | `deep-loop/SKILL.md:52` | Contract line 34 says any shape may use `after`, loop.cjs:370-374 enforces only the repeat-line rule | Authors add or strip `after` edges for no reason | Replace SKILL.md:52 with the single shape rule | documentation drift | SKILL.md:52 vs contract 34, loop.cjs 370-374, tests 275/290 | SKILL.md:52 |
| R2-P2-001 | `finding_counts` asks for a failed row with a note the template cannot carry | correctness | `commands/deep/assets/deep-loop.yaml:52` | `record_command` (yaml:53) has no `--note`, `quoting_rule` (yaml:54) omits it, `status_rules.failed` (yaml:59) covers only nonzero verify | An AI filling the template literally emits empty count flags (exit 2) or records 0 | Add a `--note` variant of the record template, quote it, and widen the failed rule | workflow-instruction gap | direct read deep-loop.yaml:52-60 vs loop.cjs:404-459, 734-797 | deep-loop.yaml:53, :54, :59, loop-contract.md:96 |
| R3-P2-001 | `record --status verified` accepts any `--verify-cmd` | security | `deep-loop/scripts/loop.cjs:739` | Guard checks only presence and exit 0 (loop.cjs:739-740), no reader of `verify.cmd` or `repair.new_cmd`. Probe closed an item with `--verify-cmd 'true'` | The evidence gate rests on the caller recording the command it ran. The substituted command stays visible in the row | Compare the recorded command with the declared or latest repaired verify, or document the trusted-caller limit in the contract | integrity gap in evidence gate | only verified guard is loop.cjs:739-740, no reader of verify.cmd or repair.new_cmd | loop.cjs, loop-contract.md, verified-record-guard.md |
| R3-P2-002 | Approved `loop.md` and `goal.md` are not pinned | security | `deep-loop/scripts/loop.cjs:752` | `checkPacket` re-reads both files on every call (loop.cjs:350-357, 752), rows carry no digest | A mutating executor can rewrite a verify cell or the cap mid-loop with no trace in state | Store a contract digest on the first row and refuse or report on mismatch | approval-to-execution trust gap | checkPacket is the only reader and runs per call, rows carry no contract digest | loop.cjs, deep-loop.yaml, loop-contract.md |
| R3-P2-003 | Symlinked or dangling `loop-state.jsonl` writes outside the packet | security | `deep-loop/scripts/loop.cjs:813` | State path built without lstat or realpath (loop.cjs:487), appended at 520-522 and 813-814. Dangling-link probe created the outside target | Bounded: whoever plants the link already controls the executed verify cells | Refuse a state file that is a symlink or whose realpath leaves the packet | write-outside-boundary hardening | state path built at loop.cjs:487 without lstat/realpath, appends at 520-522 and 813-814 | loop.cjs |
| R3-P2-004 | Non-git binding uses the unresolved path | security | `deep-loop/scripts/loop.cjs:478` | Git branch uses realpath (loop.cjs:472), fallback uses `path.resolve` (478-481). Probe through a symlinked dir was later refused | Same packet reached two ways is refused (fails closed, availability only) | Realpath the fallback branch too | path canonicalisation inconsistency | resolveBinding loop.cjs:464-484 is sole producer of binding values | loop.cjs |
| R3-P2-005 | `{spec_folder}` interpolated unquoted into four runner commands | security | `commands/deep/assets/deep-loop.yaml:53` | yaml:13, 35, 53, 69 put `--packet {spec_folder}` bare, `quoting_rule` omits it | A path with a space splits (exit 2), a path with `$(...)` is expanded by the shell | Single-quote `{spec_folder}` and add it to `quoting_rule` | shell-quoting gap in command template | deep-loop.yaml:13,35,53,69 are the only shell sinks for spec_folder | deep-loop.yaml, loop.md |
| R4-P2-001 | Parent phase map and child spec status read Pending or Draft for shipped phases | correctness | `specs/.../008-dynamic-loop-mode/spec.md:94` (outside scope) | Phase map lists phases 2 to 8 as Pending (spec.md:94-101), children 001-006 say Draft, goal.md marks every criterion Done | A resuming operator re-opens shipped phases | Reconcile packet completion metadata | completion-metadata drift | status rows of parent and child spec.md only | parent spec.md phase map, child spec.md Status rows 001-006 |
| R4-P2-002 | Contract record synopsis omits `--p0`, `--p1`, `--fixed` | correctness | `deep-loop/references/loop-contract.md:96` | loop.cjs:733-737 refuses a verified rotation repeat record without them | A caller building from the synopsis gets exit 1 | Add the three flags to the synopsis | documentation drift | loop.cjs:404 accepts and loop.cjs:733-737 enforces the flags | loop-contract.md Record work synopsis |
| R4-P2-003 | Playbook coverage note names hub 2.3.0.0 | correctness | `manual-testing-playbook/manual-testing-playbook.md:36` | Hub is 2.3.0.1 (SKILL.md:3), which changed LM-001 and LM-004 | A pinned playbook run is recorded against the wrong release | Update the note to 2.3.0.1 | documentation drift | single line, SKILL.md:3 is 2.3.0.1 | manual-testing-playbook.md coverage note |
| R5-P2-001 | LM-004 records `--verify-cmd true` instead of its declared verify | traceability | `manual-testing-playbook/loop-mode/rotation-stop-status.md:88` | Fixture declares `node inspect.cjs` (:68, :84) but records `true` (:88, :91) | A fix to R3-P2-001 makes LM-004 fail with no stop-status defect | Record the declared verify in the scenario | playbook coupling on open defect | playbook file in review target | rotation-stop-status.md:88,91 |
| R5-P2-002 | Loop-mode catalog entry omits `deep-loop.yaml` | traceability | `feature-catalog/loop-mode/loop-mode.md:34` (outside scope) | Implementation table lists command, SKILL.md, contract and runner, not the workflow YAML | Maintainers tracing finding_counts or quoting find no pointer | Add `deep-loop.yaml` to the table | descriptive catalog drift | catalog entry and YAML are review-target surfaces | loop-mode.md Implementation table |
| R6-P2-001 | Runner catch-all discards the error | correctness | `deep-loop/scripts/loop.cjs:813` | Generic catches at loop.cjs:806-815 and :851-855 print only `unable to run loop <command>`. `chmod 444` probe gave no EACCES text | I/O failures and code bugs read as a contract refusal (exit 1), the workflow points the operator at a contract that is fine | Include the error message and use a distinct exit code for internal errors | error-handling consistency | UNKNOWN | UNKNOWN |
| R6-P2-002 | `check` has its own argument parser beside `parseRunnerArgs` | correctness | `deep-loop/scripts/loop.cjs:828` | `main` parses `check --packet` separately (loop.cjs:828-855) from `parseRunnerArgs` (400-462) | Flag and exit-mapping changes must be made twice | Route `check` through `parseRunnerArgs` | duplication | UNKNOWN | UNKNOWN |
| R6-P2-003 | `getStatus` progress count has two branches computing the same value | correctness | `deep-loop/scripts/loop.cjs:651` | The `every` branch equals the filter count (loop.cjs:646-659) | Suggests a special case that does not exist | Collapse to the filter count | dead code | UNKNOWN | UNKNOWN |
| R6-P2-004 | Runner tests never exercise error paths or the non-git binding | correctness | `deep-loop/scripts/tests/loop.test.cjs:59` | Every runner test uses `git: true`, grep for `invalid JSON`, `must be an integer`, `unable to run` returns nothing | Regressions in the fallback binding and error paths pass all 51 tests | Add tests for the non-git binding, invalid JSON, integer validation and the catch-all | test coverage gap | UNKNOWN | UNKNOWN |
| R6-P2-005 | `step_report` derives open items that `status` never prints | correctness | `commands/deep/assets/deep-loop.yaml:75` | `status` prints counts only (loop.cjs:661-670), prose rule is per item while the runner rule is per area and round (547-554) | Prose and runner disagree for repeat items | Have `status` print open units and report from that | duplicated logic / doc-code drift | UNKNOWN | UNKNOWN |
| R6-P2-006 | Loop-row patterns copied between runner and lint with comment-only coupling | maintainability | `deep-loop/scripts/loop.cjs:13` | `Loop\s*:` (loop.cjs:101, :121) vs `Loop:\s*` (lint :63). `Loop : rotation` passes check and is not linted | Lint under-checks a runner-valid row. Refines R2-P1-001 | Fold into the WS-2 shared grammar | cross-file duplication | UNKNOWN | UNKNOWN |
| R6-P2-007 | SKILL.md run cycle differs from the workflow | correctness | `deep-loop/SKILL.md:59` | SKILL.md runs `status` after every record, deep-loop.yaml:33-43 loops on `next.stop` | An agent loading both gets two control flows | Align SKILL.md "Run the Loop" with the YAML | doc drift | UNKNOWN | UNKNOWN |
| R7-P2-001 | State-binding refusal has no documented repair | correctness | `commands/deep/assets/deep-loop.yaml:38` | yaml:38 names a binding repair that no surface defines, copied-packet probe exits 1 | A moved or re-created worktree blocks the loop for good | Document an archive-and-restart step or add a runner rebind path | workflow-instruction gap | copied-packet probe: status exit 1 'bound to a different packet or worktree', grep finds no rebind/repair text | loop-contract.md:100, deep-loop.yaml:38, SKILL.md:106 |
| R8-P2-001 | No step carries out the declared no-progress exit, and `status` prints no finding counts | correctness | `commands/deep/assets/deep-loop.yaml:75` | Probe pD: cap 1 rotation with open P1 counts closed `capped, items_done 2/2` with no follow-ups | A capped or no_progress close reports zero open work while findings remain open | Add a close step that executes the declared exit and surfaces last-round counts | workflow-instruction gap | probe pD: rotation cap 1, inspect p1=2, repair p1=1 fixed=1 gives status capped items_done 2/2 with no counts | deep-loop.yaml:70-75, loop.cjs:661-670, loop-contract.md:104 |

Path prefixes in the table are relative to `.skilled/skills/system-deep-loop/` unless they start with `commands/` (relative to `.skilled/`) or `specs/`.

<!-- /ANCHOR:active-finding-registry -->
<!-- ANCHOR:remediation-workstreams -->
## 4. Remediation Workstreams

P0: none.

P1, in order:

1. **WS-1 Rotation completion gate** (R1-P1-001). Change the rotation branch of `getStatus` and the dependency-area read in `getReadyItems`, or reject the table at `check`. Add the trailing-item test. Closure: rerun the R1 probe and require `publish` to be offered or `check` to refuse.
2. **WS-2 Shared Loop-row grammar** (R2-P1-001, with R6-P2-006). One cap and shape grammar for `loop.cjs` and `lint-goal-criteria.cjs`, docs quoting it once, and a parity test. Closure: the R2 cap matrix gives the same verdict in both tools.
3. **WS-3 Runtime mirror regeneration** (R5-P1-001). Generate `.dsh/prompts/deep-loop.md` and `.vibe/prompts/deep-loop.md`. Closure: both `--check` runs exit 0.
4. **WS-4 Hub-identity defer** (R9-P1-001). Narrow the loop keyword, rebuild compiled routing, add a canary case. Closure: the hub-only prompts return defer from `compiled-route.cjs --hub system-deep-loop`.

P2 advisories, separate from the required work:

- **ADV-A Runner hardening and tests:** R1-P2-001, R3-P2-001, R3-P2-002, R3-P2-003, R3-P2-004, R6-P2-001, R6-P2-002, R6-P2-003, R6-P2-004.
- **ADV-B Workflow YAML instruction gaps:** R2-P2-001, R3-P2-005, R6-P2-005, R7-P2-001, R8-P2-001.
- **ADV-C Documentation, playbook and catalog drift:** R1-P2-002, R1-P2-003, R4-P2-001, R4-P2-002, R4-P2-003, R5-P2-001, R5-P2-002, R6-P2-007. R5-P2-001 should land together with any R3-P2-001 fix.

<!-- /ANCHOR:remediation-workstreams -->
<!-- ANCHOR:spec-seed -->
## 5. Spec Seed

- loop-contract.md states that a rotation reaches `done`, `no_progress` or `capped` only when every non-repeat item is also verified, or that `check` rejects a non-repeat rotation item whose `after` names a repeat item.
- One Loop-row grammar (shape token, cap phrase, units, number words) is defined once, and both the runner and the goal lint implement it. authoring-standards.md and loop-contract.md quote the same rule.
- Every command file has a prompt stub in each generated mirror tree, and the dsh and Vibe `--check` gates are part of the feature's done criteria.
- A prompt that names only the system-deep-loop hub defers, and the canary fixture carries that case.
- The workflow close step executes the goal's declared no-progress exit and reports last-round finding counts and open units from runner output.
- The runner documents or enforces its trust model for `--verify-cmd`, state-file location and contract pinning.

<!-- /ANCHOR:spec-seed -->
<!-- ANCHOR:plan-seed -->
## 6. Plan Seed

1. Patch `getStatus` and `getReadyItems` (or `checkPacket`) for R1-P1-001 and add a `loop.test.cjs` case for a non-repeat item after the final repeat item.
2. Extract the Loop-row patterns shared by `loop.cjs` and `lint-goal-criteria.cjs`, or add a parity test over the R2 cap matrix plus the `Loop :` spacing case. Update loop-contract.md:20 and authoring-standards.md:56.
3. Run `sync-prompts-dsh.cjs` and `sync-prompts-vibe.cjs`, then `--check` on both.
4. Edit `hub-router.json` loop-aliases, rebuild the compiled routing artifacts, add a hub-identity defer case to `canary-cases.v1.json`, and rerun the canary.
5. Batch the ADV-A runner fixes with their tests, then the ADV-B YAML edits, then the ADV-C doc edits.
6. Rerun the runner suite (51 tests at handoff), the goal-lint directory suite (47 at handoff), `parent-skill-check.cjs` and the four loop-mode playbook scripts.
7. Update `check-documentation-drift.cjs` for three mode families (see Deferred Items).
8. Rerun `/deep:review` with a scope that includes `.dsh/SYNC.md`, the packet `spec.md` and `feature-catalog/loop-mode/loop-mode.md`, so the scope gate can pass, and with the traceability protocols rerun from the fixed state so the coverage gate can pass.

<!-- /ANCHOR:plan-seed -->
<!-- ANCHOR:traceability-status -->
## 7. Traceability Status

The coverage gate failed with `traceability-incomplete` (reducer record: `spec_code` and `feature_catalog_code` partial, `agent_cross_runtime` fail). Reducer summary: required 6, executed 6, pass 3, partial 2, fail 1, blocked 0, gatingFailures 1.

### Core protocols

| Protocol | Gate class | Status | Evidence | Unresolved drift |
|---|---|---|---|---|
| `spec_code` | hard | partial | loop.cjs:625, lint-goal-criteria.cjs:70. Phase REQ proofs for 008, 004 and 005 rerun and pass (iteration 4). Stop order, verified and repaired guards, area binding and exit codes match the contract | R1-P1-001, R2-P1-001, R3-P2-001, R3-P2-002, R4-P2-002, R8-P2-001, and the hub-router.json:18 defer contract broken by R9-P1-001 |
| `checklist_evidence` | hard | pass | 008 tasks Verify lines rerun: runner 51/51, goal-lint 47/47, `parent-skill-check.cjs` exit 0 (loop.test.cjs:730, 008 implementation-summary.md:126) | None |

### Overlay protocols

| Protocol | Gate class | Status | Evidence | Unresolved drift |
|---|---|---|---|---|
| `skill_agent` | advisory | pass | hub-router.json:33, mode-registry loop entry matches command-metadata.json:99 and leaf-manifest.json:5-8 | None |
| `agent_cross_runtime` | advisory | fail | `.dsh/SYNC.md:38`, `:63`. dsh and Vibe `--check` exit 1 | R5-P1-001 |
| `feature_catalog_code` | advisory | partial | loop-mode.md:26 claims match loop.cjs:752 | R5-P2-002 |
| `playbook_capability` | advisory | pass in the registry's final record (iteration 10, probe template). Earlier iterations and the strategy table read partial | All four LM bash blocks rerun in iteration 5 with every Expected Signal observed | R4-P2-003, R5-P2-001, and no scenario covers a capped close with open finding counts (iteration 8) |

- `AC_COVERAGE`: **exempt**. The phases are Level 1 and have no `acceptance-criteria.md`. Covered/total and floor: not applicable.

The Resource Map Coverage Gate section is omitted because `resource_map_present` is false in the config.

<!-- /ANCHOR:traceability-status -->
<!-- ANCHOR:deferred-items -->
## 8. Deferred Items

- **Scope gap, not an active finding:** `.skilled/skills/system-deep-loop/runtime/scripts/check-documentation-drift.cjs:372` hardcodes two mode families and errors when the count differs. With deep-loop added to `mode-registry.json` there are three packets, so the checker exits 1 with `family count mismatch: 3` (iteration 9). The file is outside the 33-file review scope. An in-scope change breaks an out-of-scope gate, so the remediation plan should carry it.
- **Scope-gate follow-up:** R5-P1-001, R4-P2-001 and R5-P2-002 cite files outside `reviewScopeFiles`. They stay active, but a re-review with those files in scope is needed before the scope gate can pass.
- **Defensive guard, not filed:** the workflow has no guard for `stop: continue` with an empty `ready` list (deep-loop.yaml:41-44). No reachable state was found in iterations 2 and 8.
- **Recorded edge, not filed:** a graph dependency reopened by a `repaired` row after its dependents verified leaves those dependents verified (iteration 7). The contract makes no invalidation promise.
- **Known residual from the packet:** the verify-cell rule is guidance only, and the runner cannot tell whether a verify command can fail.
- **Frontier:** the findings registry carries no `frontier` object, so no exhausted or blocked frontier nodes are listed.

<!-- /ANCHOR:deferred-items -->
<!-- ANCHOR:dimension-expansion-map -->
## Dimension Expansion Map

This section records breadth only. It does not change the verdict, hasAdvisories, the finding registry or the self-check results.

- `divergence.saturatedDirections`: none recorded (empty).
- Completed pivots (`divergence.completed`): none recorded (empty).
- Failed pivots (`divergence.failed`): none recorded (empty).
- Audited overrides (`divergence.overrides`): none recorded (empty).
- Started pivots (`divergence.started`): none recorded (empty). `currentFocus`: empty.
- Stuck-recovery pivot from the state log (not in reducer `divergence`): `stuckRecovery` event from iteration 9, strategy `change-granularity`, target dimension maintainability, logged outcome `pending`. The iteration it drove found R9-P1-001.
- Council artifact references: none.
- Selected review directions, by iteration: 1 runner logic vs contract (correctness), 2 workflow YAML and goal-lint parity (correctness), 3 path, write and shell surfaces (security), 4 spec_code and checklist_evidence (traceability), 5 playbook, catalog and runtime-mirror overlays (traceability), 6 structure, duplication, errors and tests (maintainability), 7 adversarial P1 re-verification (correctness, traceability), 8 security escalation check and close step (security, correctness, traceability), 9 function-level recovery on hub routing (maintainability), 10 final P1 recheck, loop-aliases overlap and P0 sweep (all four).
- Remaining frontier (`divergence.remainingFrontier`): none recorded (empty).

<!-- /ANCHOR:dimension-expansion-map -->
<!-- ANCHOR:search-ledger -->
## 9. Search Ledger

- hasSearchDebt: false. `searchDebt` is empty.
- `searchCoverage`: requiredBugClasses `trust_boundary`, `path_traversal`, `state_transition`, `contract_drift`. Covered: `contract_drift`. Ruled out: `trust_boundary`, `path_traversal`, `state_transition`. Deferred: none. Blocked: none. graphCoverageMode: `graphless_fallback`.
- `candidateCoverage`: covered 24, ruledOut 12, deferred 0, blocked 0.

| Bug class | Covered | Ruled out | Iterations |
|---|---|---|---|
| state_transition | yes | yes | 1, 2, 7, 8 |
| validation_gap | yes | no | 1 |
| doc_drift | yes | no | 1 |
| off_by_one | no | yes | 1 |
| contract_parity | yes | yes | 2, 7 |
| shell_quoting | no | yes | 2 |
| path_traversal | yes | yes | 3, 8 |
| symlink_write | yes | no | 3 |
| shell_injection | yes | no | 3 |
| integrity_bypass | yes | no | 3 |
| injection_or_spoofing | no | yes | 3 |
| integrity gap in evidence gate | yes | no | 3 |
| approval-to-execution trust gap | yes | no | 3 |
| write-outside-boundary hardening | yes | no | 3 |
| path canonicalisation inconsistency | yes | no | 3 |
| shell-quoting gap in command template | yes | no | 3 |
| runtime_mirror_drift | yes | no | 5 |
| playbook_behavior_mismatch | yes | no | 5 |
| catalog_code_drift | yes | no | 5 |
| registry_wiring | no | yes | 5 |
| error_handling | yes | yes | 6, 7 |
| duplication | yes | no | 6 |
| dead_code | yes | no | 6 |
| test_gap | yes | no | 6 |
| doc_code_drift | yes | no | 6 |
| parity_drift | yes | no | 6 |
| brittle_tests | no | yes | 6 |
| state_binding_recovery | yes | no | 7 |
| mirror_drift | no | yes | 7 |
| boundary_value | no | yes | 7 |
| contract_drift | yes | no | 8 |
| trust_boundary | no | yes | 8 |

`ruledOutCandidates` (17 entries):

| Iter | ID | Dimension | Bug class | Reason | Evidence |
|---|---|---|---|---|---|
| 1 | SL-005 | correctness | off_by_one | loop bound correct, verified by direct read | loop.cjs:563 |
| 2 | SL-2-003 | correctness | shell_quoting | correct shell practice, verified by direct read | deep-loop.yaml:54 |
| 2 | SL-2-004 | correctness | state_transition | rounds complete on repeat units only, deps resolve on verified rows | loop.cjs:553, deep-loop.yaml:41 |
| 3 | SL-3-R1 | security | injection_or_spoofing | splitMarkdownRow unescapes (loop.cjs:56-58), probe confirmed | loop.cjs:56 |
| 3 | SL-3-R2 | security | injection_or_spoofing | ID_PATTERN enforced (loop.cjs:11, 260) | loop.cjs:56 |
| 3 | SL-3-R3 | security | injection_or_spoofing | JSON-escaped quotes cannot match | loop.cjs:56 |
| 3 | SL-3-R4 | security | injection_or_spoofing | mirrors carry no own command text | loop.cjs:56 |
| 5 | SL-004 | traceability | registry_wiring | wiring consistent, verified by direct read | command-metadata.json:99 |
| 6 | SL-6-8 | maintainability | brittle_tests | deliberate lock on quoting and exit rules | loop.test.cjs:691 |
| 7 | SL-701 | correctness | state_transition | already recorded as R1-P1-001, reconfirmed at P1 | loop.cjs:625 |
| 7 | SL-702 | traceability | contract_parity | already recorded as R2-P1-001 and R6-P2-006 | loop.cjs:12, lint-goal-criteria.cjs:63 |
| 7 | SL-703 | traceability | mirror_drift | already recorded as R5-P1-001, reconfirmed at P1 | .dsh/SYNC.md:38 |
| 7 | SL-704 | correctness | error_handling | no wrong stop value or silent pass reachable, P2 retained | loop.cjs:813, deep-loop.yaml:38, :61 |
| 7 | SL-705 | correctness | boundary_value | loop.test.cjs:429-430 asserts capped for 0 rotations | loop.test.cjs:429 |
| 8 | SL-801 | security | trust_boundary | caller can equally misreport `--exit`, cmd matching adds no boundary | loop.cjs:739, SKILL.md:65 |
| 8 | SL-802 | security | path_traversal | no capability beyond deep-loop.yaml:50 verify execution | loop.cjs:487-492, loop.cjs:801 |
| 8 | SL-804 | correctness | state_transition | not reproduced, every continue state had a ready item | loop.cjs:674-710 |

`cleanSearchProof` (17 entries, the same candidates with their proof field): SL-005 "verified by direct read", SL-2-003 "verified by direct read", SL-2-004 "rounds complete on repeat units only, deps resolve on verified rows", SL-3-R1 "splitMarkdownRow unescapes (loop.cjs:56-58), probe confirmed", SL-3-R2 "ID_PATTERN enforced (loop.cjs:11,260)", SL-3-R3 "JSON-escaped quotes cannot match", SL-3-R4 "mirrors carry no own command text", SL-004 "verified by direct read", SL-6-8 "deliberate lock on quoting and exit rules", SL-701 "already recorded as R1-P1-001, reconfirmed at P1", SL-702 "already recorded as R2-P1-001 and R6-P2-006", SL-703 "already recorded as R5-P1-001, reconfirmed at P1", SL-704 "no wrong stop value or silent pass reachable", SL-705 "loop.test.cjs:429-430 asserts capped for 0 rotations", SL-801 "caller can equally misreport --exit, cmd matching adds no boundary", SL-802 "no capability beyond deep-loop.yaml:50 verify execution", SL-804 "every continue state had a ready item".

<!-- /ANCHOR:search-ledger -->
<!-- ANCHOR:audit-appendix -->
## 10. Audit Appendix

### Convergence summary

- Stop: `maxIterationsReached` at 10 of 10, stop policy `max-iterations`, terminal gate run 11.
- Terminal gates: `evidence` pass (`all-findings-cited`), `scope` fail (`findings-out-of-scope`), `coverage` fail (`traceability-incomplete`).
- newFindingsRatio by iteration: 1.00, 0.43, 0.26, 0.14, 0.24, 0.18, 0.03, 0.04, 0.12, 0.00.
- convergenceScore 1.00. graphConvergenceScore 0.96 (dimensionCoverage 1, evidenceDensity 0.77, findingStability 0.97, hotspotSaturation 1, p0ResolutionRate 1). graphDecision `CONTINUE`, graphBlockers none.
- Graph convergence returned `STOP_BLOCKED` for iterations 1 to 6 on dimension coverage below 80%, and `CONTINUE` from iteration 7 on. No blocked-stop events were recorded.
- Claim adjudication: iteration 1 first failed on a missing typed packet for R1-P1-001, then passed. Every later adjudication passed. Iteration 10 adjudicated R10-P1-001..004 to `none`.
- Each iteration file ended with `Review verdict: CONDITIONAL`, and the dashboard and strategy Next Focus also expected CONDITIONAL. The bound final verdict is FAIL because the terminal gate run failed `scope` and `coverage`.
- Registry totals: 27 open (0/4/23), 4 resolved (the R10 recheck records). persistentSameSeverity: R3-P2-003 (P2 from iteration 3 to 8). severityChanged: none. Corruption warnings: none.

### Coverage summary

| Dimension | Iterations | Open findings (dashboard) |
|---|---|---|
| correctness | 1, 2, 7, 8, 10 | 18 |
| security | 3, 8, 10 | 5 |
| traceability | 4, 5, 7, 8, 10 | 3 |
| maintainability | 6, 9, 10 | 1 |

All four dimensions are marked covered in `dimensionCoverage`. Several iteration 6 maintainability findings carry `correctness` as their registry dimension.

### Ruled-out claims

- Off-by-one in `completedRounds`, cap first-match parsing, and blocked detection across rounds (iteration 1).
- Workflow treating a `next` refusal as a stop value, continuing after a refused `record`, and command mirror drift in the claude, cursor, codex and pi mirrors (iteration 2).
- Pipe-escaping in verify cells, shell injection through item ids, child-loop verify spoofing, and mirror-specific quoting drift (iteration 3).
- `--diff-read` remnants, the feature catalog missing the loop mode, and a goal-lint test count mismatch (iteration 4).
- Feature catalog runner claims overstated, and the classification catalog still naming two modes (iteration 5).
- `RefusalError` placement, brittle YAML text-match tests, and the redundant `phase_loop` repeat flag (iteration 6).
- A zero cap as a defect, escalating the error-path group to P1, and escalating R6-P2-006 to P1 (iteration 7).
- R3-P2-001 and R3-P2-003 to P1, `round` exceeding cap in capped status, and a workflow hang on empty `ready` (iteration 8).
- Changelog v2.3.0.1 overclaiming, command-metadata drift from `loop.md`, and `depth-capped frontier` as a misroute source (iteration 9).
- Other loop-aliases keywords misrouting research or review prompts (ties fall to the designed clarify), and escalating any open P1 to P0 (iteration 10).

### Sources reviewed

- The 33 `reviewScopeFiles` in `deep-review-config.json`.
- Context outside scope, used as evidence only: `.dsh/SYNC.md`, `.dsh/prompts/`, `.vibe/prompts/`, `.opencode/commands/deep/loop.md`, the dsh, Vibe, codex and pi `sync-prompts` scripts, `.skilled/bin/compiled-route.cjs`, `canary-router.cjs`, `check-documentation-drift.cjs`, `feature-catalog/loop-mode/loop-mode.md`, `feature-catalog.md`, `.skilled/commands/doctor/scripts/parent-skill-check.cjs`, and the packet spec, plan, tasks, implementation-summary and goal docs.
- Empirical probes ran against throwaway packets in a scratchpad outside the repository. No review target was modified.

### Cross-reference appendix

#### Core Protocols

| Protocol | Status | Last iteration | Notes |
|---|---|---|---|
| `spec_code` | partial | 10 | R1 and R2 reprobes from the final state, runner gaps against loop-contract.md still open |
| `checklist_evidence` | pass | 4 | runner 51/51, goal-lint 47/47, parent-skill-check exit 0 |

#### Overlay Protocols

| Protocol | Status | Last iteration | Notes |
|---|---|---|---|
| `skill_agent` | pass | 10 | loop signal resources match the registry loop entry |
| `agent_cross_runtime` | fail | 10 | dsh and Vibe prompt `--check` exit 1 (R5-P1-001) |
| `feature_catalog_code` | partial | 5 | runner claims hold, YAML missing from the source table (R5-P2-002) |
| `playbook_capability` | pass in the registry's final record (probe template), partial in earlier iterations and the strategy table | 10 | R4-P2-003 and R5-P2-001 open |

<!-- /ANCHOR:audit-appendix -->

## Re-review Decision

- Generation: 1 of 3
- Outcome: fixAndRerun
- Active P0/P1: 0/4, distinct 0/4
- Next: Fix the active P0 and P1 findings, then run `/deep:review --rereview` to open generation 2 of 3.
