# Iteration 2: Completing the nine-repo surface inventory — feeds, in-chat approvals, dashboards

## Focus
Frontier node F-1-003 (depth 1, scope specs/system-skilled-bots/context/OpenBot-main, OpenGhost-main, OpenMausBot-main, turnstone-main, rakazo-main, buzz-main, hermes-muse-main, openhuman-main, tinychannels-main): Which terminal, chat, inbox and approval surfaces do OpenBot and the other context repos have, and what do they do better than bots-ui?

Second pass: cover the repos the inventory left unread (rakazo, buzz, tinychannels, hermes-muse, turnstone console, OpenMausBot apps), name every surface and its licence, and state the recurring "better than ours" patterns so the node can close.

## Findings
1. The full inventory: OpenBot (MIT) web/desktop/mobile — needs-you board, unread sidebar, approval cards; OpenGhost (MIT) web desktop — approval cards, ask-card question deck, stream/split views; OpenMausBot (Apache-2.0) — ask-cards + per-turn chat-tool-approval; openhuman (MIT) — openhuman-tui, the only real TUI; rakazo (Apache-2.0) — chat-ui package + approvals adapter (web/desktop/mobile); buzz (Apache-2.0) — buzz-cli feed/huddles, agent-first CLI; tinychannels (GPL-3.0) — typed client library with in-chat approval prompts, no UI of its own; hermes-muse (MIT) — plugin with a small dashboard dist; turnstone (Apache-2.0) — web cluster console over SSE. [SOURCE: specs/system-skilled-bots/context/OpenBot-main/package.json:3] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/LICENSE:1-2] [SOURCE: specs/system-skilled-bots/context/rakazo-main/LICENSE:1-2] [SOURCE: specs/system-skilled-bots/context/tinychannels-main/LICENSE:1-2] [SOURCE: specs/system-skilled-bots/context/turnstone-main/pyproject.toml:license]
2. buzz-cli's `feed` is an agent-first inbox surface: one command queries the activity feed filtered by type — `mentions`, `needs_action`, `activity`, `agent_activity` — matching events that p-tag the caller's pubkey, capped 20-50 rows. bots-tui's Inbox has no type facets. [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/commands/feed.rs:1-20]
3. rakazo's approval ask binds the card to an effect id, redacts secrets out of the shown arguments, caps the summary at 500 chars and detail at 4000, refuses fetch URLs over 2048 chars "so an approval card always shows the whole URL it sends", marks purchases `onceOnly` (never offers Always allow) and can carry a payment `receipt` instead of lines; a separate expiry job closes an unattended run's card while "a run someone is watching keeps its card open until answered". [SOURCE: specs/system-skilled-bots/context/rakazo-main/packages/adapters/src/approvals/approval-ask.ts:30-50] [SOURCE: specs/system-skilled-bots/context/rakazo-main/packages/adapters/src/approvals/approval-expiry.ts:1-15]
4. tinychannels puts approvals inside the chat stream: `src/approvals/` sends in-chat approval prompts for every provider declaring the `chat_approvals` capability — the question lives in the conversation the user already watches, not on a separate screen. [SOURCE: specs/system-skilled-bots/context/tinychannels-main/README.md:30-40]
5. turnstone's console aggregates a cluster view the way a wide empty terminal should be filled: one atomic snapshot (per-node workstreams + health + aggregate metrics) serves both the REST read and the first SSE event, then delta events stream; 50k-workstream scale is the stated bound. [SOURCE: specs/system-skilled-bots/context/turnstone-main/docs/console.md:1-50]
6. hermes-muse ships only a plugin `dashboard/dist` plus `plugin_api.py` — a thin status page, the weakest surface of the set; its strength is proactive follow-ups, not UI. [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/dashboard/manifest.json]
7. The recurring better-than-ours pattern across repos: (a) a question or approval is a CARD inside the conversation stream — OpenGhost ask-deck, OpenMausBot ask-cards, tinychannels in-chat prompts — never a separate screen; (b) the inbox holds COPIES of live cards that auto-close when the work ends or is replaced (OpenMausBot), or copies answerable in place (rakazo inbox copies); (c) the feed facets by type (buzz mentions/needs_action/activity/agent_activity); (d) badges and dots share one server-owned count (OpenBot waitingOnYou); (e) snapshot-then-delta keeps a big view current without polling storms (turnstone). [INFERENCE: synthesis of findings 2-8 across iterations 1-2]
8. Against bots-tui: our Inbox lists needs-you rows but has no unread/seen model, no card-in-chat surface (answers go through a separate `answer` flow), no feed facets, no auto-close-on-stale, and the frame's banner+status+2-line footer is heavier than openhuman's single status line; on a wide terminal the body stays mostly empty because no aggregate or grouped-list content fills it. [INFERENCE: based on .skilled/crates/bots-tui/src/view/mod.rs:47-112 and findings 2-7]

## Ruled Out
- Treating turnstone's console as a terminal UI: it is a browser dashboard; only its snapshot/delta aggregation pattern transfers.
- Reading hermes-muse's desktop folder: the dashboard dist + plugin API already show the whole surface; desktop is a separate shell, not a chat/inbox surface.

## Dead Ends
- tinychannels-main has no UI at all — it is a typed client library; its only surface contribution is the in-chat approval pattern named in its README.

## Edge Cases
- Ambiguous input: "surfaces" again read wider than TUI; the inventory now confirms only openhuman ships a TUI, so chat/inbox/approval UI in web apps is the transferable material.
- Partial success: OpenMausBot's app UI layer (apps/) was not deep-read — its server-side ask-cards/tool-approval drivers already carry the model; noted for the merge.

## Sources Consulted
- specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/commands/feed.rs:1-40
- specs/system-skilled-bots/context/rakazo-main/packages/adapters/src/approvals/approval-ask.ts:1-50
- specs/system-skilled-bots/context/rakazo-main/packages/adapters/src/approvals/approval-expiry.ts:1-15
- specs/system-skilled-bots/context/tinychannels-main/README.md:25-40
- specs/system-skilled-bots/context/turnstone-main/docs/console.md:1-60
- specs/system-skilled-bots/context/hermes-muse-main/dashboard/manifest.json
- LICENSE files: OpenBot MIT, OpenGhost MIT, OpenMausBot Apache-2.0, rakazo Apache-2.0, buzz Apache-2.0, tinychannels GPL-3.0, hermes-muse MIT, turnstone Apache-2.0, openhuman MIT (crate `license.workspace = true` under repo LICENSE)

## Assessment
- New information ratio: 0.81
- Questions addressed: F-1-003 (all nine repos inventoried; surfaces named with licences; recurring patterns stated).
- Questions answered: Which terminal, chat, inbox and approval surfaces do OpenBot and the other context repos have, and what do they do better than bots-ui? (at survey depth; children hold the file-level detail)

## Reflection
- What worked and why: reading each repo's approval/chat DRIVER (server-side ask-cards, chat-tool-approval, approval-ask) instead of its frontend — the model-level comments state the UX contract verbatim.
- What did not work and why: hermes-muse and tinychannels have almost no visual surface; spending reads there confirmed absence cheaply but yields little for the design.
- What I would do differently: for card-in-chat patterns, go straight to the message-block code (how the card serializes into the transcript) — that is the part a TUI can replicate.

## Recommended Next Focus
Frontier children in admitted order: F-2-004 (OpenBot sidebar/needs-you row anatomy → Inbox/Activity tabs) is the most directly translatable.
