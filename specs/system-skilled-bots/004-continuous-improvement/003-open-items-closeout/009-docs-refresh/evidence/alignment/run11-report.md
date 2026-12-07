# Alignment report: topic system-skilled-bots

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic system-skilled-bots`
- Commits: `6196ab64be3167acc002f8319406c43856251aae` to `6196ab64be3167acc002f8319406c43856251aae`, 0 first-parent commits
- Files: 354, of which 0 uncommitted or untracked
- Owners: 4
- Findings: 36 (P0 0, P1 2, P2 34), 34 literal, 0 inferred, 0 outside the scope; 1 more overturned by the critic and not counted
- Open findings: 36 (0 handed off, 0 rebutted)
- Lanes: L1, L2, L3
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| D1 | Docs match the topic's current code | yes | 354 | lens only |
| D2 | Topic checks pass | yes | 0 | 3 |

## Battery

pass 3, fail 0, cannot run 0, not applicable 0

Grading: topic checks from topics.json; a doc-alignment run has no change-scoped battery.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| pass | P1 | no | `D2-skill-package` | 0 | 3110 |
| pass | P1 | no | `D2-feature-catalog` | 0 | 2278 |
| pass | P1 | no | `D2-manual-testing-playbook` | 0 | 281 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **L1-1** P1 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-failed-line-stays-with-its-conversation.md:153`: The failure triage says a chat send's notice row can read `exited 3` and that the recursion guard refused the send. A chat send never returns exit 3: `bots chat` maps a failed run to `EXIT_CODES.runFailure` (1), a deferred message to `waiting` (6) and a refusal to 4; only `bots run` returns `recursionGuard` (3). The same document's warning already says a chat send reports the guard as a failed run...
  - Evidence: `rg -n "exited 3|EXIT_CODES.waiting|EXIT_CODES.runFailure|runFailure: 1|recursionGuard: 3" .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-failed-line-stays-with-its-conv...` exit 0: ...killed/bin/bots.cjs:1473: return chat.rt.runner.EXIT_CODES.waiting; .skilled/bin/bots.cjs:1483: return chat.rt.runner.EXIT_CODES.runFailure; .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts:40: runFailure: 1, .skills/system-skilled-bots/runtime/lib/run-context.ts:43: recursionGuard: 3,
- **L2-1** P1 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/status-stale-and-rebuild.md:45`: The note tells the operator that `--rebuild` writes only the index. `bots status --rebuild` calls `rebuildStatusIndex` -> `rebuildIndex`, which plans retention for every identity and calls `executeRetention` after the new index is renamed, deleting run folders and closed needs-you item files past the configured bounds, so a rebuild can delete old run folders under the state root.
  - Evidence: `rg -n "export function rebuildIndex|executeRetention\(plan\)" .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` exit 0: 695:export function rebuildIndex(stateRoot: string, options: IndexOptions = {}): Result<BuildReport> { 770: const pruned = executeRetention(plan);
- **C-1** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-reset-keeps-memory.md:174`: Replaces L1-2, whose fix claims a failed drain exits 1. The scenario drains chat requests: a chat request whose run fails is quarantined at once (request-drain.ts:747), so the drain prints `<request-id> quarantined: recursion-guard-<layer>` and exits 0 unless another request remains. No drain path returns exit 3.
  - Evidence: `rg -n "route.kind === 'retry' && request.source === CHAT_SOURCE|remaining > 0|EXIT_CODES.runFailure;$" .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts .skilled/bin/bots.cjs` exit 0: request-drain.ts:747: a chat request that would retry is quarantined under its own cause; bots.cjs:962-964: drainVerb returns 1 only when requests remain in the watched folder, 0 otherwise; no path in drainVerb returns EXIT_CODES.recursionGuard (3).
