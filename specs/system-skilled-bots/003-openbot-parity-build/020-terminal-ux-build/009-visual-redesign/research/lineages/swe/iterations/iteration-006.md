# Iteration 6: rakazo/buzz/hermes-muse/tinychannels/turnstone — inbox, notification, routine surfaces + wide-layout fill

## Focus
Frontier node F-2-007 (depth 2, scope specs/system-skilled-bots/context/rakazo-main buzz-main hermes-muse-main tinychannels-main turnstone-main/turnstone/console/static): What inbox, notification and routine surfaces do rakazo, buzz, hermes-muse, tinychannels and turnstone's console expose, and what do they place in wide empty layouts?

## Findings
1. rakazo puts ROUTINES IN THE CHAT: `20261228120000_routine_in_chat` migration plus `packages/core/src/routines/` — routine-runs, inbound-routine, routine-dispatch, schedule, routine-mention-batcher, routine-draft. Routines are first-class objects (multi-schedule, webhook+github triggers, owner computer, watch mode) that pause on failure (`routine_failure_paused_at`) and resume on restore; mentions from routines get BATCHED (routine-mention-batcher) so a routine can't flood the inbox. [SOURCE: specs/system-skilled-bots/context/rakazo-main/packages/db/prisma/migrations/20261228120000_routine_in_chat] [SOURCE: specs/system-skilled-bots/context/rakazo-main/packages/core/src/routines/]
2. buzz-cli's inbox surfaces are feed + channel_unread: feed facets by type (mentions/needs_action/activity/agent_activity over the caller's p-tag), channel_unread gives the per-channel unread count — the CLI's two queries are "what needs me" and "how much is unread", matching OpenBot's board/badge pair. [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/commands/feed.rs:1-20] [SOURCE: specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/commands/channel_unread.rs]
3. turnstone's console HOME is a launcher, not a dashboard: a composer with four cached dropdowns (skills, models, projects, personas) that fail-open pre-auth and re-warm on login; a rail that groups saved coordinators by project; active coordinators arrive over SSE via the "console" pseudo-node's workstream list — the wide empty layout is filled by a start-something composer + grouped rail, never by decoration. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/console/static/app.js:1-30]
4. turnstone's dashboard table declares a fixed-column grid `--dash-grid: 68px 110px 1fr 56px 44px` — status/name/context cells keep fixed terminal-like widths, only the name flexes; the saved table reuses the same CTX cell class. The wide-layout answer is a compact FIXED-COLUMN TABLE, not stretched content — directly translatable to TUI column widths. [SOURCE: specs/system-skilled-bots/context/turnstone-main/turnstone/console/static/style.css:371-390]
5. hermes-muse's dashboard is a single bundled `dist/index.js` over a plugin API — status page only; its real surface is proactive in-chat follow-ups (no separate inbox at all). tinychannels likewise: `src/approvals/` sends in-chat approval prompts where the provider has the capability — in both repos the "inbox" IS the chat. [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/dashboard/dist/index.js] [SOURCE: specs/system-skilled-bots/context/tinychannels-main/README.md:30-40]
6. Wide-empty-layout answer across all five: fixed-column tables (turnstone dash-grid), grouped rails (turnstone by-project), a launcher composer with cached pickers (turnstone home), feed rows faceted by type (buzz), or — the dominant pattern — THE CHAT ITSELF widened with cards inside it (rakazo routines, tinychannels approvals, hermes-muse follow-ups). Nobody stretches one column to fill width; everybody fills with grouped lists, aggregates, or in-stream cards. [INFERENCE: synthesis of findings 1-5]

## Ruled Out
- A standalone Notifications screen: no repo in scope has one; notifications are rows in inbox/feed surfaces (buzz feed, OpenBot board, rakazo inbox copies) or OS-level (OpenBot's BotsNavBadge-owned browser pings).
- hermes-muse as a UI donor: one bundled status page; its contribution is the pattern "no inbox — follow-ups arrive in chat".

## Edge Cases
- Pre-auth partial state: turnstone's dropdown caches fail-open and re-warm on login — bots-tui equivalent: panes show their empty body, never a broken half-fill, and refresh when the first successful read lands (already does via last_ok_at/Stale).
- Routine flood: rakazo's mention-batcher — if bots-ui adds routine surfaces, routine-originated needs-you items batch per routine, not per run.

## Sources Consulted
- specs/system-skilled-bots/context/rakazo-main/packages/db/prisma/migrations/ (routine_* series)
- specs/system-skilled-bots/context/rakazo-main/packages/core/src/routines/ (dir listing)
- specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/commands/{feed,channel_unread}.rs
- specs/system-skilled-bots/context/turnstone-main/turnstone/console/static/{app.js,style.css,index.html}
- specs/system-skilled-bots/context/hermes-muse-main/dashboard/dist/index.js

## Assessment
- New information ratio: 0.84
- Questions addressed: F-2-007 (all five repos covered incl. wide-layout question)
- Questions answered: What inbox, notification and routine surfaces do rakazo, buzz, hermes-muse, tinychannels and turnstone's console expose, and what do they place in wide empty layouts?

## Reflection
- What worked: migrations as a surface map — rakazo's `routine_*` migration series revealed the whole routine object model faster than source reading.
- What did not work: nothing significant; this was the lightest child because iteration 2 had pre-surveyed these repos.
- Recommended next focus: all four children answered — the loop can converge or do a synthesis pass over cross-node themes.
