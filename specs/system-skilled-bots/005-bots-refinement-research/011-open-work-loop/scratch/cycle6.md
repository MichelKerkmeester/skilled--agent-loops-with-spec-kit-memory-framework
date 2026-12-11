# Cycle 6 review: the bots terminal app, its UI and UX

Review of `.skilled/skills/system-skilled-bots/runtime/bots-tui/src` driven as a real binary:
`cargo build`, then `target/debug/bots-ui` inside tmux at 120x40, 80x24, 60x20, 40x20, 60x16
and 23x8, against a scratch repository holding six bots and a state root under `/tmp`
(`/tmp/cycle6-repo.tfqGBj`, `/tmp/cycle6-state.VKKkyf`). Design intent read from
`specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen` and section 6 of
`.skilled/skills/system-skilled-bots/USER-GUIDE.md`.

## Code Review Summary

**Files reviewed**: 13 source files and 6 test files at the named ranges, plus the screen
behaviour they draw: `components/{too_small,routine_row,activity_row,welcome,help_panel,loading,footer_keys}.rs`,
`state/{mod,rows,help,chat}.rs`, `update/{mod,reads}.rs`, `keys/{mod,chat}.rs`,
`layout/overlay.rs`; `tests/{render_keys,panes,answer_flow}.rs`, `tests/chat/flow.rs` and the
`tests/golden/{panels,lists,chat}.txt` cases cited below.
**Overall assessment**: REQUESTED_CHANGES
**Recommendation**: REQUESTED_CHANGES
**Advisory score**: 80/100 (correctness 18/30, security 25/25, patterns 17/20, maintainability 12/15, performance 8/10)
**Baseline used**: sk-code (`sk-code-review`), findings-first floor and default lens
**Surface evidence used**: the reviewed tree declares no `## Rule overrides`; the Rust and
TUI standards came from the resolver's universal checklist and the repository's own
`src/README.md` module contract, read only where a finding turns on it
**Quality gate evidence**: absent
Rule sources: hub:sk-code/shared/references/universal/code-quality-standards.md, hub:sk-code/sk-code-skilled/assets/checklists/universal-checklist.md, hub:sk-code/sk-code-skilled/assets/checklists/rust-checklist/overview-and-p0-parity.md, hub:sk-code/sk-code-skilled/assets/checklists/rust-checklist/p1-required.md. Overrides: none. Refused: none. Ignored: none. Conflicts: none

## Findings

### P0 - Critical

None. Nothing here destroys data, bypasses authentication or crosses a trust boundary: every
string the panes draw passes through `printable`, and the screen only reads the CLI.

### P1 - High

1. [`src/update/reads.rs:40`] A failed status read leaves the Activity, Inbox and Routines
   tabs on their `Loading …` line for the life of the screen, and the reads those tabs name
   are never sent, so a dead screen is indistinguishable from a slow one.

   - Case: launch the binary with `--skilled-tree /nonexistent-tree` (a status read that
     exits 1 because the loader cannot find the module), then send `Alt+1`, `Alt+2`, `Alt+3`.
     Each tab keeps its loading line while the header already says the read failed:

     ```text
      bots   1 Activity   2 Inbox   3 Routines   4 Chat                status failed
      ╭────────────────────────────────────────────────────────────────────────────╮
      │ Loading activity…  bots activity --json                                    │
      ...
      ? help   ✗ bots: status --json exited 1: node:internal/modules/cjs/loader:1607
     ```

     The same at 80x24 with a tree whose `status --json` exits 2 on purpose, on all three
     tabs (`Loading inbox…  bots inbox --json`, `Loading routines…  bots routines --json`),
     and its call log holds 28 lines, every one of them
     `status --json --repo /tmp/cycle6-repo.tfqGBj`: not one other verb was ever run.
   - Evidence for the cause: `State::identity_pending` (`src/state/mod.rs:505-509`) is
     `checkout.is_some() && status.last_ok_at.is_none()`, so a status read that *failed*
     leaves it true exactly as an unissued one does, and `refresh` (`src/update/reads.rs:36-75`)
     keeps issuing the status read alone. The panes were never issued a read, so their
     `Remote` is `last_ok_at: None, error: None`, which `Remote::pane_state`
     (`src/state/mod.rs:488-501`) reads as `PaneState::Loading`.
   - Why the tests miss it: `tests/answer_flow.rs:356` and `:397` assert `identity_pending`
     only across a *landed* status read. No test holds a failing `Msg::Fetched` for the status
     surface and asserts the effects the other surfaces then get, and the goldens that draw
     `Loading activity…` (`tests/golden/lists.txt:3406`) start from a state with no error at
     all, so "waiting" and "cannot" render the same bytes in every case.
   - Smallest change: in the `Msg::Fetched` arm (`src/update/mod.rs:320-347`), after
     `on_fetched`, when the landed surface is `Surface::Status` and `state.status.error` is
     set, stamp `state.inbox`, `state.activity` and `state.routines` with that same error.
     `Remote::pane_state` then returns `Error` and each pane draws the error body the panes
     already have, with no new drawing code and no new state field.

