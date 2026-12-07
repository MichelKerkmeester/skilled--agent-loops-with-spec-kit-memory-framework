---
title: "Claude Code shapes the version 3 design follows"
description: "The screen shapes of Claude Code that the terminal redesign takes as its reference for conversation text, each with where it was seen."
trigger_phrases:
  - "claude code screen shapes"
  - "bots ui conversation text reference"
importance_tier: "normal"
contextType: "research"
---

# Claude Code shapes

These are the shapes `design/visual-spec.md` follows for conversation text. No name, logo or wording of the product is used in a frame.

## Sources

- **Live**: one window of Claude Code 2.1.334 in a private tmux server at 120x40, on 2026-12-02 between 22:21 and 22:24 local time. Hooks and MCP servers were off. Read with `tmux capture-pane -e`. The start screen, the slash menu, the key help, the permissions view and the model picker were opened and closed, and no setting changed.
- **One slip**: the keys meant to clear the input did not clear it, so the text `//model` was sent as one message and one short reply came back. The rows for the turns, the metadata line and the working summary come from that reply. The process that was started was ended by its pid.
- **Orca**: `specs/system-skilled-bots/context/orca-main` at pin `5c723d9c7a6f`, whose tests and fixtures hold Claude Code frames.
- **Research**: the 016.004 and 016.006 folders. They describe Claude Code from its documentation and settle no glyph, indent, spacing or colour of its conversation text. They settle the code block and diff points of CC-16.

## Shapes

| ID | Part | What was seen | Where |
|----|------|---------------|-------|
| CC-01 | Operator turn | `❯ ` in grey 246, then the text in 231, on background 237. The background sits behind the text and at most one cell after it, not across the window. Continuation lines hang two columns | Live. The hang is read from the input area at `src/main/runtime/__fixtures__/claude-2-1-316-labelled-wrapped.txt:18-19`, between the two input rules, and not on a sent turn |
| CC-02 | Reply | `⏺ ` in white, then plain text in the default colour, two column hang on every further line | Live, `src/main/runtime/terminal/wait/claude-model-wait-screen.test.ts:47` |
| CC-03 | Wrap | Text wraps at the window's width less the hang | Live |
| CC-04 | Spacing | One blank line between turns, no other separator | Live |
| CC-05 | Metadata | One line in grey 246 after the reply, `✻ Cooked for 2s · done 10:22 PM`, its parts joined by ` · ` | Live, `claude-model-wait-screen.test.ts:18` |
| CC-06 | Working line | One line, a glyph, a word with `…` and the elapsed time, where the reply will appear | `claude-model-wait-screen.test.ts:34` |
| CC-07 | Notice | The same one line form with the reason joined by ` · `, no box | `claude-model-wait-screen.test.ts:29` |
| CC-08 | Nested detail | `  ⎿  ` in grey 246 under the line it belongs to, then the detail | Live (`Kept model as`), `terminal-worker-model-wait.test.ts:57-59` |
| CC-09 | Input | A grey 244 rule above and below across the window, `❯ ` in the default colour, no box and no side border. A label sits at the right end inside the top rule | Live, label: `claude-2-1-316-labelled-wrapped.txt:8` |
| CC-10 | Hint line | One line under the input, two columns in, grey 246 | Live |
| CC-11 | Permission prompt | A rule across the window, a bold title, the subject, the text, the choices and a grey hint, each part after one blank line. No box | `src/main/runtime/__fixtures__/claude-dialog-trust-workspace-narrow.txt:2-19` |
| CC-12 | Selection list | `❯ ` before the chosen row, two spaces before the others, the number in grey, the label in the default colour and a description column in grey | Live (model picker), `claude-open-dialog-hold.ts:9-10` |
| CC-13 | Slash menu | Two columns above the input, the chosen row marked and in one hue, the others grey, no frame | Live |
| CC-14 | Key help | Three plain columns under the input, no frame and no title | Live |
| CC-15 | Start screen | Three lines at the top left (bold name, two grey lines), then nothing until the input at the bottom | Live |
| CC-16 | Code and lists | Code blocks are syntax coloured, a diff sits on a background fill. No list glyph or code indent is settled by any source | 016.006 `research/lineages/opus/scratch/cc-interactive-mode.md:76` |
| CC-17 | Weight | Bold only on a title or a name, italic only on the hint of a picker, underline nowhere. Almost all secondary text is one grey | Live |
| CC-18 | Font | The terminal's own. An app sets only bold, dim, italic, underline and colour | Operator's terminal setting, 2026-12-02: SF Mono 15, weight 500, line height 1 |

Orca paths without a folder above are in `src/main/runtime/terminal/wait/`, and `terminal-worker-model-wait.test.ts` is in `src/main/runtime/terminal/lifecycle/`.

## Not settled

- The width of the operator's band on a turn of several lines.
- The glyph and indent of a list and of a code block in a reply. The design hangs both under the reply's own column.
- The working line was not seen live. Its form comes from Orca's tests.
