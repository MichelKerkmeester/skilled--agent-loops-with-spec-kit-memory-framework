# Iteration 7: `/bots:run` chat and remember — one form each against the documented set

## Focus

Broadening pass with both frontier nodes answered. This iteration takes the largest remaining hole from iteration 1's ownership map and reads it in full: the `/bots:run` route models `chat` as one send and `remember` as one append, while the CLI and the USER-GUIDE document read, rename, search, reset, delete, prune, list and forget forms for the same two verbs. The question is whether a request for one of the missing forms is refused cleanly or executed as the wrong operation.

## Findings

1. **`/bots:run` models chat as one send and remember as one append, so a search or a forget is executed as a send or an append instead of being routed or refused.** The run route's chat input is `message`, "Required for chat, passed as `--message <text>`" [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:37], and its step always runs `chat {bot_id} --message '{message}'` [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:54]; the remember input is `fact`, "The fact to add" [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:39], and its step always runs `remember '{fact}'` [SOURCE: .skilled/commands/bots/assets/bots-run-auto.yaml:56]. The confirm twin is identical [SOURCE: .skilled/commands/bots/assets/bots-run-confirm.yaml:39-41] [SOURCE: .skilled/commands/bots/assets/bots-run-confirm.yaml:65-67], and the presentation resolution table repeats the two fields [SOURCE: .skilled/commands/bots/assets/bots-run-presentation.txt:21-23]. The CLI and the guide document `chat <id> --transcript`, `--list`, `--search <text>`, `--rename`, `--reset`, `--delete` and `--prune --older-than <days>` [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:810-820], and `remember --list`, `remember --forget <entry-id>`, `--bot <id>` and `--type <type>` [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:2322]. The concrete failure: an operator asking `/bots:run` to "search digest's chat for the invoice" has a required `message` input and a send step, so the route either asks for a message or sends the search text as a new message; "forget memory entry 3" has one `fact` input and appends the text as a new fact. Both wrong operations are writes, and neither says the documented form was not available. Why the current design is not enough: the route's input table is a hand-kept single-form view of a multi-form verb, and no check compares it with the CLI's per-verb option list, so the missing forms are invisible until a request needs one. Smallest change: add the documented optional flags to the two inputs and steps — `transcript`, `list`, `search`, `rename`, `reset`, `delete`, `prune` and `older-than` for chat, `list`, `forget`, `bot` and `type` for remember — and pass each only when given, in both YAMLs and the presentation table. Leave the send and add forms as the defaults. History check: cycle 05 fixed `remember --list` refusing `--type` and `--as` in the CLI [SOURCE: specs/system-skilled-bots/004-continuous-improvement/cycles.md:24], but never added the forms to the command route; the 004 cycles' chat work was the screen redesign, not this route.

## Ruled Out

- Adding one generic free-text `chat_args` like `channel_args`. The channel verb already shows the cost of that shape: it passes any subverb, including ones that write a plist (iteration 4). Enumerated optional flags keep the route's surface readable and testable.
- Refusing the missing forms and naming the shell. The command layer forbids running the CLI from the route, so a refusal would leave the documented daily task with no path at all.

## Dead Ends

- The `--message -` stdin form is documented in the route's own input line, but the route passes the literal `-` with no stdin payload; in an agent session that reads EOF and sends an empty message. That is the same root cause as the finding (one hard-coded form), so it is recorded inside the finding rather than as a second one.
- The `--as` attribution flag is accepted by `answer`, `chat` and `remember` in the CLI, and the route passes it only for `run`. Attribution defaults to the OS user, which is the operator for a command-driven session, so this is not a wrong outcome; recorded as an observation.

## Edge Cases

- Ambiguous input: none. The documented forms are listed verbatim in the CLI usage and the guide.
- Contradictory evidence: none. The route's input table and the CLI's option list disagree, and the CLI is the executable truth.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- `.skilled/commands/bots/assets/bots-run-auto.yaml` (lines 37-39, 54-56)
- `.skilled/commands/bots/assets/bots-run-confirm.yaml` (lines 39-41, 65-67)
- `.skilled/commands/bots/assets/bots-run-presentation.txt` (lines 21-23)
- `.skilled/commands/bots/run.md:13`
- `.skilled/bin/bots.cjs` (USAGE chat lines 92-108, remember lines 109-115, `VERB_SPECS` 286-287)
- `.skilled/skills/system-skilled-bots/USER-GUIDE.md` (lines 810-820, 2322)
- `specs/system-skilled-bots/004-continuous-improvement/cycles.md:24`

## Assessment

- New information ratio: 1.0
- Questions addressed: the chat/remember surface recorded as an observation in iteration 1
- Questions answered: none open

## Reflection

- What worked and why: taking the CLI's own usage block as the list of forms and then checking each against the route's inputs showed that the route is a single-form view, not a partially complete one; the `--message -` line in the same input table is the tell that the table was written for one form and never revisited.
- What did not work and why: looking for a route-level refusal found none; the route does not refuse an unknown form, it resolves the one input it has, which is why the failure is a wrong write rather than a clean error.
- What I would do differently: for every verb whose CLI has more than one usage line, extract the usage lines first and compare them as a set with the route's inputs; the per-verb usage blocks are the exact contract.

## Recommended Next Focus

The `secret` surface next: it has three forms, no command, and the first-run channel flow asks for tokens through it. Then the remaining `answer --as` and `enqueue --event-id` forms.
