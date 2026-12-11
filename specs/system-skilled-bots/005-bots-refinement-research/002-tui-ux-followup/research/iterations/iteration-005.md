# Iteration 5: Feedback and first run

## Focus
Focus area 5: loading, stale data, CLI failure and timeout states, the first-run and health pages, and whether the screen's wording matches the CLI and the user guide. It extends O3, O9 and O11. The selected reading is the list panes' failure and freshness cues plus the first-run checklist. The chat failure notice was covered in iteration 2 and is only used here as a comparison.

## Actions Taken
1. Read the no-rows error page and its strings (`error_body.rs`, `empty_state.rs`).
2. Traced how a failed read becomes a line: timeout, quit, exit and parse paths in `cli/read.rs`, `cli/parse.rs` and `cli/child.rs`.
3. Traced the freshness cues: the tab strip's `read Ns ago` label, the status-bar stale flag, and the poll on each tick.
4. Compared the failed-page frames in `design/mockups.md` with the code that draws them.
5. Checked the first-run checklist's commands against the user guide, ARCHITECTURE.md and the CLI, and grepped the decision records for a ruling on the read label.

## Findings
1. **Recommended. The tab strip says `read 0s ago` above a page that says its read failed.** `read_label` takes the newest of `activity.last_ok_at` and `status.last_ok_at` only [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs:186-198]. When the Activity read fails and the status read succeeds, the strip reads fresh while the page body says `No rows yet. The last read failed.` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/empty_state.rs:50]. The Inbox and Routines tabs never feed the label at all, so their failure draws under the same fresh stamp. The mockups draw exactly this pairing for Activity and for Inbox [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md:543-546] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md:847-850]. A user who reads the corner to judge freshness is told the data is current while the tab they look at holds nothing. The guards miss it because the label tests assert success states only [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs:318] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/tab_bar.rs:467], and a golden frame built from the mockup would pin the contradiction rather than catch it. Smallest change: take the age from the visible tab's own last good read, or leave the label empty while that tab's last read failed. History check: a grep of every `decision-record.md` under `specs/system-skilled-bots` for the read label found no ruling. The grep is lexical, so this is weak evidence of absence. This extends O9: the one failure frame the design pins carries the contradiction.
2. **Held. The no-rows error page names no way out, unlike the chat failure.** The list pane's `r refresh` row sits on `FooterLine::Help`, so it shows in the help panel only [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:110-118] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs:270-278]. The failed frame's footer reads `? help  Ctrl+D exit` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md:566]. The chat failure carries `r retry` in its notice [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs:495-496]. Held because the screen re-reads on its own poll [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:399-407], so a passing cause heals without a key, and a lasting cause is not fixed by pressing `r` either. The user-facing cost is not knowing a retry is coming, which is below the bar's concrete-failure part.
3. **Held, UNKNOWN. The error page keeps one line of the CLI's stderr.** `exit_line` keeps the first non-empty stderr line [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:145-152] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:187-193], and the page draws only the first line of that again [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/error_body.rs:16-19]. If the CLI prints its fix on a second line, the screen drops the actionable part. Whether any `--json` read error prints a two-line message with a fix was not checked. Resolve by grepping `.skilled/bin/bots.cjs` for multi-line stderr writes on the read verbs.
4. **Held. Two speakers name the same pane failure.** A timeout reads `bots-ui: {verb} timed out after 10s` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs:75-80] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs:112], while an exit reads `bots: {call} exited {code}: ...` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/parse.rs:149]. It extends iteration 4's narrow-screen finding, because the `bots-ui: ` prefix is the fixed head that eats width. No user failure beyond that was found, so it stays held.
5. **Ruled out. The first-run checklist wording matches the user guide.** The index row reads `not built yet` with `bots status --rebuild` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/first_run.rs:93-98], which is the sentence the guide documents [SOURCE: .skilled/skills/system-skilled-bots/USER-GUIDE.md:1246]. The bot row points at `/bots:create` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/first_run.rs:108-112]. ARCHITECTURE.md lists `--rebuild` under a refused column [SOURCE: .skilled/skills/system-skilled-bots/ARCHITECTURE.md:97]. That table governs a restricted caller, not the operator's shell [INFERENCE: the same column refuses `bots answer` and `bots chat` sends, which the operator's shell runs], so it is not a contradiction for first run. Not verified against the table's heading.
6. **Ruled out. The stale flag is honest about the status read.** `flag` puts `status failed` ahead of the stale age, then the listener warning [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/header.rs:104-117]. It speaks for the status read only, so finding 1 is about the tab strip's label, not this flag.

## Questions Answered
- Feedback and first run: do loading, stale data, CLI failure and timeout states, and the first-run and health pages give actionable feedback, and does the screen's wording match the CLI and user guide? Partly. First-run wording matches the guide, and the stale flag is honest. The tab strip's freshness label contradicts a failed tab, and the list error page carries no recovery cue. Loading and the health page were not read beyond their strings.

## Questions Remaining
- Do any read verbs print a fix on a second stderr line (finding 3)?
- Does a ruling in the 004 chat UX redesign cover the read label, worded differently than the grep searched?

## Ruled Out
- First-run wording mismatch with the user guide (finding 5).
- The stale flag misreporting (finding 6).

## Dead Ends
- The lexical decision-record grep for the read label returned nothing, which settles nothing on its own.

## Edge Cases
- Ambiguous input: "loading" was read as the freshness cues. `loading.rs` and the health page body were not traced.
- Contradictory evidence: ARCHITECTURE.md's refused column against the first-run advice, resolved by inference only (finding 5).
- Missing dependencies: none.
- Partial success: the multi-line stderr check was not run, so finding 3 is UNKNOWN.

## Sources Consulted
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/{error_body,empty_state,header,tab_bar,first_run,health_page}.rs
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/{read,parse,child,mod}.rs
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/shell.rs, src/state/chat.rs, src/update/mod.rs
- .skilled/skills/system-skilled-bots/runtime/bots-tui/design/mockups.md
- .skilled/skills/system-skilled-bots/USER-GUIDE.md, ARCHITECTURE.md
- specs/system-skilled-bots/*/decision-record.md (grep)

## Assessment
- New information ratio: 0.55
- Questions addressed: feedback and first run
- Questions answered: feedback and first run (partly, with named gaps)

## Reflection
- What worked and why: reading the label function rather than the frames showed which reads feed the stamp. That made the contradiction mechanical instead of a matter of reading the mockup.
- What did not work and why: the decision-record grep is lexical, so the history check stays weak.
- What I would do differently: spend one call on `.skilled/bin/bots.cjs` stderr writes to settle finding 3 before the wording checks.

## Recommended Next Focus
The run ends at five iterations. For synthesis: rank finding 1 with iteration 4's narrow-screen cause clipping, since both decide whether a failure is legible, and carry finding 3's stderr check as the one open verification.
