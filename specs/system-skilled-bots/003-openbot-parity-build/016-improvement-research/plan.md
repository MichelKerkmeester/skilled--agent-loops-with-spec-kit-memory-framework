---
title: "Implementation Plan: Phase 16: improvement-research"
description: "Runs one /deep:research:auto of exactly five Fable 5.2 medium iterations on cli-claude-code after phase 015 merges, and synthesizes a ranked research.md of improvement opportunities with evidence and plan seeds. Nothing is built."
trigger_phrases:
  - "improvement research plan"
  - "skilled bots improvement research plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 16: improvement-research

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown spec docs and JSONL state, driven by the deep-research workflow |
| **Framework** | `/deep:research:auto` from system-deep-loop, single executor |
| **Storage** | `research/` in this folder: the state log, the iteration files and `research.md` |
| **Testing** | `validate.sh --strict`, `node -e` reads of the run's config and state, `rg -c` counts on `research.md` |

### Overview
This phase runs one deep research loop of exactly five iterations on Fable 5.2 at medium effort, after phase 015 has merged, to find further app UI, UX and skilled-bots logic improvement opportunities. The workflow owns every write under `research/` and synthesizes one ranked table in `research/research.md`. The proof is the run's own state: five iteration records, a complete config and the ranked table the acceptance rows count.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Phase 015 has merged: `node -e "const s=require('./specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review/deep-review-findings-registry.json').findingsBySeverity;console.log(s.P0,s.P1)"` prints `0 0`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/015-deep-review --strict` prints `RESULT: PASSED`
- [ ] `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/research` exits 1, so the run starts fresh

### Definition of Done
- [ ] Every row in `acceptance-criteria.md` reads `Met`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research --strict` prints `RESULT: PASSED`
- [ ] `tasks.md` has every task ticked and `implementation-summary.md` names the top opportunities
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Single-executor research loop

### Key Components
- **`/deep:research:auto` workflow**: owns setup, the per-iteration dispatch, the reducer, the stop decision, synthesis and every write under `research/`
- **`cli-claude-code` executor**: runs each iteration as `claude -p` on `claude-fable-5-2` with `--effort medium` and `--permission-mode bypassPermissions`
- **`deep-research` leaf**: writes one iteration file, one delta and one state record per iteration, and reads the three sources
- **Synthesis step**: compiles `research/research.md`, with the ranked table in its Ranked Recommendations section

### Data Flow
The workflow writes the config and strategy, then for each of five iterations renders a prompt, dispatches the leaf, validates its outputs and reduces state. After the fifth it compiles `research.md`, writes one generated findings block into `spec.md` and saves continuity into `implementation-summary.md`.

### Run command

Run this one command from the repository root of a checkout of `system-skilled-bots` that holds the merged 015. It is the plan-named workflow, so no other path replaces it.

```text
/deep:research:auto "Find further app UI, UX and general skilled-bots logic improvement opportunities after the OpenBot parity build, covering the bots-tui terminal screen, the bots CLI surface, the runtime's bot logic, routines, approvals, memory, skills, conversations and messaging channels. Read three sources. First, the OpenBot source at specs/system-skilled-bots/context/OpenBot-main, for gaps still open after the build. Second, web search on comparable bot, agent-scheduler and terminal UI tools. Third, the run results in specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch and the review findings in specs/system-skilled-bots/003-openbot-parity-build/015-deep-review/review, for friction the operator met. Cite every product claim as [SOURCE: path:line] and every web claim with its URL. Change no product file. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. In research.md section 4, Ranked Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids IO-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, at least one citation in every Evidence cell and in every Plan seed cell a phase-shaped seed that names the phase scope, the files it touches and its first acceptance check." --spec-folder=specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research --executor=cli-claude-code --model=claude-fable-5-2 --reasoning-effort=medium --sandbox-mode=danger-full-access --max-iterations=5 --stop-policy=max-iterations --depth-mode=default
```

### Why each flag

| Flag | Value | Why |
|------|-------|-----|
| `--executor` | `cli-claude-code` | The operator asked for Fable, and `cli-claude-code` is the one executor kind that runs Anthropic models through `claude -p` |
| `--model` | `claude-fable-5-2` | Fable 5.2, the id the installed Claude Code 2.1.332 binary carries. The mode's roster still lists `claude-fable-5-1`, so T002 probes the id first and falls back to the `fable` alias, which resolves to the newest Fable the CLI knows |
| `--reasoning-effort` | `medium` | The operator asked for medium. The workflow passes it to `claude -p` as `--effort medium` |
| `--sandbox-mode` | `danger-full-access` | The default `workspace-write` maps to `acceptEdits`, which cannot run Bash in `-p` mode, so the leaf could not record its state. `danger-full-access` maps to `bypassPermissions`, as the command doc requires for a `cli-claude-code` lineage that records state |
| `--max-iterations` | `5` | The operator asked for exactly five iterations |
| `--stop-policy` | `max-iterations` | Convergence is telemetry only, so the loop runs all five iterations and stops on `maxIterationsReached` |
| `--depth-mode` | `default` | A forced five-iteration run needs no frontier. `expansive` would seed follow-up nodes that share the five iterations, and the command doc names `--stop-policy=max-iterations` as the forced-depth tool, not expansive depth |

The topic carries the deliverable's literal table header and the three sources, because each leaf sees only the topic and the strategy, never this plan. The topic holds no backtick and no dollar sign, so no shell expands it.

### Host session

The recursion guard refuses a `cli-claude-code` dispatch when the `claude` binary sits in the process ancestry or `CLAUDE_CODE_SESSION_ID` is set, which is the case inside a Claude Code session. When the host is Claude Code, start that session with `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1` exported, for example `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1 claude` from the repository root, and then type the command. The switch relaxes only the ancestry and env layers. The lineage, stack and lockfile layers still refuse, and no `claude` lockfile sits in `~/.claude` today. A host that is not Claude Code needs no switch.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this phase fixes no finding and changes no product surface. It only writes research artifacts inside this folder.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. Setup checks the 015 merge, the model, the sources and the host session. Run is the one command in section 3, and its verify reads the iteration count. Synthesis checks the ranked table, the citations and the exclusions, and Close marks the acceptance rows and validates the folder.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | N/A: the phase adds no code | None |
| Integration | The run's config, state log and iteration files | `node -e` reads and `ls` counts, as `acceptance-criteria.md` writes them |
| Manual | The operator reads the ranked table in `research/research.md` | A text editor |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| Phase 015 merged into `system-skilled-bots` | Internal | Red until 015 closes | The run does not start |
| `cli-claude-code` on `claude-fable-5-2` | External | Yellow until T002 probes it | The run falls back to the `fable` alias |
| The OpenBot source at `specs/system-skilled-bots/context/OpenBot-main` | Internal | Green, the context link resolves | The first source is lost and the run records the gap |
| Web search from the leaf | External | Green, `bypassPermissions` keeps `WebSearch` and `WebFetch` | The second source is lost and the run records the gap |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: the run changes a file outside this folder, or it ends with fewer than five iterations.
- **Procedure**: a change outside this folder is reverted with `git restore` on that path and recorded as a finding. A run that ends with n iterations below five is extended in place with the same topic and `--spec-folder` plus `--extend=<5-n> --extend-minutes=60`, which keeps the session and its records. A run that must start over uses `--restart`, which archives `research/` under `research_archive/`.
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
| Synthesis | The fifth iteration | Close |
| Close | Synthesis | Nothing. The plan seeds wait for the operator |
<!-- /ANCHOR:phase-deps -->

---
