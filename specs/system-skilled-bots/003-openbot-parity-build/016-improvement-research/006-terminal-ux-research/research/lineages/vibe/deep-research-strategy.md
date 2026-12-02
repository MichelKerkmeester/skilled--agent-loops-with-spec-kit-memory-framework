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
- [x] As built today, what does the bots-tui terminal app do for the prompt box and multiline input, the slash menu and its filtering, the question-mark help, approval prompts, the status line, spinners, transcript and tool-call rendering, markdown and code blocks, colours and no-colour, narrow terminals, scrollback, history, search, notifications, startup and resize, and which rows of the 004 interaction spec and key map did 018 children 001, 003, 009 and 013 build and which are still open?
- [x] Which terminal or text UIs do OpenBot-main, OpenGhost-main, openhuman-main, buzz-main and hermes-muse-main ship, what does each do better than bots-tui, and which of them ship none?
- [x] Which terminal or text UIs do OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main ship, what does each do better than bots-tui, and which of them ship none?
- [ ] What does the chat transcript renderer do with a bot reply that carries markdown, a fenced code block or a diff, and where in panes.rs is each transcript line styled?
- [ ] Which of the 004 interaction spec UI-01 to UI-32 rows are still unbuilt after 018 children 001, 003 and 009, and which of them does the unbuilt 013 child own?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- No product file changes: the research is read-only on `.skilled/crates/bots-tui` and every other product path.
- No reopening of the build goal frozen decisions D1 to D6: no desktop app, no research skip list, no browser computer per bot.
- No recommendation may let a bot start, queue, schedule or answer another bot.
- No Anthropic branding, logos or wording is mirrored; interaction patterns only.
- No code or text lift from a source that is not MIT or Apache-2.0.

---

## 5. STOP CONDITIONS
- Stop policy is max-iterations: the loop runs all 10 iterations and treats convergence as telemetry only.
- Stop early only on unrecoverable state corruption or a refused gateway record.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
[None yet]

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the crate's own README first gave the documented contract, and grepping the source for the absent features turned a negative into citable evidence. The 018 implementation summaries' frontmatter `description` line states built versus planned in one sentence, which is the cheapest reliable built/open signal in the packet. (iteration 1)
- grepping every `Cargo.toml` for TUI crates found both real terminal clients in one call, and reading each remaining repo's manifest entry point settled the "ships none" cases with a citable line rather than an absence argument. (iteration 2)
- reading `pyproject.toml`'s `project.scripts` found turnstone's terminal surface in one call, and its `ui/` folder then yielded three separate gaps at once, markdown, spinner and tty-aware colour, because that folder is where a text UI keeps exactly those concerns. (iteration 3)
- the spec's own child column turned a 872-line document into a 32-row assignment in one parse, and a string grep per row then settled built versus open without reading each child's task list. The two rows that failed the grep are exactly the two the spec says are unbuilt or deferred, which is a clean cross-check. (iteration 4)
- parsing the shortcut table out of the page rather than reading the prose gave fourteen comparable rows in one pass, and the status-line page's JSON field list turned a vague "richer status line" into named fields a plan can target. (iteration 5)
- opencode's TUI page is written as a task walkthrough rather than a key table, so it names the operator's intent beside each key, which is exactly the shape a parity row needs. Saving each page before grepping it meant the licence line and the feature terms could be read from one file each. (iteration 6)
- grepping each page for its licence first fixed the Plan seed column for every row in one pass, and the filter, undo and search terms then found the three patterns that map onto surfaces bots-tui already has. (iteration 7)
- reading the `ChatLine` enum before the renderer fixed the answer in one step, because a seven-variant enum with no block variant proves the absence at the model layer rather than only at the draw layer. (iteration 8)
- reading the colour decision at its single source, `env_mono`, settled both what it does and what it omits in one read, because the whole rule is four lines in one function. (iteration 9)
- reading the key map's approval line before ranking fixed the tie-break rule, because a closed contract turns every key change into a cost rather than a free choice. (iteration 10)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the first pass tried to answer both halves of the focus at once, and the 004 UI table is 872 lines with a per-row build column, so the row-by-row split needs its own iteration rather than a paragraph here. (iteration 1)
- the Python and JavaScript framework grep failed on shell glob expansion, and the fallback to manifests was cheaper anyway because a repo with no `bin` field and no CLI framework cannot ship a terminal UI. (iteration 2)
- the first classification pass looked only for TUI crates, which would have missed turnstone entirely, since a readline REPL links no TUI crate. The manifest entry points are the better first signal. (iteration 3)
- the first attempt looked for a palette draw function in `overlay.rs` and found none, because the palette is drawn from `view/mod.rs`; the grep had to move one file over. (iteration 4)
- the first fetch sliced the page to 2500 characters and lost the table, so the page had to be saved whole before parsing. A truncated fetch is worse than no fetch for a table. (iteration 5)
- the Codex CLI TUI directory page returned a GitHub shell with no file list, so the per-file detail had to be dropped rather than guessed. (iteration 6)
- the GitHub HTML pages for zellij and btop are mostly navigation chrome, so a term grep returns chrome rather than content. A raw README would have been the better fetch. (iteration 7)
- grepping openhuman-tui for diff colouring by colour name returned nothing, because the colouring is likely keyed on the patch line's first character rather than on a named colour. The grep was aimed at the wrong token. (iteration 8)
- hunting for a scrollback implementation found nothing, because the alternate screen is the design and the crate deliberately has none. The search was aimed at a feature the design excludes. (iteration 9)
- looking for a build-time baseline to turn S, M and L into hours found none in the packet, so the cost column stays ordinal. The search assumed a measurement the packet does not carry. (iteration 10)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### `tinychannels-main` has no binary target and no TUI dependency in any of its five crate manifests, so no further reading of that repo can yield a terminal pattern. It is settled as shipping none. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: `tinychannels-main` has no binary target and no TUI dependency in any of its five crate manifests, so no further reading of that repo can yield a terminal pattern. It is settled as shipping none.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `tinychannels-main` has no binary target and no TUI dependency in any of its five crate manifests, so no further reading of that repo can yield a terminal pattern. It is settled as shipping none.

