# Alignment report: topic system-skilled-bots

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic system-skilled-bots`
- Commits: `2500a887047609ce88afd215f8043aaf16637e56` to `2500a887047609ce88afd215f8043aaf16637e56`, 0 first-parent commits
- Files: 206, of which 65 uncommitted or untracked
- Owners: 5
- Findings: 14 (P0 0, P1 6, P2 8), 9 literal, 0 inferred, 0 outside the scope; 0 more overturned by the critic and not counted
- Open findings: 7 (6 handed off, 1 rebutted)
- Lanes: L1, L2, L3, L4
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| D1 | Docs match the topic's current code | yes | 206 | lens only |
| D2 | Topic checks pass | yes | 0 | 3 |

## Battery

pass 3, fail 0, cannot run 0, not applicable 0

Grading: topic checks from topics.json; a doc-alignment run has no change-scoped battery.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| pass | P1 | no | `D2-skill-package` | 0 | 403 |
| pass | P1 | no | `D2-feature-catalog` | 0 | 1369 |
| pass | P1 | no | `D2-manual-testing-playbook` | 0 | 264 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **L1-1** P1 literal `.skilled/commands/README.txt:141`: The Run row says the command can "link a chat on Telegram, Slack, Signal, WhatsApp or the terminal". `bots channel link` accepts only telegram, slack, signal and whatsapp; `terminal` is a listen-only transport, so `bots channel link terminal` exits 2 with "channel link takes telegram, slack, signal, whatsapp".
  - Evidence: `node .skilled/bin/bots.cjs channel link terminal; echo exit=$?` exit 2: bots: channel link takes telegram, slack, signal, whatsapp exit=2
- **L1-2** P1 judgment `.skilled/crates/bots-tui/design/mockups.md:321`: The "Shell, Chat tab, placeholder" frame (state 4 in the index at line 50, frame at lines 311-386) says "The chat pane lands with phase 010 (`bots chat <id>`). This tab holds no state until then." The Chat tab now draws the transcript: tests/panes/chat.rs asserts the body contains no "phase 010", and chat-mockups.md documents the 13 real chat states. The doc's claim that every frame is a state the... [handed off]
  - Disposition: the crate mockups.md frame must stay byte-equal to its spec-folder source, which the CI design guard diffs and this phase keeps unchanged, so 015 changes the frame and its source together
  - Evidence: `rg -n "phase 010" .skilled/crates/bots-tui/src .skilled/crates/bots-tui/tests` exit 0: .skilled/crates/bots-tui/tests/panes/chat.rs:28: !body.contains("phase 010"),
- **L2-3** P1 judgment `.skilled/skills/system-skilled-bots/feature-catalog/requests/queue-drain.md:30`: The retry rule is stated for every run failure, but a chat request is never retried: `request-drain.ts:275` rewrites a `retry` route into a quarantine under the last cause when `request.source === CHAT_SOURCE` ('chat', conversation.ts:32), before the retry-bound check. A failed chat run is therefore quarantined at once, and the doc's 'Two failures skip the retry' undercounts the cases that skip it...
  - Evidence: `grep -n "request.source === CHAT_SOURCE" .skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` exit 0: 275: if (route.kind === 'retry' && request.source === CHAT_SOURCE) route = { kind: 'quarantine', reason: lastCause(outcome), detail: null };
- **L4-1** P1 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:69`: The `runner.ts` row states the run order as "approval, disable switch, needs-you hold, lease, pause switch, precheck, posture, secret check, dispatch, result". The code runs two more steps: the completed switch (alongside the disable switch) and the skills resolution between the secret check and dispatch. `runner.ts:6` states the order as "approval, disable and completed switches, needs-you hold, ... [handed off]
  - Disposition: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the runner row's run order lacks the completed switch and the skills step
  - Evidence: `sed -n '1,12p' .skilled/skills/system-skilled-bots/runtime/lib/runner.ts` exit 0: // Runs one bot once, in a fixed order: approval, disable and completed switches, needs-you // hold, lease, pause switch, precheck, posture, secret check, skills, dispatch, result.
