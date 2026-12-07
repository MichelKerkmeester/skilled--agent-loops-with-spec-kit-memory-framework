---
title: "Definition checker"
description: "Audits a repository's bots/ folder read-only with the runtime's own predicates and names each failed invariant."
trigger_phrases:
  - "definition checker"
  - "bot-check.cjs"
  - "check bot definitions"
  - "/doctor:bots"
version: 1.0.9.0
---

# Definition checker (bot-check.cjs)

## 1. OVERVIEW

Audits a repository's bots/ folder read-only with the runtime's own predicates and names each failed invariant.

A bad definition would otherwise fail only at its first unattended fire, when nobody is watching. The checker runs before anything installs a bot, and it restates no field rule, so it cannot pass a file the runtime would refuse. `/doctor:bots` is the command that runs it.

---

## 2. HOW IT WORKS

Run `node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs <checkout-root> [--strict]`. It prints one `PASS|FAIL|WARN|INFO: <id>: <message>` line per finding. It exits 0 when every hard invariant passes, 1 on any failure and 2 when the target is missing or the audit cannot finish. Two advisory findings, `workflow.quarantined-events` and `workflow.seen-folder-large`, print as `WARN`, and `--strict` turns them into `FAIL`.

The checker loads the runtime's definition parser, config reader, identity resolver, executor bounds, posture check, cron translator, routine floor, label grammar, worktree shared-path resolver, delivery channel list, apps resolver, skills loader and workflow file reader. Hard invariants include a missing id or trigger, an invalid trigger kind, a duplicate or reserved id, an empty body, an unknown executor kind, the `native` kind, a sandbox the executor kind cannot honor, a `maxIterations` that is not a positive integer, a timeout out of bounds, an unknown identity, undeclared or invalid isolation, unresolved worktree shared paths, an unknown delivery channel and an `apps` name the checkout's `.utcp_config.json` does not hold, reported as `apps-unknown-server`. A routine block is held to its own rules, so a trigger key beside a routine, a `tell` with a delivery key, an empty `starts` list, a second start that is neither one more cron start nor the one event start beside a single cron start, a cron start that is not first, an `until_check` with no `until` and an `until` that carries a shell metacharacter each fail under a `definition.routine-*` id. A cron trigger that fires more often than every 15 minutes fails as `routine-floor-15-minutes`, with or without a routine block. A `skills` list fails as `skills-unknown`, `skills-unreadable`, `skills-too-large` or `skills-over-budget` when a named body is missing, unreadable, over 16,384 bytes or takes the list over 20,480 bytes. A checkout with no `.utcp_config.json` prints an `INFO` line for that id instead of failing, because a checkout defect is not a definition defect. A `.utcp_config.json` that does not parse fails `apps-unknown-server`, because the runner refuses every run of a bot that declares `apps` until the config reads. A parse or config refusal reports as `definition.<reason>` or `config.<reason>`, and a cron refusal reports under the translator's own id, so every refusal the runtime can return gets a name. A folder name that differs from the bot id fails as `folder-id-mismatch`, because the runner and the installer refuse that definition. Workflow files print under `workflow`, `workflow-steps` and the seven `workflow.*` hard ids, and `bots workflow check` prints only those lines.

For each workflow file that parses, the checker also prints one `workflow-chain` line. A file the drain can follow prints `PASS: workflow-chain: <file>: the drain follows <n> step(s) from <first step> under the step cap of 8, once an operator approves the file's sha256`. An `INFO: workflow-chain:` line replaces it in two cases: the first step needs another step, or the workflow holds more than 8 steps. `bots workflow check` prints these lines too.

The checker only reads. `/doctor:bots` runs it and reports each failed invariant, and the create mode, which grants no Bash, hands the check to that command instead of running it.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | Script | The read-only checker, its invariant lists and exit codes |
| `.skilled/commands/doctor/bots.md` | Handler | The `/doctor:bots` command that runs the checker |
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Shared | The definition predicates the checker imports |
| `.skilled/skills/system-skilled-bots/runtime/lib/routine.ts` | Shared | The routine parser and the 15-minute floor the checker applies |
| `.skilled/skills/system-skilled-bots/runtime/lib/skills.ts` | Shared | The skills loader and the per-skill and list byte caps |
| `.skilled/skills/system-skilled-bots/runtime/lib/workflow.ts` | Shared | The workflow file reader and the cross-file step check the checker runs |
| `.skilled/skills/system-skilled-bots/runtime/lib/chain.ts` | Shared | The chain planner the checker asks how many steps the drain follows |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts` | Vitest | One defect fixture per hard invariant, the four clean fixtures and a folder that differs from its id |
| `.skilled/skills/system-skilled-bots/runtime/tests/workflow.vitest.ts` | Vitest | The workflow file shape, the step check and the `bots workflow check` verb |
| `.skilled/skills/system-skilled-bots/scripts/fixtures/clean` | Fixture | A repository whose bots pass every invariant |
| `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean` | Fixture | A clean repository with two routine bots and one plain bot, the base each routine defect copies |
| `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-clean` | Fixture | A clean repository with one `skills` line naming a real skill, the clean case the skills test runs |
| `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-clean` | Fixture | A clean repository with two bots and one workflow file, the base each workflow defect copies |
| `.skilled/skills/system-skilled-bots/scripts/fixtures/isolation-undeclared` | Fixture | A defect fixture for the undeclared isolation invariant |

---

## 4. SOURCE METADATA

- Group: Definition
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `definition/definition-checker.md`

Related references:
- [bot-definition-contract.md](bot-definition-contract.md) - the field rules the checker applies
- [../scheduling/cron-translation.md](../scheduling/cron-translation.md) - the translator whose refusal ids the checker reports
