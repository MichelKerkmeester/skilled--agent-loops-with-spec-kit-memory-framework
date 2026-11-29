# Iteration 9: Multi-bot composition under the child-write bar

## Focus

Multi-bot composition under the child-write bar: what a workflow that names several bots may and may not do, read against the runtime's own refusal to let a bot enqueue itself and the `SKILLED_BOT_RUN_ID` run marker that makes that refusal work.

The worked case is a code review loop that starts when a ClickUp task moves to a code review status. The frozen decision D9 keeps the child-write bar, so this iteration measures what composition is already possible without letting one bot start, queue, schedule or answer another.

## Actions Taken

1. Read `RUN_MARKER_ENV` and `buildGuardEnv` in `dispatch.ts`.
2. Read the prompt's first block, the exemption line, in `dispatch.ts`.
3. Read the known-secrets scan for the marker's exclusion.
4. Read the post-commit hook's marker check.
5. Read `EXECUTOR_KINDS` and the sandbox modes in the deep-loop executor config.
6. Read the BOT.md template's `runtime`, `isolation`, `skills` and `precheck` fields.
7. Read the runner's worktree note.

## Findings

1. Every bot run is dispatched with `AI_SESSION_CHILD=1` and `SKILLED_BOT_RUN_ID=<runId>` in its environment, and the prompt's first block tells the child it is a non-interactive bot run under the autonomous child-dispatch exemption. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:534] [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:469]

2. The run marker is excluded from the known-secrets scan, so the marker itself is never mistaken for a secret and never redacted out of a child's environment. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:268]

3. The post-commit hook skips its bots leg when `SKILLED_BOT_RUN_ID` is set, so a commit made inside a bot run cannot enqueue another bot; the one existing bot-to-bot guard is a marker check in a shell hook, not a permission system. [SOURCE: .skilled/scripts/git-hooks/post-commit:136]

4. The executor vocabulary is nine kinds — native, cli-codex, cli-claude-code, cli-opencode, cli-cursor, cli-devin, cli-pi, cli-deepseek-harness and cli-mistral-vibe — and `native` is refused for a bot because its child inherits the full environment. [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:11] [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:17]

5. The sandbox vocabulary is three modes — read-only, workspace-write and danger-full-access — and only cli-codex, cli-cursor and cli-deepseek-harness can write, so a workflow step's write ability is a property of the executor and sandbox pair rather than of the workflow. [SOURCE: .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:56] [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:17]

6. The author mode's tool surface forbids `Task`, and the same forbidden list appears on all four modes, so no mode of the hub can dispatch a sub-agent. [SOURCE: .skilled/skills/system-skilled-bots/mode-registry.json:28]

7. The BOT.md template's `skills` field carries whole SKILL.md files into a bot's prompt with a 16384-byte per-skill cap and a 20480-byte list cap, which is the only way one bot's instructions reach another bot's run — as text, never as a dispatch. [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:38]

8. The template's `precheck` field runs a command first and skips the run on a non-zero exit or `[SILENT]` output, which is a gate a workflow step could use without any new mechanism. [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:40]

9. A bot that declares `isolation: worktree` gets its own tree just before dispatch, so two bots in one workflow cannot collide on the same files if both declare it. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:22] [SOURCE: .skilled/skills/system-skilled-bots/assets/bot-template.txt:29]

## Ruled Out

- Letting a workflow step enqueue the next bot: the only enqueue paths are the CLI verb, the post-commit leg and an answered needs-you item, and the post-commit leg already refuses inside a run. A workflow that enqueued its next step would be exactly the bot-starts-another-bot the child-write bar forbids.
- Letting a workflow step answer another bot's needs-you item: `bots answer` is a run-mode verb that needs a tty unless the actor is the operator, so a bot answering another bot's item would either fail the tty check or impersonate the operator.
- Composing by having one bot's prompt name another bot's id: the prompt is text, and nothing in the runtime resolves a bot id inside a prompt into a dispatch, so this composes nothing and only invites a child to try.

## Dead Ends

- Looking for a workflow or pipeline primitive in the runtime: there is none. The runtime's units are one definition, one request, one run and one record, and the only multi-bot path is `enqueue --git-commit`, which fans one commit out to every git-hook bot independently.
- Looking for a permission that would let a bot enqueue: the mode registry's tool surfaces grant Bash to run, schedule and status but never a bot-to-bot verb, and the run marker is the only signal a child has about its own nesting.

## Edge Cases

- Ambiguous input: "multi-bot composition" could mean one workflow naming several bots or several bots cooperating at run time. Selected interpretation: the first, because the second is what the child-write bar forbids. Deferred: whether a workflow file may name several bots as independent steps that a human or a scheduler starts.
- Contradictory evidence: none.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:268
- .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:469
- .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts:534
- .skilled/scripts/git-hooks/post-commit:136
- .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:11
- .skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-config.ts:56
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:17
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:29
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:38
- .skilled/skills/system-skilled-bots/assets/bot-template.txt:40
- .skilled/skills/system-skilled-bots/runtime/lib/runner.ts:22
- .skilled/skills/system-skilled-bots/mode-registry.json:28

## Assessment

- New information ratio: 1.0
- Questions addressed: What a workflow that names several bots may and may not do under the child-write bar.
- Questions answered: What a workflow that names several bots may and may not do under the child-write bar.

## Reflection

- What worked and why: reading the post-commit hook's marker check before the runtime's dispatch code showed that the one existing bot-to-bot guard is a shell condition, which is why it is easy to miss and easy to widen. Reading the template's `skills` field found the one legitimate cross-bot channel: text carried into a prompt.
- What did not work and why: grepping for a workflow primitive cost a call, because the runtime has none. The lesson is that an absence in a small runtime is a finding, not a failed search.
- What I would do differently: read the executor and sandbox vocabularies before the dispatch code, since they decide which composition shapes are even reachable.

## Recommended Next Focus

Polling as a fallback beside the webhook: which provider APIs a poller would call, what state it would keep between polls, and whether the existing cron trigger plus a precheck already covers the case without a new mechanism.