### A cost estimate in hours. The crate has no build-time baseline in this packet, so cost stays S, M or L rather than a number. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: A cost estimate in hours. The crate has no build-time baseline in this packet, so cost stays S, M or L rather than a number.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A cost estimate in hours. The crate has no build-time baseline in this packet, so cost stays S, M or L rather than a number.

### A desktop notification as the target. It needs an OSC sequence the terminal may ignore, and the bell already covers the same signal at zero cost. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: A desktop notification as the target. It needs an OSC sequence the terminal may ignore, and the bell already covers the same signal at zero cost.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A desktop notification as the target. It needs an OSC sequence the terminal may ignore, and the bell already covers the same signal at zero cost.

### A full markdown parser as the target. turnstone's line-buffered pass covers headers, emphasis, inline code, fences and lists in one file, and that subset is what a chat reply actually uses. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: A full markdown parser as the target. turnstone's line-buffered pass covers headers, emphasis, inline code, fences and lists in one file, and that subset is what a chat reply actually uses.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A full markdown parser as the target. turnstone's line-buffered pass covers headers, emphasis, inline code, fences and lists in one file, and that subset is what a chat reply actually uses.

### A licence for the Claude Code patterns. Its documentation is public but its code is not, so every Claude Code row is `Licence: none` and mirrors the interaction only. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: A licence for the Claude Code patterns. Its documentation is public but its code is not, so every Claude Code row is `Licence: none` and mirrors the interaction only.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A licence for the Claude Code patterns. Its documentation is public but its code is not, so every Claude Code row is `Licence: none` and mirrors the interaction only.

