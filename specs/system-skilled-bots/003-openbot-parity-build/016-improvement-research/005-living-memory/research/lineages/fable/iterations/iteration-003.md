# Iteration 3: what living memory should mean for skilled bots

## Focus

Frontier node F-1-005 (depth 1, scope .skilled/skills/system-skilled-bots/runtime/lib, .skilled/bin/bots.cjs, specs/system-skilled-bots/003-openbot-parity-build/005-memory, specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build): What should living memory mean for skilled bots within the frozen decisions D1 to D6 and the child-write bar: what do the memory phase and its product code do today, which of its three deliberate exclusions could come back and on what answer to its stated reason, and which 018 build child would each change extend?

Selected interpretation: "the frozen decisions D1 to D6" are the build packet's own, in `specs/system-skilled-bots/003-openbot-parity-build/goal.md`, because the topic names D4 as the owner-only state root and D6 as the desktop app, the skip list and the browser computer. The memory phase has a D1 to D6 of its own in `005-memory/goal.md`; those are read here as the phase's design decisions, not as the frozen set.

## Actions Taken

1. Read the memory phase scope (`005-memory/spec.md` lines 60 to 125), its decision table and the headings of its design folder.
2. Read the proposal write in `runner.ts`, the settle in `answer.ts`, the `remember` verb in `bots.cjs`, and the prompt section order in `dispatch.ts`.
3. Located the frozen decisions and the 018 child map, and grepped every 018 child spec for memory.
4. Checked the roster, the per-message sender and the request source in the runtime library.

## Findings

