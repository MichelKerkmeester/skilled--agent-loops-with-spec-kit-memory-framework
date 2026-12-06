# Alignment report: topic system-skilled-bots

Report-only run: every check ran in its read-only form, and this command writes only into its run folder.

## Scope

- Kind: topic, file set doc-set
- Target: `topic system-skilled-bots`
- Commits: `744bb64dcea268a4f6c9dfc77b7517477274f8c5` to `744bb64dcea268a4f6c9dfc77b7517477274f8c5`, 0 first-parent commits
- Files: 350, of which 1 uncommitted or untracked
- Owners: 4
- Findings: 33 (P0 0, P1 7, P2 26), 24 literal, 0 inferred, 0 outside the scope; 0 more overturned by the critic and not counted
- Open findings: 33 (0 handed off, 0 rebutted)
- Lanes: L1, L2, L3
- Fix plan: [fix-plan.md](fix-plan.md)

## Surfaces

| Surface | Title | Fired | Files | Checks |
|---|---|---|---|---|
| D1 | Docs match the topic's current code | yes | 350 | lens only |
| D2 | Topic checks pass | yes | 0 | 3 |

## Battery

pass 3, fail 0, cannot run 0, not applicable 0

Grading: topic checks from topics.json; a doc-alignment run has no change-scoped battery.

Failures are not compared against the scope's start point in this version, so a failing row may be debt that predates the scope. Re-running a check at the start point needs a second checkout, which a report-only run does not create.

| Status | Severity | CI-gated | Check | Exit | ms |
|---|---|---|---|---|---|
| pass | P1 | no | `D2-skill-package` | 0 | 955 |
| pass | P1 | no | `D2-feature-catalog` | 0 | 2055 |
| pass | P1 | no | `D2-manual-testing-playbook` | 0 | 402 |

## Checks that could not run

None.

## Findings by surface

### D1 Docs match the topic's current code

- **L1-1** P1 literal `.skilled/skills/system-skilled-bots/feature-catalog/definition/bot-definition-contract.md:30`: The doc states the routine block's key set is closed at five and omits `continue`. The parser's key list is six: `what`, `starts`, `does`, `until`, `until_check` and `continue`, where `continue` takes a whole number 1 to 10, is refused `routine-field-invalid` outside that range, and needs an `until_check` beside it or is refused `routine-continue-without-check`. An author reading this contract in ...
  - Evidence: `rg -n "ROUTINE_KEYS = |routine-continue-without-check|continue: expected an integer" .skilled/skills/system-skilled-bots/runtime/lib/routine.ts` exit 0: ...til', 'until_check', 'continue'] as const; 159: return { ok: false, reason: 'routine-field-invalid', detail: `continue: expected an integer from 1 to ${CONTINUE_MAX}` }; 162: return { ok: false, reason: 'routine-continue-without-check', detail: 'routine.continue needs the until_check it waits on' };
- **L1-2** P1 literal `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:520`: The catalog's routine section says a routine block carries five keys and leaves out `continue`. The runtime's `ROUTINE_KEYS` holds six, and the same catalog describes `continue` elsewhere (line 284, "`continue` in a routine runs to its count"), so the key list contradicts both the code and the catalog's own run-control section.
  - Evidence: `rg -n "ROUTINE_KEYS = " .skilled/skills/system-skilled-bots/runtime/lib/routine.ts` exit 0: 22:export const ROUTINE_KEYS = ['what', 'starts', 'does', 'until', 'until_check', 'continue'] as const;
- **L1-3** P1 literal `.skilled/skills/system-skilled-bots/feature-catalog/routines/routine-layer.md:26`: The routine-layer reference claims to give the routine block in full and says it carries five keys, omitting `continue`. The code accepts six keys, so a reader of this page never learns that `continue` (1..10, needing `until_check`) exists, and how two or more continuations are refused.
  - Evidence: `rg -n "ROUTINE_KEYS = |CONTINUE_MAX" .skilled/skills/system-skilled-bots/runtime/lib/routine.ts` exit 0: 22:export const ROUTINE_KEYS = ['what', 'starts', 'does', 'until', 'until_check', 'continue'] as const; 25:export const CONTINUE_MAX = 10;
- **L2-1** P1 literal `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/themes-and-theme-list.md:124`: The scenario pins the exact second stderr line but quotes a crate usage string two flags short. `bots-ui` prints `[--bell] [--bell-failed] [--no-mouse] [--no-motion]`, so a correct run grades FAIL against the quoted text.
  - Evidence: `rg -n "usage: bots-ui" .skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` exit 0: 575: "usage: bots-ui --repo <path> --skilled-tree <path> [--mono] [--ascii] [--bell] [--bell-failed] [--no-mouse] [--no-motion] [--theme system|dark|light|mono] | --version"
