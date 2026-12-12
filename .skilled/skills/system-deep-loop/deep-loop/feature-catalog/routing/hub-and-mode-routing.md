---
title: "Hub and mode routing"
description: "Routes a loop request through the system-deep-loop hub to the deep-loop packet and its contract."
trigger_phrases:
  - "Hub and mode routing"
  - "system-deep-loop hub"
  - "loop workflow mode"
  - "deep-loop packet"
version: 1.0.0.0
---

# Hub and mode routing

## 1. OVERVIEW

Routes a loop request through the system-deep-loop hub to the deep-loop packet and its contract.

The hub classifies a request, resolves one `workflowMode` and loads the matching packet. A loop request resolves to the `deep-loop` packet, and that packet's router loads the loop contract on every invocation. The hub stays free of per-mode logic.

---

## 2. HOW IT WORKS

### Stage One Classification

The hub router scores the `loop` mode from its loop aliases, which include `deep loop mode`, `/deep:loop`, `dynamic loop`, `loop mode`, `bounded loop`, `loop contract`, `loop.md`, `build a loop`, `on the fly loop`, `rotation loop`, `graph loop` and `verified loop`. The tie-break order is research, review and loop. The router policy leaves `defaultMode` as `null` and treats the `defaultResource` list as a defer-time suggestion, so an unclear deep-loop intent asks for disambiguation instead of guessing.

The compiled route is resolved with `node .skilled/bin/compiled-route.cjs --hub system-deep-loop --prompt-file <task-file>`. A `route` outcome carries its targets, a `clarify` or `defer` outcome asks the operator and a `reject` outcome refuses.

### Mode Registry

The mode registry names the loop entry with `workflowMode` set to `loop`, `runtimeLoopType` set to `null` and `backendKind` set to `custom`. The explicit null matters because the loop does not use the runtime convergence backend. The registry also names `deep-loop` as the packet, `deep-loop` as the packet skill name, `/deep:loop` as the command and `null` as the agent.

### Stage Two Packet Routing

The packet `ROUTER.md` is the stage-two router. It has one leaf, `references/loop-contract.md`, and loads it on every loop invocation. Its `LOOP_MODE` intent has weight 4 and fires on `/deep:loop`, `bounded verified loop`, `dynamic loop mode` or `create a loop in a packet`. When none of those signals match, it returns `UNKNOWN_FALLBACK` with a checklist that asks for the owning goal and the result the loop should deliver. The contract still loads because it is the always-on leaf.

### Boundary

The hub owns classification and packet selection only. The loop packet owns the goal row, work table, state log, runner commands and stop conditions. The command surface `/deep:loop` reaches the same packet, so the hub route and the command stay complementary rather than forking the contract.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/hub-router.json` | Registry | Declares the loop vocabulary class, mode resources and tie-break order. |
| `.skilled/skills/system-deep-loop/mode-registry.json` | Registry | Declares the loop workflow mode, packet, command and backend kind. |
| `.skilled/skills/system-deep-loop/SKILL.md` | Skill contract | Describes stage-one and stage-two routing and the compiled route command. |
| `.skilled/skills/system-deep-loop/deep-loop/ROUTER.md` | Router | Maps a loop intent to the loop contract leaf. |
| `.skilled/skills/system-deep-loop/deep-loop/SKILL.md` | Skill contract | Defines the loop mode and its required contract load. |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/bin/tests/compiled-route-admission.test.cjs` | Automated test | Exercises compiled route admission for a hub. |
| `.skilled/skills/system-skilled-advisor/runtime/tests/routing-registry-drift-guard.vitest.ts` | Vitest | Keeps the registry projection and the advisor maps aligned. |

---

## 4. SOURCE METADATA

- Group: Routing
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `routing/hub-and-mode-routing.md`

Related references:
- [advisor-routing.md](advisor-routing.md) - The advisor identity behind the hub route.
