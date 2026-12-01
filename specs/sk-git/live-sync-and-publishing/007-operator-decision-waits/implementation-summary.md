---
title: "Implementation Summary"
description: "A choice a skill or repo rule says to wait on is now a per-change wait in AGENTS.md, handoff notes can no longer turn one answer into a standing preference, and the git advisory warns at gh pr create and gh pr merge from rules any skill can declare as data."
trigger_phrases:
  - "operator decision waits implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "sk-git/live-sync-and-publishing/007-operator-decision-waits"
    last_updated_at: "2026-12-01T07:30:00Z"
    last_updated_by: "claude-opus-5-5"
    recent_action: "Built all four fixes and verified them against the baseline"
    next_safe_action: "Ask the operator for the finish choice: merge locally, PR, keep or discard"
    blockers: []
    key_files:
      - "AGENTS.md"
      - ".skilled/skills/sk-git/scripts/lib/git-rule-checks.mjs"
      - ".skilled/skills/sk-git/hard-rules.json"
      - ".skilled/hooks/session-handover/lib/nudge.cjs"
      - ".skilled/skills/sk-git/SKILL.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "3adee744-5c6c-44d9-9e51-d5894b40f128"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 007-operator-decision-waits |
| **Completed** | 2026-12-01 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Typing `gh pr create` or `gh pr merge` now prints a warning that the finish method is the operator's choice for this change. Before, the hook printed nothing. A choice any loaded skill or repo rule says to wait on is now a mandatory wait in AGENTS.md, and handoff notes may record an operator answer only as a quote tied to its change.

### Operator decision waits

