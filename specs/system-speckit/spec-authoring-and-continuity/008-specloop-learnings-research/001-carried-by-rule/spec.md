---
title: "Feature Specification: Phase 1: carried-by-rule"
description: "No validator rule reads an operator decision's Carried by cell, so a row that names no task, a missing task or a missing doc passes strict validation. This phase adds a warn-tier DECISION_CARRIED_BY rule that resolves each referent."
trigger_phrases:
  - "carried by rule"
  - "phase 1 carried by rule"
  - "decision carried by referent"
  - "operator decision carried by check"
importance_tier: "normal"
contextType: "implementation"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: carried-by-rule

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-11-30 |
| **Branch** | `main` |
| **Parent Spec** | ../spec.md |
| **Phase** | 1 of 2 |
| **Predecessor** | None |
| **Successor** | 002-decision-worklist |
| **Handoff Criteria** | `check-decision-carried-by-helper.mjs` prints one tab-separated verdict line per operator decision row, so phase 2 can list unresolved rows without parsing the table again |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 1** of the parent packet's follow-up to its research recommendation 1. The research found that half of the decision worklist already ships (`match-decision-table --scan-orphans` lists sessions with pending answers), so this phase builds the missing half first: a rule that checks the `carriedBy` referent of every recorded decision.

**Scope Boundary**: one new warn-tier validator rule over the `operator-decisions` table of a packet's `decision-record.md`, its registry row, its test and its rule documentation. Listing unresolved decisions across packets belongs to phase 2.

**Dependencies**:
- The table shape the decision-record writer emits (`runtime/lib/continuity/decision-record-writer.ts`, `formatDecisionRow`)

**Deliverables**:
- `DECISION_CARRIED_BY` rule (shell wrapper plus Node helper), registry row, vitest suite, rule reference entry
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
Every operator decision row carries a required, non-empty `carriedBy` value, but no rule checks what it names, so a decision that no task or doc carries passes `validate.sh --strict`. The measured packet below holds 8 rows whose Carried by cell reads "Not linked to a requirement yet." and still ends `RESULT: PASSED`, and the registry's 42 rules include 0 decision-record rules.

### Purpose
`validate.sh` warns, row by row, when an operator decision's Carried by cell names no task id or packet doc, or names one that does not exist.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ grep -c "| Not linked to a requirement yet. |" $P/decision-record.md
8
$ bash validate.sh $P --strict | grep -ciE "carried|operator decision"
0
$ bash validate.sh $P --strict | tail -1
RESULT: PASSED
$ node -e (count registry rules whose id matches DECISION|OPERATOR|CARRIED)
42 rules, 0 decision-record rules
$ git ls-files "specs/**/decision-record.md" | xargs awk (Carried by cell of each Q row inside the operator-decisions anchor) | classify
rows=1691 files=261 unlinked-marker=32 has-id=487 has-path=951 neither=221
```

`$P` is `specs/system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor/005-barter-overlay-and-cite-redirect`, `validate.sh` is `.skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh`, and the registry is `runtime/cli/lib/validator-registry.json`. The last line classifies cells by token shape only (an id such as `T004` or `REQ-002`, a path, the unlinked marker, or neither); it does not say whether a named id or path exists, which is what this rule measures.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add the `DECISION_CARRIED_BY` rule: a shell wrapper that `validate.sh` runs and a Node helper that parses the `operator-decisions` table and resolves each Carried by referent.
- Register the rule in `validator-registry.json` at `warn` severity, so it never fails a run.
- Add a vitest suite that runs the rule against throwaway packet folders.
- Document the rule in `references/validation/validation-rules.md`, the skill's `SKILL.md`, the rules README, the decision-format reference, the feature catalog and the playbook, and move the "42-rule registry" count in the skill README to 43.
- Review follow-up, approved by the operator after the post-merge review: read joined ids (`T001-T003`, `T001/T002`), stop reading slash prose as a path, resolve paths in phase children and bare `NNN-slug` folder names, document the phase-parent `T001` limit, fix the root README count, name the rule in the `implement.md` and `complete.md` command docs, widen the tests, trim unused helper exports and add a changelog entry with a version bump.

### Out of Scope
- Listing unresolved decisions across packets - that is phase 2, `002-decision-worklist`.
- Changing what the session-stop hook writes as its default `carriedBy` - the marker is the honest unlinked state, and this rule reports it.
- FILL wording on the template's Carried by column - research marked it optional, and the rule's remediation line carries the same guidance.
- Checking that a named anchor (`doc.md::anchor`, `doc.md#anchor`) exists - the requirement is a real task id or doc; anchor resolution can follow once the rule's warning counts are known.
- An error tier or a creation-date cutoff - a warn rule cannot redden the corpus, so neither is needed until the prevalence is measured.
- The "Three rules check authoring" paragraph in `.skilled/commands/speckit/plan.md` - no decision row exists at plan time. The review follow-up added the rule to `implement.md` and `complete.md` only.

