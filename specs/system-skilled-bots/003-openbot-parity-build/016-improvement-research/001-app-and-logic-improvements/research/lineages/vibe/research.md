# App UI, UX and skilled-bots logic improvements after the OpenBot parity build

Ten expansive iterations on the `vibe` lineage, run after phase 015 merged. Every claim below is cited to a product file line or to a web URL. The run read three sources: the OpenBot source under `specs/system-skilled-bots/context/OpenBot-main`, web search on comparable bot, agent-scheduler and terminal-UI tools, and the 013 run results with the 015 review findings.

## What the run covered

| Iteration | Focus | Findings |
|---|---|---|
| 1 | The `bots` CLI surface: help, verbs, exit codes and the JSON contract | 7 |
| 2 | Approvals, needs-you items and the activity screen | 8 |
| 3 | Memory, skills and the skill-proposal path | 8 |
| 4 | The error envelope and the exit-code vocabulary | 8 |
| 5 | `--skilled-tree` and `--repo` persistence | 8 |
| 6 | `bots ui` and the screen's payload contract | 10 |
| 7 | The routine surface as the operator sees it | 10 |
| 8 | Answering an approval from a chat | 13 |
| 9 | The run record as the operator's audit surface | 13 |
| 10 | The operator's day-one journey across all three surfaces | 13 |

## The four shapes the findings take

**The screen teaches and the CLI does not.** Every pane in `bots-tui` carries an empty-state constant with a second line that explains the feature: the routines pane draws three lines defining a routine, the activity pane two, the inbox pane two, and the chat pane names the key to press. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:49] The CLI's equivalents print one bare line or nothing at all. The screen also tells a failed read from an empty list and says when it is showing stale data. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:103] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:71]