- **L4-2** P1 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:74`: The `delivery.ts` row says "The one channel is `desktop`, sent through `osascript`." The code declares five channels, `desktop`, `telegram`, `slack`, `signal` and `whatsapp`, and the four chat channels are not sent from this module at all: each chat target becomes one entry on the durable send queue that `request-drain.ts` sends. The doc's own playbook scenarios (`worktree-and-delivery/desktop-del... [handed off]
  - Disposition: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the delivery row still says desktop is the one channel
  - Evidence: `rg -n 'DELIVERY_CHANNELS' -A 10 .skilled/skills/system-skilled-bots/runtime/lib/delivery.ts` exit 0: ...st DELIVERY_CHANNELS = ['desktop', 'telegram', 'slack', 'signal', 'whatsapp'] as const; 54:export const CHAT_CHANNELS = ['telegram', 'slack', 'signal', 'whatsapp'] as const; // The four chat channels never send from here. A chat target becomes one entry on the durable send queue that its drain sends
- **L4-3** P1 judgment `.skilled/skills/system-skilled-bots/runtime/lib/README.md:47`: The §3 FILES table claims to be the folder's file inventory but lists 48 of the 50 modules. `apps.ts` (per-bot apps: the only reader of the checkout's connector config and the only writer of a run's filtered UTCP copy, source of the `apps-unknown-server`, `apps-unenforceable` and `apps-refused` refusals) and `contract.ts` (the payload contract number the four read verbs and `bots ui` share) have n... [handed off]
  - Disposition: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the FILES table and topology have no apps.ts or contract.ts row
  - Evidence: `node -e 'const fs=require("fs");const md=fs.readFileSync("README.md","utf8");const listed=new Set([...md.matchAll(/^\| `([a-z0-9-]+\.ts)`/gm)].map(m=>m[1]));const files=fs.readdirSync(".").filter(f=>f...` exit 0: listed 48 files 51 present but unlisted: [ 'apps.ts', 'better-sqlite3.d.ts', 'contract.ts' ]
