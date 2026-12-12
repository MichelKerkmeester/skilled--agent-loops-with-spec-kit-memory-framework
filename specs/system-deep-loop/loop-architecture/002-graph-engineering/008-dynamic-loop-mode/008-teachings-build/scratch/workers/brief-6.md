Gate 3 is pre-resolved to specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/008-teachings-build. Do not run validate.sh. Do not commit. One change: bump the system-deep-loop hub patch version from 2.3.0.0 to 2.3.0.1 and add its changelog.

Edit these four version fields from 2.3.0.0 to 2.3.0.1 and nothing else in them:
- .skilled/skills/system-deep-loop/SKILL.md line 3 (`version: 2.3.0.0`)
- .skilled/skills/system-deep-loop/mode-registry.json line 3
- .skilled/skills/system-deep-loop/description.json line 4
- .skilled/skills/system-deep-loop/hub-router.json line 3

Create .skilled/skills/system-deep-loop/changelog/v2.3.0.1.md with exactly this content:

---
title: "system-deep-loop v2.3.0.1, loop verify and shape rules tightened"
description: "The loop contract now requires a verify that can fail, the /deep:loop workflow never records a missing count as zero, the runner keeps one shape rule and drops the unread --diff-read flag."
trigger_phrases:
  - "system-deep-loop v2.3.0.1"
  - "system-deep-loop 2.3.0.1"
  - "loop verify rule"
importance_tier: "normal"
contextType: "general"
version: 2.3.0.1
---

# v2.3.0.1, Loop Verify and Shape Rules Tightened

The live trials closed fix rows as verified while the work was not done. This patch closes that gap and removes code the readiness check never needed.

&nbsp;

## What's New at a Glance

- The loop contract requires each `verify` cell to exit nonzero when its evidence bar is unmet, and the rotation example no longer uses `git diff --check`.
- The `/deep:loop` workflow reads counts from the executor's `COUNTS` and `FIXED` lines and records a `failed` row when a required line is missing, never 0.
- `loop.cjs check` keeps one shape rule: a rotation needs a `repeat:` line, a list or graph may not have one, and `after` edges are legal on every shape.
- `record` no longer accepts `--diff-read`, and rows no longer carry `diff_read`.
- The contract names the child-loop pattern, closed by `status` piped to `grep -q '"stop":"done"'`.
- Playbook scenario LM-001 now refuses a list with a repeat line, and LM-004 passes the counts the runner requires.

&nbsp;

> Spec folder: `specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/008-teachings-build`

Change nothing else. Print the four changed version lines.