**The records name people but never the surface.** A needs-you answer stores `text`, `answeredAt`, `by` and `scope`, and the surface is used only for the roster check, so a chat answer and a terminal answer are the same bytes once written. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:44] The run record repeats the pattern: `actor` and `answeredBy` name two people and neither names a surface. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1] A comparable agent console records an answer-source for every decision because the same person approving from a locked phone and from a reviewed pull request are two different postures. [SOURCE: https://pushary.com/blog/ai-agent-audit-log-compliance]

**The routine surface hides what it knows.** The `routines` text row drops the routine's own instruction and shows only the first start, while the JSON form carries both. [SOURCE: .skilled/bin/bots.cjs:1963] The state file records no last-run time and no fire count, so the verb recomputes the failure streak per bot per call. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:44] [SOURCE: .skilled/bin/bots.cjs:1950] And a fire the scheduler skipped is lost with no report, because the state carries no missed-run field. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:44]

**The richest surface is the hardest to reach.** `bots ui` needs the crate and a built binary and refuses with `ui-unavailable` or `ui-not-built` otherwise, so the surface with the best empty states is the one a fresh install cannot open. [SOURCE: .skilled/bin/bots.cjs:1985] [SOURCE: .skilled/bin/bots.cjs:1997] The one path that works without a build is the `BOTS_UI_BIN` environment variable. [SOURCE: .skilled/bin/bots.cjs:1978]

## Recommendations

Ranked by value against cost. Value is the operator-visible gain; cost is S for a change inside one module and its test, M for a change that crosses two modules or adds a stored field, L for a change that adds a new surface.

| ID | Opportunity | Area | Value | Cost | Evidence | Plan seed |
| IO-01 | Print the routine's own instruction and every start in the `bots routines` text row, not only the first start | CLI | High | S | [SOURCE: .skilled/bin/bots.cjs:1963] | Phase bots CLI routines verb: touch .skilled/bin/bots.cjs and the routines verb test; first check: `bots routines` on a two-start routine prints the what field and both starts |
| IO-02 | Print the count of prompts a chat is holding in `bots channel list`, from the index the verb already reads | Channels | High | S | [SOURCE: .skilled/bin/bots.cjs:1163] | Phase messaging channels list verb: touch .skilled/bin/bots.cjs and the channel list test; first check: `bots channel list` prints a held line for a chat with one open prompt |
| IO-03 | Give every CLI empty state a second teaching line, copying the screen's routines and inbox copy | CLI | High | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:49] | Phase bots CLI output: touch .skilled/bin/bots.cjs and the verb output tests; first check: `bots routines` on a repository with no routine prints a line that says what a routine is |
| IO-04 | Print the cargo build command and a fallback when `bots ui` finds no binary, instead of a bare refusal | TUI | High | S | [SOURCE: .skilled/bin/bots.cjs:1997] | Phase bots-tui launch: touch .skilled/bin/bots.cjs and the ui verb test; first check: `bots ui` with no binary prints the build command and exits 4 |
| IO-05 | Name the refusal inside a checker failure so a routine floor violation reads as `routine-floor-15-minutes` rather than `checker-failed` | CLI | High | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/results.csv:37] | Phase bots CLI refusals: touch .skilled/bin/bots.cjs and the refusal line tests; first check: a BOT.md with a five-minute cron prints the named refusal |
| IO-06 | Record the surface an answer came from on the needs-you item and the run record, so a chat answer and a terminal answer differ | Approvals | High | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts:44] | Phase approval records: touch needs-you.ts, answer.ts, run-record.ts and their tests; first check: an answer from a chat writes a surface field the item read returns |
| IO-07 | Report a routine fire the scheduler skipped, without replaying it | Routines | High | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:44] | Phase routines state: touch routine-state.ts, routine.ts and the routines verb; first check: a state file with a gap prints a missed line |
| IO-08 | Add a verb that lists run records newest first, with bot, exit, duration and cost | Records | High | M | [SOURCE: .skilled/bin/bots.cjs:116] | Phase run records: touch .skilled/bin/bots.cjs and a new records read module; first check: the verb prints one line per record in the state root |
| IO-09 | Tell a failed read from an empty list in the CLI, as the screen already does | CLI | Medium | S | [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:103] | Phase bots CLI output: touch .skilled/bin/bots.cjs and the verb output tests; first check: a damaged state file prints a failed-read line rather than an empty line |
| IO-10 | Make the fatigue threshold a repository setting and name the dominant failure in the question | Routines | Medium | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:38] | Phase routines fatigue: touch routine-state.ts, repo-config.ts and the routines verb; first check: a config with a threshold of three fatigues on the third failure |
| IO-11 | Warn at link time that a group chat can receive a prompt it cannot answer | Channels | Medium | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:546] | Phase messaging channels link: touch channel-link.ts and the channel link verb; first check: linking a group chat prints the warning |
| IO-12 | Print a duration on the status row, from the dispatch instant and the measured elapsed minutes | Records | Medium | S | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1] | Phase status index: touch status.ts and the status formatter; first check: a finished run row prints its duration |
| IO-13 | Compute the routine failure streak once per call instead of once per bot | Routines | Medium | S | [SOURCE: .skilled/bin/bots.cjs:1950] | Phase bots CLI routines verb: touch .skilled/bin/bots.cjs and the routines verb test; first check: a twenty-bot repository reads the records folder once |
| IO-14 | Record the last run time and outcome in the routine state file | Routines | Medium | M | [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/routine-state.ts:44] | Phase routines state: touch routine-state.ts and the routines verb; first check: a state file after one fire carries the run id and the instant |
| IO-15 | Add a first-run check page to the screen that names what is installed and what is missing | TUI | Medium | M | [SOURCE: https://github.com/asheshgoplani/agent-deck/pull/3056] | Phase bots-tui first run: touch .skilled/crates/bots-tui/src/view and its snapshot tests; first check: a repository with no bot draws the check page |
| IO-16 | Reconcile the 013 scenario inventory's Verdict column with the executed results file | Docs | Low | S | [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/scenario-inventory.md:14] | Phase manual testing records: touch the 013 scenario inventory; first check: every inventory verdict matches its results row |
| IO-17 | Print how many rows `status --unregister` hid | Records | Low | S | [SOURCE: .skilled/bin/bots.cjs:1826] | Phase status index: touch status.ts and the status verb; first check: unregistering an identity with two rows prints two |
| IO-18 | Add a who-keeps-trying view over the non-approver counts the index already keeps | Channels | Low | S | [SOURCE: .skilled/bin/bots.cjs:1186] | Phase messaging channels list verb: touch .skilled/bin/bots.cjs and the channel list test; first check: two refused answers print one line with the count |

## What the run ruled out

- Replaying a skipped routine fire. Reporting the miss is the opportunity; firing it would let a bot act on a schedule the operator did not set.
- Allowing a group chat to answer. Refusing is correct, so the opportunity is a warning at link time.
- Reading the hardcoded terminal surface as an authorisation hole. The roster check still runs on both surfaces and a channel answer with no roster is refused, so the gap is auditability.
- Reading the `ui-not-built` refusal as a defect. Shipping a Rust binary in a source checkout is a real constraint, so the opportunity is a printed build command.
- Reading the fatigue threshold as a bug. The 013 run confirms it fires as designed. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/failures.md:30]

## Strengths worth keeping

- The budget block treats an unknown cost as null, never zero, "so it never reads as a free run". [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1]
- The posture block records skills by name and digest and secrets by name only, never a value or a body. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/run-record.ts:1]
- The `ui` verb checks a payload contract version against the binary and refuses `ui-contract-mismatch` rather than drawing a stale screen. [SOURCE: .skilled/bin/bots.cjs:2003]
- The reply grammar refuses a bare number when more than one prompt is open and names every open item. [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/channel-approval.ts:569]

## Limits

- The `bots-ui` binary is not built in this checkout, so the screen was read from its view modules rather than observed running.
- One earlier finding was withdrawn: iteration 8 claimed the non-approver count is never surfaced, and iteration 9 found `channel list` prints it. [SOURCE: .skilled/bin/bots.cjs:1186]
- Every row respects the parent goal's frozen decisions and the child-write bar.
