---
title: "Implementation Plan: Phase 3: hub-routing-aside-first"
description: "Reorder the mcp-browser-use hub so Aside ranks first, Bladebro second and Chrome DevTools third on every routing surface. Add the Aside 2.0 signals and state the availability fallback as a rule the Aside mode follows. The parent-skill check, the admission check and a front-door replay of 22 prompts prove the result."
trigger_phrases:
  - "hub routing aside first plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 3: hub-routing-aside-first

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | JSON and Markdown |
| **Framework** | Skilled parent-hub routing: mode registry, hub router and the compiled route |
| **Storage** | None |
| **Testing** | `parent-skill-check.cjs`, `compiled-route-admission.cjs`, a front-door replay through `compiled-route.cjs` |

### Overview
Reorder the mcp-browser-use hub so Aside ranks first, Bladebro second and Chrome DevTools third on every routing surface. Add the Aside 2.0 signals and state the availability fallback as a rule the Aside mode follows. The parent-skill check, the admission check and a front-door replay of 22 prompts prove the result.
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
- [x] `node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/mcp-browser-use` prints `OK: parent-skill-check` and the replay routes `run a Lighthouse audit on this page` to `mcp-chrome-devtools`
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Hub routing rewire

### Key Components
- **`.skilled/skills/mcp-browser-use/hub-router.json`** and **`.skilled/skills/mcp-browser-use/mode-registry.json`**: the tie-break order, the mode order and the signals that pick a mode.
- **`.skilled/skills/mcp-browser-use/graph-metadata.json`**: the vocabulary the advisor scores the hub on. The Aside 2.0 phrases reach the advisor only through this file.
- **`.skilled/skills/mcp-browser-use/SKILL.md`**, **`.skilled/skills/mcp-browser-use/ROUTER.md`** and **`.skilled/skills/mcp-browser-use/README.md`**: the mode table, the capability matrix, the tie-break sentence and the availability fallback.
- **`.skilled/skills/mcp-browser-use/mcp-aside-devtools/ROUTER.md`**: the mode's own router. It maps `references/repl-api.md` and adds the `SESSION` and `MEMORY` intents.

### Data Flow
The advisor scores the hub from `graph-metadata.json`. The hub router then scores each mode's signals and breaks a tie in the order Aside, Bladebro, Chrome DevTools. The selected mode's `ROUTER.md` picks the references. The compiled route serves generated copies of these files, so the leaf manifest, the canary fixture and the activation manifest are regenerated after each edit.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES
<!-- FILL: Name each surface the change touches. Write `not a consumer` when it does not read the change. Write `N/A` or delete the whole addendum when no fix surface applies. GOOD: `scripts/rotate-logs.sh`: owns the deletion. Action: update. WEAK: Various files. -->

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/skills/mcp-browser-use/hub-router.json` | Owns the tie-break order and the mode signals | update | `jq` prints the order Aside, Bladebro, Chrome DevTools |
| `.skilled/skills/mcp-browser-use/mode-registry.json` | Lists the modes and their aliases | update | `jq` prints the same mode order |
| `.skilled/skills/mcp-browser-use/graph-metadata.json` | The advisor's vocabulary for the hub | update | The advisor returns `mcp-browser-use` for `use aside session resume` |
| `.skilled/skills/mcp-browser-use/leaf-manifest.json`, the canary fixture and the activation manifest | Generated from the files above | update, by regeneration | `compiled-route-sync.cjs --check` reports every served copy matches |
| `.skilled/skills/mcp-browser-use/mcp-bladebro/` and `.skilled/skills/mcp-browser-use/mcp-chrome-devtools/` | The two other mode packets | unchanged | `git status --short` lists no file in either folder |
| `.skilled/skills/mcp-code-mode/README.md` | Lists the hub's modes | not a consumer | It is a list and not a rank. Reported as adjacent |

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
| Structure | The hub's registry, router, metadata and versions | `parent-skill-check.cjs` with the hub path, `generate-router-intent-signals.cjs --check --hub mcp-browser-use` |
| Routing | 22 prompts: generic, Chrome-only, Aside 2.0 and out-of-domain | `compiled-route-admission.cjs --hub mcp-browser-use` and a replay through `compiled-route.cjs` |
| Advisor | The hub is returned for an Aside 2.0 phrase | `skill-advisor.cjs advisor_recommend` after the rebuild |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phases 1 and 2 | Internal | Green | The hub would describe a mode that does not match Aside 2.0 |
| The compiled-routing scripts under `.skilled/bin/` | Internal | Green | The order change could be edited and not replayed |
| The skill advisor rebuild | Internal | Green | The new Aside phrases would not reach the hub |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

- **Trigger**: A Chrome-only request stops selecting `mcp-chrome-devtools` in the replay, or the admission check reports drift that cannot be fixed.
- **Procedure**: Before the worktree merges, run `git checkout main --` on the nine modified hub files, the mode `ROUTER.md`, the hub playbook root, the canary fixture and the activation manifest with their authored copies. Delete `.skilled/skills/mcp-browser-use/changelog/v1.2.0.0.md` and `.skilled/skills/mcp-browser-use/manual-testing-playbook/hub-routing/generic-browser-work-aside.md`. Then rebuild the advisor.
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
| Setup | Phase 2 complete | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Packet close |
<!-- /ANCHOR:phase-deps -->

---

