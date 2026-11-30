---
title: "Implementation Plan: Phase 16.4: claude-code-ui-parity"
description: "Runs one expansive /deep:research:auto of five iterations on Fable 5.2 medium through cli-claude-code, then a Fable high agent writes the interaction spec and the key map, a fresh opus-high agent reviews them and the operator approves the key map, and nothing is built."
trigger_phrases:
  - "claude code ui parity plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 16.4: claude-code-ui-parity

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown spec docs and JSONL state driven by the deep-research workflow, then two agent dispatches |
| **Framework** | `/deep:research:auto` single-executor `cli-claude-code`, then the Fable high and opus-high agents |
| **Storage** | `research/` and `design/` in this folder |
| **Testing** | `validate.sh --strict`, `node -e` reads of the config and registry, `rg -c` counts |

### Overview
Four steps carry this phase. Research is one `/deep:research:auto` run of five iterations on Fable 5.2 medium through `cli-claude-code`, which writes only under `research/`, plus the workflow's own bounded writes: one pre-run note and one generated findings block in `spec.md`, and a continuity save into `implementation-summary.md`. Spec is a Claude agent at `model: fable` and `effort: high` that reads that research and the crate code and writes `design/interaction-spec.md` and `design/key-map.md`. Review is a fresh `opus-high` agent with no prior context that checks both files against the research and the crate and writes only `design/review.md`. Approval is the operator's answer on the key map, recorded as the row `| **Approved** | Met |`. The proof is the run's own state and the three design records.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] The Fable probe replied `OK`: `claude -p --model claude-fable-5-2 --effort medium "Reply with OK" </dev/null 2>&1` printed `OK`, exit 0, at 2026-11-29T20:59:07Z
- [ ] `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research` exits 1, so the run starts fresh
- [ ] The dry run halted at `step_create_directories` with `git status --porcelain` unchanged, so the preview wrote nothing

