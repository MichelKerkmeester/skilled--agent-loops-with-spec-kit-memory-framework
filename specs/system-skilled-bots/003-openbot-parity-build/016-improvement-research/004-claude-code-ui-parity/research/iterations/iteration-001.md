# Iteration 1: Permission and question prompts against our decision and choice overlay

## Focus

Frontier node F-1-001 (depth 1, scope `.skilled/crates/bots-tui/src/view/overlay.rs`, `.skilled/crates/bots-tui/src/keys.rs`): how Claude Code's permission prompt and its multiple-choice question dialog compare with our decision and choice overlay, and how its do-not-ask-again options should map to our standing grants.

The baseline for every key-map judgement is the approved pair: `key-map.md` and `key-map-delta.md`. Phase 018 children are planned and not built.

## Actions Taken

1. Read the run config, the state log and the strategy. The state log holds no iteration record, so this is iteration 1. An earlier dispatch failed on a recursion guard before any research ran.
2. Read `keys.rs` rows for the overlay context and `view/overlay.rs` in full down to its tests.
3. Read the overlay reducer in `state.rs`, the `Scope` enum, the `Grant` model and the context stack.
4. Read the overlay rows and the rejected-keys table of the approved key map, and the chat delta's mentions of the overlay.
5. Read sections 2.1 and 2.13 of the 018 plan, read only.
6. Fetched five public doc pages with `curl` and grepped them: permissions, interactive mode, keybindings, tools reference and the Agent SDK user-input page. Fetched text was treated as data only.

## Findings

### Our overlay as built

1. **The overlay has no cursor and no Enter-to-pick.** The overlay context binds `t`, `n`, `y`, a digit, typing, `Enter` while typing, `Backspace`, `Esc`, `Ctrl+C` and `Ctrl+D`. It binds no arrow key and no `Enter` outside text mode. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:298] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:356] The approved map lists the same set. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:28]
2. **Options are numbered and a digit picks one, up to nine.** `option_lines` draws `  1  email` style rows and keeps the first nine. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:146] A tenth option is not reachable on screen, and the panel prints a CLI command instead. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:153] The digit row maps `1` to `9` and leaves `0` out. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:880]
3. **The two shapes offer different keys, and the choice shape has no free-text answer.** The decision shape (no options) offers `t type`, `n deny`, `y approve once`. The choice shape offers `n deny` and `1-9 pick` only, because `t` and `y` both carry the `NoOptions` condition. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:301] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:322] The reducer enforces the same rule: text mode opens only when the option list is empty. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1723] So an operator who wants to answer a choice item with something other than a listed option cannot do it from the screen.
4. **Only two answer scopes exist.** `Scope` has `Once` and `Deny`. [SOURCE: .skilled/crates/bots-tui/src/state.rs:487] Approve, pick and typed text all send `Scope::Once`. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1712] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1720] [SOURCE: .skilled/crates/bots-tui/src/state.rs:1736] A unit test asserts no drawn row contains the word `always`. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:323] The approved map records why: no rule store exists, so a standing grant cannot be recorded. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:119]
5. **The grant is shown but cannot be acted on.** When the item carries a grant, the panel draws one read-only line with its kind and rung. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:97] The model holds only those two fields, with no bot scope and no expiry. [SOURCE: .skilled/crates/bots-tui/src/model.rs:136]
6. **Esc and Ctrl+C close without answering, and only `n` denies.** `Action::Close` drops the overlay and writes nothing. [SOURCE: .skilled/crates/bots-tui/src/state.rs:1696] The approved map makes this a rule: an unbound key does nothing and the screen never denies by accident. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:96]
7. **Long content is clipped, not wrapped or scrolled.** The panel is at most 100 columns and 17 rows. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:41] Lines past the room are dropped and each line is clipped to the width. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:193] The typed answer keeps its tail on one line. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:63]
8. **The panel has a fixed title and a status row.** The border title is ` Approval ` for both shapes, including a plain question. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:181] The last inner row shows the phase: ready, typing, sending, a refusal line or gone. [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:51]
9. **Under an overlay only the overlay context is live.** The context stack returns `Overlay` alone, so the list context's movement keys are not bound there. [SOURCE: .skilled/crates/bots-tui/src/state.rs:852]

### Claude Code's prompts

