---
title: "Implementation Plan: Phase 16.5: living-memory"
description: "Runs one expansive /deep:research:auto fan-out of six iterations, three on Fable 5.2 medium through cli-claude-code and three on deepseek-v4-1-flash-1017-max through cli-devin, then a Fable high agent writes the living memory synthesis and a fresh opus-high agent reviews it, and nothing is built."
trigger_phrases:
  - "living memory plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 16.5: living-memory

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown spec docs and JSONL state driven by the deep-research workflow, then two agent dispatches |
| **Framework** | `/deep:research:auto` two-lineage fan-out, then the Fable high and opus-high agents |
| **Storage** | `research/` and `design/` in this folder |
| **Testing** | `validate.sh --strict`, `node -e` reads of the config and registries, `rg -c` counts |

### Overview
Three steps carry this phase. Research is one `/deep:research:auto` fan-out run with two lineages: `fable` for three iterations on Fable 5.2 medium through `cli-claude-code` and `devin` for three iterations on `deepseek-v4-1-flash-1017-max` through `cli-devin`. It writes only under `research/`, plus the workflow's own bounded writes: one pre-run note and one generated findings block in `spec.md` and a continuity save into `implementation-summary.md`. Synthesis is a Claude agent at `model: fable` and `effort: high` that reads that research, both lineage research files, the memory phase and the product code, and writes only `design/synthesis.md`. Review is a fresh `opus-high` agent with no prior context that checks the synthesis against the research, the repos at the cited lines and the product code, and writes only `design/review.md`, and on `Verdict: REVISE` a fresh Fable high agent revises and a fresh `opus-high` agent re-checks until the record ends `Final verdict: PASS`. The proof is the run's own state and the two design records.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] The Fable probe replied `OK`: `claude -p --model claude-fable-5-2 --effort medium "Reply with OK" </dev/null 2>&1` printed `OK` at 2026-11-30T05:26:41Z
- [ ] The Devin probe replied `OK`: `devin -p --model deepseek-v4-1-flash-1017-max --permission-mode auto --respect-workspace-trust false -- "Reply with OK" </dev/null` printed `OK` at 2026-11-30T05:26:41Z, after one line saying a tool call needing confirmation was rejected in non-interactive mode
- [ ] `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory/research` exits 1, so the run starts fresh
- [ ] The dry run halted at `step_frontier_seed` with `git status --porcelain` unchanged, so the preview wrote nothing

