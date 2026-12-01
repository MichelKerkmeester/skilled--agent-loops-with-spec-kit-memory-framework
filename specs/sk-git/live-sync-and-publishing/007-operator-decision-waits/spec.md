---
title: "Feature Specification: Operator decision waits"
description: "A session opened two pull requests because a handoff note turned one operator answer into a standing preference, and no rule said the git finish choice is a per-change wait. This packet makes any choice a skill or repo rule says to wait on a mandatory per-change wait, in a way that works for any repository and any git skill."
trigger_phrases:
  - "operator decision waits"
  - "finish choice wait"
  - "handoff note operator answer"
  - "command-pattern advisory rule"
  - "operator decisions section"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Operator decision waits

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-01 |
| **Branch** | `worktrees/629-operator-decision-waits` |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
A session opened and merged two pull requests the operator never chose. The previous session's handoff note had turned one operator answer, given for one change, into the line "land by PR merged once checks pass". The receiving session treated that line as a standing preference. AGENTS.md lists only two mandatory git waits (worktree versus branch, and a push outside the allowlist), so nothing marked the finish choice as a wait. The finish options live only in sk-git's finish workflow, which that session never loaded, while sk-git NEVER #3 says "Default to feature branches + PRs". The only rules that held were the ones a hook enforces, and the git advisory hook reads only sk-git's own rules file, reacts only to `git` and needs code for every rule, so it was silent on `gh pr create`. A fix that names Skilled's sk-git files would also miss consumer repositories such as Barter, which replaces sk-git with its own copy and keeps the same "default to pull requests" sentence.

### Purpose
Any choice a loaded skill or repo rule says to present and wait on becomes a mandatory wait that binds per change, no handoff note can turn a past answer into a preference, and the git advisory hook can warn on a repository's declared decision points without code and without naming sk-git.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
```text
$ printf '%s' '{"tool_name":"Bash","tool_input":{"command":"gh pr create --base main --title x --body y"},"cwd":"'"$PWD"'"}' | node .skilled/skills/sk-git/scripts/hooks/git-preflight-advisory.mjs; echo "exit=$?"
exit=0
$ node -e "const r=require('./.skilled/skills/sk-git/hard-rules.json');console.log('rules',r.length,'pattern rules',r.filter(x=>x.match).length)"
rules 17 pattern rules 0
```
The hook printed nothing for `gh pr create`, and sk-git's rules file holds 17 rules, none of them a pattern rule.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Add to the AGENTS.md list of mandatory waits any choice a loaded skill or repo rule says to present and wait on, binding per change, and regenerate the shipped template manifest.
- Add to the handoff writer and receiver rules that an operator answer is recorded only as a quote naming its change, and covers no other change.
- Let the git advisory accept a pattern-only rule (`command-pattern`), react to `gh` as well as `git`, and read pattern rules from any skill's `hard-rules.json`, then ship one sk-git rule for `gh pr create` and `gh pr merge`.
- Add an optional `OPERATOR DECISIONS` subsection to the skill template, and declare sk-git's finish choice in it so NEVER #3 no longer reads as a default finish.