### A user-editable skins directory as the target. It needs a file format, a loader and a validation path, which is a larger change than the palette gap justifies; a third and fourth built-in palette covers the same operator need first. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: A user-editable skins directory as the target. It needs a file format, a loader and a validation path, which is a larger change than the palette gap justifies; a third and fourth built-in palette covers the same operator need first.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A user-editable skins directory as the target. It needs a file format, a loader and a validation path, which is a larger change than the palette gap justifies; a third and fourth built-in palette covers the same operator need first.

### Counting `turnstone-console` and `turnstone-admin` as separate terminal UIs. They are additional `project.scripts` entry points over the same Python package, and the terminal surface is the one `TerminalUI` in `cli.py`. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Counting `turnstone-console` and `turnstone-admin` as separate terminal UIs. They are additional `project.scripts` entry points over the same Python package, and the terminal surface is the one `TerminalUI` in `cli.py`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Counting `turnstone-console` and `turnstone-admin` as separate terminal UIs. They are additional `project.scripts` entry points over the same Python package, and the terminal surface is the one `TerminalUI` in `cli.py`.

### Counting the `openmausbot-companion` bin as a text UI. It is a server process with no drawing code, so it is recorded as a sidecar rather than a UI. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Counting the `openmausbot-companion` bin as a text UI. It is a server process with no drawing code, so it is recorded as a sidecar rather than a UI.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Counting the `openmausbot-companion` bin as a text UI. It is a server process with no drawing code, so it is recorded as a sidecar rather than a UI.

### Grepping for Python and JavaScript TUI frameworks with a `--include=*.py` glob, which the shell rejected as an unmatched pattern; the Rust manifest grep already found both real terminal clients, and the three remaining repos were classified from their manifests instead. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Grepping for Python and JavaScript TUI frameworks with a `--include=*.py` glob, which the shell rejected as an unmatched pattern; the Rust manifest grep already found both real terminal clients, and the three remaining repos were classified from their manifests instead.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Grepping for Python and JavaScript TUI frameworks with a `--include=*.py` glob, which the shell rejected as an unmatched pattern; the Rust manifest grep already found both real terminal clients, and the three remaining repos were classified from their manifests instead.

### openhuman-tui's diff overlay colours its lines somewhere other than the files grepped here, so the exact colour mapping is not citable from this pass and is left to a later one. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: openhuman-tui's diff overlay colours its lines somewhere other than the files grepped here, so the exact colour mapping is not citable from this pass and is left to a later one.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: openhuman-tui's diff overlay colours its lines somewhere other than the files grepped here, so the exact colour mapping is not citable from this pass and is left to a later one.

### Persisting composer history to disk as part of this node. It crosses the crate's read-only-on-the-repo boundary, so it is recorded as a follow-on rather than folded in. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Persisting composer history to disk as part of this node. It crosses the crate's read-only-on-the-repo boundary, so it is recorded as a follow-on rather than folded in.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Persisting composer history to disk as part of this node. It crosses the crate's read-only-on-the-repo boundary, so it is recorded as a follow-on rather than folded in.

### Ranking a full markdown parser. The line-buffered subset covers what a chat reply uses at a fraction of the cost. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Ranking a full markdown parser. The line-buffered subset covers what a chat reply uses at a fraction of the cost.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Ranking a full markdown parser. The line-buffered subset covers what a chat reply uses at a fraction of the cost.

### Ranking a redraw or suspend row. Both keys are already bound, so the row would be a no-op. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Ranking a redraw or suspend row. Both keys are already bound, so the row would be a no-op.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Ranking a redraw or suspend row. Both keys are already bound, so the row would be a no-op.

### Ranking UI-30 and UI-31 as rows. Both are blocked outside this crate, so ranking them would put an unbuildable row in front of a buildable one. -- BLOCKED (iteration 10, 1 attempts)
- What was tried: Ranking UI-30 and UI-31 as rows. Both are blocked outside this crate, so ranking them would put an unbuildable row in front of a buildable one.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Ranking UI-30 and UI-31 as rows. Both are blocked outside this crate, so ranking them would put an unbuildable row in front of a buildable one.

