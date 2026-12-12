---
title: "Advisor routing"
description: "Publishes the loop mode under the single system-deep-loop advisor identity."
trigger_phrases:
  - "Advisor routing"
  - "loop advisor identity"
  - "metadata routing class"
  - "system-deep-loop advisor"
version: 1.0.0.0
---

# Advisor routing

## 1. OVERVIEW

Publishes the loop mode under the single system-deep-loop advisor identity.

The deep-loop family exposes one advisor skill identity and three workflow modes. The loop mode does not add its own advisor entry. It is resolved by skill membership under `system-deep-loop`, and its vocabulary is published through the hub's single metadata file.

---

## 2. HOW IT WORKS

### Registry Contract

The mode registry entry for `loop` sets `workflowMode` to `loop`, `runtimeLoopType` to `null` and `backendKind` to `custom`. Its `advisorRouting.routingClass` is `metadata`, which the registry defines as resolution by skill membership with no advisor map entry. The loop carries no legacy advisor id and no lexical alias set in the advisor projection maps.

The registry also lists the mode aliases `dynamic loop`, `loop mode`, `bounded loop` and `loop contract`. It names `deep-loop` as the packet, `/deep:loop` as the command and `null` as the agent.

### Single Identity

The `system-deep-loop` hub carries the only `graph-metadata.json` for the family. Its skill id is `system-deep-loop`, its family is `deep-loop` and its intent signals include `/deep:loop`, `dynamic loop`, `loop mode`, `bounded loop`, `loop contract`, `loop.md`, `build a loop`, `rotation loop`, `graph loop` and `verified loop`. A mode packet carries no graph metadata, so the advisor discovers one identity rather than one per mode.

### Projection Drift Guard

The advisor keeps hardcoded projection maps and does not read the registry at runtime. A CI drift guard asserts that each projection map equals the registry projection. Because the loop routing class is `metadata`, the guard requires no loop entry in the lexical maps, and the loop remains reachable through the shared identity.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-deep-loop/mode-registry.json` | Registry | Declares the loop mode, aliases and metadata routing class. |
| `.skilled/skills/system-deep-loop/graph-metadata.json` | Metadata | Publishes the single advisor identity and the loop intent signals. |
| `.skilled/skills/system-deep-loop/SKILL.md` | Skill contract | States that the advisor routes every deep-loop query to the single identity. |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-advisor/runtime/tests/routing-registry-drift-guard.vitest.ts` | Vitest | Asserts the advisor projection maps match the mode registry projection. |
| `.skilled/bin/tests/compiled-route-admission.test.cjs` | Automated test | Exercises the compiled route admission path for a hub. |

---

## 4. SOURCE METADATA

- Group: Routing
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `routing/advisor-routing.md`

Related references:
- [hub-and-mode-routing.md](hub-and-mode-routing.md) - The hub route that selects the loop mode.