- **L3-1** P1 literal `.skilled/skills/system-spec-kit/runtime/ENV-REFERENCE.md:101`: The NO_COLOR row says `bots ui` passes `--mono` to "the screen binary, which reads no environment variable of its own". The bots-ui binary reads six environment variables itself and turns mono on from them: `src/main.rs` reads NO_COLOR, TERM, COLORTERM, TERM_PROGRAM, BOTS_NO_BG_QUERY and BOTS_NO_MOTION, and `src/lib.rs` `env_mono()` draws mono when NO_COLOR is non-empty or TERM is `dumb`, so a dir...
  - Evidence: `cd .skilled/skills/system-skilled-bots/runtime/bots-tui && grep -n 'var_os("' src/main.rs` exit 0: ...lor = std::env::var_os("NO_COLOR"); 10: let term = std::env::var_os("TERM"); 11: let colorterm = std::env::var_os("COLORTERM"); 12: let term_program = std::env::var_os("TERM_PROGRAM"); 13: let no_bg_query = std::env::var_os("BOTS_NO_BG_QUERY"); 14: let no_motion = std::env::var_os("BOTS_NO_MOTION");
- **C1** P2 literal `.skilled/skills/system-skilled-bots/ARCHITECTURE.md:729`: The screen's command-menu paragraph names five operator verbs, `run`, `pause`, `resume`, `enable` and `disable`, and leaves out `stop`. The crate's `Verb` enum holds six, `Verb::Stop` documented as ending the bot's run in flight and pushed into the menu by `palette_listed`, so a reader of this architecture line never learns the menu can end a live run. `USER-GUIDE.md:1301` already names all six, s...
  - Evidence: `cd .skilled/skills/system-skilled-bots/runtime/bots-tui && grep -n 'Verb::Stop,' src/state/palette.rs && grep -ci 'the six operator verbs' src/state/messages.rs` exit 0: 134: Verb::Stop, 1