### Reading opencode's DeepWiki page as a source. It is a generated summary of the repository rather than the project's own documentation, and the official TUI page carries the same facts with a stable URL. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Reading opencode's DeepWiki page as a source. It is a generated summary of the repository rather than the project's own documentation, and the official TUI page carries the same facts with a stable URL.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading opencode's DeepWiki page as a source. It is a generated summary of the repository rather than the project's own documentation, and the official TUI page carries the same facts with a stable URL.

### Reading the 004 interaction spec's UI rows as a build record. The spec is the approved target, not evidence of what exists; only the crate source and the 018 implementation summaries separate built from open, so the spec was used only to name the rows. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading the 004 interaction spec's UI rows as a build record. The spec is the approved target, not evidence of what exists; only the crate source and the 018 implementation summaries separate built from open, so the spec was used only to name the rows.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the 004 interaction spec's UI rows as a build record. The spec is the approved target, not evidence of what exists; only the crate source and the 018 implementation summaries separate built from open, so the spec was used only to name the rows.

### Reading the 018 children's `tasks.md` status markers as the built/open signal. The crate source is the authority, and the spec's child column plus a string grep settles each row faster than 32 task lists. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Reading the 018 children's `tasks.md` status markers as the built/open signal. The crate source is the authority, and the spec's child column plus a string grep settles each row faster than 32 task lists.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the 018 children's `tasks.md` status markers as the built/open signal. The crate source is the authority, and the spec's child column plus a string grep settles each row faster than 32 task lists.

### Reading the third-party Claude Code cheatsheets that ranked above the official pages in search. The dispatch requires a public source per claim and the official documentation carries the same facts with a stable URL. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Reading the third-party Claude Code cheatsheets that ranked above the official pages in search. The dispatch requires a public source per claim and the official documentation carries the same facts with a stable URL.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading the third-party Claude Code cheatsheets that ranked above the official pages in search. The dispatch requires a public source per claim and the official documentation carries the same facts with a stable URL.

### Rendering diffs from the model's own text. openhuman-tui's `git diff` route is the stronger pattern because the diff is then the working tree's, not a claim about it. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Rendering diffs from the model's own text. openhuman-tui's `git diff` route is the stronger pattern because the diff is then the working tree's, not a claim about it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Rendering diffs from the model's own text. openhuman-tui's `git diff` route is the stronger pattern because the diff is then the working tree's, not a claim about it.

### Searching `openhuman-tui` for markdown, fenced code block and syntax-highlight rendering returns only the `diff` command, the Markdown export and an unrelated `client_id` comment, so that crate renders no markdown either. A markdown-rendering peer has to come from the online survey, not the context repos. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Searching `openhuman-tui` for markdown, fenced code block and syntax-highlight rendering returns only the `diff` command, the Markdown export and an unrelated `client_id` comment, so that crate renders no markdown either. A markdown-rendering peer has to come from the online survey, not the context repos.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching `openhuman-tui` for markdown, fenced code block and syntax-highlight rendering returns only the `diff` command, the Markdown export and an unrelated `client_id` comment, so that crate renders no markdown either. A markdown-rendering peer has to come from the online survey, not the context repos.

### Searching `src/` for markdown, diff, code-block, syntax-highlight, spinner, search and notification terms returns only chat draft history and the alternate-screen comment, which confirms absence rather than a hidden implementation. No further grep on those terms is worth an iteration. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Searching `src/` for markdown, diff, code-block, syntax-highlight, spinner, search and notification terms returns only chat draft history and the alternate-screen comment, which confirms absence rather than a hidden implementation. No further grep on those terms is worth an iteration.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching `src/` for markdown, diff, code-block, syntax-highlight, spinner, search and notification terms returns only chat draft history and the alternate-screen comment, which confirms absence rather than a hidden implementation. No further grep on those terms is worth an iteration.

### Searching `src` for `is_terminal`, `IsTerminal`, `isatty` and `tty` returns one test string in `cli.rs` and no production call, so the absence of a tty check is total rather than a missed branch. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: Searching `src` for `is_terminal`, `IsTerminal`, `isatty` and `tty` returns one test string in `cli.rs` and no production call, so the absence of a tty check is total rather than a missed branch.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching `src` for `is_terminal`, `IsTerminal`, `isatty` and `tty` returns one test string in `cli.rs` and no production call, so the absence of a tty check is total rather than a missed branch.

