---
title: "Implementation Plan: Phase 16.6: terminal-ux-research"
description: "Runs one expansive /deep:research:auto fan-out of fifteen iterations, ten on deepseek-flash through cli-mistral-vibe and five on claude-opus-5-5 at medium through cli-claude-code, then a Vibe worker compiles the ranked terminal UX list and one Fable 5.2 medium reviewer checks it until the record ends Final verdict: PASS, and nothing is built."
trigger_phrases:
  - "terminal ux research plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 16.6: terminal-ux-research

<!-- SPECKIT_LEVEL: 2 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Markdown spec docs and JSONL state driven by the deep-research workflow, then one agent dispatch |
| **Framework** | `/deep:research:auto` two-lineage fan-out, then the Fable 5.2 medium reviewer |
| **Storage** | `research/` in this folder |
| **Testing** | `validate.sh --strict`, `node -e` reads of the config and registries, `rg -c` counts |

### Overview
Three steps carry this phase. Research is one `/deep:research:auto` fan-out run with two lineages: `vibe` for ten iterations on `deepseek-flash` through `cli-mistral-vibe` and `opus` for five iterations on `claude-opus-5-5` at `medium` through `cli-claude-code`. It writes only under `research/`, plus the workflow's own bounded writes: one pre-run note and one generated findings block in `spec.md` and a continuity save into `implementation-summary.md`. Compile is a Vibe worker that builds `research/research.md` from the two lineage reports. Review is one Fable 5.2 medium peer review of the ranked list, and on `Verdict: REVISE` Vibe workers fix the rows one finding per brief and the same reviewer re-checks until the record ends `Final verdict: PASS`. The proof is the run's own state and the two records.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] The Opus probe replied `OK`: `claude -p --model claude-opus-5-5 --effort medium "Reply with OK" </dev/null 2>&1` printed `OK` at 2026-12-01T22:57:28Z
- [ ] The Vibe preflight printed `vibe 3.1.2` and `.vibe/config.toml` holds `thinking = "max"` under `alias = "deepseek-flash"`
- [ ] `ls specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research` exits 1, so the run starts fresh
- [ ] The dry run halted at `step_frontier_seed` with `git status --porcelain` unchanged, so the preview wrote nothing

