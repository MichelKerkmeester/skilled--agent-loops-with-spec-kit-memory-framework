# Iteration 3: Orca mobile flows

**Captured at:** 2026-12-02 15:56:45 UTC

## Focus

Frontier node F-2-006 (depth 2, scope specs/system-skilled-bots/context/orca-main/mobile/src/theme, mobile/src/session and mobile/src/bots): How do Orca's mobile list, session, reply and approval flows prioritize content and actions on narrow screens, and which of those patterns translate to a narrow ratatui view?

## Actions Taken

- Re-read the lineage state, strategy, and steer file status before selecting F-2-006; no steer file is present.
- Read mobile dark/light tokens and typography, the home feed and rows, session header/sidebar behavior, bot item list/detail and reply dock, and native-chat ask/approval cards.
- Compared mobile layout choices with the TUI's existing narrow-width and key-map constraints; no code or tests were changed or run.

## Findings

1. Orca Mobile Home uses a vertical feed rather than a desktop sidebar. Its compact host row puts a status word beside the machine label and can add worktree detail and a numeric “needs you” count; the Home feed shows at most three active-agent rows before “See all.” A terminal transfer is a one-column list with a short explicit state line and count badge, retaining words as the state signal when hue is absent. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeHostList.tsx:35-71] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeDesktopRow.tsx:90-179] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:16-100]

2. The mobile session header is one 52-point row: back, active tab/workspace title, connection or bot state, an Items control with a needs-you count, and a tab-count control. On a phone the session sidebar slides over the content; on a wide layout it docks as a column. For a terminal, keep one active pane at 24 columns, let existing navigation open detail in the same frame, and make the current view and item count visible in labels. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionHeader.tsx:34-50,109-157,163-230] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionSurface.tsx:20-45,77-114]

3. Orca's Items screen puts Needs you first, groups the rest by status, folds lower-priority groups, and provides distinct loading, offline, error, empty and filtered-no-match states. A list row keeps unseen status in its own boolean and uses a “Nothing needs you” all-clear line when work is settled. This pattern transfers as explicit urgency grouping and state copy; color can reinforce a mark but cannot be its only meaning. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemsTab.tsx:1-4,139-203,228-273] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemsAllClear.tsx:1-28]

4. An item detail page scrolls its description, status, chat, links and activity while keeping the comment box docked at the bottom. When an ask is active, its answer card occupies that dock; the user can step through the source list and sees a position label. Drafts remain mounted under the card. In a narrow TUI, one item at a time with a persistent reply area and a visible return path is more legible than placing list, transcript and answer controls side by side. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemPage.tsx:1-4,204-219,293-350,366-378] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemCommentBox.tsx:1-6,92-105]

5. Approval cards separate the request context from the action list, give the actions their own scroll region, preserve explicit Allow/Deny wording, disable duplicate submissions while pending, and keep fold/cancel separate from the decision. Multi-question asks select first and require a later Next/Send action, reducing accidental answers. A terminal approval view should show the request and its consequence before the action row, and retain every decision word in monochrome and ASCII. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-68,99-188,194-204] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatAsk.tsx:152-224] [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotWorkerApprovalAnswers.tsx:59-115,140-199]

6. Mobile shares desktop's semantic dark/light palette and uses role-based text sizes, 4-point spacing increments, grouped surfaces and separate radii for controls, cards and floating layers. In a terminal, transfer the spacing hierarchy and token roles as cell gaps and border/foreground roles; drop the mobile corner curves and keep state labels plus glyph fallbacks. [SOURCE: specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:4-78,123-173,243-315]

## Questions Answered

- How do Orca's mobile list, session, reply and approval flows prioritize content and actions on narrow screens, and which of those patterns translate to a narrow ratatui view? A single active column, explicit state and count labels, priority-first grouping, a docked reply region, and a request-before-decision approval card all translate without adding a key.

## Questions Remaining

- Which of these mobile session and approval patterns still read clearly in a 24×8 terminal with NO_COLOR, --ascii and the approved key map?
- Further context-repository and online terminal app patterns remain to be surveyed.

## Ruled Out

- Keeping list, detail and reply in simultaneous columns at phone widths. Orca switches to a single content pane with the sidebar staged over it; a terminal should use its existing list/detail navigation at narrow widths.
- Color-only status marks. The mobile source pairs status dots with words and the TUI must also survive NO_COLOR, --ascii and TERM=dumb.
- Lifting Orca source code, copy or artwork. The transfer is limited to interaction and hierarchy patterns; no code is copied.

## Dead Ends

- A broad screen-to-screen port of mobile card radius, native touch targets or animations does not fit ratatui's character grid. [INFERENCE: based on specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:262-280 and the terminal limits in the dispatch]

## Edge Cases

- Ambiguous input: “list” could mean Home computers/agents or a bot's Items list; both were examined because the prompt also asks for replies and approvals.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none; source components for the listed flows were available.
- Workflow conflict: the workflow pins `graph_convergence` to `bookkeeping_log` rather than the append gateway, while the dispatch directs every state record through the gateway. The conflict was recorded in iteration 2; no known-refusing bookkeeping row was submitted. [SOURCE: .skilled/commands/deep/assets/deep-research.yaml:170-178,1119]

## Sources Consulted

- specs/system-skilled-bots/context/orca-main/mobile/src/theme/mobile-theme.ts:4-78,123-173,243-315
- specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeHostList.tsx:35-71
- specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeDesktopRow.tsx:90-179
- specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeActiveAgents.tsx:16-100
- specs/system-skilled-bots/context/orca-main/mobile/src/home/MobileHomeEmptyState.tsx:13-73
- specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionHeader.tsx:34-50,109-230
- specs/system-skilled-bots/context/orca-main/mobile/src/session/MobileSessionSurface.tsx:20-45,77-114
- specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemsTab.tsx:1-4,139-203,228-273
- specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemsAllClear.tsx:1-28
- specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemPage.tsx:1-4,204-219,293-350,366-378
- specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotItemCommentBox.tsx:1-6,92-105
- specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx:43-68,99-188,194-204
- specs/system-skilled-bots/context/orca-main/mobile/src/session/native-chat/input/prompts/MobileNativeChatAsk.tsx:152-224
- specs/system-skilled-bots/context/orca-main/mobile/src/bots/items/MobileBotWorkerApprovalAnswers.tsx:59-115,140-199
- .skilled/commands/deep/assets/deep-research.yaml:170-178,1119

## Assessment

- New information ratio: 1.0; all six findings are first-pass evidence about Orca's mobile-specific behavior and its terminal translation.
- Questions addressed: F-2-006.
- Questions answered: F-2-006.

## Reflection

- What worked and why: reading the list, item-detail and approval components together exposed how Orca keeps the list, response context and decision in a narrow flow instead of shrinking a desktop split.
- What did not work and why: the mobile app's tap/gesture affordances do not translate directly to keyboard navigation; only hierarchy, explicit state, scroll boundaries and staged confirmation are portable.
- What I would do differently: next check which of the mobile priorities fit the 24×8 floor and current key map before turning them into a ranked recommendation.

## Recommended Next Focus

Check which mobile list, reply and approval patterns fit 24×8, NO_COLOR, --ascii and the approved key map without adding controls.