### Searching the crate for any tool-call, diff, markdown, syntax or fence concept returns nothing outside the word "highlighted" in picker comments, so the absence is total rather than partial and no partial implementation can be extended. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Searching the crate for any tool-call, diff, markdown, syntax or fence concept returns nothing outside the word "highlighted" in picker comments, so the absence is total rather than partial and no partial implementation can be extended.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Searching the crate for any tool-call, diff, markdown, syntax or fence concept returns nothing outside the word "highlighted" in picker comments, so the absence is total rather than partial and no partial implementation can be extended.

### Syntax highlighting as part of this node. It needs a grammar per language, which is a separate dependency decision, so it is recorded as a follow-on rather than folded into the markdown row. -- BLOCKED (iteration 8, 1 attempts)
- What was tried: Syntax highlighting as part of this node. It needs a grammar per language, which is a separate dependency decision, so it is recorded as a follow-on rather than folded into the markdown row.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Syntax highlighting as part of this node. It needs a grammar per language, which is a separate dependency decision, so it is recorded as a follow-on rather than folded into the markdown row.

### Taking btop's mouse support as a target. bots-tui's key map is keyboard-only by design and the 004 spec adds no pointer binding. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Taking btop's mouse support as a target. bots-tui's key map is keyboard-only by design and the 004 spec adds no pointer binding.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Taking btop's mouse support as a target. bots-tui's key map is keyboard-only by design and the 004 spec adds no pointer binding.

### Taking helix's modal editing as a target. bots-tui's composer is a chat draft, and a modal layer would change every existing key's meaning, which the 004 key map forbids. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Taking helix's modal editing as a target. bots-tui's composer is a chat draft, and a modal layer would change every existing key's meaning, which the 004 key map forbids.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Taking helix's modal editing as a target. bots-tui's composer is a chat draft, and a modal layer would change every existing key's meaning, which the 004 key map forbids.

### Taking opencode's tab model as a target. bots-tui already has four tabs and a second tab layer would duplicate the existing tab bar rather than improve it. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: Taking opencode's tab model as a target. bots-tui already has four tabs and a second tab layer would duplicate the existing tab bar rather than improve it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Taking opencode's tab model as a target. bots-tui already has four tabs and a second tab layer would duplicate the existing tab bar rather than improve it.

### Taking zellij's WebAssembly plugin system as a target. It is a workspace host, not a single-screen app, and a plugin ABI is far outside a UI parity change. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: Taking zellij's WebAssembly plugin system as a target. It is a workspace host, not a single-screen app, and a plugin ABI is far outside a UI parity change.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Taking zellij's WebAssembly plugin system as a target. It is a workspace host, not a single-screen app, and a plugin ABI is far outside a UI parity change.

### The 004 spec's section 7 is the only place the per-row child assignment exists; the key map carries keys rather than UI rows, so no second source can cross-check the assignment. The crate source is the cross-check instead. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The 004 spec's section 7 is the only place the per-row child assignment exists; the key map carries keys rather than UI rows, so no second source can cross-check the assignment. The crate source is the cross-check instead.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The 004 spec's section 7 is the only place the per-row child assignment exists; the key map carries keys rather than UI rows, so no second source can cross-check the assignment. The crate source is the cross-check instead.

### The aider documentation landing page carries no licence or UI detail; the repository page had to be fetched separately for both. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: The aider documentation landing page carries no licence or UI detail; the repository page had to be fetched separately for both.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The aider documentation landing page carries no licence or UI detail; the repository page had to be fetched separately for both.