### Definition of Done
- [ ] Every row in `acceptance-criteria.md` reads `Met`
- [ ] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research --strict` prints `RESULT: PASSED`
- [ ] `research/review.md` ends `Final verdict: PASS`
- [ ] `tasks.md` has every task ticked
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Two-lineage expansive fan-out, then one peer review

### Key Components
- **The `/deep:research:auto` workflow**: setup, the frontier seed, the fan-out spawn, the merge, the compile, the spec write-back and the continuity save, all under `research/`
- **The fan-out runner `fanout-run.cjs`**: starts each lineage as its own CLI process in `research/lineages/<label>/`, writes the child-dispatch preamble and the write fence into each lineage prompt and reports an out-of-scope write through its post-hoc containment guard
- **The `vibe` lineage**: `vibe` on `deepseek-flash` at the roster's fixed `max` thinking tier with `--auto-approve`, ten iterations
- **The `opus` lineage**: `claude -p` on `claude-opus-5-5` at `medium` with `bypassPermissions`, five iterations
- **The merge `fanout-merge.cjs`**: writes the merged `research/findings-registry.json` and `research/fanout-attribution.md`
- **The Vibe compile worker**: the workflow's `step_compile_research`, which builds `research/research.md` from the two lineage reports
- **The Fable 5.2 medium reviewer**: the `fable` model at effort `medium`, with no prior context, which writes only `research/review.md`

### Data Flow
The workflow writes the root config and the six-node frontier seed, then the runner deals the nodes round-robin across the two lineages and spawns both. Each lineage runs its own iterations, writes its iteration files, deltas and state log and synthesizes its own `research.md`. The merge sums the two lineages, the workflow compiles the root `research/research.md`, writes one generated findings block into `spec.md` and saves continuity into `implementation-summary.md`. The unit orchestrator cannot dispatch the reviewer, so it stops at `HANDOFF RESEARCH` after the research checks, and the coordinator dispatches the review and the re-check loop from there.

### Run command

Run this one command from the repository root of this worktree. It is the plan-named workflow, so no other path replaces it.

```text
/deep:research:auto "Research how to bring the skilled bots terminal app, the bots-tui crate that the bots ui verb opens, closer in UI and UX to the terminal UI of Claude Code and to the best terminal UIs in the context repos and online, and rank the changes. Start from what is built today, not from what was planned. Our side is the crate at .skilled/crates/bots-tui with its src, tests, design and README.md, the approved interaction spec and key map at specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md and design/key-map.md, which of their rows the 018 build children 001-trust-gates, 003-screen-fixes, 009-screen-commands and 013-grants-and-skills under specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build already built, read from each child's implementation-summary.md, the reference .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md and the terminal app section of .skilled/skills/system-skilled-bots/USER-GUIDE.md. For Claude Code, find what still differs after that work: the prompt box and multiline input, the slash menu and its filtering, the question-mark help, numbered approval prompts, the status line, spinners and progress text, transcript and tool-call rendering, diffs, markdown and code blocks, colour themes, no-colour and narrow-terminal behaviour, scrollback, history and search, notifications, startup time and resize behaviour. Use public sources only and give a URL for every web claim. The context repos under specs/system-skilled-bots/context are buzz-main, hermes-muse-main, OpenBot-main, OpenGhost-main, openhuman-main, OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main. Find every terminal or text UI each one ships and what it does better than ours, cite each claim as [SOURCE: path:line] with a path under specs/system-skilled-bots/context, and when a repo ships none say so with the evidence that shows it. Online, study the best-regarded open-source terminal UIs, for example Codex CLI, opencode, crush, gemini-cli, aider, lazygit, gitui, k9s, btop, yazi, helix, zellij and ratatui or Textual showcase apps, and for each pattern worth taking give the URL, the licence and how it maps to a ratatui crate. Cite every claim about our code as [SOURCE: path:line] with a path under .skilled. Change no product file. Mirror interaction patterns only and copy no Anthropic branding, logos or wording. Code or text may be lifted only from an MIT or Apache-2.0 source, with its notice. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md give a section TUI Survey with one table whose header row is exactly | Source | Terminal UI | Better than ours | Licence | Evidence | with one row per context repo named above, each row starting with the repo name, and one row per online terminal UI studied. In research.md Recommendations give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids TX-01 upward in rank order of value to the operator against effort, Value as High, Medium or Low, Cost as S, M or L for the effort, and no pipe character inside any cell. Every Opportunity cell starts with Source: then Claude Code, the context repo or the online terminal UI and its pattern and a full stop, then holds Ours: and Target: in that order, naming our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under .skilled for our current behaviour, and for the source pattern either a SOURCE citation of a file and line under specs/system-skilled-bots/context or a URL that starts with https://. Every Plan seed cell starts with Key map: followed by unchanged or changes and a full stop, then Licence: followed by none, MIT or Apache-2.0 and a full stop, where none means no code or text is lifted, then Files: and the files the change touches, then its first acceptance check, and a row whose key map changes names the keys in its Target. End research.md with a section Top 15 holding one table whose header row is exactly | Rank | ID | Why | with ranks 1 to 15, each naming one TX id, and then a section Rejected holding one table whose header row is exactly | Pattern | Source | Why rejected |." --spec-folder=specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research --depth-mode=expansive --stop-policy=max-iterations --executor=cli-mistral-vibe --model=deepseek-flash --iters=10 --label=vibe --executor=cli-claude-code --model=claude-opus-5-5 --reasoning-effort=medium --sandbox-mode=danger-full-access --iters=5 --label=opus --concurrency=2
```

### The accepted form

The two `--executor` groups select fan-out, because two or more groups do [SOURCE: .skilled/commands/deep/research.md:127]. So the workflow runs the two lineages as one run, not as two separate runs.

### The fan-out config

```json
{"executors":[{"kind":"cli-mistral-vibe","model":"deepseek-flash","iterations":10,"label":"vibe"},{"kind":"cli-claude-code","model":"claude-opus-5-5","reasoningEffort":"medium","sandboxMode":"danger-full-access","iterations":5,"label":"opus"}],"concurrency":2}
```

### Why each flag

| Flag | Value | Why |
|------|-------|-----|
| `--depth-mode` | `expansive` | The task names it. It seeds 3 to 6 depth-1 frontier nodes from the topic and deals them round-robin across the lineages [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:388] |
| `--stop-policy` | `max-iterations` | Convergence is telemetry only, so each lineage runs every one of its iterations and closes with `maxIterationsReached` |
| `--executor` groups | one per lineage | Two groups select fan-out [SOURCE: .skilled/commands/deep/research.md:127]. Each group's `--iters` is kept as given, so the split is exact. No `--max-iterations` is passed, so no lineage takes a second budget |
| `--reasoning-effort` | `medium` on Opus, none on Vibe | Vibe has no effort flag. The roster row fixes `thinking = "max"` [SOURCE: .vibe/config.toml:20] |
| `--sandbox-mode` | `danger-full-access` on Opus, none on Vibe | Opus's default `workspace-write` runs `acceptEdits` and cannot run Bash in `-p` mode, so it could not record state [SOURCE: .skilled/commands/deep/research.md:120]. Vibe runs `--auto-approve` with post-hoc containment only |
| `--concurrency` | `2` | Both lineages run at once |

The topic carries the deliverable's literal table headers, the cell markers and the sources, because each leaf sees only the topic and the strategy, never this plan. The topic holds no backtick and no dollar sign, so no shell expands it.

### The cell markers

- Every Opportunity cell starts `Source: ` then Claude Code, a context repo or an online terminal UI and its pattern and a full stop, then holds `Ours:` and `Target:` in that order.
- Every Evidence cell holds at least one `SOURCE:` citation of a file and line under `.skilled/` for our current behaviour, and for the source pattern either a `SOURCE:` citation of a file and line under `specs/system-skilled-bots/context/` or a URL that starts `https://`.
- Every Plan seed cell starts `Key map: unchanged.` or `Key map: changes.`, then `Licence: none.`, `Licence: MIT.` or `Licence: Apache-2.0.`, then `Files: ` and the files the change touches, then its first acceptance check. `none` means no code or text is lifted. A row whose key map changes names the keys in its `Target`, checked against `004-claude-code-ui-parity/design/key-map.md`.
- Value is High, Medium or Low. Cost is S, M or L, the effort. No cell holds a pipe character.
- `research.md` ends with a `Top 15` table `| Rank | ID | Why |`, ranks 1 to 15, then a `Rejected` table `| Pattern | Source | Why rejected |`.
- The `TUI Survey` table `| Source | Terminal UI | Better than ours | Licence | Evidence |` holds one row per context repo, each starting with the repo name, and one row per online terminal UI studied.