### Files to Change

Paths below are under `.skilled/skills/system-spec-kit/`.

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `runtime/cli/rules/check-decision-carried-by.sh` | Create | `run_check` wrapper: calls the helper, maps its lines to `RULE_STATUS` warn or pass, never error |
| `runtime/cli/rules/check-decision-carried-by-helper.mjs` | Create | Parses the `operator-decisions` table and resolves each referent; prints one tab-separated verdict per row |
| `runtime/cli/lib/validator-registry.json` | Modify | Add the `DECISION_CARRIED_BY` row, severity `warn`, category `authored_template` |
| `runtime/cli/tests/decision-carried-by-rule.vitest.ts` | Create | Fixture packets for each verdict, plus a registry-severity assertion |
| `references/validation/validation-rules.md` | Modify | Summary table row and a `DECISION_CARRIED_BY` section |
| `README.md` | Modify | "42-rule registry" becomes "43-rule registry" on lines 44 and 189, which `validator-registry-doc-count.vitest.ts` checks |
| `SKILL.md` | Modify | One line beside the measured-behavior warning at line 181 |
| `runtime/cli/rules/README.md` | Modify | Add the helper to the rule-helper list |
| `references/validation/decision-format.md` | Modify | One sentence after the `operator-decisions` column line (line 329) naming the rule |
| `feature-catalog/tooling-and-scripts/decision-carried-by-rule.md` and `feature-catalog/feature-catalog.md` | Create, Modify | Catalog entry and index row, following `measured-behavior-block.md` |
| `manual-testing-playbook/template-authoring/decision-carried-by-warns-unlinked.md` and `manual-testing-playbook/manual-testing-playbook.md` | Create, Modify | One scenario and its index row, following `measured-behavior-warns-unfilled.md` |
| `changelog/v2.15.0.0.md` and `SKILL.md` | Create, Modify | Review follow-up: the release entry for the rule, and the version moves from 2.14.0.0 to 2.15.0.0 |
| `../../../README.md` (repository root), `../../commands/speckit/implement.md`, `../../commands/speckit/complete.md` | Modify | Review follow-up: the root README's three 42-rule counts become 43, and each command doc names the rule in one sentence |

