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
version: 1.6.16.0
---

# system-deep-loop

> Run research, review and bounded workflows in loops with state on disk and clear stop conditions.

---

## 1. OVERVIEW

### At a Glance

| Aspect | What it delivers |
|---|---|
| **Use it for** | A bounded, verified workflow loop, plus iterative research and iterative review |
| **Invoke with** | `/deep:loop`, `/deep:research` and `/deep:review`, or `Skill(system-deep-loop)` with a mode hint |
| **Works on** | Packet-owned workflow items with a verification command, research topics and review targets |
| **Produces** | A checked loop contract and state log beside the owning goal, plus research and review artifacts under the target spec folder |

### The Loop Mode

The dynamic loop mode is the hub's lead workflow. `/deep:loop` turns a situation into a bounded, verified loop beside the goal that owns the work. The command is a thin router that resolves the owning packet, loads the loop contract and follows the workflow. A `Loop:` row in the `goal.md` Decisions table declares the shape, the cap and the no-progress exit. A `loop.md` table beside it declares every item with six columns: `id`, `after`, `executor`, `mutates`, `evidence bar` and `verify`.

A `list` runs each item once in dependency order and completes when every item is verified. A `rotation` repeats a set of items over named areas, round by round. It reports `done` when the last completed rotation has no P0 or P1 findings and every non-repeat item is verified. It reports `no_progress` when the last completed rotation fixed nothing and P0 or P1 findings remain, and `capped` when completed rotations reach the cap. A `graph` runs items with `after` dependencies and completes when every item is verified. Every shape may use `after` edges. A rotation adds a repeat line naming its items and areas, and a list or graph must not carry one.

The [runner](./deep-loop/scripts/loop.cjs) owns the loop mechanics:

- `check` validates the goal row and the table before any work runs.
- `next` returns the round, the ready items and the stop value. It returns at most one ready item that mutates files, so one writer changes the worktree at a time.
- `record` appends each result to `loop-state.jsonl`. A verified row must carry the verification command that ran and exit code 0.
- `status` reports the shape, the cap, the round, completed and open items, findings and one stop value. It reports `continue` while work remains and `done`, `blocked`, `no_progress` or `capped` when the loop ends.
- `rebind` re-approves an edited contract or a moved packet after operator approval.

The assistant does the work. It dispatches ready items, runs each item's verify command and inspects the evidence, and the runner never dispatches an assistant or runs a verification command. Every state row stays bound to its packet and worktree. `/deep:loop` runs in `:auto` or `:confirm`. When its arguments name no situation, it asks for one instead of inferring it from context.

One-shot retrieval belongs to `@context`. Implementation planning belongs to `/speckit:plan`. A single-pass review belongs to the code-review mode in `sk-code`.

### What It Does

`system-deep-loop` routes three active workflow modes and leads with the dynamic loop mode above. A request for iterative investigation goes to the `deep-research/` packet, which writes `research/research.md` under the target spec folder. An iterative audit or release-readiness request goes to `deep-review/`, which writes `review/review-report.md` and returns a verdict. The research and review packets use the shared `runtime/` for executor config, prompt rendering, atomic state, the coverage graph and the frontier node store behind `--depth-mode=expansive`.

### Why This Skill Exists

A workflow loop orders tasks and checks progress. Research discovers sources. Review converges findings. The three mode packets keep those contracts separate under one entry point.

---

## 2. QUICK START

**Step 1: Invoke it.** Run `/deep:loop` for a bounded, verified workflow loop. You can also call `Skill(system-deep-loop)` with a mode hint such as `loop: <request>`, `research: <request>` or `review: <request>`. The other commands are `/deep:research` and `/deep:review`. Each surface reaches the packet that owns the selected mode.

**Step 2: Check where a loop request routes.**

```bash
node .skilled/bin/compiled-route.cjs --hub system-deep-loop --prompt "bounded loop for the checklist changes"
```

Expected output: one JSON decision with `"action":"route"` and a target where `"workflowMode":"loop"`. Exit code 0. Swap the prompt to `deep review of the checklist changes` to see the review route.

**Step 3: Run the loop.** Pass the situation to `/deep:loop:auto "<situation>"`. The command resolves the owning packet, drafts and checks the loop row and table, dispatches ready items through the assistant and records each verification result. At the close it reports the runner's `stop` value, reason, open items and findings as printed. Add `--spec-folder=<path>` to name the owning packet. Research and review follow their own commands, `/deep:research:auto` and `/deep:review:auto`.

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