1. A memory entry is one line of five fields (type, date, actor, source, text) whose 8-hex id is computed from the line on every read and never stored, and the block a bot reads is the label plus those five-field lines, so a bot never sees an entry id [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:110] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:104] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:190]. OpenGhost renders each record with its id precisely so the agent can name the record it wants to change [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:121].
2. Memory reaches only a freshly composed prompt, shared file first and the bot's own second, gated by the definition's `memory` boolean, and each block is checked for secret literals before dispatch [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1376] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1389] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:78].
3. Only a completed run may propose, only its first `[REMEMBER]` line counts, the type is never guessed, an over-long fact is reported and never cut, the fact is scanned for secrets, and the item's id is the run id under the reserved `memory-proposals` sentinel, so one run can raise one item by construction [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1698] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1704] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1707] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1722].
4. The prompt never tells a bot that it can propose a fact. The protocol sections carry the decision marker line and nothing about `[REMEMBER]`; the only place the grammar is given to a bot is an example BOT.md body in the user guide, so proposing is something each bot author has to remember to write in [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:490] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:495] [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:1378]. OpenGhost and turnstone both put the when-to-save rule in the runtime's own prompt or nudges [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/agent-prompt.js:107] [SOURCE: specs/system-skilled-bots/context/turnstone-main/docs/memory.md:157].
5. A confirm appends to the proposing bot's own file with the source `bot:<id> (run <id>)`, and the only duplicate check is whether that same run already landed; a reject appends nothing and records nothing a later run could be checked against [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:143] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:153] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:178]. So a bot can propose a rejected fact again on every run, and two runs can land the same text twice [INFERENCE: checkMemoryAppend at memory.ts:251-274 checks length, fields and the two bounds and compares no text]. OpenMausBot drops a candidate that is already in the notebook or that the person removed before [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/server/memory-upkeep.ts:363].
6. A full file is discovered late. The confirm's precheck runs the append check, so a full file refuses the confirm as `memory-full` at the moment the operator says yes; the fill is printed only when the operator asks with `--list` or after a write [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:173] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:228] [SOURCE: .skilled/bin/bots.cjs:1052]. No status line reports memory fill [INFERENCE: a grep of runtime/lib/status.ts for memory and proposal returned nothing].
7. The child-write bar is in the CLI: the `remember` write forms are refused inside a bot run with `child-write-refused`, `answer` is in the set of verbs a child may never run, and the code says plainly that the child marker "is not an authentication" [SOURCE: .skilled/bin/bots.cjs:2056] [SOURCE: .skilled/bin/bots.cjs:211] [SOURCE: .skilled/bin/bots.cjs:250]. Every target below keeps a bot's only write path as a line in its final answer that the runner parses.
8. The frozen set binds two things here. D4: "The state root stays owner-only: no shared-host 0770 mode, and 011 lands only the minimal `owner`/`members` roster". D6: "The desktop app, the research skip list and a browser computer per bot stay out of scope" [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/goal.md:50] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/goal.md:52]. The build children add their own: a bot run never starts, queues, schedules or answers a run and is refused each new write verb, and new JSON fields are additive [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/goal.md:49] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/goal.md:52].
9. Exclusion one, the tidy rewrite, was left out because "OpenGhost's `tidy` needs a model call inside a verb" [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md:100]. The reason is sound and it names a place, not a capability. No repo read in this run tidies inside an operator command: OpenGhost tidies after a reply, hermes-muse and OpenMausBot inside a scheduled job, rakazo inside the bot's own turn [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:3646] [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/docs/DESIGN.md:122] [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/memory.md:14]. A tidy can come back as a proposal: a run the operator already started prints a shorter list, code accepts it only when it is shorter, in bounds and free of secrets (OpenGhost's acceptance rule and hermes-muse's remove guard), and the operator confirms a before and after [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/memory.js:145] [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/hermes_muse/kernel/upkeep.py:37] [INFERENCE: the review-kind table at answer.ts:218 already takes a second kind, so a tidy kind settles the way a memory proposal does and no verb gains a model call].
10. Exclusion two, a memory service, embeddings or ranked recall, was left out because "a small team reads two files" [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md:101]. For the memory files the reason still holds and nothing in the nine repos answers it: two files of 3,600 bytes are injected whole, and every repo that ranks either ranks an unbounded store (turnstone's index budget is 65,536 characters) or hands recall to an outside service (OpenBot, openhuman, rakazo's providers) [SOURCE: specs/system-skilled-bots/context/turnstone-main/docs/memory.md:131] [SOURCE: specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md:380] [SOURCE: specs/system-skilled-bots/context/rakazo-main/docs/memory.md:31]. What the reason does not cover is run records, which are not two files and grow without bound; a literal keyword search over them (turnstone's `recall`, rakazo's history search) needs no service and no embedding [SOURCE: specs/system-skilled-bots/context/turnstone-main/docs/tools.md:624] [SOURCE: specs/system-skilled-bots/context/rakazo-main/packages/adapters/src/tools/builtin-memory.tool-definition.ts:8].
11. Exclusion three, a per-person file, was left out because "the state root is already per OS user, so a second level buys nothing until a shared host lands", and D4 keeps the shared host out [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md:103]. For a file the reason holds. But one state root now hears more than one person: the roster names one owner and any members who may answer from a chat, and every conversation message records who wrote it [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:29] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:66]. So the per-person need can be met as a subject on a `user` entry inside the two existing files, with no new file and no change to the root, which is how OpenBot scopes by a field on the row and not by a store per person [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:572].
12. Of the nineteen 018 children only `008-record-provenance` changes memory: it adds an optional `runId` as a sixth entry field and lists `memory.ts` among its files; `001-trust-gates` only reuses the wording of the memory label [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance/spec.md:135] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance/spec.md:70] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates/spec.md:121]. A row about where a fact came from extends 008; every other living-memory row needs a new child [INFERENCE: a grep of the other seventeen child specs for memory and remember returned no memory scope].
13. Of the eight repos that keep memory, six let the agent write without a person's yes (OpenGhost, turnstone, rakazo, OpenMausBot, buzz, openhuman), and each pays for that somewhere else: a visible pill, an evidence check in code, an audit journal the bot cannot reach, or a scrub before upload [SOURCE: specs/system-skilled-bots/context/OpenGhost-main/chat.js:3586] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/server/memory-fact-checks.ts:10] [SOURCE: specs/system-skilled-bots/context/OpenMausBot-main/server/memory-journal.ts:1] [SOURCE: specs/system-skilled-bots/context/openhuman-full/docs/gitbooks/en/features/memory.md:71]. Only OpenBot gates recall on a person's review, and hermes-muse stages a write when the host is set to [SOURCE: specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml:561] [SOURCE: specs/system-skilled-bots/context/hermes-muse-main/skills/companion/references/memory.md:18]. Nothing found here argues for dropping our confirmation; the borrowable parts are the guards those six built around the write, which work just as well in front of a confirmation.
14. Living memory for skilled bots is therefore not a bigger store or a freer writer. It is the same two files changing correctly under use without hand editing, every change still confirmed: a bot knows how to propose (finding 4), can propose a replacement and not only an addition (finding 1), is not asked the same thing twice (finding 5), the operator is warned before a file is full (finding 6), old facts can age out, a crowded file can be proposed shorter (finding 9), and every change leaves a trace (finding 12) [INFERENCE: each clause names a gap shown by a finding above and a pattern cited in iterations 1 and 2].

