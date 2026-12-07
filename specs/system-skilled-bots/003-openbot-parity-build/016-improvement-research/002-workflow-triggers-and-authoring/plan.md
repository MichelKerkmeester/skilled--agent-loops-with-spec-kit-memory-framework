---
title: "Implementation Plan: Phase 16.2: workflow-triggers-and-authoring"
description: "Runs one expansive /deep:research:auto fan-out of twenty iterations after phase 015 merges, 15 on Vibe deepseek-flash at max through cli-mistral-vibe and 5 on Fable 5.2 medium through cli-claude-code, and synthesizes a ranked research.md of workflow opportunities with evidence and plan seeds. Nothing is built."
trigger_phrases:
  - "workflow triggers and authoring plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 16.2: workflow-triggers-and-authoring

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown spec docs and JSONL state, driven by the deep-research workflow |
| **Framework** | `/deep:research:auto` from system-deep-loop, expansive two-lineage fan-out |
| **Storage** | `research/` in this folder: one sub-packet per lineage under `research/lineages/`, the merged registry and `research.md` at its root |
| **Testing** | `validate.sh --strict`, `node -e` reads of the root config and the merged and lineage registries, `rg -c` counts on `research.md` |

### Overview
This phase runs one deep research fan-out of twenty iterations after 015 merges, two lineages in parallel: `vibe` on Vibe deepseek-flash at max for 15 and `fable` on Fable 5.2 at medium through `cli-claude-code` for 5. The workflow owns every write under `research/`, merges the two lineages and synthesizes one ranked table in `research/research.md`. The proof is the run's own state: the merged registry reads 20 iterations, the Fable lineage's own reads 5, and the ranked table the acceptance rows count.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Phase 015 has merged: `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/015-deep-review --strict` prints `RESULT: PASSED`
- [ ] `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research` exits 1, so the run starts fresh
- [ ] T002's Fable probe and T005's Vibe preflight both passed