### Dry-run preview

The fan-out preview ran at 2026-12-01T23:09:28Z with `fanout-run.cjs --preview`, the topic file and the config above in a temp folder. It exited 0 and printed `status` `preview`, `topic_digest` `4700b0b513ce11ba5372b13c84f2913663d5f29fef84d774decca6948168988e` and the halt detail "fanout-run --preview previewed 2 lineage(s) (vibe, opus), spawned none and wrote nothing". Its one warning read "2 lineages share 0 open seed nodes, so 2 lineages get no seed share": the frontier is seeded after the preview, so every frontier scope is empty there. Its aggregate budget read `base_cost_units` 10 for `vibe` and 5 for `opus`. `git status --porcelain` read the same before and after.

| Lineage | Kind | Command | Iterations | Model | Effort | Sandbox | Permission | sandboxEnforcement | effortApplied |
|---|---|---|---|---|---|---|---|---|---|
| vibe | cli-mistral-vibe | not built by the preview, by design: the runner writes its home and prompt file into the lineage folder while it builds the command | 10, from the aggregate budget's `base_cost_units` for `vibe` | deepseek-flash | max, the roster row | default | none | none: `--auto-approve`, post-hoc containment only | none |
| opus | cli-claude-code | `claude -p <prompt digest> --model claude-opus-5-5 --permission-mode bypassPermissions --output-format stream-json --verbose --effort medium` | 5 | claude-opus-5-5 | medium | danger-full-access | bypassPermissions | none | flag |

The workflow then halted at its first state boundary, `step_frontier_seed`, which on an expansive fan-out comes before the spawn. The halt line:

```json
{"type":"event","event":"dry_run_halt","mode":"research","boundary":"state-mutation","step":"step_frontier_seed","timestamp":"2026-12-01T23:09:47Z"}
```

T005 records this preview, and a rerun before the run compares the topic_digest.

### Executor facts

