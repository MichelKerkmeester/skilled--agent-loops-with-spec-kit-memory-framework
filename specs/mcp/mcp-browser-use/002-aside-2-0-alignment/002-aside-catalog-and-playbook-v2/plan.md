---
title: "Implementation Plan: Phase 2: aside-catalog-and-playbook-v2"
description: "Bring the Aside mode's feature catalog and manual testing playbook to build 2.26.1206.512. One cli-pi child updates or creates one file, and each diff is checked against the phase 1 references. The sk-doc catalog and playbook validators and a set of ripgrep counts prove the result."
trigger_phrases:
  - "aside catalog and playbook v2 plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 2: aside-catalog-and-playbook-v2

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown |
| **Framework** | Skilled feature catalog and manual testing playbook (sk-doc canon) |
| **Storage** | None |
| **Testing** | `validate_catalog_package.py`, `validate-playbook-package.cjs`, ripgrep counts |

### Overview
Bring the Aside mode's feature catalog and manual testing playbook to build 2.26.1206.512. One cli-pi child updates or creates one file, and each diff is checked against the phase 1 references. The sk-doc catalog and playbook validators and a set of ripgrep counts prove the result.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES
<!-- FILL: Turn each gate into a check a command can answer. Keep the boxes unticked until they pass. GOOD: `ls scripts/rotate-logs.sh` prints the path and `ls logs/archive | wc -l` prints 10 before the task starts. WEAK: The team agrees the plan is ready. -->

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified

### Definition of Done
- [x] All acceptance criteria met
- [x] `validate_catalog_package.py --package mcp-browser-use/mcp-aside-devtools` prints `PASS: 0 violations` and `validate-playbook-package.cjs` prints `violations=0`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Documentation package refresh

### Key Components
- **`.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/`**: the capability inventory. Five entries are new, because sessions, memory and history, site skills, sub-profiles and remote hosts have no entry today.
- **`.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/`**: the scenarios a tester runs. Five scenarios are new and the unbound-profile scenario becomes a profile-binding scenario.

### Data Flow
The phase 1 references and the research record are the sources. Each catalog entry and scenario restates them, and each root lists its files.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES
<!-- FILL: Name each surface the change touches. Write `not a consumer` when it does not read the change. Write `N/A` or delete the whole addendum when no fix surface applies. GOOD: `scripts/rotate-logs.sh`: owns the deletion. Action: update. WEAK: Various files. -->

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/feature-catalog.md` | Lists every catalog entry | update | The five new entry names are found by `rg -c` |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook/manual-testing-playbook.md` | Lists every scenario | update | The playbook validator counts 34 scenarios |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/benchmark/reports/` | Dated run reports | unchanged | They record runs on the earlier build |

Required inventories:
- Same-class producers: `rg -n '<field|string|helper|literal|error-pattern>' <module-or-files>`.
- Consumers of changed symbols: `rg -n '<changedSymbol>|<changedConstant>|<changedPublicField>' . --glob '*.ts' --glob '*.js' --glob '*.md'`.
- Matrix axes: list every independent input axis and the required rows before implementation.
- Algorithm invariant: for path/redaction/parser/resolver/security fixes, state the invariant and adversarial cases.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES
<!-- FILL: Point to `tasks.md` and name the three phases in one line. GOOD: Setup reads `scripts/rotate-logs.sh` and counts the archives. Implementation adds `--keep` to `scripts/rotate-logs.sh`. Verification runs `scripts/rotate-logs.sh --keep 3` and counts 3. WEAK: See tasks. -->

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY
<!-- FILL: Name the one command you will run and the output it must print. GOOD: `ls logs/archive | wc -l` prints 3 after `--keep 3` and 10 after a plain run. WEAK: Test it manually. -->

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Package | The catalog and the playbook | `validate_catalog_package.py`, `validate-playbook-package.cjs` |
| Content | Stale build, removed flag and root links | ripgrep counts and a link check over both roots |
| Manual | Each child diff read against the references | `git diff` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phase 1 references | Internal | Green | Entries would restate the earlier build |
| cli-pi with DeepSeek flash on llmgateway | External | Green | The per-file updates would be written by hand |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

- **Trigger**: A scenario or entry states a result no probe recorded, or a validator reports a violation that cannot be fixed.
- **Procedure**: `git checkout main -- .skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog .skilled/skills/mcp-browser-use/mcp-aside-devtools/manual-testing-playbook` and delete the ten new files before the worktree merges.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES
<!-- FILL: Draw the phase order in the fence, then fill the table with depends-on and blocks. Write `N/A` with one reason, or delete the whole section. GOOD: Setup to Implementation to Verification. Verification blocks close. WEAK: Phases depend on each other. -->

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Phase 1 complete | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Phase 3 start |
<!-- /ANCHOR:phase-deps -->

---

