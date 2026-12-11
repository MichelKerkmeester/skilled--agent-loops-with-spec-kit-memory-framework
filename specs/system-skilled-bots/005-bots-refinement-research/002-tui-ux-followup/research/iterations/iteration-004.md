# Iteration 4: Layout robustness

## Focus

Focus area 4: narrow and short terminals, resize, the no-colour and ASCII fallbacks in `style/ascii.rs`, wide and combining characters, and truncation that hides the part a user needs. The strategy's next focus also asked whether a resize mid-answer re-gates approve through `ask_shown`. I took that as part of this area.

## Actions Taken

1. Read the size floor, its guard and the line it draws: `style/metrics.rs`, `layout/frame.rs`, `components/too_small.rs`, `state/mod.rs`.
2. Read the ASCII last pass and how `--ascii`, `NO_COLOR` and `TERM` reach it: `style/ascii.rs`, `screens/mod.rs`, `lib.rs`, `style/sheet.rs`.
3. Traced the approve gate across a resize: `layout/overlay.rs` (`ask_shown`, `capacity`, `dock`, `content_with`), `update/overlay.rs`, `update/mod.rs` (`on_resize`).
4. Read the width handling: `text/mod.rs` (`clip`, `pad`) and `text/draft.rs` (`wrap_draft`, `draft_caret`), plus the composer's caret placement.
5. Read where a failure line is drawn and cut: `components/status_line.rs`, `layout/chat.rs` (`chat_notice`) and the line builders in `data.rs` and `update/answers.rs`.

## Findings

1. **The ASCII pass turns every non-ASCII letter in a user's own text into `?`.** The last pass maps any non-ASCII symbol outside its table and outside the box-drawing range to `?` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/ascii.rs:36-42]. It runs over every drawn cell [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/mod.rs:392], and the module says it is there so a payload cannot put a byte at or above 0x80 on the screen [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/ascii.rs:11-15]. So a user who passes `--ascii` because their font lacks box glyphs sees `caf?` for `café`, and sees a Dutch, CJK or emoji chat line as a row of `?`, in their own sent lines and in the bot's replies. The guard test only covers the glyphs the frame draws [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/ascii.rs:57]. The flag is opt-in only. Only `NO_COLOR` and `TERM=dumb` add mono from the environment, and nothing adds ASCII [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs:270-275] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs:326]. That keeps the blast radius small. The replacement is a deliberate contract, so I do not recommend changing the pass. The smallest change is in the wording: the usage line lists `[--ascii]` with no meaning [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs:591], and the user guide or `--help` should say that `--ascii` also replaces non-ASCII text, so a user picks `--mono` or a font fix instead. History check: the 001, 003 and 004 decision records were not searched for `--ascii` this iteration, so a ruling on this is UNKNOWN.

2. **On a narrow screen a failure line can lose its cause, the part a user needs.** Failure lines are built as a prefix, then the cause, for example `bots-ui: run did not start: {error}` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/data.rs:387]. The status bar draws only the first line [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:32-41], and gives it the bar width less the mark [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:151-155]. The re-run suffix is dropped whole when it does not fit, on the stated rule that a clipped command is worse than none [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:94-108]. The failure text itself gets no such rule. `clip` keeps the head and cuts the tail [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/mod.rs:68-89], so at 40 to 60 columns the cut takes the cause and leaves the `bots-ui: ... did not start:` prefix. [INFERENCE: based on the prefix-first builders and the head-keeping clip. I did not read the exact clip call on the bar row, so whether the bar row clips with `clip` or ratatui's own cut is unconfirmed. Either way it is the tail that goes.] The smallest change is to drop the fixed `bots-ui: ` prefix from the status-bar copy of the line, or clip the middle so the tail survives. This extends prior items O3 and O11 only in the narrow-width case. The history check for the 004 chat UX redesign was not run on this point.

3. **On a short body the chat failure moves to the status row and loses its key.** `chat_notice` draws a chat failure on the notice row with `Resend` or `Retry` beside it, but only where the composer draws its rules. On a short body the status row carries the failure instead [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:165-190]. The status row's failure parts carry a mark and the words, and no key [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:144-162]. [INFERENCE: whether the footer still names the resend key on a short body was not checked. If it does, this is a cosmetic shift and not a failure.] It is held as a candidate for iteration 5 or a later check, not a recommendation.

4. **The too-small line does not say how big the window must be.** The floor is 24 columns and 8 rows [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs:12-15], and below it the screen draws only `Too small · Ctrl+D exit` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/frame.rs:25] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/too_small.rs:22-29]. A user in a 20-column split pane has to guess how far to widen it. The test pins this exact line [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/mod.rs:492-495], so it guards the wording rather than catching the gap. The smallest change is to name the floor, for example `Too small: need 24x8 · Ctrl+D exit`, which still fits 24 columns once clipped. This is low severity: the floor is small, so few users ever see the line.

