---
title: "system-deep-loop"
description: "The advisor-routable hub for research, review and bounded workflow loops, with shared runtime support for research and review."
trigger_phrases:
  - "system deep loop"
  - "deep loop workflows"
  - "deep research review"
  - "loop mode"
  - "/deep:loop"
  - "deep-loop hub routing"
version: 1.6.15.0
---

# system-deep-loop

> Run research, review and bounded workflows in loops with state on disk and clear stop conditions.

---

## 1. OVERVIEW

### At a Glance

| Aspect | What it delivers |
|---|---|
| **Use it for** | Iterative research, iterative review or a bounded goal-driven workflow |
| **Invoke with** | `Skill(system-deep-loop)` with a mode hint or `/deep:research`, `/deep:review` and `/deep:loop` |
| **Works on** | Research topics, review targets and packet-owned workflow items |
| **Produces** | Mode artifacts and state under the target spec folder, including loop contract and state files |

### What It Does

`system-deep-loop` routes three active workflow modes. A request for iterative investigation goes to the `deep-research/` packet, which writes `research/research.md` under the target spec folder. An iterative audit or release-readiness request goes to `deep-review/`, which writes `review/review-report.md` and returns a verdict. A bounded goal-driven workflow goes to `deep-loop/`, which keeps its contract and state beside the goal that owns the work. The research and review packets use the shared `runtime/` for executor config, prompt rendering, atomic state, the coverage graph and the frontier node store behind `--depth-mode=expansive`.

### The Loop Mode

`/deep:loop` builds a bounded workflow from a `Loop:` decision in `goal.md` and an item table in `loop.md`. Its [contract](./deep-loop/references/loop-contract.md) defines list, rotation and graph shapes. The [runner](./deep-loop/scripts/loop.cjs) checks the contract, returns ready work, records results in `loop-state.jsonl` and reports stop status. The assistant dispatches work and runs each item's verification command.

One-shot retrieval belongs to `@context`. Implementation planning belongs to `/speckit:plan`. A single-pass review belongs to the code-review mode in `sk-code`.

### Why This Skill Exists

Research discovers sources. Review converges findings. A workflow loop orders tasks and checks progress. The three mode packets keep those contracts separate under one entry point.

---

## 2. QUICK START

**Step 1: Invoke it.** Run `Skill(system-deep-loop)` with a mode hint such as `research: <request>` or `loop: <request>`. You can also call `/deep:research`, `/deep:review` or `/deep:loop`. Each surface reaches the packet that owns the selected mode.

**Step 2: Check where a request routes.**

```bash
node .skilled/bin/compiled-route.cjs --hub system-deep-loop --prompt "deep review of the checklist changes"
```

Expected output: one JSON decision with `"action":"route"` and a target where `"workflowMode":"review"`. Exit code 0. Swap the prompt to `deep research on the routing drift` to see the research route.

**Step 3: Run the mode.** Pass the request to `/deep:review:auto "skill deep-review"`. The command workflow initializes `{spec_folder}/review/`, dispatches one review iteration per pass and synthesizes the report. The run produces `review-report.md` with a verdict, a findings registry, remediation workstreams and an audit appendix, plus the iteration files under `{spec_folder}/review/iterations/`.

---

## 3. HOW IT WORKS

Routing runs in two stages. Stage one picks the mode: the hub scores the request against the vocabulary classes in `hub-router.json`. The winning `workflowMode` selects one entry in `mode-registry.json`. Stage two picks the leaves: `ROUTER.md` maps the request's intent to packet-qualified reference files. Each path resolves to a canonical pair in `leaf-manifest.json`. Research and review use the shared runtime to initialize state, dispatch iterations, check convergence and synthesize artifacts. The loop packet follows its own contract and runner. The hub only routes, so per-mode logic stays in the packet.

```text
                            ┌──────────────────────┐
                            │ Deep-loop request    │
                            └──────────┬───────────┘
                                       │
                                       ▼
                            ┌──────────────────────┐
                            │ Hub resolves mode    │
                            │                      │
                            └──────────┬───────────┘
                      ┌───────────────┼───────────────┬─────────────────┐
                      ▼               ▼               ▼                 ▼
                   research        review            loop            no mode
                ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐
                │deep-research│ │ deep-review │ │  deep-loop  │ │    defer    │
                │ packet      │ │ packet      │ │ packet      │ │ ask mode    │
                └─────┬───────┘ └─────┬───────┘ └─────┬───────┘ └─────────────┘
                      │               │               │
                      └───────┬───────┘               ▼
                              ▼                   loop.cjs
                       ┌────────────┐                 │
                       │ runtime/   │       goal.md, loop.md,
                       └─────┬──────┘       loop-state.jsonl
                             ▼
                Research and review artifacts
                    and convergence state
```

### The Three-Tier Discriminator

Every registry entry carries three keys. `workflowMode` is the public mode key, with values `research`, `review` and `loop`. `runtimeLoopType` is the convergence key that `runtime/scripts/convergence.cjs` consumes for research and review. It is `null` for the custom loop backend. The router reads the value from the registry instead of inferring it from `workflowMode`. `backendKind` is `runtime-loop-type` for research and review, and `custom` for loop.