2. [`src/keys/mod.rs:596-613`] The status bar drops the help key from the Chat tab before it
   drops `Esc leave`, inverting the order the guide states, and the Chat tab is the tab the
   screen opens on.

   - Case: a fresh screen at 120x40 names the key,
     `Enter send   Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit`. Resize to 60x20
     with the composer empty and it is gone while the lower-priority close key stays:
     `Enter send  Ctrl+J new line  Esc leave  Ctrl+D exit`. At 40x20:
     `Enter send  Esc leave  Ctrl+D exit`. `?` still opens the panel at 40x20, so the key
     works and only the name is missing. The guide's own order is "`Ctrl+D exit` first, then
     `? help`, then the other close and quit keys" (`USER-GUIDE.md:1511`) and its 40-column
     example for Activity is `Enter answer  ? help  Ctrl+D exit`.
   - Evidence for the cause: `label_priority` matches the *label* `"? help"`
     (`src/keys/mod.rs:602`) while the Chat row is labelled `"? every key"`
     (`src/keys/chat.rs:259`), so it falls through to the action arm and `Action::OpenHelp`
     is not among the close and quit actions at `:603-611`. It lands on priority 4, below
     `Action::Close` at 3, and `footer_keys` drops it first.
   - Why the tests miss it: `tests/chat/flow.rs:243-246` asserts the Chat typing footer at 80
     columns, where the whole line fits, and `src/components/footer_keys.rs:358-391` builds
     its stand-in rows with the label `? help`, so the label arm is satisfied in every case
     while the one real Chat row never is.
   - Smallest change: match the action, not the label, in `label_priority`: add
     `Action::OpenHelp => 2` beside `"Ctrl+D exit" => 1`.

3. [`src/state/rows.rs:124-161`] The Activity fold decision counts one line for a row that
   draws two, so at 60x20 the quiet groups stay open, the list is clipped, and the second
   failed row is off screen while the title still counts it.

   - Case: Activity at 60x20 with Needs you 1, Scheduled 1, Done 4, Failed 2, where both
     failed rows carry a reason line. Neither quiet group folds and the tail is cut:

     ```text
      ╭─ Activity · 1 needs you · 2 failed ────────────────────╮
      │ Needs you 1                                            │
      │   ● alpha                                       8m ago │
      │     Ship the release notes now?                        │
      │ Scheduled 1                                            │
      │ ❯ ◌ alpha                                       6m ago │
      │ Done 4                                                 │
      │   ✓ gamma / ✓ alpha / ✓ delta / ✓ epsilon              │
      │ Failed 2                                               │
      │   ✗ helper                                     12m ago │
      │     timeout · class environment                        │
      ╰────────────────────────────────────────────────────────╯
     ```

     The pane holds 16 rows and the unfolded list needs 18, so `✗ zeta` and its
     `stopped-by-operator · class operator` line fall past the rule with no indicator.
     Resizing to 60x16 folds correctly (`▸ Scheduled 1`, `▸ Done 4`) and both failed rows come
     back. The guide's promise for exactly this case is `USER-GUIDE.md:1185`: "the quiet
     groups … fold to one heading line each … so what needs you and what failed stay on one
     screen".
   - Evidence for the cause: `activity_folding` counts `2` only for a needs-you row with an
     open item (`src/state/rows.rs:139-151`) and `1` otherwise, while
     `activity_row_lines` (`src/components/activity_row.rs:169-177`) already knows that a
     `Failed` or `Stopped` row with a `reason` and a `Working` row with `progress` draw two.
     The estimate is two lines short and stays under the body height.
   - Why the tests miss it: the folding goldens (`tests/golden/lists.txt:14-21`) carry a
     failed row with no reason line and no working progress line, and no case sits within two
     rows of the fold boundary, so the estimate never disagrees with the drawing.
   - Smallest change: sum `activity_row_lines(state, row)` in `activity_folding` and delete
     the local `asks` rule, then re-record the folding goldens.