- **C-10** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/signal-chat-follows-its-history.md:143`: The Skip condition names a recursion-guard refusal with exit 3, but this scenario never calls `bots run`: its commands are `bots chat`, `bots drain` and `bots enqueue`, and neither a chat send nor a drain returns exit 3 (a failed chat send exits 1; a drain exits 0, or 1 when requests remain).
  - Evidence: `rg -c "(p?bots|BOTS_CLI\"?) run\b" .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/signal-chat-follows-its-history.md` exit 1: no match: the scenario never calls bots run; bots.cjs chatSend and drainVerb never return EXIT_CODES.recursionGuard
- **C-11** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/slack-chat-follows-its-history.md:157`: The Skip condition names a recursion-guard refusal with exit 3, but this scenario never calls `bots run`: its commands are `bots chat`, `bots drain` and `bots enqueue`, and neither a chat send nor a drain returns exit 3 (a failed chat send exits 1; a drain exits 0, or 1 when requests remain).
  - Evidence: `rg -c "(p?bots|BOTS_CLI\"?) run\b" .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/slack-chat-follows-its-history.md` exit 1: no match: the scenario never calls bots run; bots.cjs chatSend and drainVerb never return EXIT_CODES.recursionGuard
- **C-12** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/telegram-chat-follows-its-history.md:143`: The Skip condition names a recursion-guard refusal with exit 3, but this scenario never calls `bots run`: its commands are `bots chat`, `bots drain` and `bots enqueue`, and neither a chat send nor a drain returns exit 3 (a failed chat send exits 1; a drain exits 0, or 1 when requests remain).
  - Evidence: `rg -c "(p?bots|BOTS_CLI\"?) run\b" .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/telegram-chat-follows-its-history.md` exit 1: no match: the scenario never calls bots run; bots.cjs chatSend and drainVerb never return EXIT_CODES.recursionGuard
- **C-13** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/whatsapp-chat-follows-its-history.md:143`: The Skip condition names a recursion-guard refusal with exit 3, but this scenario never calls `bots run`: its commands are `bots chat`, `bots drain` and `bots enqueue`, and neither a chat send nor a drain returns exit 3 (a failed chat send exits 1; a drain exits 0, or 1 when requests remain).
  - Evidence: `rg -c "(p?bots|BOTS_CLI\"?) run\b" .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/whatsapp-chat-follows-its-history.md` exit 1: no match: the scenario never calls bots run; bots.cjs chatSend and drainVerb never return EXIT_CODES.recursionGuard
- **C-14** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/drain-lanes-run-bots-side-by-side.md:118`: The Skip condition names a recursion-guard refusal with exit 3, but this scenario never calls `bots run`: its commands are `bots chat`, `bots drain` and `bots enqueue`, and neither a chat send nor a drain returns exit 3 (a failed chat send exits 1; a drain exits 0, or 1 when requests remain).
  - Evidence: `rg -c "(p?bots|BOTS_CLI\"?) run\b" .skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/drain-lanes-run-bots-side-by-side.md` exit 1: no match: the scenario never calls bots run; bots.cjs chatSend and drainVerb never return EXIT_CODES.recursionGuard
- **C-15** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/opt-in-orphan-recovery.md:142`: The Skip condition names a recursion-guard refusal with exit 3, but this scenario never calls `bots run`: its commands are `bots chat`, `bots drain` and `bots enqueue`, and neither a chat send nor a drain returns exit 3 (a failed chat send exits 1; a drain exits 0, or 1 when requests remain).
  - Evidence: `rg -c "(p?bots|BOTS_CLI\"?) run\b" .skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/opt-in-orphan-recovery.md` exit 1: no match: the scenario never calls bots run; bots.cjs chatSend and drainVerb never return EXIT_CODES.recursionGuard
