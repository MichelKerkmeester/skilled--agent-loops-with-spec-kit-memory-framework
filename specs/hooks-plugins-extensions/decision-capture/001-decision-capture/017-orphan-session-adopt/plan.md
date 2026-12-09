---
title: "Implementation Plan: Phase 17: orphan-session-adopt"
description: "Amend step 3 of the /speckit:save procedure so an operator-named orphaned session is listed by its sweep, saved into a named packet and consumed under the project that holds its queue. No script changes."
trigger_phrases:
  - "orphan session adopt plan"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 17: orphan-session-adopt

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown command document over Node.js continuity scripts |
| **Framework** | Spec-kit `/speckit:save` direct-dispatch router |
| **Storage** | Decision-capture queue and `consumed.jsonl` under `.skilled/skills/.state/decision-capture/<project token>/` |
| **Testing** | `validate_document.py` on the command, then the two adopt saves and an orphan scan |

### Overview
One paragraph of `save.md` changes: the sentence that writes nothing for another session gains an adopt route the operator triggers. The route reuses the sweep's `--transcript` option to list the session's answers and `match-decision-table.js --apply` to consume them under the queue's own project. The adopt saves of fdd43528 and ea1d6c8f prove it.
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
- [x] `match-decision-table.js --scan-orphans` from the AI Systems root prints no line for fdd43528
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Documented procedure only.

### Key Components
- **`save.md` section 4, step 3**: holds the rule for other sessions' answers, and gains the adopt route
- **`save-presentation.txt` Orphans line**: changes only if its wording says the answers cannot be saved

### Data Flow
The sweep reads the ended session's transcript and prints its pending answers with their keys. The save writes them as `operatorDecisions` into the named packet, and the writer records the keys as consumed under the packet's project. When the queue sits under another project, the matcher run there finds each new row and records the same keys as consumed there.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads `save.md`, the writer's decision write and the queue of each session. Implementation rewrites step 3's orphan sentence in `save.md`, adopts fdd43528 through it, and teaches the matcher the source keys a written record names so the consume step can run under the queue's project. Verification runs the matcher tests, the orphan scan from the AI Systems root and reads the two decision records. The ordered work is in `tasks.md`.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`python3 .skilled/skills/sk-doc/shared/scripts/validate_document.py .skilled/commands/speckit/save.md` passes. The real adopt saves are the behavior test: the scan prints no line for the two sessions afterwards.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

`sweep-transcript.mjs` and `generate-context.js` as they ship today, and `match-decision-table.js` with source-key matching. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: an adopt run writes into the wrong packet or a runtime misreads the route. Revert the doc with `git checkout -- .skilled/commands/speckit/save.md`. A wrong decision row reverts with `git checkout` of that packet's `decision-record.md`, and its key goes back to pending with `match-decision-table.js --release <key>`.
<!-- /ANCHOR:rollback -->

---
