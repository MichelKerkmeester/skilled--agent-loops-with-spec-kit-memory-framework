---
title: "Implementation Plan: Phase 4: alignment-findings-remediation"
description: "Apply the 80 findings of the two alignment reports in worktree 659. The literal pass covers 34 of them and the judgment pass covers the rest by hand. The four playbook packages, the routing gates, the advisor suite, the 22-prompt replay and the packet validation prove the result."
trigger_phrases:
  - "alignment findings remediation plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 4: alignment-findings-remediation

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown, JSON, Bash and TypeScript |
| **Framework** | Skilled skill packages: the browser hub, its three modes and the compiled route |
| **Storage** | None |
| **Testing** | `validate-playbook-package.cjs`, the compiled-route gates, the advisor vitest suite, `check-markdown-links.cjs` and `validate.sh` |

### Overview
Every finding in the two reports is fixed in worktree 659, with the literal ones applied from the fix plans and the judgment ones written by hand. The gates that the reports fired are rerun from the final state, and so is the 22-prompt replay of the hub front door. A finding that stays as written is named in `implementation-summary.md` with its evidence.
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
- [x] `node .skilled/bin/compiled-route-sync.cjs --check` prints `all 69 served copies match their authored files` and the 22-prompt replay diffs against `003-hub-routing-aside-first/scratch/replays/replay.out` with no output
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Report-driven fix pass

### Key Components
- **`scratch/skilled-alignment/`** and **`scratch/doc-alignment/`**: the two report runs with their `fix-plan.md` and `findings.json`. Each finding names a file, a line and the evidence that raised it.
- **`.skilled/skills/mcp-browser-use/mcp-aside-devtools/`**: the mode packet, where 31 of the 83 changed paths sit. It owns the docs, the catalog, the playbook, the scripts and the examples.
- **`.skilled/skills/system-skilled-advisor/runtime/lib/scorer/fusion.ts`**: one branch that decides whether a read-only Aside prompt runs the CLI. Without it, `list my aside sessions` reads as an explanation request and the hub floors.
- **The gates**: `validate-playbook-package.cjs`, the compiled-route checks, `check-markdown-links.cjs`, the advisor suite and `validate.sh`. They decide the result, and each one was rerun from the final state.

### Data Flow
A report names a file, a line and its evidence. The fix plan sorts each finding into literal or judgment. `apply-fixes.cjs --root <worktree>` writes the literal ones, and the judgment ones are written by hand against the installed build. The gates then run from the final state, followed by the 22-prompt replay through the compiled front door.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES
<!-- FILL: Name each surface the change touches. Write `not a consumer` when it does not read the change. Write `N/A` or delete the whole addendum when no fix surface applies. GOOD: `scripts/rotate-logs.sh`: owns the deletion. Action: update. WEAK: Various files. -->

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/` | Owns the mode docs, catalog, playbook and the two MCP scripts | update | The playbook package prints `scenarios=38 ... violations=0` and the doctor stub leaves 0 processes |
| `.skilled/skills/mcp-browser-use/hub-router.json`, `ROUTER.md`, `graph-metadata.json` | Own the four page-opening phrases | unchanged in the final state | The replay keeps `open this site and check the form` on `mcp-aside-devtools` |
| `.skilled/skills/system-skilled-advisor/runtime/lib/scorer/fusion.ts` | The shared read-only gate | update | `route-gates.vitest.ts` passes, and the suite reports 195 files with 3569 passed |
| `.skilled/skills/system-spec-kit/runtime/cli/check-markdown-links.cjs` | The repo link checker | update | It prints `0 broken` in the worktree |
| `.skilled/bin/lib/compiled-routing/013-live-activation/activation/mcp-tooling/manifest.json` | The served copy the router reads | update by refresh | `compiled-route-manifest.cjs freshness` prints `"fresh":true` |
| `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/` and `mcp-bladebro/` | The other two mode packets | update | Their playbook packages print 0 violations |
| The vendored Product Owner and Barter copies | Trail the repo by design | not a consumer | They need the same sync only after a merge |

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
| Structure | The hub and its modes: registry, router, versions, derived metadata | `parent-skill-check.cjs`, `skill-graph-freshness.cjs --strict`, `generate-router-intent-signals.cjs --check` |
| Docs | The four playbook packages and every markdown link | `validate-playbook-package.cjs`, `check-markdown-links.cjs` |
| Routing | Both changed hubs and the 22 prompts | `compiled-route-admission.cjs`, `compiled-route-manifest.cjs freshness`, a replay through `compiled-route.cjs` |
| Advisor | The three new read-only cases and the rest of the suite | `vitest` under `.skilled/skills/system-skilled-advisor/runtime` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| The two report runs and their fix plans | Internal | Green | A finding would have to be read from its report page by page |
| The installed Aside build 2.26.1206.512 | External | Green | The Aside claims would rest on the web docs alone and be labelled as documented |
| The compiled-routing scripts under `.skilled/bin/` | Internal | Green | The manifest refresh and the replay could not run |
| The advisor vitest runner | Internal | Green | The three new cases would be unproven |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

- **Trigger**: A Chrome-only request stops selecting `mcp-chrome-devtools` in the replay, or a gate fails after the fixes and the cause sits in a shared document rather than in the browser hub.
- **Procedure**: Before the worktree merges, restore the 83 changed paths with `git checkout main --` per path, delete the five new Aside files under `feature-catalog/install/` and `manual-testing-playbook/`, then rebuild the advisor and refresh both compiled-route manifests.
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
| Setup | Phase 3 complete | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Packet close |
<!-- /ANCHOR:phase-deps -->

---

