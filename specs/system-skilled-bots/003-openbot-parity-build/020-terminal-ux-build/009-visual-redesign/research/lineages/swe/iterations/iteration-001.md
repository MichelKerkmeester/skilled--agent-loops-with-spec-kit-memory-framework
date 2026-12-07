# Iteration 1: Context-repo surface inventory — who has what, and the bots-tui baseline

## Focus
Frontier node F-1-003 (depth 1, scope specs/system-skilled-bots/context/OpenBot-main, OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main, tinychannels-main): Which terminal, chat, inbox and approval surfaces do OpenBot and the other context repos have, and what do they do better than bots-ui?

First pass: inventory which of the nine context repos ship a terminal, chat, inbox or approval surface; read the two richest ones (OpenBot's needs-you/approval model, openhuman-tui's frame) in depth; fix the bots-tui baseline to compare against.

## Findings
1. bots-tui draws a fixed seven-band frame — header(1), tabs(1), rule(1), body(flex), banner(1), status(1), footer(2) — and a 13-token palette keyed to RunState (working/stale/error/needs_you/scheduled/done/stopped/failed/recurring) plus a unicode/ascii glyph table; MIN floor is 24x8 with a one-line "Too small · Ctrl+D exit" fallback. [SOURCE: .skilled/crates/bots-tui/src/view/mod.rs:47-112] [SOURCE: .skilled/crates/bots-tui/src/theme.rs:21-96]
2. OpenBot (CopilotKit, MIT) models "needs you" as two quietness tiers — WAITING ON YOU (question, allow/deny, review; each decided on its row) vs FROM CHECK-INS (finds that do not count in the badge), grouped bot-first with orb+name; one server-owned count (`waitingOnYou`) feeds both the board and the sidebar badge so surfaces never disagree. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/needs-you/board.tsx:32-56]
3. OpenBot's sidebar unread model: each channel row shows title+time with a trailing unread dot, and the row's title switches to semibold when unread; the open channel never shows a dot ("unseen activity somewhere you are not looking"); bot rows end in a dot when something waits on the person. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx:42-126] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/conversations-panel.tsx:128-157] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/bots-panel.tsx:100-122]
4. OpenBot approvals use a four-answer card — Allow once / Allow for this conversation (same bot+tool+place+account) / Always allow here (saved as a rule) / Deny — gated per action kind (pay, credential, delete, send, share, post), with a "handed to you" variant for credentials offering "I did it myself" / "Don't do it"; admins can close kinds to Allow-once-only or member-does-it. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/approvals.md:21-62]
5. OpenGhost (MIT) approval cards lead with the step's purpose in plain words, state what the action does to the computer (computed by the app "so a harmless-sounding sentence can't hide a deletion") and where, with command/diff details one click away and the open-state remembered across cards; its ask-card morphs the composer into a question deck (≤4 questions × ≤4 options plus a free-answer line) that returns to a composer when done and leaves answered cards in chat as a short record. [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:2-10] [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/ask-card.js:2-10]
6. openhuman-tui is the closest terminal comparator: a ratatui chat-first frame — bold title + right-aligned nav buttons + full-width ─ rule; transcript at x+1/width-2; a Borders::ALL composer box whose border turns accent on focus, holding slash-command matches, an agent selector "name ▾", model selector, Commands/Queue/Stop/Send ↵ buttons; a single muted status line " Ready · auth   Ctrl+P commands · Ctrl+J newline · Ctrl+D exit" with a 4-frame spinner ["·","•","●","•"]+" Working"; an empty state ("What would you like to work on?" bold + muted hint); "! Pending approval · Review" and "Jump to latest ↓" pinned above the composer; and cell-based mouse hit targets per row. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:37-108] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:142-261] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:264-401]
7. openhuman-tui's palette is semantic, not state-keyed: 9 tokens (background, surface, text, muted, border, accent, success, warning, error) in 4 themes — System (terminal ANSI defaults incl. Gray/DarkGray/Cyan), Dark and Light (true RGB, e.g. dark bg rgb(17,19,21), surface rgb(27,30,34), accent rgb(121,168,242)), Mono (all Reset); entry colors map User→accent, Thinking/System→muted, Error→error, activity status→success/error/warning; first line of user/assistant bold. [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:20-80] [SOURCE: specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:173-193]
8. OpenMausBot (Apache-2.0) ask-cards land a bot's question in its own conversation AND as a copy in the person's inbox (answerable in either place), auto-close when the work ends or a newer question replaces them ("nothing stale waits on the person"), and at Full access say "who decides and what was picked" without blocking; its per-turn chat-tool-approval issues "permission"|"question" cards whose `grant` field is what "Always allow this session" would keep allowed. [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/server/host/ask-cards.ts:1-8] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/server/drivers/chat-tool-approval.ts:1-20]