- Vibe's roster is closed to `deepseek-flash` and `glm-flash` [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:457]. `deepseek-flash` is the row `deepseek-v4-1-flash-1017` with `thinking = "max"` [SOURCE: .vibe/config.toml:17] [SOURCE: .vibe/config.toml:20].
- A `cli-claude-code` lineage defaults to `workspace-write`, which runs `acceptEdits` and cannot run Bash in `-p` mode, so it could not record state. `--sandbox-mode=danger-full-access` runs it with `bypassPermissions` [SOURCE: .skilled/commands/deep/research.md:120].
- The fan-out runner writes the child-dispatch preamble into every lineage prompt: Gate 3 pre-resolved, `AI_SESSION_CHILD=1` and a write fence to the lineage folder [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2967] [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:2986].
- `--extend` is refused with fan-out [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:365].
- Recursion guard: 016's earlier runs hit `recursion-guard-ancestry` on their first `cli-claude-code` dispatch from a Claude Code host session, and the rerun used `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1`. This child uses that variable only when the same refusal appears, and records it as a deviation.
- An Opus quota or auth failure stops this child and is reported. The model never changes.
- The Opus probe `claude -p --model claude-opus-5-5 --effort medium "Reply with OK" </dev/null 2>&1` replied `OK` at 2026-12-01T22:57:28Z.
- The Vibe preflight `vibe --version </dev/null` printed `vibe 3.1.2`, and `.vibe/config.toml` holds `thinking = "max"` under `alias = "deepseek-flash"`. No keychain call is made by hand, because the fan-out runner swaps the Vibe sign-in key in itself.

### The frontier seed

The workflow's `step_frontier_seed` writes `research/frontier-seed.json`. Six depth-1 nodes, each context repo folder in exactly one node, dealt round-robin in node order, vibe first:

1. Our side as built today: the bots-tui crate, its tests and design docs, the 004 interaction spec and key map, which rows 018 children 001, 003, 009 and 013 built, `terminal-screen.md` and the USER-GUIDE terminal app section. To vibe.
2. Claude Code's terminal UI after 004, from public sources with a URL each. To opus.
3. Context repos OpenBot-main, OpenGhost-main, openhuman-main, buzz-main and hermes-muse-main. To vibe.
4. Online agent terminal UIs: Codex CLI, opencode, crush, gemini-cli and aider, with URL, licence and ratatui mapping. To opus.
5. Context repos OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main. To vibe.
6. Online general terminal UIs: lazygit, gitui, k9s, btop, yazi, helix, zellij and the ratatui and Textual showcase apps. To opus.

### Review brief

The coordinator dispatches a Fable 5.2 medium agent, the `fable` model at effort `medium`, told to do this.

- Read `research/research.md` in full, both lineage reports `research/lineages/vibe/research.md` and `research/lineages/opus/research.md`, and the product files the rows cite.
- Check each claim about our current behaviour against the product file at its cited line, at least one per row.
- Check each context repo claim against the repo at its cited line, and open at least five of the web URLs the top 15 rows lean on.
- Check every TX row carries the cell markers, and every `Key map: changes.` row names its keys and agrees with `004-claude-code-ui-parity/design/key-map.md`.
- Check every lift names MIT or Apache-2.0 and its notice, and no row copies Anthropic branding, logos or wording.
- Check no row reopens D1 to D6 or lets a bot start, queue, schedule or answer another bot.
- Check the Top 15 ranks value to the operator against effort and the Rejected list gives a reason per pattern.
- Write only `research/review.md`, in the record format below.

On `Verdict: REVISE`, Vibe workers fix `research/research.md`, one finding per brief, the orchestrator stops at `HANDOFF RE-REVIEW`, and the same reviewer re-checks. This repeats until the record ends `Final verdict: PASS`. If Fable answers with a usage or quota limit, the review stops and is reported, with no fallback to another model.

### Record formats

Two records carry this phase.

- **The review**, `research/review.md`. A findings table `| ID | Severity | Location | Finding | Fix |` with ids `TR-01` upward and severities P0, P1 or P2, then one line `Verdict: PASS` or `Verdict: REVISE`. Each re-check appends `Re-check N verdict: PASS` or `Re-check N verdict: REVISE`, N counting from 1. The record ends with exactly one line `Final verdict: PASS`. On `Verdict: PASS` the record ends with `Final verdict: PASS` at once.
- **The dispatch record**, `### Dispatches` in `implementation-summary.md`, under `## How It Was Delivered`. Header `| Step | Executor | Model | Effort | Returned |`. Rows: `| research | cli-mistral-vibe | deepseek-flash | max | 10 iterations, maxIterationsReached |`, `| research | cli-claude-code | claude-opus-5-5 | medium | 5 iterations, maxIterationsReached |`, `| compile | cli-mistral-vibe | deepseek-flash | max | ... |`, `| review | agent | fable | medium | ... |`, plus `fix N` and `re-check N` rows only when they ran, in the same shape. The Returned cell of a research row is read from the lineage registry and the lineage state log's stop reason, never from the console.