### Definition of Done
- [ ] Every row in `acceptance-criteria.md` reads `Met`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring --strict` prints `RESULT: PASSED`
- [ ] `tasks.md` has every task ticked and `implementation-summary.md` names the top three opportunities
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Two-lineage expansive fan-out

### Key Components
- **`/deep:research:auto` workflow**: setup, the frontier seed, the fan-out spawn, the merge, synthesis, the spec write-back and the continuity save
- **The fan-out runner `fanout-run.cjs`**: starts each lineage as its own CLI process in `research/lineages/<label>/`, writes the child-dispatch preamble and the write fence into each lineage prompt, retries a failed lineage on the same executor
- **The `vibe` lineage**: Vibe print mode on `deepseek-flash`, whose roster row fixes thinking at max, `--auto-approve`
- **The `fable` lineage**: `claude -p` on `claude-fable-5-2` at `medium` with `bypassPermissions`, Claude Code's own tools, web search among them
- **The merge `fanout-merge.cjs`**: writes the merged `research/findings-registry.json` and `research/fanout-attribution.md`

### Data Flow
The workflow writes the root config, seeds 3 to 6 depth-1 frontier nodes and deals them round-robin to the two lineages, then the runner spawns both. Each lineage runs its own loop of 15 or 5 iterations, writes its iteration files, deltas and state log and synthesizes its own research.md. The merge sums the lineages, the workflow compiles the root `research/research.md`, writes one generated findings block into `spec.md` and saves continuity into `implementation-summary.md`.

### Run command

Run this one command from the repository root of a checkout of `system-skilled-bots` that holds the merged 015, from the top orchestrator's Claude Code session. It is the plan-named workflow, so no other path replaces it.

```text
/deep:research:auto "Research how skilled bots should let a repo user build event-driven loops and multi-bot workflows. The worked case is a code review loop that starts when a ClickUp task moves to a code review status. Cover seven areas. First, external event triggers: webhook intake, polling and the ClickUp, GitHub and Linear webhook models, with signature checks, dedup and the replay window. Second, how an event becomes a queued run. Third, a create-workflow command or an extension of /bots:author, with guided prompts and templates. Fourth, workflow templates and a recipe gallery. Fifth, multi-bot composition that never lets a bot start, queue, schedule or answer another bot, because the child-write bar stays. Sixth, how the system-skilled-bots hub, its modes and the skill advisor should route make-a-workflow requests. Seventh, what /doctor:bots should check for workflows. Read three kinds of source. First, the runtime: .skilled/bin/bots.cjs, .skilled/skills/system-skilled-bots/runtime/lib, the BOT.md template at .skilled/skills/system-skilled-bots/assets/bot-template.txt and the hub registry at .skilled/skills/system-skilled-bots/mode-registry.json. Second, the OpenBot source at specs/system-skilled-bots/context/OpenBot-main. Third, the web for comparable tools: n8n, Zapier, GitHub Actions, Temporal, agent schedulers and the ClickUp webhook docs. Cite every product claim as [SOURCE: path:line] and every web claim with its URL. Change no product file. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids WF-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the phase scope, the files it touches and its first acceptance check." --spec-folder=specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring --depth-mode=expansive --stop-policy=max-iterations --executor=cli-mistral-vibe --model=deepseek-flash --iters=15 --label=vibe --executor=cli-claude-code --model=claude-fable-5-2 --reasoning-effort=medium --sandbox-mode=danger-full-access --iters=5 --label=fable --concurrency=2
```

The two `--executor` groups select fan-out, and every fan-out lineage needs a `cli-*` kind because a native lineage is refused [SOURCE: .skilled/commands/deep/assets/deep-research-presentation.txt:146].

### The fan-out config

```json
{"executors":[{"kind":"cli-mistral-vibe","model":"deepseek-flash","iterations":15,"label":"vibe"},{"kind":"cli-claude-code","model":"claude-fable-5-2","reasoningEffort":"medium","sandboxMode":"danger-full-access","iterations":5,"label":"fable"}],"concurrency":2}
```

### Why each flag

| Flag | Value | Why |
|------|-------|-----|
| `--depth-mode` | `expansive` | The operator's "expanded deep research mode". It seeds 3 to 6 depth-1 frontier nodes from the topic and deals them round-robin across the lineages [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:388] |
| `--stop-policy` | `max-iterations` | Convergence is telemetry only, so each lineage runs every one of its iterations and must close with `maxIterationsReached` |
| `--executor` groups | one per lineage | Each group's `--iters` is kept as given, so the split is exact. No `--max-iterations` is passed, so no lineage takes a second budget |
| `--reasoning-effort` | `medium` on Fable, none on Vibe | Vibe has no effort flag, its row is fixed at max |
| `--sandbox-mode` | `danger-full-access` on Fable, none on Vibe | Fable's default `workspace-write` runs `acceptEdits` and cannot run Bash in `-p` mode, so it could not record state. Vibe accepts only read-only, which would leave it unable to write |
| `--concurrency` | `2` | Both lineages run at once |

The topic carries the deliverable's literal table header and the three sources, because each leaf sees only the topic and the strategy, never this plan. The topic holds no backtick and no dollar sign, so no shell expands it.

### Dry-run preview

`--dry-run` appended to the command runs the fan-out preview and writes nothing.

Child 002 preview, `topic_digest` `2dbb288bac8c8514a908a3a419efc2670bb91e54891f0ae4cc0b2dda87d226d8`, halt detail "fanout-run --preview previewed 2 lineage(s) (vibe, fable), spawned none and wrote nothing":

| Lineage | Kind | Command | Iterations | Model | Effort | Sandbox | Permission | sandboxEnforcement | effortApplied |
|---|---|---|---|---|---|---|---|---|---|
| vibe | cli-mistral-vibe | not built by the preview, by design | 15, from the `aggregate_budget.upper_bound.per_lineage` entry for `vibe`, whose `base_cost_units` reads 15 | deepseek-flash, from the matrix | max, the roster row | none passed | none | none: `--auto-approve`, post-hoc containment only | none |
| fable | cli-claude-code | `claude -p <prompt digest> --model claude-fable-5-2 --permission-mode bypassPermissions --output-format stream-json --verbose --effort medium` | 5 | claude-fable-5-2 | medium | danger-full-access | bypassPermissions | none | flag |

Both previews warned "2 lineages share 0 open seed nodes, so 2 lineages get no seed share": the frontier is seeded after the preview, so every frontier scope is empty there [SOURCE: .skilled/commands/deep/research.md:147].

T006 reruns the preview right before the run and compares its `topic_digest` with the one above.

### Executor facts

- Vibe's roster is closed to `deepseek-flash` and `glm-flash` [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:457]. `deepseek-flash` is the row `deepseek-v4-1-flash-1017` with `thinking = "max"` [SOURCE: .vibe/config.toml:17] [SOURCE: .vibe/config.toml:20]. Max is the row's thinking field, so no effort flag is passed. A Vibe group takes only model, sandbox mode, timeout and live tools [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:142].
- A Vibe group passes no `--sandbox-mode`. Read-only leaves a Vibe lineage with only its two read tools, so it could not write its state. With no sandbox mode the lineage runs `--auto-approve` with no confinement [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:4827], and its writes are fenced only by the lineage prompt [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2986] and the fan-out's post-hoc containment check.
- The fan-out runner writes the child-dispatch preamble into every lineage prompt: Gate 3 pre-resolved, `AI_SESSION_CHILD=1`, and a write fence to the lineage folder [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2967] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2986].
- The dry-run preview shows no command for a Vibe lineage, by design [SOURCE: .skilled/commands/deep/research.md:147].
- Vibe web search is unconfirmed: its capability row is inherit only [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:383]. The web source therefore rests on the Fable lineage.
- The roster doc still names `claude-fable-5-1` as the current Fable [SOURCE: .skilled/skills/cli-external-orchestration/cli-claude-code/references/providers-and-models.md:57], but a `cli-claude-code` lineage on `claude-fable-5-2` at `medium` ran one iteration on 2026-11-15 under `specs/hooks-plugins-extensions/session-handover/001-history-lookup-handover-integration/review-archive/20261115T173303Z/lineages/fable-medium/`. Task T002 probes the id before the run.
- The runner's recursion guard refuses a same-kind dispatch only from inside a fan-out lineage, so a run started from the top orchestrator's Claude Code session can spawn a `cli-claude-code` lineage [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:5718].
- `--extend` is refused with fan-out [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:365].

<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this phase fixes no finding and changes no product surface. It only writes research artifacts inside this folder.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup checks the 015 merge, the Fable probe, the sources, the fresh research root, the Vibe preflight and reruns the dry run. Run is the one command in section 3, and its verify reads the config, the counts and the dispatch record. Synthesis checks the ranked table, the citations and the exclusions, and Close marks the acceptance rows and validates the folder.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | N/A: the phase adds no code | None |
| Integration | The root config, the merged and lineage registries and the iteration files | `node -e` reads and `ls` counts, as `acceptance-criteria.md` writes them |
| Manual | The operator reads the ranked table in `research/research.md` | A text editor |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phase 015 merged into `system-skilled-bots` | Internal | Red until 015 closes | The run does not start |
| The `cli-claude-code` dispatch on `claude-fable-5-2` | Internal | Yellow until T002 probes it | The run does not start |
| `vibe` 3.1.2 with its sign-in key | External | Yellow until T005 checks it | The Vibe lineage drops to the fallback in section 7 |
| The OpenBot source at `specs/system-skilled-bots/context/OpenBot-main` | Internal | Green, the context link resolves | The second source is lost and the run records the gap |
| Web search from the Fable lineage | External | Green, Claude Code's own tools | The third source is lost and the run records the gap |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: the run changes a file outside this folder, a lineage fails, or a lineage ends short of its iteration count.
- **Procedure**: a change outside this folder is reverted with `git restore` on that path and recorded as a finding.

### Vibe fallback

The operator named the fallback in two answers of 2026-11-29, decision Q038. Vibe's `deepseek-flash` is the same DeepSeek Flash model, served by a `mistral`-provider roster row [SOURCE: .skilled/skills/cli-external-orchestration/cli-mistral-vibe/SKILL.md:67] and billed to the Vibe budget. The LLM Gateway route of that model, `deepseek-v4.1-flash-1017`, is not on Vibe's closed roster [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:457] and runs only through `cli-pi`, where the id maps to the `llmgateway` provider [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:4334] and the preview builds `pi -p --offline --model llmgateway/deepseek-v4.1-flash-1017 --thinking max`.

The fan-out runner cannot swap a lineage's model mid-run. Its retries and its per-lineage rerun command reuse the same matrix [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2048], and a finished lineage is matched on its recorded kind, model and effort [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2232]. So a dropped lineage is moved out of the merge and re-run, in two steps:

1. Trigger: after the fan-out returns, `research/orchestration-summary.json` lists the `vibe` lineage as failed, for a `429`, a `402`, a provider quota refusal or any failure left after the pool's own retries, or the `vibe` lineage's own `findings-registry.json` reads fewer iterations than its `--iters`.
2. Archive before every re-run: `mkdir -p specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research_archive && mv specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research/lineages/<label> specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/002-workflow-triggers-and-authoring/research_archive/<label>-<UTC stamp>`, where `<label>` is the failed lineage's label. The merge reads every folder under `research/lineages/`, so a folder left there would add its partial count.
3. Step one, the same model on Vibe. Re-run the same command unchanged, so the `vibe` lineage runs again on `cli-mistral-vibe --model=deepseek-flash`. This covers a transient failure.
4. Step two, the LLM Gateway route. Only if step one fails as well, or if the first failure was a Mistral quota or provider error, which a re-run on the same provider would meet again: archive the failed lineage again, then re-run with the Vibe group replaced by `--executor=cli-pi --model=deepseek-v4.1-flash-1017 --reasoning-effort=max --iters=15 --label=pi-fallback`, every other flag unchanged.
5. In both steps the finished `fable` lineage keeps its label and executor, so the runner skips it as finished [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2206], and the merge and synthesis rerun over both lineages. A re-run does not seed the frontier twice: the seed step skips a store that already holds depth-1 nodes [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/frontier-admit.cjs:909]. The runner deals the root store's open depth-1 nodes round-robin over the labels in matrix order, so the re-run lineage takes the share the dropped one held [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:481].
6. Record each step under `### Lineage fallbacks` in that child's `implementation-summary.md`, one row per step: `| Dropped lineage | Cause | Archived to | Fallback lineage | Model | Iterations |`.

