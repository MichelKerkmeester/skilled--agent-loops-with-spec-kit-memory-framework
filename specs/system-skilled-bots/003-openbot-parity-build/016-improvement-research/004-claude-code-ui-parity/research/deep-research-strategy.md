---
title: "Deep Research Strategy: Claude Code UI parity for the terminal app"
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

# Deep Research Strategy - Claude Code UI parity for the terminal app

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
Review every current design surface of the skilled bots terminal app and research how to bring its UI and UX as close as possible to Claude Code's terminal UI, mirroring its interaction patterns. Read three sources. First, our screen as built: the bots-tui crate at .skilled/crates/bots-tui, its src and tests folders, design/mockups.md, design/chat-mockups.md and README.md. Second, our screen as designed and planned: the packet design docs under specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen and specs/system-skilled-bots/003-openbot-parity-build/010-conversations, .skilled/skills/system-skilled-bots/bots-status/references/terminal-screen.md, section 6 THE TERMINAL APP of .skilled/skills/system-skilled-bots/USER-GUIDE.md, and the planned screen children of phase 018 in sections 2.1, 2.3, 2.9 and 2.13 of /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md, read only. Those 018 children are planned and not built: 001 trust gates wraps and scrolls the approval overlay and adds no key, 003 screen fixes adds no key, 009 screen commands plans a key-map delta for /, r, j, k, ? and Enter on Activity and Routines that is not yet approved, and 013 grants and skills adds a standing-grant overlay key only if the operator says yes to grants. Today's approved key map is specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md together with specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md, and that pair is the baseline for every key-map judgement. Third, Claude Code's terminal UI from its public docs and other public material, with a URL for every web claim. Cover its interaction model: permission and AskUserQuestion prompts with a numbered option list, a cursor moved by the arrow keys, Enter to pick, a number key to pick directly, Esc to cancel and a free-text other answer, where options of the yes and do not ask again kind map to our standing grants. The bordered prompt box at the bottom with multiline input. Slash commands with a filtering menu, and ? for the shortcuts help. Esc to interrupt, Ctrl+C twice to exit and the history keys. The status line, spinners and progress text, the transcript and the tool-call rendering, colours and themes, and how it behaves in a narrow terminal or one without colour. Cite every product claim as [SOURCE: path:line]. Change no product file. Do not copy Anthropic branding, logos or wording verbatim, and mirror the interaction patterns only. Do not reopen the frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. In research.md Recommendations, give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids UI-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, and no pipe character inside any cell. Every Opportunity cell starts with Claude Code: and then holds Ours: and Target: in that order, naming the Claude Code pattern, our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under .skilled/crates/bots-tui for our current behaviour and at least one https URL for the Claude Code pattern. Every Plan seed cell starts with 018 child: followed by exactly one of 001, 003, 009, 013 or new crate task and a full stop, then Key map: followed by changes or unchanged against today's approved key map and a full stop, then the phase scope, the files it touches and its first acceptance check.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] How do Claude Code's permission and AskUserQuestion prompts (a numbered option list, a cursor moved by the arrows, Enter to pick, a digit to pick directly, Esc to cancel and a free-text other answer) compare with our decision and choice overlay, and how should its do-not-ask-again options map to our standing grants?
- [x] How do Claude Code's bordered prompt box at the bottom and its multiline input compare with our chat composer and draft history, and what would the target prompt box be?
- [x] How do Claude Code's slash commands with a filtering menu and its ? shortcuts help compare with our Ctrl+P and ? command palette and the two-line footer, and how do they fit the key-map delta 018 child 009 plans?
- [x] How do Claude Code's Esc to interrupt, Ctrl+C twice to exit and history keys compare with our Esc, Ctrl+C and Ctrl+D rules in each context?
- [x] How do Claude Code's status line, spinners and progress text, transcript and tool-call rendering compare with our header, tabs, banner and activity and chat panes?
- [x] How do Claude Code's colours, themes and behaviour in a narrow terminal or one without colour compare with our theme, the mono and ascii flags and the 24 by 8 too-small rule?

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS
- Building any row. The research changes no product file.
- Copying Anthropic branding, logos or wording. Only the interaction patterns are mirrored.
- Reopening the build goal's frozen decisions D1 to D6: no desktop app, no research skip list and no browser computer per bot.
- Any recommendation that lets a bot start, queue, schedule or answer another bot.

---