4. [`src/components/too_small.rs:24-30`] Below the floor the one line is cut mid-word and
   loses the only key it exists to name.

   - Case: resize the running screen to 23x8 and the whole frame is
     `Too small 23x8 · needs`, and at 22x8 `Too small 22x8 · needs`: no `Ctrl+D exit`, and the
     word `needs` is left hanging with nothing after it. The guide states the line is
     `Too small · Ctrl+D exit` and "nothing else" (`USER-GUIDE.md:1509`), which is 23 columns
     and fits exactly at the floor's edge.
   - Evidence for the cause: `line` builds
     `Too small {cols}x{rows} · needs {MIN_COLS}x{MIN_ROWS} · Ctrl+D exit` and `draw` renders
     it into `area.width` with no width decision (`src/components/too_small.rs:32-40`), so
     ratatui clips at the edge and the tail is what goes.
   - Why the tests miss it: the goldens record the clipped strings as the expected output —
     `Too small 30x7 · needs 24x8 ·`, `Too small 24x7 · needs 2` and `Too small 23x8 · needs`
     at `tests/golden/panels.txt:6097`, `:6106` and `:6115` — and `tests/render_keys.rs:694-734`
     asserts only that row 0 *starts with* the truncated head and that `Ctrl+D` quits, which
     stays true while the key is invisible.
   - Smallest change: pick the form by width in `line`: the full line while it fits, else
     `Too small · Ctrl+D exit`, else `Ctrl+D exit`. Then re-record the three `panels.txt`
     cases and their ASCII and `lists.txt` copies.

5. [`src/components/welcome.rs:129-135`] With a failed status read the Chat tab tells the
   reader the repository has no bot and to create one, in a repository that holds six.

   - Case: the broken-tree and failing-tree sessions above, sending `Alt+4`. Both draw

     ```text
      bots   1 Activity   2 Inbox   3 Routines   4 Chat                status failed
                             No bots in this repository yet.
                              Create one with /bots:create.
     ```

     while `/tmp/cycle6-repo.tfqGBj/bots` holds `alpha`, `beta`, `gamma`, `delta`, `epsilon`
     and `zeta`, and the same screen's header says the read failed. The guide has three
     separate forms for this block and says it tells them apart: "It says so instead when the
     conversation is still loading, when the read failed, or when the repository has no bot
     yet, where it names `/bots:create`" (`USER-GUIDE.md:1177`).
   - Evidence for the cause: `form_for_no_bot` asks only `chat_bots(state).is_empty()`, and
     `chat_bots` reads the status rows (`src/state/chat.rs:262`), which are empty both when
     the repository is empty and when the read that would list them failed. `Form::Refused`
     exists one variant away (`src/components/welcome.rs:41`) and is unreachable from a failed
     *status* read.
   - Why the tests miss it: the welcome tests and `tests/gallery/chat.rs:546` pass a `Form` in
     directly, and nothing drives `form_for_no_bot` from a state whose status read failed.
   - Smallest change: in `form_for_no_bot`, when `state.status.error.is_some()` and
     `chat_bots(state)` is empty, return `Form::Refused(vec![<the status error's first line>])`;
     the footer already prints that line verbatim. This shares a cause with finding 1 but not
     a fix: stamping the panes leaves the welcome block's own branch untouched.

### P2 - Suggestion