## Questions Answered

- What should living memory mean for skilled bots within the frozen decisions D1 to D6 and the child-write bar: what do the memory phase and its product code do today, which of its three deliberate exclusions could come back and on what answer to its stated reason, and which 018 build child would each change extend?

## Questions Remaining

- None in this lineage's frontier share. Open design points are listed in research.md under Open Questions.

## Ruled Out

- Recommending an unconfirmed bot write of any kind: no finding supports it and the topic bars it without a new decision row.
- Recommending embeddings or a memory service over the two files: the phase's reason still holds.
- Recommending a per-person file: D4 and the phase's reason both hold.
- A memory pane in the terminal screen as a living-memory row: it is display of what `--list` prints, and no repo pattern beyond a settings page supports ranking it here.

## Dead Ends

- Looking for an existing 018 child that owns memory behaviour beyond provenance (none exists).

## Edge Cases

- Ambiguous input: "D1 to D6" exists in three goal files. Chosen: the build packet's, as stated under Focus.
- Contradictory evidence: after iteration 2 the reducer's registry listed this node's question as resolved and the strategy's next focus read "All tracked questions are resolved", while the frontier store still held F-1-005 as open with no answered row and no iteration had named the question in `answeredQuestions`. Both states are recorded here; the dispatch's frontier share was followed, and the reducer-owned files were left as the reducer wrote them.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md:60-125
- specs/system-skilled-bots/003-openbot-parity-build/005-memory/goal.md:47-52
- specs/system-skilled-bots/003-openbot-parity-build/005-memory/design/state-machines.md:68-116, 267-316
- specs/system-skilled-bots/003-openbot-parity-build/005-memory/design/module-contract.md (headings)
- specs/system-skilled-bots/003-openbot-parity-build/goal.md:47-52
- specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/goal.md:47-52
- specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/spec.md:114, 172-189
- specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance/spec.md:23-135
- specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates/spec.md:121
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:1695-1756
- .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:136-218
- .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:470-500, 641-655
- .skilled/skills/system-skilled-bots/runtime/lib/memory.ts:104-274
- .skilled/skills/system-skilled-bots/runtime/lib/definition.ts:77-78, 316-355
- .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:33-41
- .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:6-79
- .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:66
- .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:53
- .skilled/skills/system-skilled-bots/USER-GUIDE.md:1140, 1378, 1423
- .skilled/bin/bots.cjs:208-254, 988-1112, 2050-2057
- Iterations 1 and 2 of this lineage, for the repo patterns cited again here

## Assessment

- New information ratio: 0.79
- Questions addressed: the F-1-005 question
- Questions answered: the F-1-005 question

## Reflection

- What worked and why: reading each exclusion's reason as a sentence with a subject (a verb, two files, a file per person) showed what the reason covers and what it leaves open, which is what decides whether a row answers it.
- What did not work and why: expecting the 018 map to hold a memory child; the improvement children were cut from other research, so living memory has no home there yet.
- What I would do differently: read the prompt builder before the memory module, since the largest gap (a bot is never told it can propose) is in the prompt and not in the store.

## Recommended Next Focus

Synthesis. If the run were extended, the next node would be the tidy proposal's grammar: how a run prints a whole replacement list in its final answer without colliding with the single-line `[REMEMBER]` parse, and whether the shared file may ever be tidied from one bot's run.