- **C-16** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/orphaned-claim-triage.md:119`: The Skip condition names a recursion-guard refusal with exit 3, but this scenario never calls `bots run`: its commands are `bots chat`, `bots drain` and `bots enqueue`, and neither a chat send nor a drain returns exit 3 (a failed chat send exits 1; a drain exits 0, or 1 when requests remain).
  - Evidence: `rg -c "(p?bots|BOTS_CLI\"?) run\b" .skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/orphaned-claim-triage.md` exit 1: no match: the scenario never calls bots run; bots.cjs chatSend and drainVerb never return EXIT_CODES.recursionGuard
- **C-17** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/link-cmd-click.md:176`: Sibling of L1-1 the lanes missed: the triage says a screen chat send fails with `exited 3`. A chat send never exits 3: a recursion-guard failure is quarantined and `bots chat` returns runFailure (1).
  - Evidence: `sed -n 1415,1485p .skilled/bin/bots.cjs` exit 0: chatSend returns refused (4), runFailure (1), waiting (6), completed (0) or awaitingDecision (5); a quarantined line falls through to `return chat.rt.runner.EXIT_CODES.runFailure;` at 1483. EXIT_CODES.recursionGuard (3) is never returned by a chat send.
- **C-18** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/link-bytes-per-row.md:136`: Sibling of L1-1 the lanes missed: the triage says the send fails with `exited 3`. A chat send never exits 3; a recursion-guard failure makes `bots chat` return runFailure (1).
  - Evidence: `sed -n 1415,1485p .skilled/bin/bots.cjs` exit 0: chatSend returns refused (4), runFailure (1), waiting (6), completed (0) or awaitingDecision (5); a quarantined line falls through to `return chat.rt.runner.EXIT_CODES.runFailure;` at 1483. EXIT_CODES.recursionGuard (3) is never returned by a chat send.
- **C-19** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/markdown-and-code-rendering.md:182`: Sibling of L1-1 the lanes missed: the triage says the send is refused as `bots: chat --message exited 3`. A chat send never exits 3; a recursion-guard failure makes `bots chat` return runFailure (1).
  - Evidence: `sed -n 1415,1485p .skilled/bin/bots.cjs` exit 0: chatSend returns refused (4), runFailure (1), waiting (6), completed (0) or awaitingDecision (5); a quarantined line falls through to `return chat.rt.runner.EXIT_CODES.runFailure;` at 1483. EXIT_CODES.recursionGuard (3) is never returned by a chat send.
- **C-2** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/signal-chat-follows-its-history.md:151`: Sibling copy the lanes missed: the failure triage says a drain can exit 3. `bots drain` never returns exit 3; a chat request whose run the recursion guard fails is quarantined and printed as `<request-id> quarantined: recursion-guard-<layer>`. The document's own recursion-guard warning already says a drain never exits 3.
  - Evidence: `rg -n "route.kind === 'retry' && request.source === CHAT_SOURCE|remaining > 0|EXIT_CODES.runFailure;$" .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts .skilled/bin/bots.cjs` exit 0: request-drain.ts:747: a chat request that would retry is quarantined under its own cause; bots.cjs:962-964: drainVerb returns 1 only when requests remain in the watched folder, 0 otherwise; no path in drainVerb returns EXIT_CODES.recursionGuard (3).
- **C-20** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/notice-row.md:158`: Sibling of L1-1 the lanes missed: the triage says the notice row reads `bots: chat --message exited 3: `. A chat send never exits 3; a recursion-guard failure makes `bots chat` return runFailure (1) after appending a failed reply.
  - Evidence: `sed -n 1415,1485p .skilled/bin/bots.cjs` exit 0: chatSend returns refused (4), runFailure (1), waiting (6), completed (0) or awaitingDecision (5); a quarantined line falls through to `return chat.rt.runner.EXIT_CODES.runFailure;` at 1483. EXIT_CODES.recursionGuard (3) is never returned by a chat send.
