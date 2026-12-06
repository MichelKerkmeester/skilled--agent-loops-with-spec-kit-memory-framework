---
title: "Implementation Plan: Phase 1: aside-mode-v2-refresh"
description: "Rewrite the Aside mode's core Markdown files and its two helper scripts against the installed 2.26.1206.512 help and the recorded probes. The work changes one mode packet and adds two references, one fixture and one changelog entry. A scripted doctor run and a set of ripgrep counts prove it."
trigger_phrases:
  - "aside mode v2 refresh plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 1: aside-mode-v2-refresh

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY
<!-- FILL: Fill the stack row and write three sentences: what changes, where, and how you will prove it. GOOD: Change one bash script. Add one `--keep <n>` option. Prove it with an archive count. WEAK: This plan describes the implementation. -->

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown, Bash, JSON |
| **Framework** | Skilled skill packet (sk-doc create-skill canon) |
| **Storage** | None |
| **Testing** | `scripts/doctor.sh`, `bash -n`, ripgrep counts, the sk-doc skill checks |

### Overview
Rewrite the Aside mode's core Markdown files and its two helper scripts against the installed 2.26.1206.512 help and the recorded probes. The work changes one mode packet and adds two references, one fixture and one changelog entry. A scripted doctor run and a set of ripgrep counts prove it.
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
- [x] `bash .skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` exits 0 and prints the four default MCP tools
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE
<!-- FILL: Name the pattern in three words, then list the one component that changes. Name what fails today without each component you add, or drop it. GOOD: Single script branch. The component is `scripts/rotate-logs.sh`. WEAK: Standard architecture. -->

### Pattern
Mode packet refresh

### Key Components
- **`.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md` and the four references**: the contract an agent reads before it drives Aside.
- **`.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md`** (new): without it the REPL globals the probes confirmed have no home, and `SKILL.md` cannot carry them within its size budget.
- **`.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md`** (new): without it no file records which v2 claim came from the help, from Aside's docs or from a probe.
- **`.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` and `install.sh`**: the checks an operator runs. The doctor still expects one MCP tool and the installer still rejects Linux.

### Data Flow
The installed help, `aside guide` and the probe outputs in `scratch/probes/` are the sources. Each claim moves from a source into `references/`, and `SKILL.md` summarizes the references.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES
<!-- FILL: Name each surface the change touches. Write `not a consumer` when it does not read the change. Write `N/A` or delete the whole addendum when no fix surface applies. GOOD: `scripts/rotate-logs.sh`: owns the deletion. Action: update. WEAK: Various files. -->

Use this section when `research_intent=fix_bug`, when planning from a deep-review FAIL/CONDITIONAL verdict, or when any finding touches security, path handling, env precedence, schema boundaries, persistence, public responses, or shared policy.

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/SKILL.md` | States the mode's rules | update | `rg -c 'aside session resume'` prints at least 1 |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/scripts/doctor.sh` | Asserts the MCP inventory | update | The run prints four tools |
| `.utcp_config.json` | Registers `aside mcp` | unchanged | The `aside` manual still starts `aside mcp` with no arguments |
| Hub `SKILL.md` and `mode-registry.json` | Route to the mode | not in this phase | Phase 3 updates them |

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

Setup records the installer digest and the baseline counts. Implementation rewrites the references, then `SKILL.md`, then the scripts and the remaining files. Verification runs the doctor, the ripgrep counts and the strict validator.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification phase checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY
<!-- FILL: Name the one command you will run and the output it must print. GOOD: `ls logs/archive | wc -l` prints 3 after `--keep 3` and 10 after a plain run. WEAK: Test it manually. -->

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Script | `scripts/doctor.sh`, `scripts/install.sh` | `bash -n`, a live doctor run |
| Content | Every `aside` command named in `SKILL.md` and the CLI reference | A loop that checks each one against `aside --help` output |
| Manual | The two REPL probes in `scratch/probes/` | `aside repl --file` |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES
<!-- FILL: List each tool the change needs, or write `None`. GOOD: `bash` and `awk`. No new package. WEAK: Usual dependencies. -->

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Aside CLI 2.26.1206.512 | External | Green | Probes and the doctor cannot run |
| `https://releases.aside.com/install.sh` | External | Green | The installer digest cannot be re-pinned, so `install.sh` keeps failing closed |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN
<!-- FILL: Name the trigger and the one command that reverts the change. GOOD: Trigger: `--keep 3` removes an archive newer than the three kept. Revert the one commit. WEAK: Roll back if needed. -->

- **Trigger**: A rule in the new `SKILL.md` contradicts the installed help, or the doctor fails on a signed-in 2.26.x install.
- **Procedure**: `git revert` the phase commit, or `git checkout main -- .skilled/skills/mcp-browser-use/mcp-aside-devtools` in the worktree before it merges.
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
| Setup | None | Implementation |
| Implementation | Setup | Verification |
| Verification | Implementation | Phase 2 start |
<!-- /ANCHOR:phase-deps -->

---