10. **A permission prompt states the action, then lists options, with a key hint footer.** The documented example shows a title, the description, the command, a proceed question and a short option list of the yes, yes-and-stop-asking and no kind, plus a footer naming Esc to cancel and Tab to amend. [SOURCE: https://code.claude.com/docs/en/permissions.md]
11. **A cursor moves through the options and Enter confirms.** The confirmation context binds Enter to confirm, Escape to decline, Up and Down to the previous and next option and Space to toggle. [SOURCE: https://code.claude.com/docs/en/keybindings.md] The select context adds `J`, `K`, `Ctrl+N`, `Ctrl+P`, PageUp, PageDown, Home and End. [SOURCE: https://code.claude.com/docs/en/keybindings.md]
12. **Letter shortcuts were removed as defaults.** Before v2.1.280 `y` and `n` confirmed and declined by default. They are now opt-in bindings. [SOURCE: https://code.claude.com/docs/en/keybindings.md] Our overlay still leads with `y` and `n`, which is the older pattern.
13. **Esc means decline or cancel.** Escape is the decline action in a confirmation and the cancel action in a select. [SOURCE: https://code.claude.com/docs/en/keybindings.md] Esc also closes any open dialog. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md]
14. **The question dialog is multiple choice with a typed escape hatch.** A question is answered by picking an option or by typing through an other row or a notes field. [SOURCE: https://code.claude.com/docs/en/tools-reference.md] The SDK guidance says to show the other choice after the listed options and to use the typed text as the answer value, and it describes a short header per question and multi-select. [SOURCE: https://platform.claude.com/docs/en/agent-sdk/user-input.md] While the other field has focus, bare letters and digits go to the field and not to shortcuts. [SOURCE: https://code.claude.com/docs/en/keybindings.md] Esc twice cancels from inside that field in vim mode. [SOURCE: https://code.claude.com/docs/en/interactive-mode.md]
15. **A question waits, and a permission prompt never resolves itself.** Questions stay open until answered, an optional idle timeout exists for questions only, and permission prompts never auto-resolve. [SOURCE: https://code.claude.com/docs/en/tools-reference.md]
16. **The stop-asking option names its exact scope, and is withheld when it cannot.** The option label carries the pattern it would allow. Its lifetime depends on the tool type: a shell command or a fetch domain is saved per repository, and a file edit lasts until the session ends. [SOURCE: https://code.claude.com/docs/en/permissions.md] When a prompt cannot show everything the option would allow, it offers the one-time approval only. [SOURCE: https://code.claude.com/docs/en/permissions.md] A compound command saves one rule per sub-command and not one rule for the whole string. [SOURCE: https://code.claude.com/docs/en/permissions.md]
17. **Saved rules have a list-and-revoke surface.** A permissions dialog lists every rule and the file it came from, and rules can be added or removed there. [SOURCE: https://code.claude.com/docs/en/permissions.md] The SDK calls the same idea approve and remember: the host echoes back a suggested rule. [SOURCE: https://platform.claude.com/docs/en/agent-sdk/user-input.md]
18. **A comment can ride on a single yes or no.** Tab on the yes or no row opens a note field. The options that save a rule or cover the session take no note. [SOURCE: https://code.claude.com/docs/en/permissions.md]
19. **Digit-to-pick is not confirmed by the pages read.** None of the five pages states that a number key picks an option directly. The keybindings page only says a bare digit typed in the other field is text. [SOURCE: https://code.claude.com/docs/en/keybindings.md] The topic assumes the digit pick. It stays UNKNOWN until a public source shows it. Our digit pick already exists, so no recommendation depends on it.

### Comparison and mapping

20. **Gap: cursor and Enter.** Claude Code moves a cursor and confirms with Enter. Ours takes single keys only. Adding Up, Down and Enter-to-pick to the overlay context changes the approved key map, because that map binds Enter in the overlay only while typing. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md:59] [INFERENCE: based on findings 1 and 11]
21. **Risk: Enter after Enter.** The inbox opens an item with Enter. [SOURCE: .skilled/crates/bots-tui/src/keys.rs:289] If the overlay opened with the cursor already on a row, a second Enter would answer. With deny drawn first, a double Enter would deny, which breaks the no-accidental-answer rule in finding 6. The safe target is a cursor that starts on no row, so Enter does nothing until an arrow has moved it. [INFERENCE: based on findings 6 and 20]
22. **Gap: one list for both shapes.** Claude Code shows every answer as a row in one list, the typed answer included. Ours has two shapes with different keys. A target that draws deny, approve once and type an answer as rows of the same numbered list, for both shapes, removes the split and gives the choice shape its missing free-text answer (finding 3). [INFERENCE: based on findings 3 and 14]
23. **Keep, do not mirror: Esc closes and writes nothing.** In Claude Code Esc declines, because the prompt blocks a live turn. Our item is a queued inbox row that can be reopened, so closing without an answer is the right meaning here. Mirroring Esc as deny would turn the safest key into an answer. [INFERENCE: based on findings 6 and 13]
24. **Contradiction in the plan: 018 child 001 scrolls with keys the overlay does not bind.** The plan says the overlay scrolls with movement keys its context already binds and adds no key. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:175] The overlay context binds no movement key (finding 1) and is the only live context (finding 9). So scrolling needs new overlay rows for Up, Down, PageUp or PageDown, which is a key-map change, or the plan's no-key claim is wrong. The same arrows are the ones a cursor would use, so scroll and cursor have to be designed together: the cursor moves through rows and the view follows it. No operator is present, so this is recorded and not resolved.
25. **Mapping do-not-ask-again to standing grants.** Five properties of the Claude Code option carry over, and each one already has a hook in 018 child 013:
    - *Named scope in the option itself.* 013 D4 requires the overlay key to name kind, bot and expiry before it grants. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:599] Target: a third row reading approve and stop asking for this kind from this bot until the expiry, not a bare key.
    - *Withheld when the scope cannot be shown.* Target: the row is drawn only when the item carries a grant and the grant store exists. It is never drawn on a choice item or a typed answer, where there is nothing bounded to grant. Today's `Grant` has no bot or expiry field (finding 5), so the payload must grow before the row can be honest.
    - *Narrow by construction.* Claude Code saves one rule per sub-command. Phase 006 recorded that bot plus kind is too wide, and 013 D2 demands a narrower scope or a no. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:597]
    - *Bounded lifetime.* Claude Code's file-edit approval ends with the session. Ours is an expiry, tested as a one-hour grant. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:606]
    - *List and revoke.* 013 D4 plans list and revoke verbs that are refused inside a bot run. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:599] That refusal keeps a bot from granting itself anything, which fits the rule that no bot answers another bot.
    The whole mapping is conditional. If the operator says no to grants, the rows read waived and no row is added. [SOURCE: /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:598]
26. **Small gap: the title.** A plain question is drawn under ` Approval `. Claude Code titles the prompt by what is being asked. A title that follows the shape (approval or question) costs one line and no key. [INFERENCE: based on findings 8 and 10]
27. **Small gap: more than nine options.** A cursor list that scrolls reaches option ten and beyond, so the CLI fallback line in finding 2 would no longer be needed. [INFERENCE: based on findings 2 and 11]

### Candidate rows for the final table

| Draft | Pattern | 018 child | Key map |
|---|---|---|---|
| A | Cursor list with Enter, cursor starting on no row | new crate task | changes |
| B | One list for both shapes, with a typed-answer row on choice items | new crate task | changes (`t` gains the options case) |
| C | Wrap and scroll designed with the cursor | 001 | changes, against the plan's no-key claim |
| D | Scoped stop-asking row that names kind, bot and expiry | 013 | changes, only on an operator yes |
| E | Title follows the shape | 003 | unchanged |
| F | Keep Esc as close-without-answer | none, a non-change | unchanged |

## Ruled Out

- **Esc as deny.** Rejected in finding 23.
- **A default-selected row.** Rejected in finding 21.
- **A permanent or repository-wide grant.** Claude Code has one, but 013 D2 already rules that width out for us.
- **An idle timeout that answers a question.** Claude Code offers one for questions. Ours are queued items with their own expiry, and an auto-answer would be an answer the operator did not give.

## Dead Ends

- The five doc pages do not confirm digit-to-pick. Further grepping of the same pages will not change that. A changelog or a screenshot source is the next place to look.

## Edge Cases

- Ambiguous input: none.
- Contradictory evidence: plan 2.1 D6 against the overlay key table, finding 24. Unresolved, recorded.
- Missing dependencies: no WebFetch tool in this runtime, so pages were fetched with `curl` and grepped. The SDK page came back as HTML and was stripped to text. The docs carry no line anchors, so web claims cite the page URL.
- Partial success: the digit-pick claim is unverified, finding 19.

## Sources Consulted

- `.skilled/crates/bots-tui/src/keys.rs:18-394`, `:848-881`
- `.skilled/crates/bots-tui/src/view/overlay.rs:1-420`
- `.skilled/crates/bots-tui/src/state.rs:139-167`, `:487-492`, `:848-866`, `:1696-1753`
- `.skilled/crates/bots-tui/src/model.rs:136-141`
- `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/key-map.md`
- `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/key-map-delta.md`
- `/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/plan-018-fable.md:162-194`, `:588-616`
- https://code.claude.com/docs/en/permissions.md
- https://code.claude.com/docs/en/keybindings.md
- https://code.claude.com/docs/en/interactive-mode.md
- https://code.claude.com/docs/en/tools-reference.md
- https://platform.claude.com/docs/en/agent-sdk/user-input.md

## Assessment

- New information ratio: 0.96
- Questions addressed: the permission and question prompt question.
- Questions answered: the permission and question prompt question, with one sub-claim (digit pick in Claude Code) left UNKNOWN.

## Questions Answered

- How do Claude Code's permission and AskUserQuestion prompts (a numbered option list, a cursor moved by the arrows, Enter to pick, a digit to pick directly, Esc to cancel and a free-text other answer) compare with our decision and choice overlay, and how should its do-not-ask-again options map to our standing grants?

## Questions Remaining

- The prompt box and multiline input.
- Slash commands, the filtering menu and the shortcuts help.
- Esc to interrupt, Ctrl+C twice and the history keys.
- The status line, spinners, transcript and tool-call rendering.
- Colours, themes, narrow terminals and no-colour behaviour.

## Reflection

- What worked and why: reading the key table and the reducer side by side showed the two-shape split, which the view alone hides. The keybindings page was the best web source, because it names each dialog action and its default key.
- What did not work and why: the SDK page is served as HTML, so the first greps returned markup. Stripping tags with perl fixed it.
- What I would do differently: fetch the keybindings page first on every later question, since it covers the prompt box, history and exit keys too.

## Recommended Next Focus

The prompt box question: compare the bordered bottom input and its multiline keys with our chat composer and draft history in `view/panes.rs` and the chat rows of `keys.rs`. Reuse the keybindings and interactive-mode pages, and look for a public source that confirms or denies digit-to-pick.
