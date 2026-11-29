# Alignment report: topic system-skilled-bots

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic system-skilled-bots`
- Commits: `bbf034512c4e204ee49940a8f89bf93f3439780c` to `bbf034512c4e204ee49940a8f89bf93f3439780c`, 0 first-parent commits
- Files: 208, of which 0 uncommitted or untracked
- Owners: 5
- Findings: 9 (P0 0, P1 2, P2 7), 7 literal, 0 inferred, 0 outside the scope; 0 more overturned by the critic and not counted
- Open findings: 5 (4 handed off, 0 rebutted)
- Lanes: L1, L2, L3, L4
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| D1 | Docs match the topic's current code | yes | 208 | lens only |
| D2 | Topic checks pass | yes | 0 | 3 |

## Battery

pass 3, fail 0, cannot run 0, not applicable 0

Grading: topic checks from topics.json; a doc-alignment run has no change-scoped battery.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| pass | P1 | no | `D2-skill-package` | 0 | 423 |
| pass | P1 | no | `D2-feature-catalog` | 0 | 1401 |
| pass | P1 | no | `D2-manual-testing-playbook` | 0 | 122 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **C1** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/foundations/state-layout.md:24`: The identity-folder enumeration names ten things and omits seven folders that `identityStatePaths` and its siblings actually create under the identity base: `routines/`, `memory/`, `secrets/`, `proposals/`, `conversations/`, `deliveries/` and `agent-logs/`. A reader of the state-layout feature doc cannot find where a bot's memory, the vault, a skill proposal, a conversation or a routine state file...
  - Evidence: `rg -n "join\(base, '" .skilled/skills/system-skilled-bots/runtime/lib/state-root.ts; rg -n "base, 'deliveries'|base, 'slots'|base, 'agent-logs'" .skilled/skills/system-skilled-bots/runtime/lib/state-r...` exit 0: ...ePaths(stateRoot, identity).base, 'deliveries'); 318: return join(identityStatePaths(stateRoot, identity).base, 'slots', `${segmentOrThrow('bot-id', botId)}.${scheduleIndex}.json`); 336: return join(identityStatePaths(stateRoot, identity).base, 'agent-logs', `${segmentOrThrow('label', label)}.log`);
- **C2** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/activity/activity-report.md:39`: The group-source table says `done` is "A run record with no exit class", which overlaps the `stopped` row directly below it ("A run record whose refusal carries no exit class"). `runGroup` sends a record with a refusal and no exit class to `stopped` and only a record with no refusal and no exit class to `done`, so as written the table puts one record in two groups and a reader implementing from it...
  - Evidence: `sed -n '146,152p' .skilled/skills/system-skilled-bots/runtime/lib/activity.ts` exit 0: ...): ActivityGroupId | null { if (summary.exitReason === 'awaiting-decision') return null; const refusal = summary.refusalCause ?? null; const exitClass = summary.exitClass ?? null; if (refusal !== null) return exitClass === null ? 'stopped' : 'failed'; return exitClass === null ? 'done' : 'failed'; }
- **L1-1** P2 judgment `.skilled/crates/bots-tui/design/mockups.md:50`: The state index still lists state 4 as "Shell, Chat tab, placeholder" and the frame at line 311 still draws "The chat pane lands with phase 010 (`bots chat <id>`). This tab holds no state until then." The chat pane has landed: the crate draws a real Chat tab (13 states in design/chat-mockups.md), and tests/panes/chat.rs asserts the body draws no placeholder ("the body draws no placeholder at {cols... [handed off]
  - Disposition: the crate mockups.md frame must stay byte-equal to its spec-folder source, which the CI design guard diffs and this phase keeps unchanged, so 015 changes the frame and its source together
  - Evidence: `rg -n "placeholder" .skilled/crates/bots-tui/tests/panes/chat.rs .skilled/crates/bots-tui/design/mockups.md` exit 0: ...line naming phase 010, no state | .skilled/crates/bots-tui/design/mockups.md:311:### Shell, Chat tab, placeholder .skilled/crates/bots-tui/design/mockups.md:321: The chat pane lands with phase 010 (`bots chat <id>`). .skilled/crates/bots-tui/design/mockups.md:322: This tab holds no state until then.
- **L2-1** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/conversations/bot-conversations.md:38`: The doc says an address with nothing after it is refused as an empty message, which conflates two distinct refusals. `parseAddress` returns `message-empty` only for text that trims to nothing (conversation.ts:422); an `@<bot-id>` with no text after it returns the separate reason `address-without-message` with detail `@<token>` (conversation.ts:428), and the CLI prints `bots: chat needs a message a...
  - Evidence: `rg -n "address-without-message|message-empty" .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts .skilled/bin/bots.cjs` exit 0: ...time/lib/conversation.ts:428: if (rest.trim() === '') return { ok: false, reason: 'address-without-message', detail: `@${token}` }; .skilled/bin/bots.cjs:876: if (prepared.reason === 'address-without-message') { .skilled/bin/bots.cjs:877: const line = `chat needs a message after ${prepared.detail}`;

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

None.

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

None.

## Probes awaiting the critic

None.

## Files no lane reviewed

None.

