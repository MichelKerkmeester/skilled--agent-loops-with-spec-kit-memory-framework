---
title: "Four-mode hub routing"
description: "Routes a bot request to the create, run, schedule or status mode through the hub router and mode registry, and defers when no mode is named."
trigger_phrases:
  - "four-mode hub routing"
  - "system-skilled-bots routing"
  - "bots hub modes"
  - "bot request defer"
version: 1.0.9.0
---

# Four-mode hub routing

## 1. OVERVIEW

Routes a bot request to the create, run, schedule or status mode through the hub router and mode registry, and defers when no mode is named.

The hub is one skill with one advisor identity and four workflow modes. It holds no per-mode logic: each mode keeps its contract in its own packet and calls the runtime, and the hub only picks the mode.

---

## 2. HOW IT WORKS

`hub-router.json` scores a request against its vocabulary classes and selects one `workflowMode`, an ordered bundle or a defer outcome. `mode-registry.json` maps that mode to its packet folder, its command and its tool surface. The root router then picks the selected mode's leaves. Every mode routes by hub membership, so the advisor routes the hub and the hub picks the mode.

Create writes or edits a definition from the template, or copies one from a recipe with `--recipe`, through `/bots:create` and grants no Bash. Its aliases name a bot recipe, `bot recipe` and `a bot from a recipe`, and the trigger phrase `make a bot that triggers when`. They carry no workflow or loop word, so a request that names only a workflow or a loop does not route to create through this hub. Run, schedule and status each run verbs of `.skilled/bin/bots.cjs` through `/bots:run`, `/bots:schedule` and `/bots:status`, limited to that CLI by the Bash allowlist each mode declares in `mode-registry.json`. The command files grant plain `Bash`, so the allowlist is the declared contract the workflow steps follow, not a permission the runtime enforces. `bots inbox` belongs to status and `bots answer` belongs to run, and neither has a mode of its own.

Every signal but `~link chat` is anchored on the word bot or the bot-only term needs-you, because bare verbs like run, schedule and status also name unrelated work. A bot request that names no mode defers and asks which mode the reader means. A request that never names a bot, such as running tests or scheduling a meeting, routes elsewhere. Checking definitions as a doctor task goes to `/doctor:bots`.

The `/bots` workflow assets are checked against the CLI parser exported by `parseArgs`. `command-assets.vitest.ts` verifies every command a route names, checks that owned CLI options appear in a step or have a current waiver and fails on deliberate drift mutations. It also checks that every CLI verb has a route owner or an explicit CLI-only record. `/bots:run` accepts `--skilled-tree <path>` and passes it only to `run` and `drain`; `/bots:schedule` accepts it and passes it only to `schedule install`. Each workflow passes the flag only when the operator supplies it. Each `/bots` presentation also carries a `STATUS=CANCELLED` result block, so a confirm route the operator cancels reports that, not a failure.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/hub-router.json` | Shared | Stage-one policy, signals, vocabulary classes and tie-break order |
| `.skilled/skills/system-skilled-bots/mode-registry.json` | Shared | Mode identity, packet, command, aliases and tool surface |
| `.skilled/skills/system-skilled-bots/ROUTER.md` | Shared | The hub routing directive and stage-two maps |
| `.skilled/skills/system-skilled-bots/SKILL.md` | Handler | The hub contract and its mode table |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | Manual playbook | The hub-routing scenario index |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/hub-routing/hub-only-defer.md` | Manual playbook | A bot request naming no mode defers |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/hub-routing/out-of-domain-defer.md` | Manual playbook | A request that never names a bot routes elsewhere |
| `.skilled/skills/system-skilled-bots/runtime/tests/command-assets.vitest.ts` | Vitest | Route commands parse, owned options are covered and drift mutations fail |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/hub-routing/command-assets-match-cli.md` | Manual playbook | The command asset suite checks routes, option coverage and deliberate drift |

---

## 4. SOURCE METADATA

- Group: Hub routing
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `hub-routing/four-mode-hub-routing.md`

Related references:
- [../definition/bot-definition-contract.md](../definition/bot-definition-contract.md) - what the create mode writes
- [../runs/bot-runner.md](../runs/bot-runner.md) - what the run mode starts