### Definition of Done
- [ ] Every row in `acceptance-criteria.md` reads `Met`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity --strict` prints `RESULT: PASSED`
- [ ] `design/review.md` ends `Final verdict: PASS`
- [ ] `tasks.md` has every task ticked
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Research, spec, review, approval

### Key Components
- **The `/deep:research:auto` workflow on the single-executor path**: setup, the frontier seed, the iteration loop, synthesis, the spec write-back and the continuity save, all under `research/`
- **`dispatch-iteration.cjs` and the Fable leaf per iteration**: each iteration runs `node .skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs --executor cli-claude-code ...` from the repository root, which runs `claude -p` on `claude-fable-5-2` at `medium` with `bypassPermissions`
- **The Fable high spec agent**: a Claude agent at `model: fable` and `effort: high` that reads the research and the crate code and writes `design/interaction-spec.md` and `design/key-map.md`
- **The fresh `opus-high` reviewer**: the user-level agent `~/.claude/agents/opus-high.md`, model `claude-opus-5-5` at effort `high`, with no prior context, which writes only `design/review.md`
- **The Vibe worker that records the approval**: it writes the operator's answer into the approval table of `design/key-map.md` as the row `| **Approved** | Met |`

### Data Flow
Research runs first. The workflow writes the root config, seeds 3 to 6 depth-1 frontier nodes from the topic, runs five iterations through `dispatch-iteration.cjs` and the Fable leaf, then compiles `research/research.md` with one ranked table, writes one generated findings block into `spec.md` and saves continuity into `implementation-summary.md`. Spec comes next: the top orchestrator dispatches the Fable high agent, which reads `research/research.md`, the crate code and the two key map files and writes `design/interaction-spec.md` and `design/key-map.md`. Review comes next: the top orchestrator dispatches a fresh `opus-high` agent with no prior context, which checks both files against the research and the crate and writes only `design/review.md`. On `Verdict: REVISE` only, one revision pass by a fresh Fable high agent, then one re-check by a fresh `opus-high` agent. Approval comes last: the top orchestrator relays the operator's answer and a Vibe worker records it in `design/key-map.md`. The unit orchestrator cannot dispatch agents, so it stops at three handoffs: `HANDOFF UI-SPEC` after the research, `HANDOFF UI-REVIEW` after the spec and `HANDOFF UI-APPROVAL` after the review.

### Run command

Run this one command from the repository root of this worktree. It is the plan-named workflow, so no other path replaces it.

```text
/deep:research:auto "Review every current design surface of the skilled bots terminal app and research how to bring its UI and UX as close as possible to Claude Code's terminal UI, mirroring its interaction patterns. Read three sources. First, our screen as built: the bots-tui crate at .skilled/crates/bots-tui, its src and tests folders, design/mockups.md, design/chat-mockups.md and README.md. Second, our screen as designed and planned: the packet design docs under specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen and specs/system-skilled-bots/003-openbot-parity-build/010-conversations, .skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md, section 6 THE TERMINAL APP of .skilled/skills/system-skilled-bots/USER-GUIDE.md, and the planned screen children of phase 018 in sections 2.1, 2.3, 2.9 and 2.13 of /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md, read only. Those 018 children are planned and not built: 001 trust gates wraps and scrolls the approval overlay and adds no key, 003 screen fixes adds no key, 009 screen commands plans a key-map delta for /, r, j, k, ? and Enter on Activity and Routines that is not yet approved, and 013 grants and skills adds a standing-grant overlay key only if the operator says yes to grants. Today's approved key map is specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md together with specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md, and that pair is the baseline for every key-map judgement. Third, Claude Code's terminal UI from its public docs and other public material, with a URL for every web claim. Cover its interaction model: permission and AskUserQuestion prompts with a numbered option list, a cursor moved by the arrow keys, Enter to pick, a number key to pick directly, Esc to cancel and a free-text other answer, where options of the yes and do not ask again kind map to our standing grants. The bordered prompt box at the bottom with multiline input. Slash commands with a filtering menu, and ? for the shortcuts help. Esc to interrupt, Ctrl+C twice to exit and the history keys. The status line, spinners and progress text, the transcript and the tool-call rendering, colours and themes, and how it behaves in a narrow terminal or one without colour. Cite every product claim as [SOURCE: path:line]. Change no product file. Do not copy Anthropic branding, logos or wording verbatim, and mirror the interaction patterns only. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids UI-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, and no pipe character inside any cell. Every Opportunity cell starts with Claude Code: and then holds Ours: and Target: in that order, naming the Claude Code pattern, our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under .skilled/crates/bots-tui for our current behaviour and at least one https URL for the Claude Code pattern. Every Plan seed cell starts with 018 child: followed by exactly one of 001, 003, 009, 013 or new crate task and a full stop, then Key map: followed by changes or unchanged against today's approved key map and a full stop, then the phase scope, the files it touches and its first acceptance check." --spec-folder=specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity --depth-mode=expansive --stop-policy=max-iterations --executor=cli-claude-code --model=claude-fable-5-2 --reasoning-effort=medium --sandbox-mode=danger-full-access --max-iterations=5
```

### The accepted form

The task named one lineage as `--executor=cli-claude-code --model=claude-fable-5-2 --reasoning-effort=medium --sandbox-mode=danger-full-access --iters=5`, and said: if the command refuses a single-lineage fan-out, run it as a plain `cli-claude-code` executor run. The workflow routes zero or one `--executor` group to the single-executor path [SOURCE: .skilled/commands/deep/research.md:124], and a direct call of the fan-out runner that expands to one research lineage is refused [SOURCE: .skilled/commands/deep/research.md:128]. So the form the workflow accepts is the plain `cli-claude-code` executor run. On that path `--iters` has no stated binding, so the budget is passed as `--max-iterations=5`, the flag source, which the frontier budget step keeps as given.

### Why each flag

| Flag | Value | Why |
|------|-------|-----|
| `--depth-mode` | `expansive` | The operator's task names it. It seeds 3 to 6 depth-1 frontier nodes from the topic and vetoes a convergence stop while a node stays open |
| `--stop-policy` | `max-iterations` | Convergence is telemetry only, so the run uses every one of its five iterations |
| `--executor` | `cli-claude-code`, one group | One lineage. One `--executor` group runs the single-executor path [SOURCE: .skilled/commands/deep/research.md:124] |
| `--model` and `--reasoning-effort` | `claude-fable-5-2` and `medium` | The operator's answer "Fable 5.2 medium (Recommended)" |
| `--sandbox-mode` | `danger-full-access` | It runs `claude -p` with `bypassPermissions`. The default `workspace-write` runs `acceptEdits` and cannot run Bash in `-p` mode [SOURCE: .skilled/commands/deep/assets/deep-research-presentation.txt:254] |
| `--max-iterations` | `5` | An explicit budget is kept as given [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/frontier-admit.cjs:508]. A defaulted expansive budget is resized from the seed to at least 10 [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:749] |

The topic carries the deliverable's literal table header, the cell markers and the three sources, because the leaf sees only the topic and the strategy, never this plan. The topic holds no backtick and no dollar sign, so no shell expands it.

### The executor block

```json
{"kind":"cli-claude-code","model":"claude-fable-5-2","configDir":null,"reasoningEffort":"medium","serviceTier":null,"sandboxMode":"danger-full-access","timeoutSeconds":900,"governor":null,"agentPersona":null,"liveTools":{"webSearch":"inherit","mcpServers":[]}}
```

### Dry-run preview

A single-executor dry run builds no lineage command and prints no fan-out table [SOURCE: .skilled/commands/deep/research.md:147]. It binds setup in memory and halts at the first persistent state boundary [SOURCE: .skilled/commands/deep/research.md:151]. The preview of 2026-11-29T21:04:32Z printed:

- `step_resolve_artifact_root`: artifactDir `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research`, subfolder null, archive root `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/research_archive`.
- Skipped as single-executor: `step_fanout_dry_run_preview`, `step_frontier_seed` at the top level and `step_fanout_spawn`. Skipped as `lineage_mode` auto: `step_apply_lifecycle_request`.
- `step_preflight_contract` bindings: `max_iterations` 5 from the flag, `convergence_threshold` 0.05, `convergence_mode` default, `depth_mode` expansive, `stop_policy` max-iterations, `lineage_mode` auto, `dry_run` true.
- `git status --porcelain` read the same before and after, and `research/` did not exist.

The halt line:

```json
{"type":"event","event":"dry_run_halt","mode":"research","boundary":"state-mutation","step":"step_create_directories","timestamp":"2026-11-29T21:04:32Z"}
```

The `topic_digest` is `4a8628ba46e1c3450e8a19182de5f1516f4ed67770e0f6f1562b68b5083c3ad9`. T004 records this preview, and a rerun before the run compares the topic_digest.

### Executor facts

- Each iteration runs `node .skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs --executor cli-claude-code ...` from the repository root, which runs `claude -p` with `--permission-mode bypassPermissions`, `--effort medium`, `--output-format stream-json --verbose`, and writes the session cost to `research/iterations/iteration-NNN.cost.json` [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:1623].
- The run's registry is `research/findings-registry.json` [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:218] and its iteration files are `research/iterations/iteration-NNN.md` [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:225]. `metrics.iterationsCompleted` counts the distinct iteration records in the state log [SOURCE: .skilled/skills/system-deep-loop/deep-research/scripts/reduce-state.cjs:2934].
- The run has a 120-minute duration budget [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:709] and a 900-second timeout per iteration.
- The Fable probe `claude -p --model claude-fable-5-2 --effort medium "Reply with OK" </dev/null 2>&1` replied `OK`, exit 0, at 2026-11-29T20:59:07Z.
- A Fable failure on quota or auth stops the child and is reported. The model never changes.
- The run is driven from inside a Claude Code session, so the recursion guard refuses a `cli-claude-code` dispatch with `recursion-guard-ancestry` unless `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1` is set. The run sets it on the dispatch command only. It relaxes only the ancestry and session checks, keeps the lineage, stack and lockfile checks, and the leaf does not inherit it [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:42].

The 018 facts, read from the Fable plan at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md`, sections 2.1, 2.3, 2.9 and 2.13, read only:

- Phase 018, `018-improvements-build`, is not on this branch. It sits uncommitted in another unit's worktree, which this unit does not read.
- 001 trust gates: the overlay wraps to the panel width and scrolls with keys its context already binds. No key is added.
- 003 screen fixes: no key is added.
- 009 screen commands: plans `design/key-map-delta.md` with new keys `/`, `r`, `j`, `k`, `?` and `Enter` on Activity and Routines. Its crate wave opens only when that file holds `| **Approved** | Met |`. It was approved by the operator on 2026-11-29 (Q040); `design/key-map.md` supersedes it, and keeps every key it approved.
- 013 grants and skills: a standing grant overlay key that names kind, bot and expiry, written only if the operator says yes to grants.
- 009's delta was approved by the operator on 2026-11-29 (Q040); `design/key-map.md` supersedes it, and keeps every key it approved.

### Spec brief

The top orchestrator dispatches a Claude agent with `model: fable` and `effort: high`, told to do this, in this order.

- Read `research/research.md` in full.
- Read the crate under `.skilled/crates/bots-tui/src` and `.skilled/crates/bots-tui/tests`.
- Read the two key map files of today's approved key map: `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md` and `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md`.
- Read sections 2.1, 2.3, 2.9 and 2.13 of the 018 plan file at `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md`.
- Write only `design/interaction-spec.md` and `design/key-map.md`, in the formats of the record formats below.
- Turn every UI row into one exact rule in the Rules table.
- Draw each frame at 80x24 and at 24x8.
- In `design/key-map.md` give every key a context, an action and a source: the UI row id for a new or changed key, and the line of today's key map for a kept key.
- End the file with the approval table whose last row is `| **Approved** | Unmet |`.
- Mirror the interaction patterns and copy no Anthropic branding, logos or wording.
- Do not reopen D1 to D6 and let no key or rule start, queue, schedule or answer another bot.

