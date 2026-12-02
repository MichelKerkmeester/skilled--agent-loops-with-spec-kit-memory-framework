---
title: Deep Research Strategy Template
description: Runtime template copied to research/ during initialization to track research progress, focus decisions, and outcomes across iterations.
trigger_phrases:
  - "deep research strategy"
  - "research strategy template"
  - "research session tracking"
  - "exhausted research approaches"
  - "research stop conditions"
  - "ruled out research directions"
importance_tier: normal
contextType: planning
version: 1.14.3.0
---

# Deep Research Strategy - Session Tracking Template

Runtime template copied to `{spec_folder}/research/` during initialization. Tracks research progress across iterations.

## 1. OVERVIEW

### Purpose

Serves as the "persistent brain" for a deep research session. Records what to investigate, what worked, what failed, and where to focus next. Read by the orchestrator and agents at every iteration.

### Usage

- **Init:** Orchestrator copies this template to `{spec_folder}/research/deep-research-strategy.md` and populates Topic, Key Questions, Known Context, and Research Boundaries from config and memory context.
- **Per iteration:** Agent reads Next Focus, writes iteration evidence, and the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** Mutable — analyst-owned sections remain stable, while machine-owned sections are rewritten by the reducer after each iteration. Section 3 is a generated projection from the reducer registry.
- **Protection:** Shared state with explicit ownership boundaries. Orchestrator validates consistency on resume.

### Question Injection Surface

Use `{spec_folder}/research/inbox.jsonl` to append external questions during an active run. Each line is one JSON object with:

- `id`: stable inbox record identifier
- `text`: question text to promote
- `source`: concrete source label, such as an angle bank entry, analyst strategy, or operator note
- `origin`: one of `angle-bank`, `analyst-strategy`, `frontier`, `operator`, or `legacy-import`
- `injectedAtIteration`: iteration number when the question was introduced
- `promotedQuestionId`: promoted registry question id, or `null` until promotion

The reducer reads the inbox on every reduce step and carries `origin` into the question registry and dashboard badges. Direct edits to Section 3 still work as a compatibility path, but they are attributed as `legacy-import`.

Question ownership is explicit:

- Inbox rows are immutable input.
- The reducer registry is canonical question state.
- Section 3 is rendered only from the registry view.

When an inbox row targets an existing registry question but carries different text, the reducer keeps the registry value, records `operatorDecision: needs_decision`, and appends a `question_conflict` event with both `inboxValue` and `registryValue`.

---

## 2. TOPIC
Research how to bring the skilled bots terminal app, the bots-tui crate that the bots ui verb opens, closer in UI and UX to the terminal UI of Claude Code and to the best terminal UIs in the context repos and online, and rank the changes. Start from what is built today, not from what was planned. Our side is the crate at .skilled/crates/bots-tui with its src, tests, design and README.md, the approved interaction spec and key map at specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md and design/key-map.md, which of their rows the 018 build children 001-trust-gates, 003-screen-fixes, 009-screen-commands and 013-grants-and-skills under specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build already built, read from each child's implementation-summary.md, the reference .skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md and the terminal app section of .skilled/skills/system-skilled-bots/USER-GUIDE.md. For Claude Code, find what still differs after that work: the prompt box and multiline input, the slash menu and its filtering, the question-mark help, numbered approval prompts, the status line, spinners and progress text, transcript and tool-call rendering, diffs, markdown and code blocks, colour themes, no-colour and narrow-terminal behaviour, scrollback, history and search, notifications, startup time and resize behaviour. Use public sources only and give a URL for every web claim. The context repos under specs/system-skilled-bots/context are buzz-main, hermes-muse-main, OpenBot-main, OpenGhost-main, openhuman-main, OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main. Find every terminal or text UI each one ships and what it does better than ours, cite each claim as [SOURCE: path:line] with a path under specs/system-skilled-bots/context, and when a repo ships none say so with the evidence that shows it. Online, study the best-regarded open-source terminal UIs, for example Codex CLI, opencode, crush, gemini-cli, aider, lazygit, gitui, k9s, btop, yazi, helix, zellij and ratatui or Textual showcase apps, and for each pattern worth taking give the URL, the licence and how it maps to a ratatui crate. Cite every claim about our code as [SOURCE: path:line] with a path under .skilled. Change no product file. Mirror interaction patterns only and copy no Anthropic branding, logos or wording. Code or text may be lifted only from an MIT or Apache-2.0 source, with its notice. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md give a section TUI Survey with one table whose header row is exactly | Source | Terminal UI | Better than ours | Licence | Evidence | with one row per context repo named above, each row starting with the repo name, and one row per online terminal UI studied. In research.md Recommendations give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids TX-01 upward in rank order of value to the operator against effort, Value as High, Medium or Low, Cost as S, M or L for the effort, and no pipe character inside any cell. Every Opportunity cell starts with Source: then Claude Code, the context repo or the online terminal UI and its pattern and a full stop, then holds Ours: and Target: in that order, naming our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under .skilled for our current behaviour, and for the source pattern either a SOURCE citation of a file and line under specs/system-skilled-bots/context or a URL that starts with https://. Every Plan seed cell starts with Key map: followed by unchanged or changes and a full stop, then Licence: followed by none, MIT or Apache-2.0 and a full stop, where none means no code or text is lifted, then Files: and the files the change touches, then its first acceptance check, and a row whose key map changes names the keys in its Target. End research.md with a section Top 15 holding one table whose header row is exactly | Rank | ID | Why | with ranks 1 to 15, each naming one TX id, and then a section Rejected holding one table whose header row is exactly | Pattern | Source | Why rejected |.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] From public sources only, how does the Claude Code terminal UI handle the prompt box and multiline input, the slash menu and filtering, help, numbered approval prompts, the status line, spinners and progress text, transcript and tool-call rendering, diffs, markdown and code blocks, themes, no-colour and narrow terminals, scrollback, history and search, notifications, startup and resize, and which of these still differ from bots-tui after the 004 work, with a URL for every claim?
- [x] Which interaction patterns of the open-source agent terminal UIs Codex CLI, opencode, crush, gemini-cli and aider are worth taking for bots-tui, under which licence, and how does each map to a ratatui crate?
- [x] Which navigation, discoverability, help, theming, layout, scrollback and resize patterns of lazygit, gitui, k9s, btop, yazi, helix, zellij and the ratatui and Textual showcase apps are worth taking for bots-tui, under which licence, and how does each map to a ratatui crate?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- No product file changes; no desktop app, research skip list or per-bot browser computer (frozen D1-D6).
- No recommendation that lets a bot start, queue, schedule or answer another bot.
- No Anthropic branding, logos or wording; code or text lifted only from MIT or Apache-2.0 sources with notice.

