---
title: "Tasks: Phase 4: rebuild-and-verify"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "rebuild and verify tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: Phase 4: rebuild-and-verify

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:notation -->
## Task Notation

| Prefix | Meaning |
|--------|---------|
| `[ ]` | Pending |
| `[x]` | Completed |
| `[P]` | Parallelizable |
| `[B]` | Blocked |

**Task Format**: `T### [P?] Description (file path). Verify: <command> prints <expected output>`
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Record main baselines for the touched suites (main checkout). Verify: counts written to scratch. Evidence: hub registry 18/22, sk-skill-check 57/57, rule-checks 88/88, cite-drift 67/67 and 5/5, README parity PASS, fan-out 158/158, spec-kit retrieval 177 plus 1 skipped, advisor 3,586 plus 4 skipped, advisor Python 137/0
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T002 Rebuild the advisor graph and database (system-skilled-advisor). Verify: skill-graph.json has no cli-classifier. Evidence: `init-skill-graph.sh` exit 0 with 14 skills in sync, the JSON and the SQLite dump hold 0 matches, the advisor `dist` was rebuilt, and three research snapshots of the old database were pruned and vacuumed
- [x] T003 Rebuild compiled routing for the renamed hub (compiled-routing). Verify: the sync check passes. Evidence: three stale manifests re-minted with `compiled-route-manifest.cjs refresh` and mirrored to the authored copies. `compiled-route-sync.cjs --check` and `--verify` pass, and 8 of 8 hubs serve compiled
- [x] T004 Regenerate trigger index and retrieval fixtures (system-spec-kit). Verify: no old name remains. Evidence: `generate-trigger-index.mjs` rewrote the index and three fixtures, `--check` exits 0, and each file holds 0 matches
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T005 Run the suites and the final grep (repository root). Verify: counts match or beat main and the grep prints only this program's docs. Evidence: every suite matches main or loses only deleted Jev tests, the advisor suite is 3,586 plus 4 skipped as on main, and the raw sweep leaves only image bytes and one false positive
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Final grep and suites pass
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---
