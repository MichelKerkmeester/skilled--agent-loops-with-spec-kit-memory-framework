# Iteration 5: F-1-003 the two meanings of a leading @

## Focus

Frontier node F-1-003, third slice: what a chat message that starts with `@` becomes on its way from the screen's composer to the conversation file (plan Q4), because the screen advertises `@` for files and the CLI reserves a leading `@` for bot addressing. Deferred: the parked-turn drawing, which the admitted child node F-2-008 frames.

## Findings

1. A message whose first token starts with `@` and is not a bot id is refused, so a file mention typed at the start of a chat message never reaches the conversation. `parseAddress` enters its address branch on any leading `@` followed by a non-space character, then refuses the token with `bot-unknown` when it fails the bot-id pattern [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:585-598], and that pattern admits only lowercase letters, digits and hyphens [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:130]. `sendMessage` turns that refusal into a `bot-unknown` line and a refused exit before the append [SOURCE: .skilled/bin/bots.cjs:1487-1490], so the line is neither saved nor run. The screen is where this bites: its composer opens a file list on `@`, and the accept path replaces the `@` and its text with the picked path [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1205-1225], so the picker teaches `@` as the file sigil while the CLI reads it as an address. The two behave differently on the same keystroke: a picked path is safe because the `@` is consumed, and a typed `@src/chat.rs` is refused as a bot nobody has. The smallest change is to fall through to the default bot when the leading token cannot be a bot id, instead of refusing it, and to keep the refusal for a well-formed id that names no bot.

2. No test covers a leading `@` that is not a bot id. The chat suite covers an address with no message and a bare address [SOURCE: .skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:143-150], and no case types a path-shaped token, so the current refusal is unasserted and a change to it is unguarded in both directions. The smallest change is one case in that suite: a message leading with `@src/chat.rs` appends and runs as an ordinary message to the default bot.

## Ruled Out

- Treating the screen's `@` picker as a duplication of the CLI's addressing rule: the picker consumes its `@`, so the picked text cannot also be an address. It is a different meaning for the same sigil, not a second implementation, and finding 1 is the place to settle it.
- Reading slash-starting lines as a screen defect: the screen always sends `--message`, so a line starting with `/` reaches the bot as text, which is the behaviour the CLI's own help tells the operator to get with `--message` [SOURCE: .skilled/bin/bots.cjs:1341-1346]. The screen is already correct here.

## Dead Ends

- Looking for a screen-side address rule: the screen has none, and it never parses the draft beyond hidden characters and file mentions. All addressing happens in the CLI.

## Edge Cases

- Ambiguous input: `@` has two documented meanings, one per surface. The iteration named both rather than picking one as the truth.
- Contradictory evidence: the screen's picker and the CLI's parser disagree about what a leading `@` means; recorded with both citations rather than resolved by assumption.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:567-601` (`parseAddress`), `:751-780` (`prepareHumanMessage`)
- `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts:130` (`BOT_ID_PATTERN`)
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:1168-1230` (`file_list_key`, the accept path)
- `.skilled/bin/bots.cjs:1270-1360` (chat loop and help), `:1480-1495` (refusals in `sendMessage`)
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-chat.vitest.ts:140-155`

## Assessment

- New information ratio: 1.0
- Questions addressed: the message-shaping half of the chat-turn question (plan Q4)
- Questions answered: none completely; the `@` conflict and its missing test are now recorded

## Reflection

- What worked and why: following one keystroke instead of one file found the conflict. The screen's accept path had to be read to see whether the `@` survives, and that detail decides whether the collision is fatal or cosmetic.
- What did not work and why: the first reading of `parseAddress` suggested every `@` was an address, and only the pattern constant at `definition.ts:130` showed that a path-shaped token is refused rather than ignored.
- What I would do differently: read the refusal reasons a parser returns before reading its happy path, because the refusal is where a chat line is lost.

## Recommended Next Focus

Take the parked-turn drawing and the answer flow the child node F-2-008 frames, or the CLI-side reading of an `@alias` that resolves to a bot of another checkout. Do not re-derive the `@` picker behaviour.