- **C2** P2 judgment `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md:326`: The menu section states `The five verbs are listed when the opening tab names a bot`, repeats the count twice more (`The Chat tab lists the five verbs, then `print` as the sixth entry` and `draws a confirm line for the five verbs`), and the entry table above it carries rows only for `run`, `pause`, `resume`, `enable` and `disable`. The crate binds six: `Verb` holds `Run, Stop, Pause, Resume, Enabl...
  - Evidence: `cd .skilled/skills/system-skilled-bots/runtime/bots-tui && sed -n '131,140p' src/state/palette.rs` exit 0: if let Some(bot) = &bot { for verb in [ Verb::Run, Verb::Stop, Verb::Pause, Verb::Resume, Verb::Enable, Verb::Disable, ] {
- **C3** P2 literal `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/README.md:59`: The prose says `mod.rs` declares the nine modules and that `status` is the one public module with the other eight private. `src/state/mod.rs` declares ten: `attention`, `chat`, `context`, `help`, `identity`, `messages`, `overlay`, `palette`, `rows` and `pub mod status`, so nine are private. The KEY FILES table repeats the omission, because it has no `attention.rs` row at all, so the folder's inven...
  - Evidence: `cd .skilled/skills/system-skilled-bots/runtime/bots-tui && grep -c '^mod \|^pub mod ' src/state/mod.rs && ls src/state/*.rs | wc -l && grep -c 'attention.rs' src/state/README.md` exit 0: 10 11 0
- **C4** P2 judgment `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/README.md:20`: `src/text/draft.rs` is a shipped module, declared as `pub mod draft;` in `text/mod.rs` and described there as the draft's rows, its caret and the paste chips it stands in for, but this folder guide never names it: not in the section 1 enumeration of `mod.rs`, `age.rs`, `markdown.rs` and `highlight.rs`, not in the DIRECTORY TREE, and not in the KEY FILES table. A reader of the folder guide cannot f...
  - Evidence: `cd .skilled/skills/system-skilled-bots/runtime/bots-tui && grep -n 'pub mod' src/text/mod.rs && grep -c 'draft.rs' src/text/README.md` exit 0: 9:pub mod age; 11:pub mod draft; 13:pub mod highlight; 15:pub mod markdown; 0
- **C5** P2 literal `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/README.md:205`: The metrics section says `Thirteen of the twenty-three are named in `state.rs``, but the table above it has 26 size rows and 16 of those 26 names appear in `src/state/`. `src/style/metrics.rs` defines 27 constants, the 27th being `HELP_DESCRIPTION_MIN`, which the table omits even though `src/state/help.rs` imports and uses it, so the denominator and the numerator are both stale and the table is on...
  - Evidence: `cd .skilled/skills/system-skilled-bots/runtime/bots-tui && awk '/^\| Constant \| Value \|/,/^These sizes stay/' src/style/README.md | grep -c '^| `' ; for c in $(awk '/^\| Constant \| Value \|/,/^Thes...` exit 0: 26 16
- **C6** P2 literal `.skilled/skills/system-skilled-bots/USER-GUIDE.md:530`: The `stall_minutes` paragraph names the executor kinds the key is refused for as `cli-pi`, `cli-cursor`, `cli-devin` and `cli-mistral-vibe`. `STALL_UNJUDGED_KINDS` in `runtime/lib/definition.ts` is `['native', 'cli-pi', 'cli-cursor', 'cli-devin', 'cli-mistral-vibe']`, and `native` is the parser's `DEFAULT_RUNTIME`, so an operator who adds `stall_minutes` to a bot with no `runtime` block is refused...
  - Evidence: `cd .skilled/skills/system-skilled-bots/runtime && rg -n 'STALL_UNJUDGED_KINDS = |DEFAULT_RUNTIME = ' lib/definition.ts` exit 0: 127:export const DEFAULT_RUNTIME: Readonly<RuntimeBlock> = Object.freeze({ kind: 'native' }); 125:export const STALL_UNJUDGED_KINDS: ReadonlySet<string> = new Set(['native', 'cli-pi', 'cli-cursor', 'cli-devin', 'cli-mistral-vibe']);
- **C7** P2 literal `.skilled/skills/system-skilled-bots/skilled-bot-creation/references/bot-definition.md:51`: The authoring reference says `stall_minutes` is refused `stall_minutes-unsupported` for `cli-pi`, `cli-cursor`, `cli-devin` and `cli-mistral-vibe`. The runtime's `STALL_UNJUDGED_KINDS` starts with `native`, which is also the definition parser's default runtime, so the reference an author copies a template from names four of the five refused kinds and omits the one a bot with no `runtime` block get...
  - Evidence: `cd /Users/michelkerkmeester/worktrees/public/655-openbot-closeout-runtime && rg -n 'STALL_UNJUDGED_KINDS' .skilled/skills/system-skilled-bots/runtime/lib/definition.ts` exit 0: 125:export const STALL_UNJUDGED_KINDS: ReadonlySet<string> = new Set(['native', 'cli-pi', 'cli-cursor', 'cli-devin', 'cli-mistral-vibe']); 444: if (typeof stall === 'number' && STALL_UNJUDGED_KINDS.has(runtime.value.kind)) {
- **C8** P2 judgment `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/gallery/README.md:38`: The FILES table gives the entries each gallery file draws as `frame.rs` 32, `lists.rs` 32, `chat.rs` 22, `states.rs` 13 and `panels.rs` 23, which sum to 122, and the sentence under the table repeats that total. `STATES` in `tests/gallery.rs` is declared `[(&str, usize); 34]` and its rows total 155, so the five row counts are stale as well as the summary. Rewriting only the total, as the lane findi...
  - Evidence: `cd .skilled/skills/system-skilled-bots/runtime/bots-tui && sed -n '36,43p' tests/gallery/README.md | grep -o '| [0-9]* |$' | tr -cd '0-9\n' | paste -sd+ - | bc; grep -n 'const STATES' tests/gallery.rs` exit 0: 122 62:const STATES: [(&str, usize); 34] = [
- **L1-4** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/routines/routine-layer.md:65`: The source-file table describes `runtime/lib/routine.ts` as owning "the five keys", while that module's `ROUTINE_KEYS` list holds six, `continue` included.
  - Evidence: `rg -n "ROUTINE_KEYS = " .skilled/skills/system-skilled-bots/runtime/lib/routine.ts` exit 0: 22:export const ROUTINE_KEYS = ['what', 'starts', 'does', 'until', 'until_check', 'continue'] as const;
- **L1-5** P2 literal `.skilled/skills/system-skilled-bots/feature-catalog/feature-catalog.md:524`: The cross-reference summarises the routine reference as covering "the five keys", but the block has six keys in the code (`continue` included).
  - Evidence: `rg -n "ROUTINE_KEYS = " .skilled/skills/system-skilled-bots/runtime/lib/routine.ts` exit 0: 22:export const ROUTINE_KEYS = ['what', 'starts', 'does', 'until', 'until_check', 'continue'] as const;

### D2 Topic checks pass

- **L2-2** P1 judgment `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/screen-refuses-without-binary.md:88`: Turn 4 expects `license = "MIT"`, and the same claim sits at lines 29, 100 and 121, so the Pass/Fail verdict cannot be met: Cargo.toml declares `license = "MIT AND Apache-2.0"`. The triage at line 121 is the worse half, because it tells a maintainer to set the field to `MIT`, which would drop the Apache-2.0 half of the crate's licence. The expected string and the triage line should both be correct...
  - Evidence: `rg -n '^license' .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exit 0: 6:license = "MIT AND Apache-2.0"
- **L3-2** P2 literal `.skilled/skills/system-skilled-bots/USER-GUIDE.md:1880`: The sentence introduces the list as "the same for every verb that would change another bot's state" and then omits `stop`, which the CLI refuses for a bot child. `CHILD_REFUSED_VERBS` in `.skilled/bin/bots.cjs:316` holds 'stop' beside the ten named verbs, so `bots stop <bot>` from inside a run prints `bots: child-write-refused` and exits 2. The same omission repeats at USER-GUIDE.md:2373 and at `s...
  - Evidence: `grep -n "CHILD_REFUSED_VERBS = " .skilled/bin/bots.cjs` exit 0: 316:const CHILD_REFUSED_VERBS = new Set(['answer', 'enable', 'skill', 'run', 'disable', 'pause', 'resume', 'stop', 'enqueue', 'drain', 'schedule', 'intake']);

## Findings outside the scope

A lane or the critic reported these on files that are not in scope.json, so they are not attributed to this range. "merged-in" means the file changed between the merge base and the head only through a merge the first-parent scope leaves out; "unchanged in range" means the range never touched it, which is usually a cause a lane traced from an in-scope change. "pre-existing (critic)" means the critic showed the finding predates the scope, whatever file it names. A finding here can still block CI; its severity stands.

None.

## Overturned by the critic

The critic refuted these or showed they repeat another finding, so they are left out of every count above. Each keeps the severity its lane gave it.

None.

## Probes awaiting the critic

None.

## Files no lane reviewed

- `.skilled/commands/doctor/assets/doctor-install-presentation.txt`
- `.skilled/commands/doctor/assets/doctor-setup-presentation.txt`
- `.skilled/skills/sk-git/assets/worktree-checklist.md`
- `.skilled/skills/sk-git/references/continuous-integration.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/messaging-channels.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/operator-loop/run-delivery.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/runs/worktree-isolation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/actor-on-answer-and-record.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/activity/inbox-json-item-fields.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/apps/apps-filter-utcp-config.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-authoring/author-and-check-bot.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-authoring/checker-reports-defects.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/agents-md-approval-and-bounds.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/agents-md-before-every-chat.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/chat-title-and-rename.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/chat-title-cut-and-secret-free.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/chat-title-goes-with-its-conversation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-alias-bots-column.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-alias-rows-and-notices.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-alias-test-conversation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-at-alias-completion.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-chat-alias-and-title.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-picker-conversation-titles.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-rename-key.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-rename-refusals.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-title-test-conversation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/screen-untrusted-title.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/telegram-alias-address.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-link-and-reply.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/channel-non-approver.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-appends-one-message.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-failed-line-stays-with-its-conversation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-failed-send.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-first-send-and-reply.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-fixture-transcripts-render.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-list-and-search.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-long-markdown-reply.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-markdown-links.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-multi-turn-and-history.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-refused-send.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-reset-keeps-memory.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-scroll-and-jump-to-bottom.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-select-and-copy-reply.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-switch-bot.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-to-busy-bot-waits.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-working-then-reply.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/grants-on-the-item.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/live-bot-first-conversation.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/live-bot-multi-turn-markdown.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/bots-column-attention-order.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/compact-tile-prefix.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/composer-editing-and-stash.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/composer-held-and-sending.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/crisp-panes.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/failed-reason-and-fresh-done.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/link-bytes-per-row.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/link-cmd-click.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/mouse-capture-and-wheel.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/mouse-click-targets.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/real-window-look.md`
- `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/startup-welcome-and-last-bot.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/answer_flow/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat/README.md`
- `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/common/README.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/bad-budget/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/clean/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/cron-untranslatable/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/delivery-channel-unknown/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/duplicate-id/bots/nightly-digest-copy/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/duplicate-id/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/empty-body/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/executor-kind-native/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/identity-invalid/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/isolation-invalid/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/isolation-undeclared/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/missing-id/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/missing-trigger/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/no-identity/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/posture-unhonorable/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/reserved-id/bots/nightly-digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-clean/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-floor/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-cron-not-first/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-empty/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple-cron/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-starts-multiple/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/digest/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/nightly-report/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-tell-with-targets/bots/plain/BOT.md`
- `.skilled/skills/system-skilled-bots/scripts/fixtures/routine-trigger-conflict/bots/digest/BOT.md`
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
- `.skilled/skills/system-skilled-bots/scripts/fixtures/timeout-over-bound/bots/nightly-digest/BOT.md`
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
- `.skilled/skills/system-skilled-bots/skilled-bot-creation/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/README.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/README.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-scheduling/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-status/README.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-status/ROUTER.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md`