## Ruled Out
- Reading every context repo end-to-end this pass: nine repos × thousands of files cannot fit one 24-call iteration; the inventory pass chose the two densest surfaces (OpenBot needs-you/approvals, openhuman-tui render) for depth and deferred the rest to child nodes.

## Dead Ends
- None yet; every repo checked exists on disk and carries at least one relevant surface.

## Edge Cases
- Ambiguous input: "terminal, chat, inbox and approval surfaces" reads both as "TUI-only" and as "any chat/inbox/approval UI worth translating". Interpreted the wider way — the topic's part two asks for improvements from these repos' surfaces, not only their TUIs — because only openhuman ships a real ratatui TUI.
- Missing dependency: rakazo-main, buzz-main, tinychannels-main, hermes-muse-main and turnstone's static UI were inventoried but not deep-read this pass; deferred to frontier children.

## Sources Consulted
- .skilled/crates/bots-tui/src/view/mod.rs:47-112
- .skilled/crates/bots-tui/src/theme.rs:21-96
- .skilled/crates/bots-tui/README.md:1-60
- specs/system-skilled-bots/context/OpenBot-main/docs/app-guidelines.md:1-60
- specs/system-skilled-bots/context/OpenBot-main/docs/approvals.md:1-80
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/needs-you/board.tsx:32-80
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/channel-item-content.tsx:11-126
- specs/system-skilled-bots/context/OpenBot-main/app/src/components/app-sidebar/bots-panel.tsx:100-122
- specs/system-skilled-bots/context/OpenGhost-main/approval-card.js:1-40
- specs/system-skilled-bots/context/OpenGhost-main/ask-card.js:1-40
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/render.rs:1-406
- specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui/src/theme.rs:1-93
- specs/system-skilled-bots/context/OpenMausBot-main/server/host/ask-cards.ts:1-40
- specs/system-skilled-bots/context/OpenMausBot-main/server/drivers/chat-tool-approval.ts:1-40
- specs/system-skilled-bots/context/turnstone-main/docs/console.md:1-60

## Assessment
- New information ratio: 0.94
- Questions addressed: the inventory half of F-1-003 (which repos have which surfaces); deeper "better than ours" detail split into proposed children.
- Questions answered: none yet (F-1-003 stays open pending child nodes).

## Reflection
- What worked and why: seeding the comparison from bots-tui's own band/palette constants first made every "better than ours" claim concrete; doc-comment headers in the context repos (board.tsx, ask-cards.ts) carry the design rationale verbatim, so a few targeted reads returned citable intent, not just shapes.
- What did not work and why: broad `ls` sweeps over 9 repos burned calls on repos (turnstone console, OpenMausBot apps) whose relevant surfaces need a narrower second pass.
- What I would do differently: split the remaining repos by surface kind (chat/composer, inbox/notification, approval) rather than by repo, so each child reads only the files that own that surface.

## Recommended Next Focus
Admit the four frontier children proposed in this iteration's delta, then work the inbox/notification one first: OpenBot's unread-dot + semibold + single-count model is the direct gap against bots-tui's Inbox tab.
