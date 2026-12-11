---
title: "Tasks: OpenScale two-slot concurrency limit for cli-pi and cli-opencode"
description: "Task Format: T### [P?] Description (file path). Verify: <command> prints <expected output>"
trigger_phrases:
  - "openscale concurrency limit tasks"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: tasks-core | v2.4 -->
# Tasks: OpenScale two-slot concurrency limit for cli-pi and cli-opencode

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

`S` is `.skilled/skills/system-cli-orchestration/cli-pi/scripts/openscale-slot.sh`. `D` is `.skilled/skills/system-cli-orchestration`.
<!-- /ANCHOR:notation -->

---

<!-- ANCHOR:phase-1 -->
## Phase 1: Setup

- [x] T001 Count `openscale-slot` mentions in the four docs at `HEAD` (`D`). Verify: each prints 0.
- [x] T002 Read the operator's lock copy (`~/.openscale-slot/openscale-slot.sh`). Verify: its lock root is `/private/tmp/openscale-slot/locks`.
<!-- /ANCHOR:phase-1 -->

---

<!-- ANCHOR:phase-2 -->
## Phase 2: Implementation

- [x] T003 Ship the lock script with the same lock root (`S`). Verify: `bash -n S` and `shellcheck S` exit 0.
- [x] T004 Point the operator's path at it (`~/.openscale-slot/openscale-slot.sh`). Verify: `ls -l` shows a symlink to `S`, old copy at `.bak`.
- [x] T005 State the cap and wrap the envelopes in cli-pi (`D/cli-pi/SKILL.md`, `D/cli-pi/references/providers-and-models.md`). Verify: `grep -c openscale-slot` prints 2 and 4.
- [x] T006 State the cap and wrap the envelopes in cli-opencode (`D/cli-opencode/SKILL.md`, `D/cli-opencode/references/providers-and-models.md`). Verify: `grep -c openscale-slot` prints 1 and 4.
- [x] T007 Add the changelogs (`D/cli-pi/changelog/v1.5.24.0.md`, `D/cli-opencode/changelog/v2.0.4.0.md`). Verify: each `version:` matches its `SKILL.md`.
<!-- /ANCHOR:phase-2 -->

---

<!-- ANCHOR:phase-3 -->
## Phase 3: Verification

- [x] T008 Run the happy path in a `mktemp -d` lock root (`S`). Verify: `S sh -c 'exit 7'` exits 7.
- [x] T009 Run the edge cases (`S`). Verify: no args exits 64, a third caller exits 75, dead-pid locks are reclaimed, TERM exits 143 with 0 locks left.
- [x] T010 Confirm the soft-queue wording is gone (`D`). Verify: `grep -rc "A third waits"` over the four docs prints 0 each.
- [x] T011 Align the script with the sk-code Skilled shell standards: `set -euo pipefail`, `[[ ]]`, numbered sections, `main` with local variables, and a usage exit for a non-numeric wait or a slot count below 1 (`S`). Verify: the T008 and T009 probe gives the same results before and after, the two bad-input cases exit 64, `shellcheck` and `verify_alignment_drift.py` report 0 findings, and `/bin/bash` 3.2 gives identical results.
<!-- /ANCHOR:phase-3 -->

---

<!-- ANCHOR:completion -->
## Completion Criteria

- [x] All tasks marked `[x]`
- [x] No `[B]` blocked tasks remaining
- [x] Manual verification passed
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:cross-refs -->
## Cross-References

- **Specification**: See `spec.md`
- **Plan**: See `plan.md`
<!-- /ANCHOR:cross-refs -->

---