- **C-1** P2 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md:194`: The hub-routing summary table under §7 has no header row. Line 194 is a bare separator `----|--------|------|` with no leading pipe and no `| Scenario | Prompt | Gold |` line above it, so the eight rows at 195-202 render as plain text instead of a table. A scan of all 206 in-scope docs for a separator line whose predecessor is not a table row finds this one line and no other, so it is the corpus's...
  - Evidence: `awk 'NR>=193 && NR<=196 {printf "%d: %s\n", NR, $0}' .skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` exit 0: 193: 194: ----|--------|------| 195: | BOT-001 | `author a bot that summarizes open pull requests every morning` | author | 196: | BOT-002 | `run the bot nightly-digest now` | run |
- **C-2** P2 judgment `.skilled/skills/system-skilled-bots/bots-schedule/references/schedule-lifecycle.md:38`: The `bots enable <id>` row says the verb "Lifts a disable and approves the bot's current `BOT.md` and `bots/config.json`". The verb also clears the `completed` switch (bots.cjs:2207-2213), and that clear is the only way to reopen a bot a routine's until check completed: `runner.ts:1196` refuses every later run `routine-completed` with exit 4, and `feature-catalog/routines/routine-layer.md` names n...
  - Evidence: `grep -n "clearSwitch(stateRoot, identity, parsed.id, 'completed')" .skilled/bin/bots.cjs; grep -n "routine-completed" .skilled/skills/system-skilled-bots/runtime/lib/runner.ts` exit 0: 2208: const cleared = switches.clearSwitch(stateRoot, identity, parsed.id, 'completed'); 1197: return refusalRecord(context.stateRoot, seed, 'routine-completed', null, null, null);
- **L1-3** P2 literal `.skilled/crates/bots-tui/design/chat-mockups.md:15`: The intro says "The frames replace the one placeholder frame the screen draws today." The screen no longer draws a placeholder: the Chat tab draws the transcript, and tests/panes/chat.rs asserts the body holds no placeholder. [handed off]
  - Disposition: the crate chat-mockups.md must stay byte-equal to its spec-folder source, which the CI design guard diffs and this phase keeps unchanged, so 015 changes the fixture and its source together
  - Evidence: `rg -n "placeholder" .skilled/crates/bots-tui/src .skilled/crates/bots-tui/tests` exit 0: .skilled/crates/bots-tui/tests/panes/chat.rs:29: "the body draws no placeholder at {cols}x{rows}: {body}"
- **L1-4** P2 literal `.skilled/crates/bots-tui/README.md:177`: The EXIT CODES table lists 0, 1, 101 and 128+N but omits 2, which the binary returns for a usage error: `main_with` returns 2 when `parse_args` fails, so a direct run with an unknown option or a missing `--repo`/`--skilled-tree` exits 2.
  - Evidence: `rg -n "Err\(message\) =>|^ 2$" .skilled/crates/bots-tui/src/lib.rs` exit 0: 155: Err(message) => { 160: 2
- **L2-1** P2 literal `.skilled/skills/system-skilled-bots/bots-status/references/status-and-inbox.md:68`: The doc says a cron start whose expression the phrase table cannot render reads 'its own expression'. `describeStart` returns null for such a cron (routine.ts:164, 175, 200) and `routinesVerb` prints `row.starts[0].summary ?? '-'` (bots.cjs:1902), so the start column prints `-`, not the expression. `feature-catalog/routines/routine-layer.md` already states the correct behavior ('a cron the table c...
  - Evidence: `grep -n "summary ?? '-'" .skilled/bin/bots.cjs; grep -n "return null;" .skilled/skills/system-skilled-bots/runtime/lib/routine.ts | tail -2` exit 0: 1902: const fields = [row.botId, row.starts[0].summary ?? '-', row.does, row.until ?? '-', row.untilMetAt ?? '-', row.switch, `streak ${row.failureStreak}`]; 175: if (fields.length !== 5) return null; 200: return null;
- **L2-2** P2 literal `.skilled/skills/system-skilled-bots/bots-run/references/run-queue-and-answer.md:51`: The order is reversed. `remember --list` writes the path line with its entry and byte counts first (bots.cjs:1014) and then one tab-separated row per entry (bots.cjs:1015), so the path is not printed after the entries. `feature-catalog/memory/bot-memory.md` states the correct order.
  - Evidence: `grep -n "of \${limits.entries} entries\|for (const entry of read.entries)" .skilled/bin/bots.cjs` exit 0: 1014: process.stdout.write(`bots: ${path} (${read.entries.length} of ${limits.entries} entries, ${read.byteCount} of ${limits.bytes} bytes${skipped})\n`); 1015: for (const entry of read.entries) {
- **L2-4** P2 judgment `.skilled/skills/sk-git/assets/worktree-checklist.md:57`: The decision guide says a detached experiment gets no number, but `create-detached` allocates from the `worktrees` counter (`allocate_number worktrees`, worktree-naming.sh:449) and creates `.worktrees/<NNN>-detached-<slug>` (line 450), so it does consume a number; the doc's own Option C `cd` line shows the `NNN`. [rebutted]
  - Disposition: the file is an sk-git asset that no bots doc names, and this phase writes only the bots docs its spec lists, so the finding is outside the phase scope
  - Evidence: `grep -n "allocate_number worktrees" .skilled/skills/sk-git/scripts/worktree-naming.sh; grep -n 'dir="\$wtbase/\$nnn-detached-\$slug"' .skilled/skills/sk-git/scripts/worktree-naming.sh` exit 0: 412: nnn="$(allocate_number worktrees)" || return 1 449: nnn="$(allocate_number worktrees)" || return 1 450: dir="$wtbase/$nnn-detached-$slug"
- **L4-4** P2 literal `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15`: The opening sentence gives the module count as 32. The folder holds 50 TypeScript modules (51 `.ts` files including the `better-sqlite3.d.ts` declaration), so the count is stale by 18. [handed off]
  - Disposition: runtime/lib/README.md is the code root's own README and this phase writes nothing under runtime/lib/, so 015 fixes it: the overview still counts 32 modules
  - Evidence: `cd .skilled/skills/system-skilled-bots/runtime/lib && ls *.ts | grep -v '\.d\.ts$' | wc -l` exit 0: 50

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