6. [`src/components/routine_row.rs:49-54`] The Routines row does not draw the form the guide
   documents, so the `starts`, `state` and `streak` labels the guide names never appear, and
   a routine with no next fire draws three lines where the guide says four.

   - Case: at 60x20 the only routine draws

     ```text
      ╭─ Routines · 1 routine ─────────────────────────────────╮
      │ ❯ ↻ helper                                 daily 02:00 │
      │     act · until the report is filed                    │
      │     enabled                                            │
     ```

     against `USER-GUIDE.md:1187`: "four lines each: the bot, then `    starts  <start> · does
     <does>` … then `    state   <switch> · streak <n> · next <next> · last <last>`, then a
     blank line". The screen puts the start at the row's right end, labels nothing, prints no
     streak and no `last`, and drops the next line when there is no next fire.
   - Evidence for the drawn form: `routine_height` returns 3 without a next fire and 4 with
     one, `name_line` holds the start at the right end, and `sentence_line`, `next_line` and
     `switch_line` build the rest (`src/components/routine_row.rs:49-54`, `:78-123`, `:140-172`, `:176-232`). The draw is consistent with itself and the goldens; the guide's dated refresh
     (`15d615a1439`, 2026-12-02) predates the row redraw (`ae24288f876`, 2026-12-03).
   - Why the tests miss it: no test compares a drawn pane with the guide's prose, and the
     `next`/`due` line never draws in a scratch repository with no installed schedule, so the
     fourth line of the documented form has no coverage at all.
   - Smallest change: correct `USER-GUIDE.md:1187` to the drawn form. The alternative, drawing
     the labelled form, changes `routine_row.rs` and its goldens to match a stale sentence.

7. [`src/components/help_panel.rs:28-67`] The help panel draws no title, though the guide
   names one.

   - Case: at 120x40 on Chat, `?` draws the panel with a bare rule and then the keys; nothing
     reads `Keys · Chat tab`:

     ```text
           │  ─────────────────────────────────────────────────────────────────────────────
        A ●│  Alt+1..4 tabs           Go straight to Activity, Inbox, Routines or Chat
           │  ↑↓ scroll               Scroll the text one row up or down
     ```

     `USER-GUIDE.md:1335`: "The panel's title reads `Keys · <tab> tab`."
   - Evidence for the cause: `draw_help` renders only `HelpRow::Section`, `Keys` and `Gap`
     under the rule, and the first group's name is the empty string
     (`src/state/help.rs:59`), so the panel's first row is blank where the title belongs.
   - Why the tests miss it: the help tests assert the key rows and the scroll, and no case
     asserts a title row.
   - Smallest change: give `help_groups` its title as the first group's name
     (`Keys · {tab} tab`) and let `draw_help` draw it.

8. [`src/layout/overlay.rs:531-549`] The grant confirm line and the grant row print a local
   clock and drop the `confirm  ` label the guide documents.

   - Case: on the Inbox prompt, `Enter` then `2`:

     ```text
           │    1. Approve once
           │  ❯ 2. Approve and stop asking for send from alpha until 02:11
           │    3. Deny
           │    4. Type an answer…
           │  Approve this and stop asking for send from alpha until 02:11?
           │  send · asks because of its kind
           │  waiting for Enter · nothing is written yet
     ```

     at 01:11 CET and 00:11 UTC. The guide says the row reads `until <time>` "where the time
     is `HH:MM UTC`" (`USER-GUIDE.md:1417`) and the confirm line reads
     `confirm  Approve this and stop asking for …` (`USER-GUIDE.md:1442`).
   - Evidence for the cause: `grant_confirm_text` formats with
     `short_date(state.now, grant_expiry(state.now), state.local_offset)`, deliberately local,
     and its format string carries no prefix; the same local clock appears in the detail column
     (`asked 11m ago · 00:59`) and the Chat detail panel (`last reply helper · 00:06 · failed`),
     so the screen is consistent and the guide is the outlier on both counts.
   - Why the tests miss it: the goldens record the current text
     (`tests/golden/panels.txt:2802` and the four copies), and no test compares the drawn time
     with a UTC rendering.
   - Smallest change: correct the two guide sentences to the drawn form. Making the code match
     the guide instead means a UTC formatter for this one line, which would then disagree with
     every other time on the same screen.

9. [`src/layout/overlay.rs:504-528`] The overlay's status line is documented as able to read
   `ready` and never does, and it draws a sentence the documented list of six does not hold.

   - Case: the same prompt at rest draws no status line at all between the reason line and the
     footer, while `USER-GUIDE.md:1436` opens with "The overlay's last line is its `status`
     field, and it reads one of six things: `ready`, `typing · single-key shortcuts paused`, …".
     `status_text` returns `None` for `Phase::Idle`, so `ready` is unreachable, and it returns
     `read the ask first` for an idle panel whose ask is not shown, which the six-item list
     omits.
   - Why the tests miss it: the overlay tests assert the status text of the states that have
     one, and no case asserts that an idle panel says `ready`.
   - Smallest change: correct `USER-GUIDE.md:1436` to the five states the panel can say and add
     `read the ask first`. Drawing `ready` instead would put a line on screen that says nothing
     the panel's own rows do not already say.

10. [`src/keys/lists.rs:74-82`] The empty Inbox footer offers `Enter open` and `↑↓ select`
    while there is nothing to open or select.

    - Case: a fresh state root with the same six bots, `Alt+2`:

      ```text
       bots   1 Activity   2 Inbox   3 Routines   4 Chat                                    read 1s ago
            │ ╭─────────────────────────────────────────────────────────────────────╮
         A ○│ │ Nothing needs you                                                    │
         H ○│ │ A bot that needs an answer appears here.                             │
       Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
      ```

      `Enter` and `↓` both leave the screen unchanged, so the two leading labels name keys that
      do nothing. `USER-GUIDE.md:1200` says the status bar "names the keys that act now".
    - Evidence for the cause: the row is gated on `When::InboxTab` alone and knows nothing
      about whether a row exists, so `OpenRow` and the list movement keys are offered on an
      empty list.
    - Why the tests miss it: the footer tests build a state with rows and assert the labels
      they expect there; no case has an empty list and asserts the absent ones.
    - Smallest change: add a rows-exist condition to those two rows' `When`, so the footer's
      leading action falls to the next key that does act.

## Evidence

Every command below ran in this session unless it is marked as the harness set up before the
review resumed. The tmux keys are the literal ones sent; each capture is
`tmux capture-pane -p -t <session>` with the rows numbered from 0 as the pane draws them.

| # | Command | Exit |
|---|---------|------|
| 1 | `cargo build` in `.skilled/skills/system-skilled-bots/runtime/bots-tui` | 0, `Finished dev profile … in 0.19s` |
| 2 | `tmux new-session -d -s c6g -x 120 -y 40 "… bots-ui --repo /tmp/cycle6-repo.tfqGBj --skilled-tree <repo> --no-mouse"`, `SKILLED_BOTS_STATE_ROOT=/tmp/cycle6-state.VKKkyf` | 0 |
| 3 | `tmux new-session … -s c6h -x 120 -y 40` with `SKILLED_BOTS_STATE_ROOT=/tmp/cycle6-empty.I9i0n6` | 0 |
| 4 | sessions `c6` (120x40), `c6n` (60x20/60x16/40x20/23x8/22x8), `c6e` (`--skilled-tree /nonexistent-tree`), `c6f` (`--skilled-tree /tmp/cycle6-faketree`, `bots.cjs` logging and exiting 2) | 0 |
| 5 | `tmux send-keys -t c6n M-1`, `M-3`, `M-4`, `Down` × 9, `Enter`, `?`, `Escape` | 0 |
| 6 | `tmux resize-window -t c6n -x 60 -y 20`, `-x 60 -y 16`, `-x 40 -y 20`, `-x 23 -y 8`, `-x 22 -y 8` | 0 |
| 7 | `tmux send-keys -t c6e M-1 M-2 M-3 M-4`, `tmux send-keys -t c6f M-1 M-4` | 0 |
| 8 | `tmux send-keys -t c6g M-2`, `Enter`, `2`, `Escape`, `M-4`, `d`, `M-1`, `Down` × 7 | 0 |
| 9 | `date -u '+%Y-%m-%d %H:%M UTC'` and `date '+%Y-%m-%d %H:%M %Z'` | 0, `2026-12-11 00:11 UTC`, `2026-12-11 01:11 CET` |
| 10 | `cat /tmp/cycle6-faketree/calls.log` and `wc -l` | 0, 28 lines, all `status --json` |
| 11 | `git log -L 1187,1187:USER-GUIDE.md`, `git log --follow routine_row.rs`, `git log -S …` | 0 (read-only) |
| 12 | `grep`/`sed`/`rg` over the source and test files cited above | 0 |

Earlier in the same review, and recorded here without a re-run: the crate was built once with
`cargo build` (exit 0), the state root was seeded through two `tsx` scripts
(`/tmp/cycle6-seed2.mts`, `/tmp/cycle6-more.mts`, exit 0 each), and each state edit was followed
by `env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT=… node .skilled/bin/bots.cjs status --rebuild --repo …`
(exit 0). `AI_SESSION_CHILD` is set in this sandbox, so every CLI call and every screen launch
ran under `env -u AI_SESSION_CHILD`; without it the CLI refuses every write and the rebuild.

## Adversarial self-check

| Finding | Hunter severity | Skeptic challenge | Referee verdict | Final severity |
|---------|-----------------|-------------------|-----------------|----------------|
| 1 stranding | P1 | The header already says `status failed`, so a reader is told | Confirmed: the panes still claim to be loading and never send their reads, so the state contradicts itself | P1 |
| 2 help key | P1 | Is this not just a narrow-width trade-off? | Confirmed: the guide fixes the order and the dropped key outranks a key that stays | P1 |
| 3 folding | P1 | The selection can still reach the clipped row | Confirmed: the fold contract is what keeps failures on one screen, and the title counts a row the body cannot show | P1 |
| 4 too small | P1 | `Ctrl+D` still quits, so nothing is stuck | Confirmed: the line is the only content and it loses the one key it exists to name, in three recorded sizes | P1 |
| 5 no bots | P1 | The header says the read failed | Confirmed: the block asserts a fact about the repository that is false, and the guide has a form for this case | P1 |
| 6 to 10 docs, and the empty-list footer | P2 | Are these reviewer nitpicks? | Dropped from P1: no key dies and no state is lost, but each is a user-visible disagreement with a sentence the guide states | P2 |

## Observations

- At 40 columns the tab strip keeps only the digits and the active tab's name
  (` 1  2 (1)  3  4 Chat`). A reader can tell where they are and not what `2` is, which is a
  coherent compact form the guide does not describe.
- The empty Activity, Inbox and Routines panes draw no pane title, while the guide's frames
  show titled panes. `src/components/empty_state.rs:162-178` drops the title on purpose, and the
  body line already names the state, so this reads as deliberate.
- Selection survives a tab switch: with `❯ ✗ zeta` selected on Activity, `Alt+2` and `Alt+1`
  return to `❯ ✗ zeta`.
- The Activity list scrolls the selection into view once the selection reaches it, so the
  clipped tail in finding 3 is reachable with `↓`; the harm is the silent clip and the fold that
  did not fire, not an unreachable row.
- Transcript wrapping held at 40 and 60 columns: markdown blocks, the numbered list, the table
  and the link rows wrapped with `…` at the edge and no word cut, and the down-scroll marker
  reads `↓ 34 more lines · Ctrl+O`.
- `?` types a letter in the composer and `Ctrl+P` opens the command menu there, as the guide
  states; `a ask` filled the composer on a failed row; `d` on Chat draws the detail panel
  (title, default bot, messages, last reply, reason).
- The answer flow wrote a real answer from the Inbox prompt (surface `terminal`, resume
  request queued), and `bots grants list` stayed empty after an approve once, as the guide says.

## Removal/Iteration Plan

Nothing to remove. Findings 1, 2, 4 and 5 are one-arm changes in files that already hold the
pattern. Finding 3 deletes a duplicated rule in favour of the one that exists beside it.
Findings 6 to 9 correct guide sentences, and finding 10 adds one condition to two `keys.rs`
rows.

## Next Steps

1. Stamp the held-back surfaces with the status error in `Msg::Fetched`, then drive
   `--skilled-tree /nonexistent-tree` again and confirm all three tabs draw an error body.
2. Key `label_priority` on `Action::OpenHelp`, then assert the 60 and 40 column Chat footer in
   `tests/chat/flow.rs` beside the 80 column case.
3. Count with `activity_row_lines` in `activity_folding`, then add one golden that pairs reason
   lines with a list two rows over the body height.
4. Pick the too-small line by width and re-record the three `panels.txt` cases.
5. Branch the welcome block on `state.status.error`, then add a case that fails the status read
   and asserts the block does not say `No bots in this repository yet.`
6. Correct `USER-GUIDE.md:1187`, `:1417`, `:1436` and `:1442` to the drawn forms, or amend the
   code where the guide is the intended contract; the four sentences are independent.
7. Draw the help panel's title from the first group's name.
8. Gate `Enter open` and the list movement keys on a list that holds a row.

Not checked: mouse and click targets (the sessions ran `--no-mouse` and a capture is text only); colour, theme, `Mono` and `ASCII` rendering beyond the golden text; `Ctrl+Z` suspend and `Ctrl+O` transcript, which hand the terminal to the shell and `less`; the loading state against a genuinely slow read (every read answered inside a second); a quarantined Inbox row and the `Alt+S` health page, for which no fixture was built; a status read that succeeds and a later read that fails mid-session (covered by the goldens, not driven live); the Routines `next`/`due` line, which never draws without an installed schedule; and the `--ascii` variants of the too-small and fold marks beyond the golden files. Confidence is MEDIUM: each finding was reproduced on the running binary, but the source was read at the ranges the findings turn on rather than whole, and the states above were not driven.

Review status: REQUESTED_CHANGES