- **C-21** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/real-window-captures.md:49`: The warning says the recursion guard refuses a run or a chat send and that the refusal exits 3. Only `bots run` returns exit 3; a chat send reports the guard as a failed run with exit 1.
  - Evidence: `sed -n 1415,1485p .skilled/bin/bots.cjs` exit 0: chatSend returns refused (4), runFailure (1), waiting (6), completed (0) or awaitingDecision (5); a quarantined line falls through to `return chat.rt.runner.EXIT_CODES.runFailure;` at 1483. EXIT_CODES.recursionGuard (3) is never returned by a chat send.
- **C-22** P2 literal `.skilled/skills/system-skilled-bots/skilled-bot-status/references/status-and-inbox.md:113`: Sibling of L2-1 the lanes missed: the write summary says `--rebuild` rewrites the status index, but `rebuildIndex` also applies retention after the rename, deleting run folders and closed needs-you item files past their bounds.
  - Evidence: `rg -n "export function rebuildIndex|executeRetention\(plan\)" .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` exit 0: 695:export function rebuildIndex(...) 770: const pruned = executeRetention(plan);
- **C-23** P2 literal `.skilled/skills/system-skilled-bots/skilled-bot-status/SKILL.md:75`: Sibling of L2-1 the lanes missed: the reason given for handing `--rebuild` to the operator names only the index rewrite, but the rebuild also applies retention and can delete run folders and closed needs-you items.
  - Evidence: `rg -n "export function rebuildIndex|executeRetention\(plan\)" .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` exit 0: 695:export function rebuildIndex(...) 770: const pruned = executeRetention(plan);
- **C-24** P2 literal `.skilled/commands/bots/assets/bots-status-presentation.txt:79`: Sibling of L2-1 the lanes missed: the next-step row says `bots status --rebuild` rewrites the status index, leaving out that it applies retention and can delete run folders and closed needs-you items.
  - Evidence: `rg -n "export function rebuildIndex|executeRetention\(plan\)" .skilled/skills/system-skilled-bots/runtime/lib/status-index.ts` exit 0: 695:export function rebuildIndex(...) 770: const pruned = executeRetention(plan);
- **C-25** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-switch-bot.md:93`: Sibling of L2-3 the lanes missed: the citation for the composer taking the keys at start-up points at `update/chat.rs:251`, which is the `Ctrl+F` search branch. The start-up branch that sets `ChatMode::Typing` is at line 322.
  - Evidence: `sed -n 251p;318,322p .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` exit 0: 251: Key::Ctrl('f') => search.typing = true, 318: if state.start_on_chat && !bots.is_empty() { 322: state.chat_view.mode = ChatMode::Typing;
- **C-26** P2 literal `.skilled/commands/bots/assets/bots-run-confirm.yaml:38`: Sibling of L1-3 the lanes missed: the key input says the CLI accepts `--event-id` in its place, but this route has no event id input and always runs `--key {key}`, so a request that gives only an event id cannot be passed through, and putting the id in `key` gives a dedupe key without the `<source>:` prefix `--event-id` would derive.
  - Evidence: `rg -n "event-id|--key \{key\}" .skilled/commands/bots/assets` exit 0: the only enqueue step runs `bots.cjs enqueue {bot_id} --source {source} --key {key}`; the route has no event_id input.
- **C-27** P2 literal `.skilled/commands/bots/assets/bots-run-presentation.txt:20`: Sibling of L1-3 the lanes missed: the input table says the CLI accepts `--event-id` in place of `--key`, but the run route has no event id input and always passes `--key {key}`.
  - Evidence: `rg -n "event-id|--key \{key\}" .skilled/commands/bots/assets` exit 0: the only enqueue step runs `bots.cjs enqueue {bot_id} --source {source} --key {key}`; the route has no event_id input.
- **C-28** P2 literal `.skilled/skills/system-skilled-bots/INSTALL-GUIDE.md:508`: Sibling of L1-4 the lanes missed: the config table says that with `worktreeSharedPaths` absent the launcher's own list applies, but `resolveSharedPaths` reads `SPECKIT_WORKTREE_SHARED_PATHS` before the launcher's default.
  - Evidence: `sed -n 263,275p .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts` exit 0: config.worktreeSharedPaths, else env SPECKIT_WORKTREE_SHARED_PATHS, else launcherSharedPaths(...)
- **C-3** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/slack-chat-follows-its-history.md:165`: Sibling copy the lanes missed: the failure triage says a drain can exit 3. `bots drain` never returns exit 3; a chat request whose run the recursion guard fails is quarantined and printed as `<request-id> quarantined: recursion-guard-<layer>`. The document's own recursion-guard warning already says a drain never exits 3.
  - Evidence: `rg -n "route.kind === 'retry' && request.source === CHAT_SOURCE|remaining > 0|EXIT_CODES.runFailure;$" .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts .skilled/bin/bots.cjs` exit 0: request-drain.ts:747: a chat request that would retry is quarantined under its own cause; bots.cjs:962-964: drainVerb returns 1 only when requests remain in the watched folder, 0 otherwise; no path in drainVerb returns EXIT_CODES.recursionGuard (3).
- **C-4** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/telegram-chat-follows-its-history.md:151`: Sibling copy the lanes missed: the failure triage says a drain can exit 3. `bots drain` never returns exit 3; a chat request whose run the recursion guard fails is quarantined and printed as `<request-id> quarantined: recursion-guard-<layer>`. The document's own recursion-guard warning already says a drain never exits 3.
  - Evidence: `rg -n "route.kind === 'retry' && request.source === CHAT_SOURCE|remaining > 0|EXIT_CODES.runFailure;$" .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts .skilled/bin/bots.cjs` exit 0: request-drain.ts:747: a chat request that would retry is quarantined under its own cause; bots.cjs:962-964: drainVerb returns 1 only when requests remain in the watched folder, 0 otherwise; no path in drainVerb returns EXIT_CODES.recursionGuard (3).
- **C-5** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/whatsapp-chat-follows-its-history.md:151`: Sibling copy the lanes missed: the failure triage says a drain can exit 3. `bots drain` never returns exit 3; a chat request whose run the recursion guard fails is quarantined and printed as `<request-id> quarantined: recursion-guard-<layer>`. The document's own recursion-guard warning already says a drain never exits 3.
  - Evidence: `rg -n "route.kind === 'retry' && request.source === CHAT_SOURCE|remaining > 0|EXIT_CODES.runFailure;$" .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts .skilled/bin/bots.cjs` exit 0: request-drain.ts:747: a chat request that would retry is quarantined under its own cause; bots.cjs:962-964: drainVerb returns 1 only when requests remain in the watched folder, 0 otherwise; no path in drainVerb returns EXIT_CODES.recursionGuard (3).
- **C-6** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-delete-and-prune.md:140`: The Skip condition names a recursion-guard refusal with exit 3, but this scenario never calls `bots run`: its commands are `bots chat`, `bots drain` and `bots enqueue`, and neither a chat send nor a drain returns exit 3 (a failed chat send exits 1; a drain exits 0, or 1 when requests remain).
  - Evidence: `rg -c "(p?bots|BOTS_CLI\"?) run\b" .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-delete-and-prune.md` exit 1: no match: the scenario never calls bots run; bots.cjs chatSend and drainVerb never return EXIT_CODES.recursionGuard
- **C-7** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-list-and-search.md:135`: The Skip condition names a recursion-guard refusal with exit 3, but this scenario never calls `bots run`: its commands are `bots chat`, `bots drain` and `bots enqueue`, and neither a chat send nor a drain returns exit 3 (a failed chat send exits 1; a drain exits 0, or 1 when requests remain).
  - Evidence: `rg -c "(p?bots|BOTS_CLI\"?) run\b" .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-list-and-search.md` exit 1: no match: the scenario never calls bots run; bots.cjs chatSend and drainVerb never return EXIT_CODES.recursionGuard
- **C-8** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-reset-keeps-memory.md:167`: The Skip condition names a recursion-guard refusal with exit 3, but this scenario never calls `bots run`: its commands are `bots chat`, `bots drain` and `bots enqueue`, and neither a chat send nor a drain returns exit 3 (a failed chat send exits 1; a drain exits 0, or 1 when requests remain).
  - Evidence: `rg -c "(p?bots|BOTS_CLI\"?) run\b" .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-reset-keeps-memory.md` exit 1: no match: the scenario never calls bots run; bots.cjs chatSend and drainVerb never return EXIT_CODES.recursionGuard
- **C-9** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/queued-message-sees-reply-ahead.md:179`: The Skip condition names a recursion-guard refusal with exit 3, but this scenario never calls `bots run`: its commands are `bots chat`, `bots drain` and `bots enqueue`, and neither a chat send nor a drain returns exit 3 (a failed chat send exits 1; a drain exits 0, or 1 when requests remain).
  - Evidence: `rg -c "(p?bots|BOTS_CLI\"?) run\b" .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/queued-message-sees-reply-ahead.md` exit 1: no match: the scenario never calls bots run; bots.cjs chatSend and drainVerb never return EXIT_CODES.recursionGuard
- **L1-3** P2 judgment `.skilled/commands/bots/assets/bots-run-auto.yaml:36`: The input note says `--event-id` may replace `--key`, but the route has no event_id input and its only enqueue step always runs `--key {key}`. A request that supplies only an event id cannot be resolved. If the id is put into `key`, the CLI receives a literal key and uses `evt-1`, not the `webhook:evt-1` it derives from `--event-id`, so the dedupe key differs from the documented form.
  - Evidence: `rg -n "event-id|--key \{key\}|deriveIdempotencyKey" .skilled/commands/bots/assets/bots-run-auto.yaml .skilled/commands/bots/assets/bots-run-presentation.txt .skilled/skills/system-skilled-bots/runtime...` exit 0: ...esult<string> { .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:148: if (typeof input.eventId === 'string' && input.eventId.trim() !== '') { .skilled/skills/system-skilled-bots/runtime/lib/request-record.ts:149: return { ok: true, value: `${input.source}:${input.eventId.trim()}` };
  - Critic override: severity P1 to P2. Confirmed against bots-run-auto.yaml:36,51 and request-record.ts:146-150, but the note is literally true of the CLI and the route still works with --key, so the harm is a lost event-id option, not a wrong outcome: P2. A literal fix is in the top-level `fixes` array.
- **L1-4** P2 judgment `.skilled/skills/system-skilled-bots/feature-catalog/runs/worktree-isolation.md:24`: The doc says a bot worktree gets the launcher's shared paths or the repository's `worktreeSharedPaths`. The runtime also honors `SPECKIT_WORKTREE_SHARED_PATHS`, with precedence `worktreeSharedPaths` in `bots/config.json`, then the environment variable, then the launcher's default. A run with the variable set and no config links paths the doc does not name.
  - Evidence: `rg -n "launcher's shared paths|SPECKIT_WORKTREE_SHARED_PATHS|worktreeSharedPaths" .skilled/skills/system-skilled-bots/feature-catalog/runs/worktree-isolation.md .skilled/skills/system-skilled-bots/run...` exit 0: ...s` .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:246: * in `bots/config.json`, else `SPECKIT_WORKTREE_SHARED_PATHS`, else the .skilled/skills/system-skilled-bots/runtime/lib/isolation.ts:265: if (input.config.worktreeSharedPaths !== undefined) { raw = input.config.worktreeSharedPaths;
- **L2-2** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/live-bot-multi-turn-markdown.md:116`: The block-cap citation names the wrong constant. `conversation.ts:36` is `CHAT_SOURCE`; the 8,000-character cap is `TRANSCRIPT_MAX_CHARS` at line 42, while the 40-message cap is line 39. A reader checking the 8,000-character claim at line 36 lands on an unrelated constant.
  - Evidence: `rg -n "CHAT_SOURCE|TRANSCRIPT_MAX_MESSAGES|TRANSCRIPT_MAX_CHARS" .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` exit 0: 36:export const CHAT_SOURCE = 'chat'; 39:export const TRANSCRIPT_MAX_MESSAGES = 40; 42:export const TRANSCRIPT_MAX_CHARS = 8_000;
- **L2-3** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/startup-chat-first.md:164`: Both inline anchors are stale. `state/mod.rs:459` is the `Remote::pane_state` row-count branch, not the start-up state; `start_state` is at line 549. `update/chat.rs:251` is the `Ctrl+F` search branch; the start-up branch that sets `ChatMode::Typing` is at line 322.
  - Evidence: `rg -n "pub fn start_state|start_on_chat && !bots.is_empty" .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` exit 0: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/mod.rs:549:pub fn start_state(checkout: Option<String>) -> State { .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:318: if state.start_on_chat && !bots.is_empty() {
- **L3-1** P2 literal `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/README.md:74`: The summary says the body at the 24x8 floor "keeps three rows", but the test it summarises asserts a six-row body at 24x8 (`(24, 8, 6)`) and `state.body_rows() == height - 2`, which is four text rows. The layout and terminal-screen references also say the floor keeps six body rows, four of them text rows.
  - Evidence: `grep -n "24, 8, 6" -A 8 .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes.rs` exit 0: ..., 0, cols, rows)); 568- assert_eq!( 569- b.body, 570- Rect::new(0, 1, cols, height), 571- "the body at {cols}x{rows}" 572- ); 574- let state = base(cols, rows, Tab::Activity); 575- assert_eq!( 576- state.body_rows(), 577- usize::from(height - 2), 578- "the state's body rows at {cols}x{rows}" 579- );
- **L3-2** P2 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:79`: The runner row says the exit codes re-exported from `run-context.ts` are "0 to 5", but `run-context.ts` defines exit 6 (`waiting: 6`), and the very next row in the same table says the exit codes are 0 to 6. The 0-to-5 range is stale now that a chat message that waits for a free bot has its own code.
  - Evidence: `grep -n "waiting: 6" .skilled/skills/system-skilled-bots/runtime/lib/run-context.ts` exit 0: 47: waiting: 6,

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

None.

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

### refuted

- **L1-2** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-reset-keeps-memory.md:174`: The failure triage says a drain can exit 3. `bots drain` never returns `EXIT_CODES.recursionGuard` (3): `drainVerb` returns 0, or 1 for a failed run or requests left in the watched folder, and 4 for a refusal. The document's warning already says a drain reports a recursion-guard run as a failed run, never as exit 3. [D1, L1]
  - Evidence: `rg -n "Exit 3 on a drain|request\(s\) remain|EXIT_CODES.runFailure" .skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-reset-keeps-memory.md .skilled/bin/bots.cjs` exit 0: ...eps-memory.md:174:4. Exit 3 on a drain: the recursion guard fired. Start the block from a clean shell. .skilled/bin/bots.cjs:963: process.stderr.write(`bots: ${remaining} request(s) remain in the watched folder for the next pass\n`); .skilled/bin/bots.cjs:964: return rt.runner.EXIT_CODES.runFailure;
  - Critic override: refuted, lane severity P2. The issue (a drain never exits 3) holds, but the fix text is false: it says a failed drain exits 1. This scenario drains chat requests, and request-drain.ts:747 quarantines a chat request whose run would retry, so the drain prints `<id> quarantined: recursion-guard-<layer>` and bots.cjs drainVerb returns 0 unless a request remains (bots.cjs:962-965). Superseded by C-1, which carries a correct fix ...

## Probes awaiting the critic

None.

## Files no lane reviewed

- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/chat-mockups.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/answer_flow/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/common/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/gallery/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes/README.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/cron-untranslatable/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/delivery-channel-unknown/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/duplicate-id/bots/nightly-digest-copy/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/duplicate-id/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/empty-body/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/isolation-invalid/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/isolation-undeclared/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/missing-id/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/missing-trigger/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/no-identity/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/posture-unhonorable/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/reserved-id/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-check-without-outcome/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-until-shell-metacharacters/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-clean/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-over-budget/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-too-large/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/skills-unknown/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/unknown-executor-kind/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/unknown-trigger-kind/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-clean/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-clean/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-duplicate-id/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-duplicate-id/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-event-source-unknown/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-event-source-unknown/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-file-invalid/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-file-invalid/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-needs-cycle/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-needs-cycle/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-needs-unknown/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-needs-unknown/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-step-bot-unknown/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-step-bot-unknown/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-step-precheck-mismatch/bots/review/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/workflow-step-precheck-mismatch/bots/triage/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/worktree-shared-paths-unresolved/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/THIRD-PARTY-NOTICES.md`
- `README.md`

