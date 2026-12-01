---
title: "Implementation Plan: Operator decision waits"
description: "Four small changes make a declared operator decision a per-change wait: one AGENTS.md line, two handoff rules, a pattern-only advisory rule that reads any skill's rules file and reacts to gh, and an optional OPERATOR DECISIONS subsection in the skill template. Each is proven by the suite that already covers its surface."
trigger_phrases:
  - "operator decision waits plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Operator decision waits

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Node.js ES modules and CommonJS, one TypeScript adapter, Markdown |
| **Framework** | None |
| **Storage** | None |
| **Testing** | `node --test`, `agents-md-manifest.cjs --check`, `package_skill.py --check` |

### Overview
The change adds one wait clause to AGENTS.md, two rules to the handoff writer and claim text, a declarative `command-pattern` check to the git advisory, and an optional skill-template subsection that sk-git fills. The advisory change is the only code: the shared evaluator passes the rule to each check, `git-rule-checks.mjs` gains the check, a wider shape and a rule loader, and the four adapters switch to that loader. Each surface is proven by the suite that already covers it, rerun against the baseline counts.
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
- [x] The six baseline suites pass with counts at or above 66, 7, 29, 87, 92 and 9, and both `--check` commands print PASS
- [x] Docs updated (spec/plan/tasks)
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Declarative rule data

### Key Components
- **`command-pattern` check**: Fires when a command matches the rule's `match` regex. Without it every new advisory rule needs a JavaScript function, so a repository cannot declare its own decision point.
- **`readAdvisoryRules(skillsRoot)`**: Returns sk-git's rules plus the `command-pattern` rules of every other skill. Without it each of the four adapters hardcodes sk-git's path, so a repository whose git skill has another name gets nothing.

### Data Flow
A runtime hands the shell command to the advisory. The shape test passes `git` and `gh` commands only. The loader reads the rules, the shared evaluator runs each check with the command, the repository context and now the rule itself, and any failed check prints one advisory line. Nothing blocks.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

| Surface | Current Role | Action | Verification |
|---------|--------------|--------|--------------|
| `dispatch-rule-checks.mjs` `evaluate` | Runs every check for the dispatch preflight and the git advisory | update: pass `rule` as a third argument | 66 dispatch tests pass |
| `git-rule-checks.mjs` | Owns `GIT_SHAPE` and `GIT_CHECKS`, imported by four adapters | update: `gh` shape, `command-pattern`, `readAdvisoryRules` | `git-rule-checks.test.mjs` |
| Claude, Codex, Devin and Cursor entry (`git-preflight-advisory.mjs`) | Loads sk-git rules by path | update: use the loader | `git-preflight-advisory.test.mjs` |
| Pi, OpenCode and dsh adapters | Each loads sk-git rules by path | update: use the loader | `source-root-consumers.test.cjs`, `node --check` |
| `git-setup-check.cjs` | Cross-checks declared rule checks against `GIT_CHECKS` | unchanged: the new check is in `GIT_CHECKS` | 87 setup-check tests pass |
| `advisory-noise-audit.mjs` | Replays history against the rules | unchanged: calls `evaluate` the same way | `rg -n 'evaluate\(' advisory-noise-audit.mjs` shows the same two calls |

Consumers of the changed symbols were listed with `rg -n "GIT_SHAPE|GIT_CHECK_IDS|readHardRules|evaluate\(" .skilled .opencode`. The matrix axes for the advisory are command family (git, gh, other), rule kind (state check, pattern), and rule source (sk-git, another skill), each covered by a test row.
<!-- /ANCHOR:affected-surfaces -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup captures the baseline counts of the six suites and both `--check` commands. Implementation edits AGENTS.md, the handoff text, the advisory code and rules, and the skill template with sk-git's subsection. Verification reruns every baseline command and the measured `gh pr create` command. `tasks.md` owns the ordered work.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | `command-pattern`, the `gh` shape, `readAdvisoryRules`, the nudge text lines | `node --test` |
| Integration | The advisory hook fed a `gh pr create` payload, and a rule declared by another skill | `node --test` on `git-preflight-advisory.test.mjs` |
| Manual | The measured command from `spec.md` section 2 | Shell |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| None new | Internal | Green | No package or tool is added |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: The advisory fires on commands it should not, or a dispatch preflight test fails after merge.
- **Procedure**: Revert this packet's commits with `git revert`, or set `SKGIT_ADVISORY_SKIP=finish-needs-operator-choice` to silence the one shipped rule while a fix lands.
<!-- /ANCHOR:rollback -->

---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Implementation ──► Verification
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Nothing | Implementation, because the baseline must exist before any edit |
| Implementation | Setup | Verification |
| Verification | Implementation | Closing the packet |
<!-- /ANCHOR:phase-deps -->

---
