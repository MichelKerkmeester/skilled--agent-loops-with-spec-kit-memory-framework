---
title: "Implementation Plan: OpenScale two-slot concurrency limit for cli-pi and cli-opencode"
description: "Ship one bash lock script with cli-pi and point both runtimes' dispatch docs at it. The script holds one of two `mkdir` lock folders for the life of the wrapped command, so every session on the machine shares two slots. Five shell checks and the strict packet validator prove it."
trigger_phrases:
  - "openscale concurrency limit plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: OpenScale two-slot concurrency limit for cli-pi and cli-opencode

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Bash 3.2 (macOS), Markdown |
| **Framework** | None |
| **Storage** | `mkdir` lock folders under `/private/tmp/openscale-slot/locks` |
| **Testing** | Shell checks in a `mktemp -d` lock root, `shellcheck`, `validate.sh --strict` |

### Overview
Ship one bash lock script with cli-pi and point both runtimes' dispatch docs at it. The script holds one of two `mkdir` lock folders for the life of the wrapped command, so every session on the machine shares two slots. Five shell checks and the strict packet validator prove it.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] The five script checks print usage 64, passthrough 7, third caller 75, stale reclaim 0 and TERM 143 with 0 locks left
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Wrapper command lock.

### Key Components
- **`cli-pi/scripts/openscale-slot.sh`**: Takes a slot with an atomic `mkdir`, writes its pid, runs the command, removes the slot on exit. Without it nothing on the machine counts OpenScale callers.
- **The four skill docs**: Tell a session the cap exists and show the wrapped envelope it copies.

### Data Flow
A caller runs `openscale-slot.sh <command...>`. The script tries `slot1` and `slot2`, reclaims a slot whose pid is dead, and retries every 3 seconds until `OPENSCALE_SLOT_WAIT` passes. It then runs the command, or exits `75`.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Run the five script checks from `implementation-summary.md` against a `mktemp -d` lock root, so live slots are never touched. Each prints its exit code, and the expected codes are 64, 7, 75, 0 and 143.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

`bash`, `mkdir`, `kill -0` and `find -mmin`. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: OpenScale dispatches stall behind locks no live process holds. Revert the docs and script with `git checkout` on the six files, and point `~/.openscale-slot/openscale-slot.sh` back at its `.bak` copy.
<!-- /ANCHOR:rollback -->

---