### Definition of Done
- [ ] Every row in `acceptance-criteria.md` reads `Met`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory --strict` prints `RESULT: PASSED`
- [ ] `design/review.md` ends `Final verdict: PASS`
- [ ] `tasks.md` has every task ticked
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Two-lineage expansive fan-out, then synthesis and review

### Key Components
- **The `/deep:research:auto` workflow**: setup, the frontier seed, the fan-out spawn, the merge, synthesis, the spec write-back and the continuity save, all under `research/`
- **The fan-out runner `fanout-run.cjs`**: starts each lineage as its own CLI process in `research/lineages/<label>/`, writes the child-dispatch preamble and the write fence into each lineage prompt and reports an out-of-scope write through its post-hoc containment guard
- **The `fable` lineage**: `claude -p` on `claude-fable-5-2` at `medium` with `bypassPermissions`, three iterations
- **The `devin` lineage**: `devin -p` on `deepseek-v4-1-flash-1017-max` with `--permission-mode dangerous` and no `--sandbox`, three iterations
- **The merge `fanout-merge.cjs`**: writes the merged `research/findings-registry.json` and `research/fanout-attribution.md`
- **The Fable high synthesis agent**: a Claude agent at `model: fable` and `effort: high` that reads the research, both lineage research files, the memory phase and the product code, and writes only `design/synthesis.md`
- **The fresh `opus-high` reviewer**: the user-level agent `~/.claude/agents/opus-high.md`, model `claude-opus-5-5` at effort `high`, with no prior context, which writes only `design/review.md`

### Data Flow
The workflow writes the root config and the six-node frontier seed, then the runner deals three nodes to each lineage and spawns both. Each lineage runs its own three iterations, writes its iteration files, deltas and state log and synthesizes its own `research.md`. The merge sums the two lineages, the workflow compiles the root `research/research.md`, writes one generated findings block into `spec.md` and saves continuity into `implementation-summary.md`. The unit orchestrator cannot dispatch agents, so it stops at one handoff, `HANDOFF SYNTHESIS`, after the research, and the top orchestrator dispatches the synthesis and the review loop from there.

### Run command

Run this one command from the repository root of this worktree. It is the plan-named workflow, so no other path replaces it.

```text
/deep:research:auto "Research how skilled bots could gain living memory, and compare every repo in specs/system-skilled-bots/context with what the memory phase built. The repos are buzz-main, hermes-muse-main, OpenBot-main, OpenGhost-main, openhuman-main read together with openhuman-full, OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main. For each repo find what memory it keeps, who writes it (the agent itself, the operator, or both with a confirmation step), how it is bounded and tidied (consolidation, summarising, forgetting), how it is recalled (whole-file injection, search over past sessions or runs, ranked recall or embeddings), what user modelling it does, and how it guards secrets and privacy. A repo that keeps no memory says so with the evidence that shows it. Our side is the memory phase at specs/system-skilled-bots/003-openbot-parity-build/005-memory and its design folder, and the product code it built: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts, buildBotPrompt and the REMEMBER marker parse in .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts, the proposal write in .skilled/skills/system-skilled-bots/runtime/lib/runner.ts, the confirm and reject settle in .skilled/skills/system-skilled-bots/runtime/lib/answer.ts and .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts, and the remember verb in .skilled/bin/bots.cjs. Today a bot reads two bounded files, the shared file and its own, each at most 60 entries and 3,600 bytes, injected whole into its prompt inside a labelled untrusted block. The operator adds and forgets facts with bots remember, and a bot proposes at most one fact per clean run with a [REMEMBER] line that becomes a memory-proposal item the operator confirms or rejects with bots answer. The remember write forms are refused inside a bot child run, so a bot never writes its own memory unconfirmed. The memory phase left out three things on purpose, and its spec.md lines 100, 101 and 103 give the reasons: the tidy rewrite, because it needs a model call inside a verb; a memory service, embeddings or ranked recall, because a small team reads two files; and a per-person file, because the state root is already per OS user. Any row that brings one of these back must answer that reason. The planned build children are under specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build, so name the one a row extends or say it needs a new child. Then recommend what living memory should mean for skilled bots. Cite every repo claim as [SOURCE: path:line] with a path under specs/system-skilled-bots/context, and every product claim as [SOURCE: path:line] with a path under .skilled. Change no product file. Do not reopen the frozen decisions D1 to D6: D4 keeps the state root owner-only and D6 keeps out the desktop app, the research skip list and a browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. A bot's own memory write must never become a way around operator confirmation unless the row names an explicit new decision row for it. In research.md give a section Repo Comparison with one table whose header row is exactly | Repo | Memory kept | Writer | Bounding and tidying | Recall | User modelling | Secrets and privacy | and one row per repo named above, openhuman-main and openhuman-full sharing one row. In research.md Recommendations give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids LM-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, and no pipe character inside any cell. Every Opportunity cell starts with Repo: then the source repo and its pattern and a full stop, then holds Ours: and Target: in that order, naming our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under specs/system-skilled-bots/context for the repo pattern and at least one SOURCE citation of a file and line under .skilled for our current behaviour. Every Plan seed cell starts with 018: followed by exactly new child or extends and a three-digit 018 child number, and a full stop, then Frozen: followed by none or the D number it touches and a full stop, then Confirmation: followed by kept or needs decision row and a full stop, then the phase scope, the files it touches and its first acceptance check." --spec-folder=specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/005-living-memory --depth-mode=expansive --stop-policy=max-iterations --executor=cli-claude-code --model=claude-fable-5-2 --reasoning-effort=medium --sandbox-mode=danger-full-access --iters=3 --label=fable --executor=cli-devin --model=deepseek-v4-1-flash-1017-max --iters=3 --label=devin --concurrency=2
```

### The accepted form

The two `--executor` groups select fan-out, because two or more groups do [SOURCE: .skilled/commands/deep/research.md:124], and the dry-run preview above accepted both lineages. So the workflow ran the two lineages as one run, not as two separate runs.

### The fan-out config

```json
{"executors":[{"kind":"cli-claude-code","model":"claude-fable-5-2","reasoningEffort":"medium","sandboxMode":"danger-full-access","iterations":3,"label":"fable"},{"kind":"cli-devin","model":"deepseek-v4-1-flash-1017-max","iterations":3,"label":"devin"}],"concurrency":2}
```

### Why each flag

| Flag | Value | Why |
|------|-------|-----|
| `--depth-mode` | `expansive` | The task names it. It seeds 3 to 6 depth-1 frontier nodes from the topic and deals them round-robin across the lineages [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:388] |
| `--stop-policy` | `max-iterations` | Convergence is telemetry only, so each lineage runs every one of its three iterations and closes with `maxIterationsReached` |
| `--executor` groups | one per lineage | Two groups select fan-out [SOURCE: .skilled/commands/deep/research.md:124]. Each group's `--iters` is kept as given, so the split is exact. No `--max-iterations` is passed, so no lineage takes a second budget |
| `--reasoning-effort` | `medium` on Fable, none on Devin | Devin has no effort flag. The thinking tier is the `-max` in the model id [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:4269] |
| `--sandbox-mode` | `danger-full-access` on Fable, none on Devin | Fable's default `workspace-write` runs `acceptEdits` and cannot run Bash in `-p` mode, so it could not record state. Devin's default `workspace-write` runs `--permission-mode dangerous`, which a leaf needs to write its state, while `read-only` would run `auto` and reject every write [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:4293] |
| `--concurrency` | `2` | Both lineages run at once |

The topic carries the deliverable's literal table headers, the cell markers and the sources, because each leaf sees only the topic and the strategy, never this plan. The topic holds no backtick and no dollar sign, so no shell expands it.

### The cell markers

- Every Opportunity cell starts `Repo: ` then the source repo and its pattern and a full stop, then holds `Ours:` and `Target:` in that order.
- Every Evidence cell holds at least one `SOURCE:` citation of a file and line under `specs/system-skilled-bots/context/` and at least one `SOURCE:` citation of a file and line under `.skilled/`.
- Every Plan seed cell starts `018: new child.` or `018: extends NNN.` with a three-digit 018 child number, then `Frozen: none.` or `Frozen: Dn.` with n from 1 to 6, then `Confirmation: kept.` or `Confirmation: needs decision row.`, then the phase scope, the files it touches and its first acceptance check.
- Value is High, Medium or Low. Cost is S, M or L. No cell holds a pipe character.

### Dry-run preview

The fan-out preview ran at 2026-11-30T05:27:32Z with `fanout-run.cjs --preview`, the topic file and the config above in a temp folder. It printed `status` `preview`, `topic_digest` `43554b076da5bf7c11861c34bd22ba13583d0e2426e923f653f8a2a2d3b104c4` and the halt detail "fanout-run --preview previewed 2 lineage(s) (fable, devin), spawned none and wrote nothing". Its one warning read "2 lineages share 0 open seed nodes, so 2 lineages get no seed share": the frontier is seeded after the preview, so every frontier scope is empty there [SOURCE: .skilled/commands/deep/research.md:147].

| Lineage | Kind | Command | Iterations | Model | Effort | Sandbox | Permission | sandboxEnforcement | effortApplied |
|---|---|---|---|---|---|---|---|---|---|
| fable | cli-claude-code | `claude -p <prompt digest> --model claude-fable-5-2 --permission-mode bypassPermissions --output-format stream-json --verbose --effort medium` | 3 | claude-fable-5-2 | medium | danger-full-access | bypassPermissions | none | flag |
| devin | cli-devin | `devin -p <prompt digest> --model deepseek-v4-1-flash-1017-max --permission-mode dangerous --respect-workspace-trust false` | 3 | deepseek-v4-1-flash-1017-max | none | danger-full-access, widened from workspace-write | dangerous | none | none |

The workflow then halted at its first state boundary, `step_frontier_seed`, which on an expansive fan-out comes before the spawn. The halt line:

```json
{"type":"event","event":"dry_run_halt","mode":"research","boundary":"state-mutation","step":"step_frontier_seed","timestamp":"2026-11-30T05:30:51Z"}
```

T005 records this preview, and a rerun before the run compares the topic_digest.

### Executor facts

- `deepseek-v4-1-flash-1017-max` is on Devin's enforced model allowlist [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:643].
- A Devin lineage runs `--permission-mode dangerous` without `--sandbox` for any mode but read-only, because `--sandbox` forces a mode that rejects every write in print mode [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:4276]. Its writes are fenced by the lineage prompt and the fan-out's post-hoc containment guard, which reports an out-of-scope write rather than preventing it.
- The fan-out runner writes the child-dispatch preamble into every lineage prompt: Gate 3 pre-resolved, `AI_SESSION_CHILD=1` and a write fence to the lineage folder [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2967] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2986].
- `--extend` is refused with fan-out [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:365].
- A Fable or Devin failure on quota or auth stops the child and is reported. The model never changes.
- The Fable probe `claude -p --model claude-fable-5-2 --effort medium "Reply with OK" </dev/null 2>&1` replied `OK` at 2026-11-30T05:26:41Z.
- The Devin probe `devin -p --model deepseek-v4-1-flash-1017-max --permission-mode auto --respect-workspace-trust false -- "Reply with OK" </dev/null` replied `OK` at 2026-11-30T05:26:41Z, after one line saying a tool call needing confirmation was rejected in non-interactive mode.

### The frontier seed

The workflow's `step_frontier_seed` writes `research/frontier-seed.json` from `/Users/michelkerkmeester/worktrees/public/606-openbot-016-005-living-memory/.skilled/skills/.state/vibe-runs/016-005/prompts/frontier-seed.json`. Six depth-1 nodes, each repo folder in exactly one node, dealt round-robin in node order:

1. OpenBot-main and OpenGhost-main, to fable.
2. openhuman-main and openhuman-full, to devin.
3. turnstone-main and hermes-muse-main, to fable.
4. rakazo-main and buzz-main, to devin.
5. Our memory phase, its product code, D1 to D6 and the child-write bar, to fable.
6. OpenMausBot-main and tinychannels-main, to devin.

### Synthesis brief

The top orchestrator dispatches a Claude agent with `model: fable` and `effort: high`, told to do this, in this order.

- Read `research/research.md`, `research/lineages/fable/research.md` and `research/lineages/devin/research.md` in full.
- Read `specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md`, its `design/record-schemas.md` and its `design/module-contract.md`, and the product files the topic names.
- Open each repo citation the rows lean on, and drop or correct a claim the cited line does not hold.
- Write only `design/synthesis.md`, in the format of the record formats below.
- Rank every LM row by value against cost, renumber them `LM-01` upward and keep every cell marker above.
- Answer, in section 1, what living memory should mean for skilled bots: who writes, what bounds and tidies it, how it is recalled and what of the person it models.
- Give every row that needs a new decision, or names a frozen decision, its row in section 4.
- Do not reopen D1 to D6, let no row start, queue, schedule or answer another bot and let no bot write its own memory around the operator's confirmation unless section 4 names the decision that would allow it.

### Review brief

The top orchestrator dispatches a fresh `opus-high` agent with no prior context, told to do this.

- Read `design/synthesis.md`, `research/research.md` and the product files the topic names.
- Check each repo claim against the repo at its cited line, at least one per row.
- Check each claim about our current behaviour against the product file at its cited line.
- Check every row carries the cell markers above.
- Check every row that needs a decision or names a frozen decision has its DR row.
- Check no row reopens D1 to D6, lets a bot drive another bot or lets a bot's own memory write go around the operator's confirmation without a DR row.
- Check each row that brings back a memory phase exclusion answers that exclusion's stated reason.
- Write only `design/review.md`, in the format of the record formats below.

### Record formats

Three records carry this phase.

- **The synthesis**, `design/synthesis.md`. Five sections with these exact headings, in this order: `## 1. What living memory means for skilled bots`, `## 2. Repo comparison`, `## 3. Recommendations`, `## 4. Decision rows needed`, `## 5. Not recommended`. Section 2 holds one table whose header is exactly `| Repo | Memory kept | Writer | Bounding and tidying | Recall | User modelling | Secrets and privacy |`, one row per repo, openhuman-main and openhuman-full sharing one row. Section 3 holds one table whose header is exactly `| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |`, ids `LM-01` upward in final rank order, every cell carrying the cell markers above. Section 4 holds one table whose header is exactly `| DR | Row | Decision needed | Why |`, rows `| DR-01 | LM-nn | ... | ... |` upward, one row for every LM row whose Plan seed reads `Confirmation: needs decision row` or names a frozen `D1` to `D6`. Section 5 lists the patterns the synthesis rejects, each with its reason.
- **The review**, `design/review.md`. A findings table `| ID | Severity | Location | Finding | Fix |` with ids `LR-01` upward, then one line `Verdict: PASS` or `Verdict: REVISE`. Each re-check appends `Re-check N verdict: PASS` or `Re-check N verdict: REVISE`, N counting from 1. The record ends with exactly one line `Final verdict: PASS`. On `Verdict: PASS` the record ends with `Final verdict: PASS` at once.
- **The dispatch record**, `### Dispatches` in `implementation-summary.md`, under `## How It Was Delivered`. Header `| Step | Executor | Model | Effort | Returned |`. Rows: `| research | cli-claude-code | claude-fable-5-2 | medium | 3 iterations, maxIterationsReached |`, `| research | cli-devin | deepseek-v4-1-flash-1017-max | max | 3 iterations, maxIterationsReached |`, `| synthesis | agent | fable | high | ... |`, `| review | opus-high | opus | high | ... |`, plus `revision N` and `re-check N`, only when they ran, in the same shape. The model and effort are written exactly as passed. Devin's effort reads `max` because the `-max` model id sets it. The Returned cell of a research row is read from the lineage registry and the lineage state log's stop reason.

