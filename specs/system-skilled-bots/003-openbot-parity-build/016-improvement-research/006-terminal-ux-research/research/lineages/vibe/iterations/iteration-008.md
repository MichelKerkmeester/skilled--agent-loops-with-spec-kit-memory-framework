# Iteration 8: The transcript renderer and what it does with markdown, code and diffs

## Focus

Frontier node F-2-006: what the chat transcript renderer does with a bot reply that carries markdown, a fenced code block or a diff, and where in `panes.rs` each transcript line is styled.

## Findings

1. Every message body line is drawn as one unstyled `Line`, `ChatLine::Text(text) => Line::from(clip(text, width, ascii))`, so a reply's markdown, code and diff text reaches the screen as plain characters with no style at all. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1495]
2. The transcript line vocabulary has seven variants, `Earlier`, `Newer`, `Label`, `Text`, `Working`, `StaleNote` and `Blank`, and none of them carries a code block, a diff hunk or a tool call, so there is no place in the model where such a thing could be styled. [SOURCE: .skilled/crates/bots-tui/src/state.rs:702]
3. Message text is wrapped, not clipped, before it reaches the renderer: `chat_text_lines` splits on newlines, strips a trailing carriage return, runs the text through `printable` and wraps it to the pane width minus four columns, then indents every line by four. [SOURCE: .skilled/crates/bots-tui/src/state.rs:3615]
4. `printable` runs before the wrap, so a control character in a reply is stripped rather than drawn, which is the one piece of reply sanitising the crate already does. [SOURCE: .skilled/crates/bots-tui/src/state.rs:3620]
5. The only styled transcript line is the label: a bot reply's label picks its state marker from the reply text's own prefix, `needs you: ` for the needs-you marker and `failed: ` for the failed marker, so the run state is inferred from a string prefix rather than read from a field. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1439]
6. The same prefix test is repeated in the chat detail builder, so the prefix protocol is load-bearing in two places rather than one. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1859]
7. The chat detail pane is a key and value list, `conversation`, `default bot`, `messages`, `sending` and `file`, and it holds no per-reply detail, so there is no tool-call or file-touched view to open from a reply. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:1776]
8. turnstone renders fenced code blocks with a state toggle: a line starting with three backticks flips `in_code_block` and is drawn dim, and every line inside the block is drawn cyan with no further markdown processing. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/markdown.py:68]
9. turnstone's renderer is line-buffered and keeps its fence state across lines, which is the property that lets a streamed reply be rendered a line at a time without re-parsing what came before. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/markdown.py:29]
10. turnstone also renders headers, bold, italic, inline code, bullet lists and numbered lists from the same line pass, so one small renderer covers the whole markdown subset a chat reply uses. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/ui/markdown.py:77]
11. openhuman-tui has a first-class diff overlay kind, `Diff`, alongside its other overlay kinds, so a diff is a screen the operator opens rather than text in the transcript. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs:23]
12. openhuman-tui builds that diff by shelling out to `git diff --no-ext-diff --stat --patch`, so the diff it shows is the working tree's own diff rather than a model's rendering of one. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/app/artifacts.rs:22]
13. openhuman-tui opens the result as `Overlay::new(OverlayKind::Diff, "Working-tree diff")`, which is the two-line shape of the whole feature: run the command, put the output in a titled overlay. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/app/artifacts.rs:33]
14. openhuman-tui can export the transcript as markdown, so the transcript's own model is markdown-shaped even though its screen is styled. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/state.rs:182]
15. gemini-cli renders diffs in its terminal UI, which is the second independent confirmation that a diff view is table stakes for an agent terminal UI. [SOURCE: https://github.com/google-gemini/gemini-cli]
16. aider does diff review as a first-class step, showing the proposed change and asking before it is applied. [SOURCE: https://aider.chat/docs/]

## Ruled Out

- A full markdown parser as the target. turnstone's line-buffered pass covers headers, emphasis, inline code, fences and lists in one file, and that subset is what a chat reply actually uses.
- Syntax highlighting as part of this node. It needs a grammar per language, which is a separate dependency decision, so it is recorded as a follow-on rather than folded into the markdown row.
- Rendering diffs from the model's own text. openhuman-tui's `git diff` route is the stronger pattern because the diff is then the working tree's, not a claim about it.

## Dead Ends

- Searching the crate for any tool-call, diff, markdown, syntax or fence concept returns nothing outside the word "highlighted" in picker comments, so the absence is total rather than partial and no partial implementation can be extended.
- openhuman-tui's diff overlay colours its lines somewhere other than the files grepped here, so the exact colour mapping is not citable from this pass and is left to a later one.

## Edge Cases

- Ambiguous input: none. The node names the two files and the question.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: the diff colour mapping inside openhuman-tui was not located, which is recorded as a dead end rather than guessed.

## Sources Consulted

- .skilled/crates/bots-tui/src/view/panes.rs:1439
- .skilled/crates/bots-tui/src/view/panes.rs:1495
- .skilled/crates/bots-tui/src/view/panes.rs:1776
- .skilled/crates/bots-tui/src/view/panes.rs:1859
- .skilled/crates/bots-tui/src/state.rs:702
- .skilled/crates/bots-tui/src/state.rs:3615
- .skilled/crates/bots-tui/src/state.rs:3620
- specs/system-skilled-bots/context/turnstone-main/turnstone/ui/markdown.py:29
- specs/system-skilled-bots/context/turnstone-main/turnstone/ui/markdown.py:68
- specs/system-skilled-bots/context/turnstone-main/turnstone/ui/markdown.py:77
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/cockpit.rs:23
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/app/artifacts.rs:22
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/app/artifacts.rs:33
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/state.rs:182
- https://github.com/google-gemini/gemini-cli
- https://aider.chat/docs/

## Assessment

- New information ratio: 1.0
- Questions addressed: what the transcript renderer does with markdown, a fenced code block and a diff, and where each transcript line is styled.
- Questions answered: the node's question, in full. The renderer styles nothing but the label, and the model has no variant that could carry a block.

## Reflection

- What worked and why: reading the `ChatLine` enum before the renderer fixed the answer in one step, because a seven-variant enum with no block variant proves the absence at the model layer rather than only at the draw layer.
- What did not work and why: grepping openhuman-tui for diff colouring by colour name returned nothing, because the colouring is likely keyed on the patch line's first character rather than on a named colour. The grep was aimed at the wrong token.
- What I would do differently: grep for the patch line prefix characters, a leading plus or minus, rather than for colour names, when hunting a diff renderer's styling.

## Recommended Next Focus

Read the crate's terminal-behaviour surfaces, no-colour, narrow terminals, resize, startup and notifications, against what the surveyed UIs do, so the low-cost rows rest on our code rather than on a general claim.