---

## 5. STOP CONDITIONS
- stopPolicy max-iterations: run all 5 iterations, then synthesize with stopReason maxIterationsReached.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- From public sources only, how does the Claude Code terminal UI handle the prompt box and multiline input, the slash menu and filtering, help, numbered approval prompts, the status line, spinners and progress text, transcript and tool-call rendering, diffs, markdown and code blocks, themes, no-colour and narrow terminals, scrollback, history and search, notifications, startup and resize, and which of these still differ from bots-tui after the 004 work, with a URL for every claim?
- Which interaction patterns of the open-source agent terminal UIs Codex CLI, opencode, crush, gemini-cli and aider are worth taking for bots-tui, under which licence, and how does each map to a ratatui crate?
- Which navigation, discoverability, help, theming, layout, scrollback and resize patterns of lazygit, gitui, k9s, btop, yazi, helix, zellij and the ratatui and Textual showcase apps are worth taking for bots-tui, under which licence, and how does each map to a ratatui crate?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the code for each 004 row before the docs kept the gap list to what is really missing, because two of the 32 rows were planned but never built. (iteration 1)
- reading module doc comments from the Codex tree gave a precise, citable map of each pattern in the same stack as ours. (iteration 2)
- checking each pattern against an approved 004 rule (UI-17, UI-24) stopped two patterns from reopening settled design. (iteration 3)
- pairing a manifest search with a source-marker search caught both library-based and standard-library TUIs. (iteration 4)
- re-reading the geometry turned a vague "zoom" idea into a hard fact, no detail below 120 columns, which moved it to the top. (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the 018 summaries do not list every UI id they built, so the code, not the summaries, had to settle the baseline. (iteration 1)
- HTML docs sites (aider, opencode) needed tag stripping; raw markdown sources were faster. (iteration 2)
- several patterns (themes, mouse) repeat what iteration 1 already found from Claude Code, so they add sources, not new gaps. (iteration 3)
- the marker search returns many false positives in web code (`input(` in JS), so each hit had to be read. (iteration 4)
- startup could not be measured without a build, so it is ranked as a check to add rather than a gap. (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### A user status-line command and a keybinding file: both need bots-ui to run or read a person's file, against the crate's "opens no state file" rule. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: A user status-line command and a keybinding file: both need bots-ui to run or read a person's file, against the crate's "opens no state file" rule.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A user status-line command and a keybinding file: both need bots-ui to run or read a person's file, against the crate's "opens no state file" rule.

### buzz's emulator fences and damage tracking: ratatui diffs frames already and our screen masks control characters. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: buzz's emulator fences and damage tracking: ratatui diffs frames already and our screen masks control characters.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: buzz's emulator fences and damage tracking: ratatui diffs frames already and our screen masks control characters.

### Diff rendering, status-line commands, keybinding and theme files, persistent history files, fuzzy menu matching, shell mode, permission-mode cycling and turn steering, for the reasons in finding 7 and 8. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Diff rendering, status-line commands, keybinding and theme files, persistent history files, fuzzy menu matching, shell mode, permission-mode cycling and turn steering, for the reasons in finding 7 and 8.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Diff rendering, status-line commands, keybinding and theme files, persistent history files, fuzzy menu matching, shell mode, permission-mode cycling and turn steering, for the reasons in finding 7 and 8.

### Fuzzy subsequence matching in the command menu: reopens the UI-17 typo rule. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Fuzzy subsequence matching in the command menu: reopens the UI-17 typo rule.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Fuzzy subsequence matching in the command menu: reopens the UI-17 typo rule.

### GitHub code search needs authentication; module listings and raw files were read instead. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: GitHub code search needs authentication; module listings and raw files were read instead.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: GitHub code search needs authentication; module listings and raw files were read instead.

### Lifting code from crush: FSL-1.1-MIT is not MIT or Apache-2.0 today. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Lifting code from crush: FSL-1.1-MIT is not MIT or Apache-2.0 today.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Lifting code from crush: FSL-1.1-MIT is not MIT or Apache-2.0 today.

### Lifting code from helix (MPL-2.0) or throbber-widgets-tui (Zlib). -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Lifting code from helix (MPL-2.0) or throbber-widgets-tui (Zlib).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Lifting code from helix (MPL-2.0) or throbber-widgets-tui (Zlib).

### Lifting code from opencode, gemini-cli or aider into Rust: licences allow it but the languages differ, so only the patterns carry. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Lifting code from opencode, gemini-cli or aider into Rust: licences allow it but the languages differ, so only the patterns carry.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Lifting code from opencode, gemini-cli or aider into Rust: licences allow it but the languages differ, so only the patterns carry.

### Lifting from openhuman-tui or tinychannels: GPL-3.0. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Lifting from openhuman-tui or tinychannels: GPL-3.0.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Lifting from openhuman-tui or tinychannels: GPL-3.0.

### Manifest search alone missed turnstone, whose TUI uses only the standard library readline; the source-marker search found it. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Manifest search alone missed turnstone, whose TUI uses only the standard library readline; the source-marker search found it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Manifest search alone missed turnstone, whose TUI uses only the standard library readline; the source-marker search found it.

### None this iteration. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: None this iteration.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None this iteration.

### None. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: None.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: None.

### rakazo's per-bot PTY terminal: frozen decision, no browser computer per bot. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: rakazo's per-bot PTY terminal: frozen decision, no browser computer per bot.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: rakazo's per-bot PTY terminal: frozen decision, no browser computer per bot.

### Skin or theme files read from a config directory, as k9s and btop do: the crate reads no state file of its own. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Skin or theme files read from a config directory, as k9s and btop do: the crate reads no state file of its own.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Skin or theme files read from a config directory, as k9s and btop do: the crate reads no state file of its own.

### Textual's `guide/themes.md` path does not exist; the themes page is `guide/design.md`. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Textual's `guide/themes.md` path does not exist; the themes page is `guide/design.md`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Textual's `guide/themes.md` path does not exist; the themes page is `guide/design.md`.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- A user status-line command and a keybinding file: both need bots-ui to run or read a person's file, against the crate's "opens no state file" rule. (iteration 1)
- None this iteration. (iteration 1)
- GitHub code search needs authentication; module listings and raw files were read instead. (iteration 2)
- Lifting code from crush: FSL-1.1-MIT is not MIT or Apache-2.0 today. (iteration 2)
- Lifting code from opencode, gemini-cli or aider into Rust: licences allow it but the languages differ, so only the patterns carry. (iteration 2)
- Fuzzy subsequence matching in the command menu: reopens the UI-17 typo rule. (iteration 3)
- Lifting code from helix (MPL-2.0) or throbber-widgets-tui (Zlib). (iteration 3)
- Skin or theme files read from a config directory, as k9s and btop do: the crate reads no state file of its own. (iteration 3)
- Textual's `guide/themes.md` path does not exist; the themes page is `guide/design.md`. (iteration 3)
- buzz's emulator fences and damage tracking: ratatui diffs frames already and our screen masks control characters. (iteration 4)
- Lifting from openhuman-tui or tinychannels: GPL-3.0. (iteration 4)
- Manifest search alone missed turnstone, whose TUI uses only the standard library readline; the source-marker search found it. (iteration 4)
- rakazo's per-bot PTY terminal: frozen decision, no browser computer per bot. (iteration 4)
- Diff rendering, status-line commands, keybinding and theme files, persistent history files, fuzzy menu matching, shell mode, permission-mode cycling and turn steering, for the reasons in finding 7 and 8. (iteration 5)
- None. (iteration 5)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
[None yet]

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
resource-map.md not present; skipping coverage gate. Fan-out lineage opus bound to frontier nodes F-1-002, F-1-004, F-1-006.

### Bounded Context Snapshot

Populate during initialization when the target is codebase-scoped. Keep this pointer-based and small:

- Source pointers: paths, symbols, or resource-map entries relevant to the topic.
- Reuse candidates: existing utilities, patterns, docs, or agents worth extending.
- Integration points: files or contracts the research is likely to touch.
- Constraints and risks: scope limits, stale graph or memory gaps, and known non-goals.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use `@context` for one-shot retrieval, and use this snapshot only to seed the research loop.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 5
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true (default)
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `{spec_folder}/research/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-12-01T23:12:01.195Z