### The Codex CLI repository page lists the TUI directory but not its file contents, so no per-file pattern can be cited from it. Only the paste-burst state machine is citable from the changelog line. -- BLOCKED (iteration 6, 1 attempts)
- What was tried: The Codex CLI repository page lists the TUI directory but not its file contents, so no per-file pattern can be cited from it. Only the paste-burst state machine is citable from the changelog line.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The Codex CLI repository page lists the TUI directory but not its file contents, so no per-file pattern can be cited from it. Only the paste-burst state machine is citable from the changelog line.

### The crate has no scrollback of its own beyond the alternate screen, so there is nothing to search for a scrollback implementation; the terminal's own scrollback is what the alternate screen deliberately gives up. -- BLOCKED (iteration 9, 1 attempts)
- What was tried: The crate has no scrollback of its own beyond the alternate screen, so there is nothing to search for a scrollback implementation; the terminal's own scrollback is what the alternate screen deliberately gives up.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The crate has no scrollback of its own beyond the alternate screen, so there is nothing to search for a scrollback implementation; the terminal's own scrollback is what the alternate screen deliberately gives up.

### The ratatui site documents its own API rather than a UI pattern, so it yields one composition fact and nothing about interaction. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: The ratatui site documents its own API rather than a UI pattern, so it yields one composition fact and nothing about interaction.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The ratatui site documents its own API rather than a UI pattern, so it yields one composition fact and nothing about interaction.

### The slash-commands page now redirects to a skills page and no longer carries a flat command table, so it yields no per-command row to compare. The interactive-mode page's shortcut table is the usable source. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: The slash-commands page now redirects to a skills page and no longer carries a flat command table, so it yields no per-command row to compare. The interactive-mode page's shortcut table is the usable source.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The slash-commands page now redirects to a skills page and no longer carries a flat command table, so it yields no per-command row to compare. The interactive-mode page's shortcut table is the usable source.

### The zellij and btop repository pages spend most of their bytes on GitHub navigation chrome, so only their licence and their headline feature are citable from them. No per-key detail can be taken from those two pages. -- BLOCKED (iteration 7, 1 attempts)
- What was tried: The zellij and btop repository pages spend most of their bytes on GitHub navigation chrome, so only their licence and their headline feature are citable from them. No per-key detail can be taken from those two pages.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The zellij and btop repository pages spend most of their bytes on GitHub navigation chrome, so only their licence and their headline feature are citable from them. No per-key detail can be taken from those two pages.

### Treating `buzz-cli` as a TUI peer. It is a clap command-line tool with no alternate screen and no key loop, so only its help-tree rendering is a transferable pattern. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating `buzz-cli` as a TUI peer. It is a clap command-line tool with no alternate screen and no key loop, so only its help-tree rendering is a transferable pattern.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating `buzz-cli` as a TUI peer. It is a clap command-line tool with no alternate screen and no key loop, so only its help-tree rendering is a transferable pattern.

### Treating every Claude Code key as a parity target. Several bind to surfaces bots-tui does not have and must not grow, such as background subagents, so only the interaction pattern is transferable. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Treating every Claude Code key as a parity target. Several bind to surfaces bots-tui does not have and must not grow, such as background subagents, so only the interaction pattern is transferable.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating every Claude Code key as a parity target. Several bind to surfaces bots-tui does not have and must not grow, such as background subagents, so only the interaction pattern is transferable.

### Treating the crate README's key table as the whole truth. The README is a copy of the table's intent; the `Context` enum and the row list in `keys.rs` are the authority, and the README omits the `Help` context's own row set. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating the crate README's key table as the whole truth. The README is a copy of the table's intent; the `Context` enum and the row list in `keys.rs` are the authority, and the README omits the `Help` context's own row set.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the crate README's key table as the whole truth. The README is a copy of the table's intent; the `Context` enum and the row list in `keys.rs` are the authority, and the README omits the `Help` context's own row set.