### Out of Scope
- A blocking gate on the finish step. The advisory warns and never blocks, because a false block costs more than a missed warning and blocking belongs to the git hooks.
- A state check for a local merge into `main`. A pattern cannot see the current branch, and the advisory module accepts only state-gated checks for verbs this common.
- Editing Barter's AGENTS.md overlay or its sk-git copy. Barter owns those files and adopts the change on its next re-pin.
- Editing the operator's global `~/.claude/CLAUDE.md` copy. It lives outside this repository.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `AGENTS.md` | Modify | Add declared skill and repo-rule waits to the mandatory-wait list |
| `.skilled/commands/doctor/assets/agents-md-manifest.json` | Modify (generated) | Refresh `derived` with `agents-md-manifest.cjs --write` |
| `.skilled/commands/speckit/handoff.md` | Modify | Writer rule for operator answers, receiver rule that an answer covers only its change |
| `.skilled/hooks/session-handover/lib/nudge.cjs` | Modify | The same two rules in the writer and claim text |
| `.skilled/hooks/session-handover/tests/nudge.test.cjs` | Modify | Assert both new lines |
| `.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.mjs` | Modify | Pass the rule to each check as a third argument |
| `.skilled/skills/sk-git/scripts/lib/git-rule-checks.mjs` | Modify | Widen the shape to `gh`, add `command-pattern`, add `readAdvisoryRules` |
| `.skilled/skills/sk-git/scripts/lib/git-rule-checks.test.mjs` | Modify | Tests for the shape, the check and the loader |
| `.skilled/skills/sk-git/scripts/hooks/git-preflight-advisory.mjs` | Modify | Load rules through `readAdvisoryRules`, label `gh` commands |
| `.skilled/skills/sk-git/scripts/hooks/git-preflight-advisory.test.mjs` | Modify | Hook tests for `gh pr create` and a rule from another skill |
| `.skilled/skills/sk-git/scripts/hooks/pi/git-preflight-advisory.ts` | Modify | Same loader |
| `.skilled/skills/sk-git/scripts/hooks/dsh/git-preflight-advisory.mjs` | Modify | Same loader |
| `.opencode/plugins/sk-git-preflight-advisory.js` | Modify | Same loader |
| `.skilled/skills/sk-git/hard-rules.json` | Modify | Add the `finish-needs-operator-choice` rule |
| `.skilled/skills/sk-git/scripts/hooks/README.md`, `.skilled/skills/sk-git/scripts/lib/README.md` | Modify | Describe the pattern rule, the `gh` shape and the loader |
| `.skilled/skills/sk-git/SKILL.md` | Modify | `OPERATOR DECISIONS` subsection, NEVER #3 points at it |
| `.skilled/skills/sk-doc/sk-create-skill/assets/skill/skill-md-template.md` | Modify | Optional `OPERATOR DECISIONS` subsection under RULES |
| `.skilled/hooks/git-preflight/tests/dsh-git-preflight-advisory.test.mjs` | Modify | The fixture core supplies `readAdvisoryRules` instead of `readHardRules` |
| sk-git and cli-opencode git-preflight-advisory playbook scenarios | Modify | The stated rule count moves from 17 to 18, which this change makes true |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | The AGENTS.md "Do not ask permission to continue" bullet names any choice a loaded skill or repo rule says to present and wait on as a mandatory wait, binding per change, which an answer for another change, an earlier session or a handoff note never answers. `agents-md-manifest.cjs --check` prints PASS after the change. |
| REQ-002 | The handoff writer text and `handoff.md` tell the writer to record an open operator decision as open, and an operator answer only as a quote naming the change it answered. The claim text and `handoff.md` tell the receiver that such an answer covers only that change. `nudge.test.cjs` asserts both lines. |
| REQ-003 | A rule `{ "check": "command-pattern", "match": "<regex>" }` in sk-git's `hard-rules.json` fires the advisory when the command matches and stays silent when it does not. An invalid regex stays silent. |
| REQ-004 | The advisory reacts to `gh <sub>` commands. An ordinary `gh pr view` prints nothing. |
| REQ-005 | sk-git's `hard-rules.json` carries a warn rule that fires on `gh pr create` and `gh pr merge` and names the finish choice as the operator's, per change. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-006 | The advisory reads `command-pattern` rules from every other skill's `hard-rules.json` (skill root and one level of mode packets), so a repository whose git skill is not named sk-git can declare its own decision points. Rules from other skills with any other check are ignored. |
| REQ-007 | All four advisory entry points (the shared `.mjs` used by Claude, Codex, Devin and Cursor, plus the Pi, OpenCode and dsh adapters) load rules through the same `readAdvisoryRules` function. |
| REQ-008 | The skill template carries an optional `OPERATOR DECISIONS` subsection under RULES, and sk-git's `SKILL.md` declares its finish choice there, with NEVER #3 pointing at it instead of naming pull requests as the default finish. `package_skill.py --check` still prints PASS for sk-git. |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The measured command in section 2 prints an advisory naming `finish-needs-operator-choice` instead of nothing.
- **SC-002**: The six suites from the baseline (66, 7, 29, 87, 92 and 9 tests) still pass, plus the new tests.
- **SC-003**: `agents-md-manifest.cjs --check` and `package_skill.py .skilled/skills/sk-git --check` both still print PASS.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | The shared evaluator in `dispatch-rule-checks.mjs` also serves the CLI dispatch preflight | A changed call shape could break dispatch checks | Add only a third argument no existing check reads, and rerun the 66 dispatch tests |
| Risk | A pattern rule keyed to a verb fires too often and trains readers to skip it | Med | Ship one rule on `gh pr create` and `gh pr merge` only, which run about once per change, and keep the suppression switches working for it |
| Risk | Scanning every skill folder on each `git` or `gh` command adds latency | Low | Scan only after the shape matches, read at most two folder levels, and fail open on any read error |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: The advisory adds no git process for a command that is neither `git` nor `gh`.

### Reliability
- **NFR-R01**: Every new path fails open: an unreadable rules file, an invalid regex or a throwing check prints nothing and exits 0.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a skill folder with no `hard-rules.json`, or one holding `[]`, contributes no rules.
- Maximum input: two skills declaring a rule with the same id produce one advisory line each, capped at three lines by the existing limit.
- Failure path: a `command-pattern` rule with no `match` or an invalid regex is skipped silently, and the command still runs.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 12/25 | About 18 files, roughly 350 lines, four surfaces |
| Risk | 10/25 | Shared rule schema and evaluator, shipped AGENTS.md template |
| Research | 6/20 | Done in the session that wrote this packet, including the Barter consumer read |
| **Total** | **28/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. The operator chose all four fixes and this folder on 2026-12-01.
<!-- /ANCHOR:questions -->

---
