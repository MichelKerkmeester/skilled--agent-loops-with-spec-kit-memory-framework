---
title: "Resource Map — Research five fixes that an audit proposed after a /deep:review remediation loop ran 25 rounds without converging. For EACH fix, establish: feasibility, a concrete design, the exact files it would change (verify every path and line in the repository before citing it), the risks, and whether something in the deep-loop system already covers it in whole or in part. Test each fix against counterarguments and failure cases, not only evidence in its favour, and end with a verdict of adopt, adapt or drop plus a confidence level. Fix 1: a re-review mode for /deep:review that owns \"review until clean\": it stops after a set number of rounds (3 by default), looks only at what changed since the last round plus the files of earlier P0 and P1 findings, and stops to ask when the count of active P1s stops falling. Fix 2: a goal lint rule in .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs that rejects any \"until 0 P1\" criterion without a round cap and a stall exit. Fix 3: two scope rules: keep a round's own write-ups (the packet's implementation summary, acceptance criteria and continuity docs) out of the next round's review scope, and in round 1 sweep every doc that describes the changed screens or code. Fix 4: a runner fix in .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs: once a reviewer lineage has written its review report and logged its terminal stop, end its process after a short grace wait and count it as succeeded instead of failed. Fix 5: a severity rule: a wrong sentence in a doc is P2 unless it is a step or an expected value that someone will actually run. EVIDENCE (read these, sample the large ones): the audit report /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md; the audited run in /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/ (implementation-summary.md and its \"Deep review round\" sections, goal.md amendment log near lines 86-91, acceptance-criteria.md row AC-006, and review-archive/ with one folder per round whose lineage folders are large, so sample them); the deep-loop code and docs under .skilled/skills/system-deep-loop/ and .skilled/commands/deep/ in this repository (the 661 worktree holds uncommitted edits to fanout-run.cjs, so the audit's fanout-run.cjs line numbers may not match this repository). Also report anything the five fixes miss."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 35
- **By category**: READMEs=0, Documents=9, Commands=2, Agents=0, Skills=23, Specs=1, Scripts=0, Tests=0, Config=0, Meta=0
- **Missing on disk**: 6
- **Scope**: research convergence output for 007-bounded-re-review-loops
- **Generated**: 2026-12-09T08:42:08.615Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 2. Documents

> Long-form markdown artifacts that are not READMEs: guides, specs, references, install docs, catalogs, playbooks.

| Path | Action | Status | Note |
|------|--------|--------|------|
| /private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md | Cited | OK | Citations=2; Iterations=2 |
| /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/acceptance-criteria.md | Cited | OK | Citations=1; Iterations=1 |
| /Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/goal.md | Cited | OK | Citations=1; Iterations=1 |
| file:/private/tmp/claude-501/s/108652585039/scratchpad/review-loop-audit.md | Cited | MISSING | Citations=3; Iterations=3 |
| file:/Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/acceptance-criteria.md | Cited | MISSING | Citations=3; Iterations=3 |
| file:/Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/goal.md | Cited | MISSING | Citations=1; Iterations=1 |
| file:/Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/implementation-summary.md | Cited | MISSING | Citations=2; Iterations=2 |
| file:/Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261207T233742Z/lineages/vibe-1/review-scope-files.txt | Cited | MISSING | Citations=1; Iterations=1 |
| file:/Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign/specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/review-archive/20261209T013228Z/lineages/ocgo-1/review-scope-files.txt | Cited | MISSING | Citations=1; Iterations=1 |

---

## 3. Commands

> `.skilled/commands/**` and any runtime-specific command surfaces.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/commands/deep/assets/deep-review.yaml | Cited | OK | Citations=3; Iterations=3 |
| .skilled/commands/deep/review.md | Cited | OK | Citations=1; Iterations=1 |

---

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/sk-code/sk-code-review/references/review-core.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/sk-create-goal/assets/goal-top-level-template.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/sk-create-goal/README.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/sk-create-goal/scripts/lint-goal-criteria.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/sk-create-goal/scripts/README.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/sk-create-goal/scripts/tests/lint-goal-criteria.test.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/sk-create-goal/scripts/tests/template-parity.test.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/sk-doc/sk-create-goal/SKILL.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/deep-review/assets/prompt-pack-iteration.md.tmpl | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/deep-review/manual-testing-playbook/initialization-and-state-setup/scope-discovery-and-dimension-ordering.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/deep-review/references/protocol/loop-protocol.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/deep-review/references/state/state-reducer-registry.md | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/deep-review/SKILL.md | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-deep-loop/runtime/lib/deep-loop/lifecycle-taxonomy.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/runtime/lib/deep-review-ledger-schema/deep-review-ledger-schema.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/runtime/scripts/convergence.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/runtime/scripts/fanout-merge.cjs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-deep-loop/runtime/scripts/fanout-pool.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-deep-loop/runtime/tests/unit/fanout-run.vitest.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-spec-kit/templates/addons/acceptance-criteria.md.tmpl | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-speckit/runtime-and-release/001-system-speckit-v4/019-memory-decommission-branch-landing/goal.md | Cited | OK | Citations=1; Iterations=1 |

---