### Treating UI-31 as an open parity gap. The spec defers it explicitly and says no other row waits on it, so counting it as a gap would inflate the opportunity list. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Treating UI-31 as an open parity gap. The spec defers it explicitly and says no other row waits on it, so counting it as a gap would inflate the opportunity list.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating UI-31 as an open parity gap. The spec defers it explicitly and says no other row waits on it, so counting it as a gap would inflate the opportunity list.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- Reading the 004 interaction spec's UI rows as a build record. The spec is the approved target, not evidence of what exists; only the crate source and the 018 implementation summaries separate built from open, so the spec was used only to name the rows. (iteration 1)
- Searching `src/` for markdown, diff, code-block, syntax-highlight, spinner, search and notification terms returns only chat draft history and the alternate-screen comment, which confirms absence rather than a hidden implementation. No further grep on those terms is worth an iteration. (iteration 1)
- Treating the crate README's key table as the whole truth. The README is a copy of the table's intent; the `Context` enum and the row list in `keys.rs` are the authority, and the README omits the `Help` context's own row set. (iteration 1)
- Grepping for Python and JavaScript TUI frameworks with a `--include=*.py` glob, which the shell rejected as an unmatched pattern; the Rust manifest grep already found both real terminal clients, and the three remaining repos were classified from their manifests instead. (iteration 2)
- Searching `openhuman-tui` for markdown, fenced code block and syntax-highlight rendering returns only the `diff` command, the Markdown export and an unrelated `client_id` comment, so that crate renders no markdown either. A markdown-rendering peer has to come from the online survey, not the context repos. (iteration 2)
- Treating `buzz-cli` as a TUI peer. It is a clap command-line tool with no alternate screen and no key loop, so only its help-tree rendering is a transferable pattern. (iteration 2)
- `tinychannels-main` has no binary target and no TUI dependency in any of its five crate manifests, so no further reading of that repo can yield a terminal pattern. It is settled as shipping none. (iteration 3)
- Counting `turnstone-console` and `turnstone-admin` as separate terminal UIs. They are additional `project.scripts` entry points over the same Python package, and the terminal surface is the one `TerminalUI` in `cli.py`. (iteration 3)
- Counting the `openmausbot-companion` bin as a text UI. It is a server process with no drawing code, so it is recorded as a sidecar rather than a UI. (iteration 3)
- Reading the 018 children's `tasks.md` status markers as the built/open signal. The crate source is the authority, and the spec's child column plus a string grep settles each row faster than 32 task lists. (iteration 4)
- The 004 spec's section 7 is the only place the per-row child assignment exists; the key map carries keys rather than UI rows, so no second source can cross-check the assignment. The crate source is the cross-check instead. (iteration 4)
- Treating UI-31 as an open parity gap. The spec defers it explicitly and says no other row waits on it, so counting it as a gap would inflate the opportunity list. (iteration 4)
- Reading the third-party Claude Code cheatsheets that ranked above the official pages in search. The dispatch requires a public source per claim and the official documentation carries the same facts with a stable URL. (iteration 5)
- The slash-commands page now redirects to a skills page and no longer carries a flat command table, so it yields no per-command row to compare. The interactive-mode page's shortcut table is the usable source. (iteration 5)
- Treating every Claude Code key as a parity target. Several bind to surfaces bots-tui does not have and must not grow, such as background subagents, so only the interaction pattern is transferable. (iteration 5)
- Reading opencode's DeepWiki page as a source. It is a generated summary of the repository rather than the project's own documentation, and the official TUI page carries the same facts with a stable URL. (iteration 6)
- Taking opencode's tab model as a target. bots-tui already has four tabs and a second tab layer would duplicate the existing tab bar rather than improve it. (iteration 6)
- The aider documentation landing page carries no licence or UI detail; the repository page had to be fetched separately for both. (iteration 6)
- The Codex CLI repository page lists the TUI directory but not its file contents, so no per-file pattern can be cited from it. Only the paste-burst state machine is citable from the changelog line. (iteration 6)
- Taking btop's mouse support as a target. bots-tui's key map is keyboard-only by design and the 004 spec adds no pointer binding. (iteration 7)
- Taking helix's modal editing as a target. bots-tui's composer is a chat draft, and a modal layer would change every existing key's meaning, which the 004 key map forbids. (iteration 7)
- Taking zellij's WebAssembly plugin system as a target. It is a workspace host, not a single-screen app, and a plugin ABI is far outside a UI parity change. (iteration 7)
- The ratatui site documents its own API rather than a UI pattern, so it yields one composition fact and nothing about interaction. (iteration 7)
- The zellij and btop repository pages spend most of their bytes on GitHub navigation chrome, so only their licence and their headline feature are citable from them. No per-key detail can be taken from those two pages. (iteration 7)
- A full markdown parser as the target. turnstone's line-buffered pass covers headers, emphasis, inline code, fences and lists in one file, and that subset is what a chat reply actually uses. (iteration 8)
- openhuman-tui's diff overlay colours its lines somewhere other than the files grepped here, so the exact colour mapping is not citable from this pass and is left to a later one. (iteration 8)
- Rendering diffs from the model's own text. openhuman-tui's `git diff` route is the stronger pattern because the diff is then the working tree's, not a claim about it. (iteration 8)
- Searching the crate for any tool-call, diff, markdown, syntax or fence concept returns nothing outside the word "highlighted" in picker comments, so the absence is total rather than partial and no partial implementation can be extended. (iteration 8)
- Syntax highlighting as part of this node. It needs a grammar per language, which is a separate dependency decision, so it is recorded as a follow-on rather than folded into the markdown row. (iteration 8)
- A desktop notification as the target. It needs an OSC sequence the terminal may ignore, and the bell already covers the same signal at zero cost. (iteration 9)
- A user-editable skins directory as the target. It needs a file format, a loader and a validation path, which is a larger change than the palette gap justifies; a third and fourth built-in palette covers the same operator need first. (iteration 9)
- Persisting composer history to disk as part of this node. It crosses the crate's read-only-on-the-repo boundary, so it is recorded as a follow-on rather than folded in. (iteration 9)
- Searching `src` for `is_terminal`, `IsTerminal`, `isatty` and `tty` returns one test string in `cli.rs` and no production call, so the absence of a tty check is total rather than a missed branch. (iteration 9)
- The crate has no scrollback of its own beyond the alternate screen, so there is nothing to search for a scrollback implementation; the terminal's own scrollback is what the alternate screen deliberately gives up. (iteration 9)
- A cost estimate in hours. The crate has no build-time baseline in this packet, so cost stays S, M or L rather than a number. (iteration 10)
- A licence for the Claude Code patterns. Its documentation is public but its code is not, so every Claude Code row is `Licence: none` and mirrors the interaction only. (iteration 10)
- Ranking a full markdown parser. The line-buffered subset covers what a chat reply uses at a fraction of the cost. (iteration 10)
- Ranking a redraw or suspend row. Both keys are already bound, so the row would be a no-op. (iteration 10)
- Ranking UI-30 and UI-31 as rows. Both are blocked outside this crate, so ranking them would put an unbuildable row in front of a buildable one. (iteration 10)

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
Frontier node F-2-007 (depth 2, scope specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md, specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build): Which of the 004 interaction spec UI-01 to UI-32 rows are still unbuilt after 018 children 001, 003 and 009, and which of them does the unbuilt 013 child own?

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT
Prior packet work exists in this phase: `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/interaction-spec.md` and `design/key-map.md` are the approved interaction contract, and the 018 build children 001-trust-gates, 003-screen-fixes, 009-screen-commands and 013-grants-and-skills record what was built. The crate under study is `.skilled/crates/bots-tui`.

### Bounded Context Snapshot

Populate during initialization when the target is codebase-scoped. Keep this pointer-based and small:

- Source pointers: paths, symbols, or resource-map entries relevant to the topic.
- Reuse candidates: existing utilities, patterns, docs, or agents worth extending.
- Integration points: files or contracts the research is likely to touch.
- Constraints and risks: scope limits, stale graph or memory gaps, and known non-goals.

Do not inline full source bodies. Do not dispatch the retired standalone context loop. Use `@context` for one-shot retrieval, and use this snapshot only to seed the research loop.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 10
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
- Started: 2026-12-01T23:12:37.905Z
