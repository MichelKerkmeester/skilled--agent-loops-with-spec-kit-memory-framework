# Iteration 8: answering an approval from a chat

## Focus
Broadened angle. The iteration asked what happens when the operator answers a needs-you item from a chat instead of the terminal: which roster check runs, what the answer records, and whether the record can tell the two surfaces apart afterwards. Scope read: `channel-approval.ts`, `channel-link.ts`, `answer.ts`, `needs-you.ts`, the `answer` and `channel list` verbs in `.skilled/bin/bots.cjs`, 013's `results.csv` and `scenario-inventory.md`, plus three web sources on approval audit trails.

## Actions Taken
1. Read the approvals index module for the prompt entry, the reply grammar and the answer seam.
2. Read `answer.ts` for the surface vocabulary, the roster check and what the answer writes.
3. Read `needs-you.ts` for the stored answer shape.
4. Read the `answer` verb and the `channel list` verb for what the CLI exposes.
5. Read 013's `results.csv` and `scenario-inventory.md` for the executed channel verdicts.
6. Searched the web for how comparable agent consoles record an approval's surface.

## Findings
1. The answer record carries who and what but not where: `NeedsYouAnswer` is `text`, `answeredAt`, `by` and `scope`, and the surface is used only for the roster check, so a chat answer and a terminal answer are indistinguishable once written. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:44] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/answer.ts:61]
2. The surface never crosses the chat seam: `ChannelAnswerFn` takes only `{ itemId, text }`, so the transport supplies `surface: 'channel'` itself and the answer call cannot carry the channel name even though the transport knows it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:420]
3. Both CLI answer paths hardcode the terminal surface: `bots answer` and the TUI answer call both pass `surface: 'terminal'`, so no CLI path can answer as a channel and no printed line names the surface. [SOURCE: .skilled/bin/bots.cjs:665] [SOURCE: .skilled/bin/bots.cjs:2249]
4. `bots channel list` prints `name enabled secret linked queued` and nothing about held prompts, so the operator cannot see from the CLI which questions a chat is holding. [SOURCE: .skilled/bin/bots.cjs:1181]
5. The approvals index is the only place a held prompt lives and this module is its only writer, so a prompt the operator wants to inspect has no CLI surface at all. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:5]
6. The ambiguity refusal is the only place the operator learns how many prompts are open: a bare number with more than one candidate returns `reply-ambiguous` naming every open item, which is a good refusal but the sole disclosure. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:569]
7. A group chat can receive a prompt it can never answer: both the typed-line path and the press path return M16 for a group conversation, so a team channel is a delivery target with no answer path. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:546] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:604]
8. Non-approver refusals are counted per actor in the index and the count is never surfaced: `countNotApprover` increments `notApprover[actor]` with a `lastAt`, so the data for a "who keeps trying" view exists and no verb reads it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:386]
9. A comparable agent console records an answer-source for every decision because the same person approving from a locked phone and from a reviewed pull request are two different postures, which is exactly the distinction the item file drops. [SOURCE: https://pushary.com/blog/ai-agent-audit-log-compliance]
10. The failure mode is documented in the wild twice over: one Slack approve callback "verifies that the request came from Slack, but not who clicked", and one Slack approval runs the action with nothing written to the incident's logs or audit. [SOURCE: https://github.com/open-devops-agent/open-devops-agent/issues/117] [SOURCE: https://github.com/open-devops-agent/open-devops-agent/issues/207]
11. A comparable console's Needs-you panel "says who an approval reaches and how, says plainly when nothing waits", which is the empty-state and reachability pattern the skilled bots surface lacks. [SOURCE: https://github.com/reply-team/jason-ai/pull/125]
12. The 013 run proves the chat answer works and shows the record's silence: BOT-033 passed with "the numbered answer recorded scope once and one resume ran", naming the scope but never who answered or from where. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/results.csv:34]
13. The two operator-facing 013 records disagree: `scenario-inventory.md` still reads SKIP in the Verdict column for all 33 rows while `results.csv` holds 56 PASS and 2 FAIL across 58 scenarios, so the inventory was never updated after the run. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/scenario-inventory.md:14] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/results.csv:1]

## Ruled Out
- Reading the group-chat refusal as a defect: refusing an approval in a group is the right call, so the opportunity is to warn at link time rather than to allow it.
- Reading the hardcoded terminal surface as a security hole: the roster check still runs on both surfaces and a channel answer without a roster is refused, so the gap is auditability, not authorisation.

## Dead Ends
- Looking for a verb that lists held prompts: the `channel` group has link, unlink, roster, list, send, drain and listen, and none of them reads the approvals index.

## Edge Cases
- Ambiguous input: the broadened focus was chosen by this lineage; the alternative was to stop early, which the max-iterations policy forbids.
- Contradictory evidence: `scenario-inventory.md` says SKIP for every row while `results.csv` records 56 PASS and 2 FAIL; `results.csv` is the executed record and is treated as authoritative, and the disagreement is reported as a finding rather than resolved.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:5`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:386`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:420`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:546`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:569`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:604`
- `.skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts:100`
- `.skilled/skills/system-skilled-bots/runtime/lib/answer.ts:61`
- `.skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:44`
- `.skilled/bin/bots.cjs:665`
- `.skilled/bin/bots.cjs:1181`
- `.skilled/bin/bots.cjs:2249`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/results.csv:1`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/results.csv:34`
- `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/scenario-inventory.md:14`
- `https://pushary.com/blog/ai-agent-audit-log-compliance`
- `https://github.com/open-devops-agent/open-devops-agent/issues/117`
- `https://github.com/open-devops-agent/open-devops-agent/issues/207`
- `https://github.com/reply-team/jason-ai/pull/125`

## Assessment
- New information ratio: 0.95
- Questions addressed: What happens when the operator answers a needs-you item from a chat instead of the terminal, which roster check runs, what the answer records, and can the record tell the two surfaces apart afterwards?
- Questions answered: What happens when the operator answers a needs-you item from a chat instead of the terminal, which roster check runs, what the answer records, and can the record tell the two surfaces apart afterwards?

## Reflection
- What worked and why: reading the stored answer shape before the answer function settled the question in one step, because the surface is absent from the interface and no amount of reading the call sites could add it back.
- What did not work and why: the first web query returned an empty result set because the search tool returns a keyed map rather than a list, so the shape had to be inspected before the snippets could be read.
- What I would do differently: read `results.csv` before `scenario-inventory.md`, because the inventory's stale Verdict column cost a detour into a coverage gap that did not exist.

## Recommended Next Focus
Broadened angle: the run record as the operator's audit surface, covering what a run record carries, what it omits, and whether the operator can reconstruct a day of work from the records alone.