### Auto-decisions

- AD-1: Home is a new child 006 of 016, research only, like 004 and 005. Nothing is built here.
- AD-2: Lineages are 10 iterations on Vibe `deepseek-flash` (label `vibe`) and 5 on Opus 5.5 at `medium` through `cli-claude-code` (label `opus`).
- AD-3: Review is one Fable 5.2 medium peer review of the ranked list, per the operator's standing order "Only review with fable from here on out", a fix pass on REVISE and a re-check, until `Final verdict: PASS`.
- AD-4: The review writes `research/review.md`, as the coordinator's task names it. A `--restart` would move `research/` to the archive, so no restart runs after the review starts.
- AD-5: The frontier seed has six nodes. The web work (Claude Code and online TUIs) is dealt to `opus` and the repo reading (our code and the nine context repos) to `vibe`, each context repo folder in exactly one node.
- AD-6: The 016 goal's criterion 5 also reads 006, because the goal checker allows seven criteria and the parent already has seven.
- AD-7: TX-03, TX-11, TX-24 and TX-26 stay. Each is marked Key map: changes. and names the keys section 6 of the approved key map lists as not bound, and the Constraint Check lists every row that binds an unbound key. These rows go through phase 020's key-map approval, like every other key-changing row.
- AD-8: TX-06 keeps the queue-the-next-line behaviour and drops the Up recall of a queued line, so Up on an empty draft keeps one meaning. No edit key is added for the queued line.
- AD-9: TX-14, TX-23 and TX-28 are patterns only with no lift, because their sources are TypeScript or Python.
- AD-10: The former TX-19, the folded tool-call rows, moves to the Rejected table: it needs a runtime steps record that no phase owns (build goal D3), so it goes to a later runtime phase.
- AD-11: each Codex lift names Apache-2.0 and the Codex NOTICE lines it carries, and TX-10 cites its source file and line. TX-04 became pattern only under AD-12, so three Codex lifts remain.
- AD-12: TX-04 is an in-crate subset renderer with no new dependency (bold, italic, inline code, fenced code blocks, lists and headings), with Codex's renderer as a pattern only. The pulldown-cmark seed is dropped, and the Rejected full-parser row agrees. AD-22 extends the same no-dependency rule to TX-19's highlighting.
- AD-13: every band is re-ranked by the report's own rule that a key-changing row ranks below an equal row that does not change a key, and the Top 15 is regenerated from that ranking.
- AD-14: TX-23's check is that the screen writes no colour or style escape sequence (SGR). Alternate-screen and cursor sequences stay allowed.
- AD-15: TX-21 takes no wall-clock assertion. It compares against the ready metric of 019.001's ui-idle case in the 019 harness, not as an assertion in the pty smoke test, and phase 020 sets the budget from it (AD-23 corrected this from ui-inbox-large first-frame).
- AD-16: TX-13, TX-18, TX-14, TX-19 and TX-28 gain the missing rule, a test file and the doc files, and TX-19's Ours describes what exists today.
- AD-17: TX-27 is a key-map change and names Backspace.
- AD-18: TX-02 notes that Alt+B and Alt+F need Option-as-Meta on macOS and that without it the composer inserts a plain character.
- AD-19: the built-row count is dropped, and each built row is cited to the file that shows it.
- AD-20: TX-09's Ours says the help labels already carry a verb, and the row stays for the gap that remains: one row per key with a longer description.
- AD-21 (TR-15): the command palette, TX-14, lists only the rows of the context it was opened from, never a prompt row, so approve and deny never appear in it. Its first check is that Ctrl+P on the Inbox tab lists Enter open and r refresh beside the five verbs and no approve or deny entry.
- AD-22 (TR-16): TX-19 keeps its value with no new dependency. It is an in-crate tokenizer for keywords, strings, comments and numbers in TypeScript or JavaScript, Python, Rust, shell, JSON and diff, at cost M with Licence: none., and syntect is gone.
- AD-23 (TR-17): TX-21 compares against ui-idle's ready metric, not ui-inbox-large first-frame.
- AD-24 (TR-18): the summary names the moved row as the former TX-19, and AD-7 to AD-20 use the final ids with the old to new mapping written once under the list.
- AD-25 (TR-19): TX-02 adds Ctrl+Y (yank, the pair of Ctrl+K) and Alt+D (delete word forward), and a Rejected row leaves out Ctrl+_ undo because it needs an undo stack that no row builds.