## 5. STOP CONDITIONS
- The stop policy is max-iterations, so the run ends after its fifth iteration whatever the convergence vote says.
- A Fable failure on quota or auth stops the run, and the model never changes.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- How do Claude Code's permission and AskUserQuestion prompts (a numbered option list, a cursor moved by the arrows, Enter to pick, a digit to pick directly, Esc to cancel and a free-text other answer) compare with our decision and choice overlay, and how should its do-not-ask-again options map to our standing grants?
- How do Claude Code's bordered prompt box at the bottom and its multiline input compare with our chat composer and draft history, and what would the target prompt box be?
- How do Claude Code's slash commands with a filtering menu and its ? shortcuts help compare with our Ctrl+P and ? command palette and the two-line footer, and how do they fit the key-map delta 018 child 009 plans?
- How do Claude Code's Esc to interrupt, Ctrl+C twice to exit and history keys compare with our Esc, Ctrl+C and Ctrl+D rules in each context?
- How do Claude Code's status line, spinners and progress text, transcript and tool-call rendering compare with our header, tabs, banner and activity and chat panes?
- How do Claude Code's colours, themes and behaviour in a narrow terminal or one without colour compare with our theme, the mono and ascii flags and the 24 by 8 too-small rule?

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- reading the key table and the reducer side by side showed the two-shape split, which the view alone hides. The keybindings page was the best web source, because it names each dialog action and its default key. (iteration 1)
- reading the approved delta's rejected-keys table beside the reducer showed that each missing key was a recorded choice with a reason, which turned "missing feature" into "which reason still holds". Reading the verb's stdin reader showed the newline change stays inside the crate. (iteration 2)
- reading the palette functions beside the reducer showed two defects, the missing chat rows and the entries that do nothing, that the docs and the footer tests do not show, because each layer is right on its own. (iteration 3)
- reading the Ctrl+C rows of every context side by side showed that the screen already has a two-step exit by accident, with no hint. No single context shows that, because each row is correct on its own. (iteration 4)
- reading the line kinds of the transcript beside the activity row model showed that tool-call rendering is a data gap and not a drawing gap. The view alone would have suggested a drawing task. (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the SDK page is served as HTML, so the first greps returned markup. Stripping tags with perl fixed it. (iteration 1)
- the docs give no picture of the border, because the pages describe behaviour and theme tokens, not layout. (iteration 2)
- the Claude Code pages describe keys and matching rules but not frames, so the look of the menu and the help panel could not be compared. (iteration 3)
- the Claude Code pages describe keys and settings, not screens, so the too-small case and the width rules had nothing to be compared with. The env-vars page did not settle the no-colour question. (iteration 4)
- the docs describe the spinner through its settings, not its content, so the progress text itself could not be compared. (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### **A default-selected row.** Rejected in finding 21. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: **A default-selected row.** Rejected in finding 21.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A default-selected row.** Rejected in finding 21.

### **A history file on disk.** The transcript already holds the human messages (finding 30). -- BLOCKED (iteration 2, 1 attempts)
- What was tried: **A history file on disk.** The transcript already holds the human messages (finding 30).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A history file on disk.** The transcript already holds the human messages (finding 30).

### **A message queue while a send is out.** It collides with the refused-send rule and the one-send rule of the approved delta (finding 35). -- BLOCKED (iteration 2, 1 attempts)
- What was tried: **A message queue while a send is out.** It collides with the refused-send rule and the one-send rule of the approved delta (finding 35).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A message queue while a send is out.** It collides with the refused-send rule and the one-send rule of the approved delta (finding 35).

### **A permanent or repository-wide grant.** Claude Code has one, but 013 D2 already rules that width out for us. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: **A permanent or repository-wide grant.** Claude Code has one, but 013 D2 already rules that width out for us.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **A permanent or repository-wide grant.** Claude Code has one, but 013 D2 already rules that width out for us.

### **An always-live composer with no Enter to type.** It would take the main context's single-key commands (finding 34). -- BLOCKED (iteration 2, 1 attempts)
- What was tried: **An always-live composer with no Enter to type.** It would take the main context's single-key commands (finding 34).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **An always-live composer with no Enter to type.** It would take the main context's single-key commands (finding 34).

### **An external editor key, a vim mode, image paste and spell-check.** None is a prompt-box basic, each adds a context or a child process, and image paste has no receiver in a bot chat (finding 24). -- BLOCKED (iteration 2, 1 attempts)
- What was tried: **An external editor key, a vim mode, image paste and spell-check.** None is a prompt-box basic, each adds a context or a child process, and image paste has no receiver in a bot chat (finding 24).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **An external editor key, a vim mode, image paste and spell-check.** None is a prompt-box basic, each adds a context or a child process, and image paste has no receiver in a bot chat (finding 24).

### **An idle timeout that answers a question.** Claude Code offers one for questions. Ours are queued items with their own expiry, and an auto-answer would be an answer the operator did not give. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: **An idle timeout that answers a question.** Claude Code offers one for questions. Ours are queued items with their own expiry, and an auto-answer would be an answer the operator did not give.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **An idle timeout that answers a question.** Claude Code offers one for questions. Ours are queued items with their own expiry, and an auto-answer would be an answer the operator did not give.

### **Esc as deny.** Rejected in finding 23. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: **Esc as deny.** Rejected in finding 23.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Esc as deny.** Rejected in finding 23.

### **Model-written prompt suggestions.** They cost a model request per turn, and a bot run here has its own budget (finding 23). -- BLOCKED (iteration 2, 1 attempts)
- What was tried: **Model-written prompt suggestions.** They cost a model request per turn, and a bot run here has its own budget (finding 23).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Model-written prompt suggestions.** They cost a model request per turn, and a bot run here has its own budget (finding 23).

### **Shift+Enter as the only newline key.** It depends on the terminal and on tmux, and Claude Code itself documents Ctrl+J as the route that works everywhere (finding 15). -- BLOCKED (iteration 2, 1 attempts)
- What was tried: **Shift+Enter as the only newline key.** It depends on the terminal and on tmux, and Claude Code itself documents Ctrl+J as the route that works everywhere (finding 15).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: **Shift+Enter as the only newline key.** It depends on the terminal and on tmux, and Claude Code itself documents Ctrl+J as the route that works everywhere (finding 15).

### A bare `r` that starts a run with no confirm line. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: A bare `r` that starts a run with no confirm line.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A bare `r` that starts a run with no confirm line.

### A double Esc that clears the draft. Our first Esc already leaves typing (finding 9). -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A double Esc that clears the draft. Our first Esc already leaves typing (finding 9).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A double Esc that clears the draft. Our first Esc already leaves typing (finding 9).

### A key that interrupts or cancels a send. The approved delta rejects it and the reason still holds (finding 8). -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A key that interrupts or cancels a send. The approved delta rejects it and the reason still holds (finding 8).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A key that interrupts or cancels a send. The approved delta rejects it and the reason still holds (finding 8).

### A linear screen reader mode inside the screen. The status verb already prints plain text (finding 27). -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A linear screen reader mode inside the screen. The status verb already prints plain text (finding 27).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A linear screen reader mode inside the screen. The status verb already prints plain text (finding 27).

### A reverse history search on Ctrl+R. The history is one session long (finding 12). -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A reverse history search on Ctrl+R. The history is one session long (finding 12).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A reverse history search on Ctrl+R. The history is one session long (finding 12).

### A separate transcript viewer with search and jump-to-prompt keys. The conversation is a file the detail column already names, and the viewer would add a context and at least six keys. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A separate transcript viewer with search and jump-to-prompt keys. The conversation is a file the detail column already names, and the viewer would add a context and at least six keys.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A separate transcript viewer with search and jump-to-prompt keys. The conversation is a file the detail column already names, and the viewer would add a context and at least six keys.

### A status line script the user configures. It runs a shell command on each refresh, and the header has one job. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A status line script the user configures. It runs a shell command on each refresh, and the header has one job.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A status line script the user configures. It runs a shell command on each refresh, and the header has one job.

### A tip line under the working line. The two footer lines already teach the keys. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A tip line under the working line. The two footer lines already teach the keys.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A tip line under the working line. The two footer lines already teach the keys.

### An animated spinner or a shimmer. Nothing on the screen moves today, and a count shows liveness under every flag. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: An animated spinner or a shimmer. Nothing on the screen moves today, and a count shows liveness under every flag.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: An animated spinner or a shimmer. Nothing on the screen moves today, and a count shows liveness under every flag.

### Click to expand a folded line. The screen reads no mouse event. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Click to expand a folded line. The screen reads no mouse event.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Click to expand a folded line. The screen reads no mouse event.

### Completing a command in the middle of a chat message. A chat draft is a message to a bot, not a command line, and the composer has no completion list. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Completing a command in the middle of a chat message. A chat draft is a message to a bot, not a command line, and the composer has no completion list.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Completing a command in the middle of a chat message. A chat draft is a message to a bot, not a command line, and the composer has no completion list.

### Ctrl+D as delete-forward when the draft has text. It needs the caret of UI-11 first, and the two-press exit of UI-21 already protects the draft. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Ctrl+D as delete-forward when the draft has text. It needs the caret of UI-11 first, and the two-press exit of UI-21 already protects the draft.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Ctrl+D as delete-forward when the draft has text. It needs the caret of UI-11 first, and the two-press exit of UI-21 already protects the draft.

### Custom themes and a colour-blind preset. The colours are the terminal's own and no meaning rests on colour alone (finding 18). -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Custom themes and a colour-blind preset. The colours are the terminal's own and no meaning rests on colour alone (finding 18).
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Custom themes and a colour-blind preset. The colours are the terminal's own and no meaning rests on colour alone (finding 18).

### Mouse hover and click on the menu. The screen reads no mouse event today. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Mouse hover and click on the menu. The screen reads no mouse event today.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Mouse hover and click on the menu. The screen reads no mouse event today.

### Rebinding `Ctrl+P` to previous. The main context has nothing to step back through. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Rebinding `Ctrl+P` to previous. The main context has nothing to step back through.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Rebinding `Ctrl+P` to previous. The main context has nothing to step back through.

### Removing the two-line footer to look like Claude Code. It is a recorded requirement and the screen's keys change per tab. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Removing the two-line footer to look like Claude Code. It is a recorded requirement and the screen's keys change per tab.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Removing the two-line footer to look like Claude Code. It is a recorded requirement and the screen's keys change per tab.

### Tab to accept a menu row. Enter already accepts and the screen binds no Tab. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Tab to accept a menu row. Enter already accepts and the screen binds no Tab.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Tab to accept a menu row. Enter already accepts and the screen binds no Tab.

### The Claude Code pages read do not say whether it honours `NO_COLOR`. More grepping of the env-vars page will not change that. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The Claude Code pages read do not say whether it honours `NO_COLOR`. More grepping of the env-vars page will not change that.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The Claude Code pages read do not say whether it honours `NO_COLOR`. More grepping of the env-vars page will not change that.

### The Claude Code pages read do not show the layout of the `?` panel or the look of a menu row, so no claim is made about either. A frame-level comparison would need a screenshot source. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: The Claude Code pages read do not show the layout of the `?` panel or the look of a menu row, so no claim is made about either. A frame-level comparison would need a screenshot source.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The Claude Code pages read do not show the layout of the `?` panel or the look of a menu row, so no claim is made about either. A frame-level comparison would need a screenshot source.

### The docs do not describe the border's shape (rounded, full or top and bottom only). They name its colour tokens only. More grepping of the same five pages will not settle it, and the pattern does not depend on it. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: The docs do not describe the border's shape (rounded, full or top and bottom only). They name its colour tokens only. More grepping of the same five pages will not settle it, and the pattern does not depend on it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The docs do not describe the border's shape (rounded, full or top and bottom only). They name its colour tokens only. More grepping of the same five pages will not settle it, and the pattern does not depend on it.

### The five doc pages do not confirm digit-to-pick. Further grepping of the same pages will not change that. A changelog or a screenshot source is the next place to look. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: The five doc pages do not confirm digit-to-pick. Further grepping of the same pages will not change that. A changelog or a screenshot source is the next place to look.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The five doc pages do not confirm digit-to-pick. Further grepping of the same pages will not change that. A changelog or a screenshot source is the next place to look.

### The pages read describe no tab bar and no fixed header, so our tabs and header title have nothing to be compared with. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: The pages read describe no tab bar and no fixed header, so our tabs and header title have nothing to be compared with.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The pages read describe no tab bar and no fixed header, so our tabs and header title have nothing to be compared with.

### The pages read describe no too-small screen and no width rule for a side column, so the 24 by 8 floor and the 120-column detail rule have nothing to be compared with. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: The pages read describe no too-small screen and no width rule for a side column, so the 24 by 8 floor and the 120-column detail rule have nothing to be compared with.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The pages read describe no too-small screen and no width rule for a side column, so the 24 by 8 floor and the 120-column detail rule have nothing to be compared with.

### The pages read do not say whether the spinner line carries elapsed time or a token count. More grepping of the same six pages will not settle it. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: The pages read do not say whether the spinner line carries elapsed time or a token count. More grepping of the same six pages will not settle it.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The pages read do not say whether the spinner line carries elapsed time or a token count. More grepping of the same six pages will not settle it.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- **A default-selected row.** Rejected in finding 21. (iteration 1)
- **A permanent or repository-wide grant.** Claude Code has one, but 013 D2 already rules that width out for us. (iteration 1)
- **An idle timeout that answers a question.** Claude Code offers one for questions. Ours are queued items with their own expiry, and an auto-answer would be an answer the operator did not give. (iteration 1)
- **Esc as deny.** Rejected in finding 23. (iteration 1)
- The five doc pages do not confirm digit-to-pick. Further grepping of the same pages will not change that. A changelog or a screenshot source is the next place to look. (iteration 1)
- **A history file on disk.** The transcript already holds the human messages (finding 30). (iteration 2)
- **A message queue while a send is out.** It collides with the refused-send rule and the one-send rule of the approved delta (finding 35). (iteration 2)
- **An always-live composer with no Enter to type.** It would take the main context's single-key commands (finding 34). (iteration 2)
- **An external editor key, a vim mode, image paste and spell-check.** None is a prompt-box basic, each adds a context or a child process, and image paste has no receiver in a bot chat (finding 24). (iteration 2)
- **Model-written prompt suggestions.** They cost a model request per turn, and a bot run here has its own budget (finding 23). (iteration 2)
- **Shift+Enter as the only newline key.** It depends on the terminal and on tmux, and Claude Code itself documents Ctrl+J as the route that works everywhere (finding 15). (iteration 2)
- The docs do not describe the border's shape (rounded, full or top and bottom only). They name its colour tokens only. More grepping of the same five pages will not settle it, and the pattern does not depend on it. (iteration 2)
- A bare `r` that starts a run with no confirm line. (iteration 3)
- Completing a command in the middle of a chat message. A chat draft is a message to a bot, not a command line, and the composer has no completion list. (iteration 3)
- Mouse hover and click on the menu. The screen reads no mouse event today. (iteration 3)
- Rebinding `Ctrl+P` to previous. The main context has nothing to step back through. (iteration 3)
- Removing the two-line footer to look like Claude Code. It is a recorded requirement and the screen's keys change per tab. (iteration 3)
- Tab to accept a menu row. Enter already accepts and the screen binds no Tab. (iteration 3)
- The Claude Code pages read do not show the layout of the `?` panel or the look of a menu row, so no claim is made about either. A frame-level comparison would need a screenshot source. (iteration 3)
- A double Esc that clears the draft. Our first Esc already leaves typing (finding 9). (iteration 4)
- A key that interrupts or cancels a send. The approved delta rejects it and the reason still holds (finding 8). (iteration 4)
- A linear screen reader mode inside the screen. The status verb already prints plain text (finding 27). (iteration 4)
- A reverse history search on Ctrl+R. The history is one session long (finding 12). (iteration 4)
- Ctrl+D as delete-forward when the draft has text. It needs the caret of UI-11 first, and the two-press exit of UI-21 already protects the draft. (iteration 4)
- Custom themes and a colour-blind preset. The colours are the terminal's own and no meaning rests on colour alone (finding 18). (iteration 4)
- The Claude Code pages read do not say whether it honours `NO_COLOR`. More grepping of the env-vars page will not change that. (iteration 4)
- The pages read describe no too-small screen and no width rule for a side column, so the 24 by 8 floor and the 120-column detail rule have nothing to be compared with. (iteration 4)
- A separate transcript viewer with search and jump-to-prompt keys. The conversation is a file the detail column already names, and the viewer would add a context and at least six keys. (iteration 5)
- A status line script the user configures. It runs a shell command on each refresh, and the header has one job. (iteration 5)
- A tip line under the working line. The two footer lines already teach the keys. (iteration 5)
- An animated spinner or a shimmer. Nothing on the screen moves today, and a count shows liveness under every flag. (iteration 5)
- Click to expand a folded line. The screen reads no mouse event. (iteration 5)
- The pages read describe no tab bar and no fixed header, so our tabs and header title have nothing to be compared with. (iteration 5)
- The pages read do not say whether the spinner line carries elapsed time or a token count. More grepping of the same six pages will not settle it. (iteration 5)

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
The ripgrep recipe found the topic only in this packet's own plan.md, which quotes it. No prior research on this topic exists.

resource-map.md not present; skipping coverage gate

### Bounded Context Snapshot

Populate during initialization when the target is codebase-scoped. Keep this pointer-based and small:

- Source pointers: .skilled/crates/bots-tui/src (keys.rs, state.rs, view/overlay.rs, view/footer.rs, view/panes.rs, theme.rs), the approved key map at specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md and its chat delta under 010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md.
- Reuse candidates: the existing contexts, the palette and the overlay modes.
- Integration points: the planned 018 screen children 001, 003, 009 and 013 in the 018 plan file named in the topic.
- Constraints and risks: phase 018 is planned and not on this branch, and 009's key-map delta is not yet approved.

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
- Started: 2026-11-29T21:17:11.317Z
