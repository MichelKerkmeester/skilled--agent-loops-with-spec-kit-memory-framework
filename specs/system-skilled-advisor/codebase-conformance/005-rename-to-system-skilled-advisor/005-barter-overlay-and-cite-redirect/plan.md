---
title: "Implementation Plan: Phase 5: barter-overlay-and-cite-redirect"
description: "Add one cite-drift redirect row for the moved skill root, then rebase the 23 old-root lines of the Barter overlay manifest and repin that project to a commit that contains the rename."
trigger_phrases:
  - "barter overlay and cite redirect plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 5: barter-overlay-and-cite-redirect

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
| -------- | ------- |
| **Language/Stack** | JSON, the overlay engine behind `/doctor:overlay` |
| **Framework** | `jq`, `/doctor:overlay`, `cite-drift-scan.mjs` |
| **Storage** | The repin engine's own backup of the vendored tree |
| **Testing** | `jq` and `grep -c` counts, `/doctor:overlay status` |

### Overview
The redirect row goes in first and can land on the rename branch. The Barter steps run after the merge so the pin names a commit on `main`: a staged repin lists the paths, the manifest is rebased, then the live repin runs and its status is read.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] `git log --oneline --diff-filter=R -1 -- .skilled/skills/system-skilled-advisor/SKILL.md` prints a commit
- [ ] Phase 004's `acceptance-criteria.md` rows are `Met`
- [ ] `ls barter/ai-speckit/overlays/overlay-manifest.json` prints the path

### Definition of Done
- [ ] The three requirement checks in `spec.md` section 4 print what they state
- [ ] `scratch/repin.txt` holds the run id
- [ ] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Redirect then repin

### Key Components
- **`cite-drift-redirects.json`**: 2 fields per rule that matter here, `from` and `to`; rows are derived from git rename records.
- **`overlay-manifest.json`**: names what the Barter project overlays on its vendored Skilled tree, with `strictWrites: true`.

### Data Flow
A cite-drift scan reads a citation in a frozen doc, finds no file at the old path, and follows the redirect row to the new one. A repin copies the upstream tree at the new commit into Barter, then re-applies the overlays the manifest names.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup confirms a commit with the rename exists. Implementation adds one row to `cite-drift-redirects.json`, rebases `barter/ai-speckit/overlays/overlay-manifest.json` and repins. Verification reads two counts and `/doctor:overlay status`.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.

- **Entry condition**: a commit that contains the rename exists; for T003 to T006 it is on `main`.
- **Observable check**: the T002 `jq` count prints 1, the manifest count prints 0 and `/doctor:overlay status --root barter/ai-speckit` reports the overlays in place.
- **If decision D-001 is answered "rename"**: nothing in this phase changes. The manifest and the redirect row name folder paths, not protocol identifiers.
- **Comment rule**: no spec path, packet or phase number, task id, requirement id or decision id goes into a code comment. A comment keeps the durable reason only.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

`jq '[.rules[] | select(.from==".skilled/skills/system-skill-advisor/")] | length' .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json` must print 1, `grep -c system-skill-advisor barter/ai-speckit/overlays/overlay-manifest.json` must print 0, and `/doctor:overlay status --root barter/ai-speckit` must report no missing overlay.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

`jq`, `/doctor:overlay`, `node` for `cite-drift-scan.mjs`, and the gitignored `barter/` checkout. No new package.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: the live repin reports a failed regeneration or verification row, or `/doctor:overlay status` reports a missing overlay afterwards.
- **Procedure**: `/doctor:overlay repin --rollback <run-id>` with the run id from `scratch/repin.txt`, then restore the manifest from the repin's backup. For the redirect row, `git revert` its commit.
<!-- /ANCHOR:rollback -->

---