If the `fable` lineage fails, the same command is re-run unchanged after archiving it, so its rerun keeps `claude-fable-5-2`. A run that must start over uses `--restart`, which archives `research/` under `research_archive/`.

### Resume and restart

A crashed run, with its root config and lineage folders intact, resumes by running the same command again: a finished lineage is skipped as finished and an unfinished one runs again [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2206]. A run that must start over uses `--restart`, which archives `research/` under `research_archive/`. `--extend` is refused with fan-out [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:365].

### Duration

Each lineage runs the workflow's loop with a 120-minute duration budget [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:709] under a 4-hour lineage ceiling. On record, Vibe research lineages in this track ran 10 to 13 iterations in 6 to 16 minutes (`specs/system-skilled-bots/002-openbot-parity-research/*/research/lineages/vibe*`), and the slowest Vibe lineage on record ran 5 review iterations in 128 minutes. An Opus medium research lineage ran 5 iterations in about 17 minutes. So 10 and 15 Vibe iterations are expected to fit, and a lineage that stops short fails the runner's max-iterations check and follows the fallback in section 7.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Run ──► Synthesis ──► Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Phase 015 merged | Run |
| Run | Setup | Synthesis |
| Synthesis | Both lineages finishing | Close |
| Close | Synthesis | Child 003, which reads this research, and child 001, which runs beside this one |
<!-- /ANCHOR:phase-deps -->

---