### Review brief

The top orchestrator dispatches a fresh `opus-high` agent with no prior context, told to do this.

- Read `design/interaction-spec.md`, `design/key-map.md`, `research/research.md` and the crate code under `.skilled/crates/bots-tui/src`.
- Check that each UI row has exactly one rule and the rule matches the row's Target.
- Check that every frame fits its size.
- Check that no key carries two meanings inside one context.
- Check that every key has a context, an action and a source.
- Check that every kept key matches today's key map.
- Check that every new or changed key traces to a UI row.
- Check that each claim about our current behaviour matches the crate at the cited line.
- Check that no Anthropic branding or wording is copied.
- Check that no rule reopens D1 to D6 or lets a bot drive another bot.
- Write only `design/review.md`, in the format of the record formats below.

### Record formats

Four records carry this phase.

- **The interaction spec**, `design/interaction-spec.md`. Six sections with these exact headings, in this order: `## 1. Approval prompt`, `## 2. Prompt box`, `## 3. Slash menu`, `## 4. Shortcuts help`, `## 5. Esc and Ctrl+C`, `## 6. Status line`. Each section holds at least one ASCII frame at 80x24 and one at the minimum size 24x8, each frame a fenced `text` block preceded by a caption line `Frame: <name> at 80x24` or `Frame: <name> at 24x8`. Then a `## 7. Rules` section with one table, header `| Row | Rule | Key map | 018 child |`, one row per UI row of `research/research.md`, each row id `UI-nn` exactly as in `research/research.md`. The minimum size is 24x8 because the screen draws its too-small message below 24 columns or 8 rows [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:30].
- **The key map**, `design/key-map.md`. The complete key map after parity. One key table, header `| Key | Context | Action | Source |`, every key with a context, an action and a source. It replaces the key-map delta that 018 child 009 plans. It ends with an approval table `| Field | Value |` whose last row, and the last line of the file, is `| **Approved** | Unmet |` until the operator answers, then `| **Approved** | Met |`. The rows above it hold `| **Approved by** |`, `| **Approved on** |` and `| **Key set approved** |`.
- **The review**, `design/review.md`. A findings table `| ID | Severity | Location | Finding | Fix |` with ids `UR-01` upward, then one line `Verdict: PASS` or `Verdict: REVISE`. After a revision pass the re-check appends `Re-check verdict: PASS` or `Re-check verdict: FAIL`. The record ends with exactly one line `Final verdict: PASS` or `Final verdict: FAIL`. On `Verdict: PASS` the record ends with `Final verdict: PASS` at once.
- **The dispatch record**, `### Dispatches` in `implementation-summary.md`, under `## How It Was Delivered`. Header `| Step | Executor | Model | Effort | Returned |`. Rows: `research`, executor `cli-claude-code`, model `claude-fable-5-2`, effort `medium`, Returned the iteration count and stop reason, for example `5 iterations, maxIterationsReached`. `spec`, executor `agent`, model `fable`, effort `high`. `review`, executor `opus-high`, model `opus`, effort `high`. `revision` and `re-check`, only when they ran, in the same shape. `approval`, executor `cli-mistral-vibe`, model `deepseek-flash`, effort `max`. The model and effort are written exactly as passed.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this phase fixes no finding and changes no product surface. It writes research and design artifacts inside this folder.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Run, Research checks, Spec, Review, Approval and Close phase checkboxes and task state. Setup probes the Fable dispatch, checks the three sources and the fresh research root, records the dry run and adds the 016 parent rows. Run is the one command in section 3. Research checks count the ranked table, its fields and the three sources. Spec, review and approval stop at the three handoffs: `HANDOFF UI-SPEC`, `HANDOFF UI-REVIEW` and `HANDOFF UI-APPROVAL`. Close checks the tree and validates the folder.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | N/A: the phase adds no code | None |
| Integration | The run's config and registry, the ranked table and the three design files | `node -e` reads and `rg -c` counts, as `acceptance-criteria.md` writes them |
| Manual | The operator reads the ranked table in `research/research.md`, the spec and the key map | A text editor |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| The `cli-claude-code` dispatch on `claude-fable-5-2` | Internal | Green, probed 2026-11-29 | The run does not start |
| The three sources: the crate, the packet design docs and Claude Code's public docs | Internal and External | Green, all three resolve | A source is lost and the run records the gap |
| The Fable high and `opus-high` dispatches by the top orchestrator | Internal | Yellow until the three handoffs return | The spec and the review do not start |
| The operator's answer on the key map | External | Yellow, an overnight auto-approval under the standing instruction | The key map stays `\| **Approved** \| Unmet \|` and the 018 screen children wait |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a dispatch writes a file outside this folder, the Fable dispatch fails on quota or auth, the run crashes, or the review returns `Final verdict: FAIL`.
- **Procedure**: a change outside this folder is reverted with `git restore` on that path and recorded as a finding.

A Fable failure on quota or auth stops the child and is reported. The model never changes.

A crashed run resumes by running the same command again. A run that must start over uses `--restart`, which archives `research/` under `research_archive/`.

A `Final verdict: FAIL` holds the child for the operator, and no second revision pass runs without the operator.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Run ──► Research checks ──► Spec ──► Review ──► Approval ──► Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Nothing | Run |
| Run | Setup | Research checks |
| Research checks | Run | Spec |
| Spec | Research checks | Review |
| Review | Spec | Approval |
| Approval | Review | Close |
| Close | Approval | The planned 018 screen children, which read `design/key-map.md` and `design/interaction-spec.md` |
<!-- /ANCHOR:phase-deps -->

---