5. **Ruled out: a resize mid-answer leaves approve gated wrongly.** `ask_shown` recomputes from the current `state.size` on every key, through `body_rect` and `capacity` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs:485-500]. The approve key checks it at press time [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/overlay.rs:101-106]. `on_resize` only stores the size and clamps the scroll [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:423-426]. At the floor the panel drops its rule and gap rows under six main rows and pages with at least one row of room [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs:164-170] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs:175-178] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs:248-257]. So the question can always be scrolled into view, and "read the ask first" stays true advice.

6. **Ruled out: wide and combining characters break clipping, wrapping or the caret.** `clip` walks by display width, never splits a double-width character and drops a combining mark with its base [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/mod.rs:64-89]. `wrap_draft` and `draft_caret` measure by `UnicodeWidthChar` [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/draft.rs:90-111] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/draft.rs:170-181], and the composer places its caret from those columns [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs:124-129].

7. **Ruled out: the ASCII status marks lose meaning.** Each site picks its own stand-in, `!` for needs-you and `+` for a reply [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs:112] [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs:123]. The last pass is only a backstop, so the two do not collide in ASCII.

## Questions Answered

- Layout robustness: under narrow and short terminals, resize, no-colour and ASCII fallbacks, and wide or combining characters, where does truncation or layout hide what a user needs?

Answered with two caveats: finding 2 rests on an inference about the bar row's clip call, and finding 3 waits on a footer check.

## Questions Remaining

- Feedback and first run: do loading, stale data, CLI failure and timeout states, and the first-run and health pages give actionable feedback, and does the screen's wording match the CLI and user guide?

## Ruled Out

- A resize mid-answer leaving approve gated wrongly (finding 5).
- Wide and combining characters breaking the clip, the wrap or the caret (finding 6).
- The ASCII needs-you and reply marks colliding (finding 7).

## Dead Ends

- None this iteration.

## Edge Cases

- Ambiguous input: the strategy's next focus ran past its stored length. I took the resize re-gate of approve as part of this area.
- Contradictory evidence: none.
- Missing dependencies: the 001, 003 and 004 decision records were not searched this iteration, so the history check is open on findings 1, 2 and 4.
- Partial success: findings 2 and 3 each carry one unread step, named inline.

## Sources Consulted

- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/ascii.rs:11-57
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/metrics.rs:12-58
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/overlay.rs:164-257, 485-525
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/status_line.rs:25-192
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:165-190
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/mod.rs:64-96, src/text/draft.rs:86-190
- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs:260-300, 326, 591

## Assessment

- New information ratio: 0.6
- Questions addressed: layout robustness
- Questions answered: layout robustness, with the caveats above

## Reflection

- What worked and why: tracing each candidate failure to the function that decides it settled three candidates as ruled out on code alone. Resize, wide characters and the ASCII marks each have a single owner that measures live.
- What did not work and why: the tool budget went to tracing and left no call for the decision-record grep, so the history check is open on every recommendation here.
- What I would do differently: run the decision-record grep for `--ascii`, `Too small` and `bots-ui:` first, before tracing, since it decides whether a finding is reopened history.

## Recommended Next Focus

Focus area 5, feedback and first run. Start by checking findings 2 and 3 of this iteration against the footer and the bar row's clip call, and grep the 001, 003 and 004 decision records for `--ascii`, `Too small` and the `bots-ui:` prefix. Then cover loading, stale data, CLI failure and timeout states, the first-run and health pages, and wording against the CLI and the user guide.
