---
title: "Implementation Plan: Phase 3: worklist-signal-quality"
description: "Fix the decision-record writer so a new decision stays in the Carried by table, restructure the one record the old writer broke, then drop the helper's width guess, widen its referent forms and make the worklist list tracked records through an in-process check."
trigger_phrases:
  - "worklist signal quality plan"
importance_tier: "normal"
contextType: "planning"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: worklist-signal-quality

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | TypeScript (writer), Node ESM (helper, worklist), Bash (rule) |
| **Framework** | None |
| **Storage** | None. Reads Markdown records and the git index |
| **Testing** | Vitest, CLI project |

### Overview
The writer change fixes the producer of the answer-log problem, so the helper's width guess can go once the one affected record is restructured. The helper then learns four referent forms, each resolved against something real: a merge commit, a commit object, exactly one tracked file or an ADR heading in `plan.md`. The worklist imports the helper's per-packet check and lists records through `git ls-files`, so ignored copies drop out and one node process serves the whole run.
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
- [x] `npx vitest run --config ../../vitest.config.ts --project cli` from `runtime/cli` shows no failure beyond the two baseline hook-timeout files
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Shared helper, two callers.

### Key Components
- **`check-decision-carried-by-helper.mjs`**: owns the table reader and every verdict, now exported as a per-packet check
- **`decision-worklist.mjs`**: lists records and imports that check, so the list and the rule never disagree
- **`decision-record-writer.ts`**: places new decisions where the reader looks for them

### Data Flow
The worklist lists `decision-record.md` files through git, reads each for the anchor, and calls the helper's check in-process. The helper reads the Carried by table, splits each cell into referents and resolves each against the packet, its children, the repository root and, for the new forms, the git history, object store and index, each read once per process.
<!-- /ANCHOR:architecture -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup records the per-packet checked counts. Implementation goes writer, record, helper, worklist, rule, docs. Verification compares counts, runs the CLI suite, the alignment battery and strict validation.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each behavior change gets a test that fails before the change and passes after it. The helper's per-packet checked counts before and after are compared over every tracked record, which catches a decision the reader stops seeing.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

`git` on the path. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: the worklist or rule reports a decision as resolved that names nothing real, or a record's checked count drops. Revert the merge commit of this phase's pull request.
<!-- /ANCHOR:rollback -->

---
