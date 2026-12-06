---
title: "ASD-027 -- Site skills browse"
description: "This scenario validates the read-only half of the `aside skills` group for `ASD-027`: `aside skills list` names the site skills the installed build ships and `aside skills show <name>` prints one of them."
version: 1.0.0.0
---

# ASD-027 -- Site skills browse

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-027`.

---

## 1. OVERVIEW

This scenario lists Aside's site skills with `aside skills list` and prints one with `aside skills show slack`. Both commands are read-only. Both were recorded on 2.26.1206.512 on 2026-12-06.

### Why This Matters

A site skill documents a ready-made REPL global for a site Aside already knows how to drive. A caller that skips this check drives the site by hand with snapshots. `aside skills install` belongs to the same group and writes files into coding agents, so it stays operator-invoked and this scenario never runs it.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-027` and confirm the expected signals without contradictory evidence.

- Objective: List the site skills, then print the `slack` skill and confirm it is non-empty text.
- Real user request: `"Which sites does Aside already know how to drive?"`
- Prompt: `List the Aside site skills and show me the Slack one.`
- Expected execution process: two read-only commands, the list first and the show second.
- Expected signals: the list names `slack` among its skills. The show prints text for that skill and exits 0.
- Desired user-visible outcome: The skill names the build ships, and a short statement that the Slack skill prints. No file is written.
- Pass/fail: PASS when the list names `slack` and the show prints non-empty text with exit 0. FAIL on an empty list, a missing `slack` row or a non-zero exit.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `List the Aside site skills and show me the Slack one.`

### Commands

1. `bash: aside --version 2>&1`
2. `bash: aside skills list 2>&1`
3. `bash: aside skills show slack 2>&1 | head -20`

### Expected

- Step 1 prints a 2.x build.
- Step 2 lists the skills. On 2.26.1206.512 the list held `aside`, `google-accounts`, `google-docs`, `google-gmail`, `google-sheets`, `linkedin`, `notion`, `slack` and `youtube`.
- Step 3 prints the opening lines of the Slack skill and exits 0. On 2.26.1206.512 the text opened with a `# Slack` heading and named the `slack` REPL global.

### Evidence

The transcript of steps 1 to 3. Record the build, the skill names and the line count of step 3.

### Pass / Fail

- **Pass**: the list names `slack` and the show prints non-empty text with exit 0.
- **Fail**: an empty list, no `slack` row or a non-zero exit from either command.

### Failure Triage

1. `unknown command 'skills'`: the build is the 1.26 line. That is CLI_OUTDATED, and the operator updates Aside.
2. A different skill list: the build changed. Record the new names and rerun ASD-002.
3. A signed-out error: run ASD-003 and have the operator sign in.
4. Never run `aside skills install` to make this scenario pass. It writes into coding agents and is operator-invoked.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/repl/site-skills.md` | The site skills capability and its evidence status |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | Site skills section: the list names and the REPL global each one documents |

---

## 5. SOURCE METADATA

- Group: CLI LIFECYCLE
- Playbook ID: ASD-027
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `cli-lifecycle/site-skills-browse.md`