AD-7 to AD-20 use the final ids. The first review named rows by their earlier ids, which map to the final ids as follows: TX-10 is now TX-08, TX-11 is now TX-09, TX-13 is now TX-10, TX-08 is now TX-11, TX-09 is now TX-12, TX-12 is now TX-13, TX-18 is now TX-14, TX-14 is now TX-15, TX-15 is now TX-16, TX-16 is now TX-17, TX-17 is now TX-18, TX-20 is now TX-19, TX-22 is now TX-20, TX-23 is now TX-21, TX-24 is now TX-22, TX-25 is now TX-23, TX-21 is now TX-24, TX-28 is now TX-25, TX-29 is now TX-28. TX-01 to TX-07 kept their ids, and the former TX-19 went to Rejected.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:affected-surfaces -->
## FIX ADDENDUM: AFFECTED SURFACES

N/A: this phase fixes no finding and changes no product surface. It writes research artifacts inside this folder.
<!-- /ANCHOR:affected-surfaces -->


---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Follow the ordered tasks in `tasks.md`. It owns the Setup, Run, Research checks, Handoff and review and Close phase checkboxes and task state. Setup probes both executors, checks the sources and the fresh research root, records the dry run and adds the 016 parent rows. Run is the one command in section 3. Research checks count the ranked table, its fields, the TUI survey, the sources and the seed. Handoff and review stop at `HANDOFF RESEARCH`. Close checks the tree and validates the folder.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

| Test Type | Scope | Tools |
|-----------|-------|-------|
| Unit | N/A: the phase adds no code | None |
| Integration | The run's config and registries, the ranked table, the TUI survey and the review record | `node -e` reads and `rg -c` counts, as `acceptance-criteria.md` writes them |
| Manual | The operator reads `research/research.md` and `research/review.md` | A text editor |
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

| Dependency | Type | Status | Impact if Blocked |
|------------|------|--------|-------------------|
| The `cli-mistral-vibe` dispatch on `deepseek-flash` | Internal | Green, preflighted 2026-12-01 | The `vibe` lineage does not start |
| The `cli-claude-code` dispatch on `claude-opus-5-5` | Internal | Green, probed 2026-12-01 | The `opus` lineage does not start |
| The nine repo folders under `specs/system-skilled-bots/context`, the bots-tui crate and the 004 design folder | Internal | Green, all resolve | A source is lost and the run records the gap |
| The Fable 5.2 medium review dispatch by the coordinator | Internal | Yellow until the handoff returns | The review does not start |
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

- **Trigger**: a dispatch writes a file outside this folder, an Opus quota or auth failure, a dropped Vibe lineage, a crashed run or a review loop that cannot reach `PASS`.
- **Procedure**: a change outside this folder is reverted with `git restore` on that path and recorded as a finding.

An Opus quota or auth failure stops this child and is reported. The model never changes.

A dropped Vibe lineage reruns first on Vibe with the same command. If that also fails, or the failure was a Mistral quota or provider error, the Vibe group is replaced by `--executor=cli-pi --model=deepseek-v4.1-flash-1017 --reasoning-effort=max --iters=10 --label=pi-fallback`, every other flag unchanged.

A crashed run resumes by running the same command again. A run that must start over uses `--restart`, which archives `research/` under `research_archive/`, so no restart runs after the review starts.
<!-- /ANCHOR:rollback -->

---


---

<!-- ANCHOR:phase-deps -->
## L2: PHASE DEPENDENCIES

```
Setup ──► Run ──► Research checks ──► Handoff and review ──► Close
```

| Phase | Depends On | Blocks |
|-------|------------|--------|
| Setup | Nothing | Run |
| Run | Setup | Research checks |
| Research checks | Run | Handoff and review |
| Handoff and review | Research checks | Close |
| Close | Handoff and review | The operator's pick of a TX row, which becomes a build phase only when the operator approves it |
<!-- /ANCHOR:phase-deps -->

---
