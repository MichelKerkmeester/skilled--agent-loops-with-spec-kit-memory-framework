# Iteration 6: F-2-007 one drawn state per drain outcome

## Focus

Frontier node F-2-007 (depth 2): does each drain outcome reach exactly one drawn screen state, and which of those states does a test pin? The frontier budget moved this run from the depth-1 nodes to their admitted children, and this question is the one iteration 1 opened when it found `retry` and `lost-claim` sharing a code.

## Findings

1. A parked turn is drawn through the failure-notice path with a key that does nothing. `on_chat_sent` gives every warning line the source `Source::ChatSend` except for exit code 6, which alone gets `Source::ChatWaiting` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:989-999]. `is_notice` reads only those two sources, and returns true for `ChatWaiting` and for one fixed removal sentence [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/status.rs:123-131]. So a send that exits 5, the parked outcome, reaches the notice row as a non-notice `ChatSend` line, and that branch attaches `NoticeKey::Resend` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:176-185]. The resend key is a synthetic Enter [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:809], and a parked send leaves an empty draft, so the key reads "Enter type" and sends nothing [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs:493-494]. The operator is left with the CLI's sentence telling them to run `bots answer` in a shell, beside a key that cannot answer. The smallest change is a third source for the parked outcome, drawn as a notice with an inbox key rather than the resend key.

2. The screen's reducer tests drive exit codes 0 and 1 only, so the drawn state of the waiting and parked outcomes is unpinned. The `on_chat_sent` cases construct `ChatOk { code: 0 }` or `ChatOk { code: 1 }` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1714-1720] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1836-1842] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1982-1988] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:2032-2038], and none builds a 5 or a 6. The CLI suite pins 5 and the parked sentence [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:225-231], so the half that decides what the operator sees has no case at all. The smallest change is one reducer case per code: 5 draws no resend key, 6 draws the waiting notice.

## Ruled Out

- A duplicate-turn risk from the resend key on a parked notice: the key only presses Enter, and an empty draft sends nothing, so it is inert rather than harmful [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:809] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1688-1700]. The defect is a misleading key, not a second send.
- Reading the failed-turn row as untested: it is pinned twice, in the reducer and in the drawing tests [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs:960-1034].

## Dead Ends

- Looking for a `ChatParked` source or an equivalent parked mark: there is none, which is why the parked outcome falls through the failure branch.

## Edge Cases

- Ambiguous input: the node asks for exactly one drawn state per outcome. This iteration checked the two outcomes the reducer has no case for, because the other six already have one drawn state each.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:860-1060`, `:1680-2050`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/status.rs:120-135`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs:485-500`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:150-200`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:800-815`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs:955-1040`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:220-232`

## Assessment

- New information ratio: 1.0
- Questions addressed: F-2-007, the drawn state of the two outcomes the CLI already distinguishes
- Questions answered: the node's question in part; the waiting and parked states are now mapped and their test gap named

## Reflection

- What worked and why: starting from `is_notice` rather than from the reducer was faster, because one predicate decides the drawing of every chat line and its two cases are the whole taxonomy.
- What did not work and why: an initial search for a `NoticeKey::Resend` handler in `update/chat.rs` found nothing, because the key is dispatched through a generic key event in `update/mod.rs`; the indirection had to be followed.
- What I would do differently: read the test constructors first, since `code: 0` and `code: 1` alone told me which outcomes have no case before any drawing code was read.

## Recommended Next Focus

Take F-2-008, the parked turn's answer path and the key that should reach it, since this iteration stopped at the drawing and did not test the flow. Do not re-derive the notice taxonomy.