A shell-only rule was the cheaper move and it fails here: phase 2's worklist must read the same verdicts from a CLI, and an awk parser inside a sourced rule cannot be called from one. The helper follows the `check-source-tags.sh` plus `check-source-tags-helper.mjs` pair that already exists. Extending `SPEC_DOC_INTEGRITY` in place also fails: it is error-tier, so 221 cells with neither an id nor a path, plus the 32 unlinked markers, would turn strict runs red.
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | A packet with no `decision-record.md`, or one with no `operator-decisions` anchor or no Q rows, passes the rule as not applicable. | The vitest fixture with no decision record gets status `pass` and a message that starts `Not applicable`. |
| REQ-002 | A row whose Carried by cell is the unlinked marker `Not linked to a requirement yet.` warns and names the row id. | A fixture with one such row Q001 gets status `warn` and a detail line containing `Q001` and `unlinked`. |
| REQ-003 | A task id `T###` resolves only when the packet's `tasks.md` has a task line for it (`- [ ] T###`, `- [x] T###` or `- [B] T###`). | A fixture citing `T004` passes when `tasks.md` holds `- [ ] T004 ...` and warns with `Q001` and `T004` when it does not. |
| REQ-004 | A doc path resolves when the file exists relative to the packet folder or to the repository root, after stripping a trailing `:line`, `::anchor` or `#anchor`. | Fixtures citing `plan.md::phases` and `spec.md:12` pass when the file exists; a fixture citing `missing.md` warns naming `missing.md`. |
| REQ-005 | A cell that names no task id, requirement id and no path warns as having no resolvable referent. | A fixture with Carried by `pull request 99` gets status `warn` and a detail naming `Q001`. |
| REQ-006 | The rule never reports `error` or `fail`, in strict mode included, even when the helper cannot run. | The registry row has severity `warn`, and the vitest suite asserts no fixture ever yields a status other than `pass` or `warn`. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-007 | Requirement ids resolve in their home doc: `REQ-###` and `SC-###` in `spec.md`, `AC-###` in `acceptance-criteria.md`, `ADR-###` in `decision-record.md`. | A fixture citing `REQ-002` passes when `spec.md` has a `\| REQ-002 \|` row and warns when it does not. |
| REQ-008 | The Carried by column is found by its header name, and an escaped pipe (`\|`, which the writer emits) does not split a cell. | A fixture whose Carried by value holds `a \| b` reads as one cell, and a table with an extra column still reads the right cell. |
| REQ-009 | In a phase parent, an id that is not in the parent's own docs also resolves against each direct child folder, because cross-phase decisions land in the parent record. | A phase-parent fixture citing `T001` passes when only `001-child/tasks.md` holds it. |
| REQ-010 | The helper prints one tab-separated verdict line per row (`ROW`, id, verdict, referent) and a final `CHECKED` count, so phase 2 can reuse it. | Running the helper on a two-row fixture prints two `ROW` lines and `CHECKED<TAB>2`. |
| REQ-011 | Ids joined by a hyphen or slash resolve as separate ids. | Fixtures citing `T001-T003` and `T001/T002` pass when `tasks.md` holds the tasks, and `T001-T009` warns naming `T009`. |
| REQ-012 | A slash word with no extension counts as a path only when its first segment exists. In a phase parent, a path also resolves in a direct child, and a bare `NNN-slug` resolves as a child or sibling folder. | `N/A` alone warns as no-referent, `T001 (read/write split)` passes, and fixtures citing a child's `plan.md`, a child slug and a sibling slug pass. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `validate.sh $P --strict` on the measured packet still ends `RESULT: PASSED`, and now shows a `DECISION_CARRIED_BY` warning naming 8 unlinked rows.
- **SC-002**: `npx vitest run runtime/cli/tests/decision-carried-by-rule.vitest.ts`, `validator-registry-doc-count.vitest.ts`, `validate-runs-every-registry-rule.vitest.ts` and `validate-help-lists-every-rule.vitest.ts` all pass.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The writer's row format, `\| Q### \| decided \| why \| supersedes \| carriedBy \|` | A format change makes the helper read the wrong cell | Find the column by its `Carried by` header, not by position (REQ-008) |
| Risk | Many legacy rows warn: the shape count above has 221 cells with neither an id nor a path and 32 unlinked markers | Med: noisy output on old packets | Warn tier only (REQ-006); the rule reports the count, and phase 2 turns it into a worklist |
| Risk | A word such as `T100` inside prose reads as a task id | Low: a false warning | Match task ids only as whole tokens, and report the unresolved token so the author sees why |
| Risk | The phase decomposition does not meet the phase thresholds (`recommend-level.sh` printed `phase_score` 0, Level 1) | Low: one more folder level than the scoring asks for | The operator chose this placement at setup; it is recorded in the parent spec |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None block this phase. How often a referent is wrong, as opposed to absent, is still unmeasured; the first run of this rule over the corpus produces that number.
<!-- /ANCHOR:questions -->

---