You get four layers, each covering a gap the incident went through. AGENTS.md names declared waits without naming any skill, so a consumer repository with its own git skill gets the same rule. The handoff writer and receiver text stop a note from carrying "land by PR" into work the operator never answered for. The advisory hook reads rules as data: a `command-pattern` rule is a regex and a message, it reacts to `gh` as well as `git`, and it comes from any skill's `hard-rules.json`, so a repository declares its own decision points without code. The skill template offers an optional `OPERATOR DECISIONS` subsection, and sk-git fills it with its three waits, so NEVER #3 no longer reads as "PR by default".

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `AGENTS.md` | Modified | Declared skill and repo-rule waits join the mandatory-wait list, binding per change |
| `.skilled/commands/doctor/assets/agents-md-manifest.json` | Modified (generated) | `derived` refreshed by `agents-md-manifest.cjs --write` |
| `.skilled/commands/speckit/handoff.md` | Modified | Writer and receiver rules for operator answers |
| `.skilled/hooks/session-handover/lib/nudge.cjs` | Modified | Same two rules in the writer and claim text |
| `.skilled/hooks/session-handover/tests/nudge.test.cjs` | Modified | Asserts both lines |
| `.skilled/hooks/cli-dispatch/lib/dispatch-rule-checks.mjs` | Modified | Passes the rule to each check as a third argument |
| `.skilled/skills/sk-git/scripts/lib/git-rule-checks.mjs` | Modified | `gh` in the shape, `command-pattern` check, `readAdvisoryRules` loader |
| `.skilled/skills/sk-git/scripts/lib/git-rule-checks.test.mjs` | Modified | Shape, check and loader tests |
| `.skilled/skills/sk-git/scripts/hooks/git-preflight-advisory.mjs` | Modified | Uses the loader and labels `gh` operations |
| `.skilled/skills/sk-git/scripts/hooks/git-preflight-advisory.test.mjs` | Modified | `gh pr create`, `gh pr view` and another-skill rule tests |
| `.skilled/skills/sk-git/scripts/hooks/pi/git-preflight-advisory.ts` | Modified | Uses the loader |
| `.skilled/skills/sk-git/scripts/hooks/dsh/git-preflight-advisory.mjs` | Modified | Uses the loader |
| `.skilled/hooks/git-preflight/tests/dsh-git-preflight-advisory.test.mjs` | Modified | Fixture core supplies `readAdvisoryRules` |
| `.opencode/plugins/sk-git-preflight-advisory.js` | Modified | Uses the loader |
| `.skilled/skills/sk-git/hard-rules.json` | Modified | `finish-needs-operator-choice` rule |
| `.skilled/skills/sk-git/scripts/hooks/README.md`, `.skilled/skills/sk-git/scripts/lib/README.md` | Modified | Describe the pattern rule, the `gh` shape and the loader |
| `.skilled/skills/sk-git/SKILL.md` | Modified | `OPERATOR DECISIONS` subsection, NEVER #3 points at it |
| `.skilled/skills/sk-doc/sk-create-skill/assets/skill/skill-md-template.md` | Modified | Optional `OPERATOR DECISIONS` subsection |
| `.skilled/skills/sk-git/manual-testing-playbook/git-preflight-advisory/advisory-fires-on-silent-scope-drop.md`, `.skilled/skills/cli-external-orchestration/cli-opencode/manual-testing-playbook/git-preflight-advisory/git-preflight-advisory.md` | Modified | Rule count 17 to 18, which this change made stale |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The six affected suites and both `--check` commands ran first as a baseline: 66, 7, 29, 87, 92 and 9 tests passing, manifest PASS, sk-git package PASS. After the edits the same suites printed 66, 9, 32, 87, 93 and 9 passing with 0 failures, the dsh adapter test printed 2 passing, and both checks still passed. The measured `gh pr create` probe went from silence to naming `finish-needs-operator-choice`. The work sits in worktree `worktrees/629-operator-decision-waits`, uncommitted, waiting for the operator's finish choice.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Pass the rule to checks as a third argument instead of a separate evaluator | One shared evaluator stays the only place rules run, and no existing check reads a third argument, so the 66 dispatch tests did not move |
| Widen the shared `GIT_SHAPE` instead of adding a second gate per adapter | Four adapters import the same constant, so one change reaches every runtime, and the state checks parse only `git`, so `gh` passes them |
| Read only `command-pattern` rules from skills other than sk-git | Another skill's other checks belong to its own preflight, and reading them here would fire dispatch rules on git commands |
| Ship one rule, on `gh pr create` and `gh pr merge` only | The module's rule is to gate on state, not verbs. These two run about once per change, so a verb rule stays rare enough to read |
| Put the writer rule at the end of the nudge guidance block | The nudge tests pin the positions of the earlier guidance lines, and the end of the block sits next to the In-flight lines it belongs with |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `git-rule-checks.test.mjs` | PASS, 32 of 32 (baseline 29) |
| `git-preflight-advisory.test.mjs` | PASS, 9 of 9 (baseline 7) |
| `dispatch-rule-checks.test.mjs` | PASS, 66 of 66 (baseline 66) |
| `nudge.test.cjs` | PASS, 93 of 93 (baseline 92) |
| `git-setup-check.test.cjs` | PASS, 87 of 87 (baseline 87) |
| `source-root-consumers.test.cjs` and the dsh adapter test | PASS, 9 of 9 and 2 of 2 |
| `agents-md-manifest.cjs --check` and `check-rule-copies.js` | PASS, exit 0 |
| `package_skill.py .skilled/skills/sk-git --check` | PASS, same word-count warning as baseline |
| `ci-skill-derived-freshness.cjs` and `ci-leaf-manifest-freshness.cjs` | PASS, 15 fresh, 0 stale |
| Loader cost | About 1.1 ms per call, averaged over 20 calls on this checkout |
| `dispatch-audit.test.mjs` | FAIL, 0 of 1, with the same `TypeError` on main, so it predates this change |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A local merge into `main` gets no warning.** A pattern cannot see the current branch. The AGENTS.md wait and sk-git's `OPERATOR DECISIONS` list still cover it, but no hook does.
2. **Barter adopts this on its next re-pin, partly by hand.** The handoff text, the advisory code and sk-git's `hard-rules.json` arrive with the vendored tree. Barter's AGENTS.md and its sk-git copy are whole-file overlays, so the wait line and the `OPERATOR DECISIONS` subsection need adding to those overlays.
3. **The operator's global `~/.claude/CLAUDE.md` copy is unchanged.** It lives outside this repository and still lacks the new wait line until it is refreshed.
<!-- /ANCHOR:limitations -->

---
