---
title: "Site skills"
description: "Aside's own site skills through the aside CLI. List the recipes shipped with the build and read one by name. Write Aside's aside-browser skill into coding agents. Browsing is read-only and the install is mutating and operator-invoked."
trigger_phrases:
  - "aside site skills"
  - "aside skills list"
  - "aside skills show"
  - "aside skills install"
  - "aside aside-browser skill"
version: 1.0.1.0
---

# Site skills

## 1. OVERVIEW

Browses Aside's own site skills and installs Aside's own agent skill. A site skill is Aside's ready-made recipe for a site such as Slack or Gmail. Each one documents a ready-made REPL global. Check for a skill before driving a site by hand with snapshots.

`aside skills list` names the skills the installed build ships. `aside skills show <name>` shows one skill by name. `aside skills install` writes Aside's `aside-browser` skill into coding agents' skill folders.

The capability class is MUTATING for the group as a whole, because `aside skills install` writes files outside this repository. `aside skills list` and `aside skills show` are READ-ONLY.

`aside skills list` and `aside skills show slack` were recorded on 2.26.1206.512 on 2026-12-06. `aside skills install` was read from help and not run. Not yet run on 2.26.1206.512.

---

## 2. HOW IT WORKS

Start with `aside skills list`. On the installed build the list holds `aside`, `google-accounts`, `google-docs`, `google-gmail`, `google-sheets`, `linkedin`, `notion`, `slack` and `youtube`. The block name that matches the site is the one to read.

`aside skills show <name>` shows one skill. Follow it. Tell the user which Aside skill is in use and why. The text of a site skill is Aside's guidance for that site. It does not override this skill's rules on captures, approvals or scope.

Site skills live inside `aside repl`, where the skill's global is already available. Read [repl-api.md](../../references/repl-api.md) for the globals, the reading order and what was recorded on this build.

`aside skills install` writes Aside's `aside-browser` skill into coding agents. It tells the agent to prefer Aside over other browser tools and to read `aside guide`. It is not part of this skill's setup. It stays operator-invoked. Inside this repository the `mcp-browser-use` hub decides the browser mode. `aside guide` is read as the freshest usage source.

The `aside skills` group is new in 2.x. The 1.26 line shipped four subcommands and no skills group.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/aside-cli-reference.md` | Shared | The `aside skills` group, the operator-invoked install and the boundary rule |
| `references/repl-api.md` | Shared | Site skills section: the list names, the REPL global each documents and the precedence rule |
| `references/aside-2-0-research-2026-12-06.md` | Shared | Probe record showing `aside skills list` was run and the rest was read from help |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/cli-lifecycle/help-fixture.md` | Manual playbook | ASD-002 captures the help that lists the `aside skills` group |
| `manual-testing-playbook/cli-lifecycle/site-skills-browse.md` | Manual playbook | ASD-027 lists the site skills and prints one |

No scenario runs `aside skills install`, because it writes into coding agents and is operator-invoked.

---

## 4. SOURCE METADATA

- Group: Repl
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `repl/site-skills.md`

Related references:
- [repl-evidence-capture.md](repl-evidence-capture.md) covers the deterministic lane where the skill's global runs
- [agent-tasks.md](../task/agent-tasks.md) covers the lane that already applies Aside's site skills inside a session
- [mcp-transport-and-code-mode.md](../mcp/mcp-transport-and-code-mode.md) covers the MCP `repl` tool over the same sandbox
- [troubleshooting-recipes.md](../troubleshoot/troubleshooting-recipes.md) covers signed-out and unbound-profile recovery