### One Advisor Identity

Each packet carries no `graph-metadata.json`. The hub root carries the only one, so the advisor sees one skill identity no matter which surface reaches a mode.

---

## 4. INTEGRATION & NAVIGATION

### When To Use This Skill

Reach for the hub when a request needs more than one round. Use research for a topic that spans several sources, where each round shapes the next query. Use review for a multi-pass audit or a release-readiness verdict. Use loop for a bounded workflow with ordered items, verification and an explicit stop condition. Research and review fit an unattended run because each keeps state on disk and checks convergence after every pass. A run can also go wider. `--depth-mode=expansive` keeps a frontier of follow-up questions or sub-targets in the shared runtime, and the loop keeps going while one stays open, within its iteration cap and duration budget. A finished single-executor run can also go further. `--extend=N` reopens it in the same session for N more iterations, `--extend-minutes=M` adds time, and the extension keeps the stop policy the run was created with.

Use `@context` for a one-shot lookup and `/speckit:plan` for implementation planning. A single-pass review belongs to the code-review mode in `sk-code`. A planning council is a separate agent, reached through `/speckit:ai-council`. It is not a mode of this hub.

### Related Skills

| Skill | Relationship |
|---|---|
| `system-spec-kit` | Owns the spec packets, validation and memory continuity that all three modes read and write. |
| `sk-code` | Its code-review mode handles a single-pass review. The `deep-review/` packet runs the multi-pass loop. |

---

## 5. TROUBLESHOOTING

| What you see | Why | Fix |
|---|---|---|
| The compiled route returns `"action":"defer"` | The prompt names no mode, because `routerPolicy.defaultMode` is `null` | Add a mode word such as `deep research`, `deep review` or `bounded loop`. A mode hint works too. |
| The loop did not start | The selected workflow was dispatched outside its command | Run the command that owns the mode. `/deep:loop` loads the loop workflow and contract. Its runner checks the packet while the assistant dispatches work. |
| The drift check reports `registry packet absent from hub index` | This README no longer names a packet folder that `mode-registry.json` registers | Add the folder name with a trailing slash to the README |

---

## 6. VERIFICATION

The parent-skill check validates the registry shape, the tool-surface union, the hub-router consistency and the ROUTER contract in one pass.

```bash
node .skilled/commands/doctor/scripts/parent-skill-check.cjs .skilled/skills/system-deep-loop
```

Expected output: `PASS:` lines for the checked invariants, with `INFO:` lines where the hub declares no surface packets. The summary reads `all hard invariants passed, 0 warnings`. Exit code 0.

```bash
node .skilled/skills/system-deep-loop/runtime/scripts/check-documentation-drift.cjs
```

Expected output: a JSON report whose `errors` array is empty. Exit code 0. The check confirms that every registered packet appears in this README with a trailing slash and that every benchmark report folder is indexed. It also fails on a broken relative link in the hub, packet, runtime and report docs.

```bash
python3 .skilled/skills/sk-doc/scripts/validate_document.py .skilled/skills/system-deep-loop/README.md --type readme
```

Expected output: `✅ VALID` and `Total issues: 0`.

---

## 7. RELATED DOCUMENTS

| Document | Purpose |
|---|---|
| [`SKILL.md`](./SKILL.md) | The hub contract: routing, invariants and the mode table |
| [`ROUTER.md`](./ROUTER.md) | Stage-two leaf router and the machine-readable resource map |
| [`mode-registry.json`](./mode-registry.json) | The three-tier discriminator and each mode's packet path |
| [`hub-router.json`](./hub-router.json) | Stage-one vocabulary classes, router signals and tie-break order |
| [`ARCHITECTURE.md`](./ARCHITECTURE.md) | Package topology, canonical flows and runtime subsystems |
| [`deep-research/SKILL.md`](./deep-research/SKILL.md) | The research mode's operating contract |
| [`deep-review/SKILL.md`](./deep-review/SKILL.md) | The review mode's operating contract |
| [`deep-loop/SKILL.md`](./deep-loop/SKILL.md) | The bounded loop mode's operating contract |
| [`deep-loop/references/loop-contract.md`](./deep-loop/references/loop-contract.md) | The loop files, runner commands and stop conditions |
| [`runtime/README.md`](./runtime/README.md) | The shared runtime surface and its validation commands |
| [`shared/synthesis/README.md`](./shared/synthesis/README.md) | The shared resource-map render seam |
| [`manual-testing-playbook/`](./manual-testing-playbook/) | Operator scenarios for hub routing, state discipline and per-mode artifact ownership |
| [`benchmark/`](./benchmark/) | Baseline and compiled-routing benchmark reports |
| [`changelog/`](./changelog/) | Versioned release notes |

<!-- readme-check
allow-ref research/research.md | the research workflow writes it inside the target spec folder, not in this repository
allow-ref review/review-report.md | the review workflow writes it inside the target spec folder, not in this repository
-->