### Auto-decisions

- AD-1: Devin runs with `--permission-mode dangerous`. The cli-devin skill asks for approval before that mode. The operator's "3 cli devin deepseek flssh max iters" names a research lineage that must write its own state, and read-only would run `auto` and reject the writes, so the operator's instruction is taken as that approval.
- AD-2: The synthesis and the review write under `design/`, not `research/`. `research/` belongs to the workflow, and a `--restart` would move it to the archive.
- AD-3: The 016 goal's 004 criterion and the new 005 criterion share one criterion. The goal checker allows seven criteria and the parent already had seven, and the slice had 57 characters to spare.
- AD-4: The lineage labels are `fable` and `devin`.
- AD-5: The frontier seed has six nodes, each repo folder in exactly one, so no repo depends on a leaf choosing to read it.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this phase fixes no finding and changes no product surface. It writes research and design artifacts inside this folder.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Run, Research checks, Synthesis and review and Close phase checkboxes and task state. Setup probes both executors, checks the sources and the fresh research root, records the dry run and adds the 016 parent rows. Run is the one command in section 3. Research checks count the ranked table, its fields, the repo comparison, the sources and the seed. Synthesis and review stop at the handoff `HANDOFF SYNTHESIS`. Close checks the tree and validates the folder.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | N/A: the phase adds no code | None |
| Integration | The run's config and registries, the two tables and the two design files | `node -e` reads and `rg -c` counts, as `acceptance-criteria.md` writes them |
| Manual | The operator reads `research/research.md` and `design/synthesis.md` | A text editor |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| The `cli-claude-code` dispatch on `claude-fable-5-2` | Internal | Green, probed 2026-11-30 | The `fable` lineage does not start |
| The `cli-devin` dispatch on `deepseek-v4-1-flash-1017-max` | Internal | Green, probed 2026-11-30 | The `devin` lineage does not start |
| The ten repo folders under `specs/system-skilled-bots/context` and the memory phase | Internal | Green, all resolve | A source is lost and the run records the gap |
| The Fable high and `opus-high` dispatches by the top orchestrator | Internal | Yellow until the handoff returns | The synthesis and the review do not start |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a dispatch writes a file outside this folder, a Fable or Devin quota or auth failure, a crashed run or a review loop that cannot reach `PASS`.
- **Procedure**: a change outside this folder is reverted with `git restore` on that path and recorded as a finding.

A Fable or Devin failure on quota or auth stops the child and is reported. The model never changes.

A crashed run resumes by running the same command again. A run that must start over uses `--restart`, which archives `research/` under `research_archive/`.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Run ──► Research checks ──► Synthesis and review ──► Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Nothing | Run |
| Run | Setup | Research checks |
| Research checks | Run | Synthesis and review |
| Synthesis and review | Research checks | Close |
| Close | Synthesis and review | The planned 018 build children, which read `design/synthesis.md` when the operator picks a row |
<!-- /ANCHOR:phase-deps -->

---
