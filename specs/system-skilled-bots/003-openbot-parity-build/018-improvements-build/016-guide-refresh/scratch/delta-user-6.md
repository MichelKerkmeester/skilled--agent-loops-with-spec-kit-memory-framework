# User guide delta: section 6

Audit of `.skilled/skills/system-skilled-bots/USER-GUIDE.md` lines 687 to 955 (`## 6. THE TERMINAL APP` through `### 6.7 When it will not open`) against the merged code in this checkout. Notes only. The guide is not edited here.

Method: every guide sentence that names a literal was read against the file that prints it. Line numbers before a quote are the guide's. Line numbers after a literal are the code's, read from the file itself.

Reading the "Wrong today" parts: a bullet that ends `No change needed` records a claim that was checked and holds against the merged code. Every other bullet is a claim the code contradicts or leaves incomplete, and it is the one to change.

Sources read in full: `USER-GUIDE.md` lines 687 to 955, this packet's `spec.md` (Section map, Setup additions to the guides), `.skilled/crates/bots-tui/README.md`, `src/keys.rs`, `src/state.rs`, `src/view/mod.rs`, `src/view/header.rs`, `src/view/banner.rs`, `src/view/tabs.rs`, `src/view/panes.rs`, `src/view/footer.rs`, `src/view/overlay.rs`, `src/theme.rs`, `src/lib.rs`, `src/app.rs`, `src/cli.rs`, `src/terminal.rs`, `src/event.rs`, `tests/common/frames.rs`, `tests/panes/snapshot.rs`, `tests/panes/first_run.rs`, `tests/pty_smoke.rs`, `design/mockups.md`, `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md`, and `.skilled/bin/bots.cjs` (`uiVerb`, `uiBuildOffer`, `confirmChange`, `isBotChild`, `USAGE`).

Frame check run: `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test panes activity_rows_80x24` printed `test result: ok. 1 passed; 0 failed`. That test compares every row of the 80x24 frame against `design/mockups.md`, so the fixture below is what the merged code draws.

Known Limitations lists read under `018-improvements-build/`: `002-cli-clarity` item 6 names `USER-GUIDE.md:699`, `:916` and `:917` as `ui` refusals quoted without the sentence naming the four reads. All three line numbers are inside this range. The substance holds and the line numbers are stale: the refusal at 699 is the `bots ui` block, and the two refusals the item means are at 945 and 946, not 916 and 917. `003-screen-fixes`, `009-screen-commands`, `011-declared-chain`, `012-channel-messages`, `013-grants-and-skills`, `014-trigger-extensions`, `015-create-mode-rename` and `016-guide-refresh` name no line of section 6.

---

## 6. THE TERMINAL APP

### 6.1 Build and open it

#### 6.1 Build and open it Wrong today

- Line 695, `Before the build, bots ui refuses and names the binary it looked for:` Incomplete. At a terminal, outside a bot run and with `cargo` on `PATH`, the verb offers the build first and refuses only when the offer is declined. `uiBuildOffer` returns false when `isBotChild(io.env)` or `io.tty !== true` or `findOnPath('cargo', io.env) === null` (`.skilled/bin/bots.cjs:3001-3005`), and `isBotChild` is `SKILLED_BOT_RUN_ID` set and not empty, or `AI_SESSION_CHILD === '1'` (`.skilled/bin/bots.cjs:323-327`).
- Line 702, `bots: ui-not-built: no bots-ui binary at <path>. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` Wrong, the line is short. The merged line ends with a sentence naming the four reads: `bots: ui-not-built: no bots-ui binary at <bin>. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data` (`.skilled/bin/bots.cjs:3044`).
- Line 705, `The verb exits 4 and starts nothing.` True for the refusal and incomplete for the verb. A typed `yes` at the offer runs the build and then starts the screen, so the verb can exit with the screen's own code. `uiBuildOffer` returns `status === 0 && existsSync(io.bin)` (`.skilled/bin/bots.cjs:3010-3011`), and the verb returns `run.status`, or `128 + signals[run.signal]` when the screen died on a signal (`.skilled/bin/bots.cjs:3070-3071`).
- Line 693, `The screen is optional, and you build it once: INSTALL-GUIDE.md section 3.6 holds the build command and the version check.` No change needed. `INSTALL-GUIDE.md:202-224` is `### 3.6 Build the terminal screen (optional)` and holds both commands.
- Line 705, `Once the build has written the binary, bots ui finds it, checks that it speaks the same payload contract and hands over the terminal you ran the command from.` No change needed. The verb runs `bin --version`, reads `contract <n>` from the first line and compares it with the payload contract (`.skilled/bin/bots.cjs:3049-3057`), then spawns the binary with `stdio: 'inherit'` (`.skilled/bin/bots.cjs:3065`).

#### 6.1 Build and open it To add

- The build offer, from `uiBuildOffer` and `confirmChange` (`.skilled/bin/bots.cjs:3001-3012`, `1931-1936`). It prints `  cargo build --release --locked --manifest-path <skilledTree>/.skilled/crates/bots-tui/Cargo.toml` on stdout, then `Type yes to run them: ` on stderr, and it runs the build only when the typed line trims to `yes`. Any other answer falls through to the `ui-not-built` line and exit 4.
- The offer is skipped inside a bot run and with no terminal, so a script or a bot child sees the `ui-not-built` line and exit 4 (`.skilled/bin/bots.cjs:3002`, `3043-3046`).
- The two flags the verb forwards: `bots ui --ascii` adds `--ascii` and `bots ui --bell` adds `--bell` (`.skilled/bin/bots.cjs:3063-3064`). The usage line is `  ui [--ascii] [--bell]` (`.skilled/bin/bots.cjs:170`).
- The verb adds `--mono` when `NO_COLOR` is set to a value that is not empty (`.skilled/bin/bots.cjs:3061-3062`), and it always passes `--repo <checkout> --skilled-tree <skilledTree>` (`.skilled/bin/bots.cjs:3060`).
- The verb returns the screen's own exit code, with a signal turned into 128 plus the signal number (`.skilled/bin/bots.cjs:3070-3071`). A binary that does not start prints `bots: ui did not start: <reason>` and the verb returns 1 (`.skilled/bin/bots.cjs:3066-3068`).

### 6.2 What you see

#### 6.2 What you see Wrong today

- Line 740, the blank line inside the 80x24 frame. Wrong, the fixture draws `1 working · read 0s ago` there. The frame is `design/mockups.md:88-111` under `### Shell, Activity tab, rows`, loaded by `tests/common/frames.rs:14-56` and compared row by row by `tests/panes/snapshot.rs:11-19` and `:44`. The status row is `<n> working · read <age>` (`src/view/footer.rs:112-123`, separator ` · ` at `src/view/footer.rs:27`). The current fixture frame, pasted whole:

```text
bots · 4 bots · index 12s ago
 [1 Activity]  2 Inbox   3 Routines   4 Chat
────────────────────────────────────────────────────────────────────────────────
Activity · 7 groups · 10 rows

Needs you
› ! hello            needs_you   2m ago
  ! digest           needs_you   9m ago
Working
  · nightly-report   working     now
Scheduled
  ○ digest           scheduled   in 3h
  ○ nightly-report   scheduled   in 5h
Done
  ✓ hello            done        12m ago
Stopped
  – archive          stopped     1h ago
Failed
  ✗ nightly-report   failed      4m ago
Recurring
! 2 pending approvals · Alt+2 → inbox
1 working · read 0s ago
Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page
/ commands · ? help · Ctrl+C exit · Ctrl+D exit
```

- Line 745, `The header reads bots · <n> bots · index <age>.` Incomplete. The title is `bots · <n> bots · index <age>` for two or more bots and `bots · 1 bot · index <age>` for one (`src/view/header.rs:64-80`), and the same row carries a right-aligned flag: `status failed` when the status read failed (`src/view/header.rs:88-90`), `stale <age>` when the index is stale (`src/view/header.rs:91-98`), or `listener down: <channel>, <channel>` when a listener is down (`src/view/header.rs:102-117`).
- Line 713, `` `3 Routines` lists every bot with a routine block, four lines each: the bot, its start and what it does, its switch and streak, then a blank line. `` Incomplete. Line 2 is `    starts  <start> · does <does>`, with ` · until "<until>"` appended when the routine carries one (`src/view/panes.rs:1034-1044`). Line 3 is `    state   <switch> · streak <n> · next <next> · last <last>` (`src/view/panes.rs:1047-1061`).
- Line 747, `` the pane title carries `stale <n>m` in place of its counts `` Incomplete. The literal is `<Pane> · stale <age>`, where the age is the largest whole unit that fits, `59s`, `2m`, `3h` or `2d` (`src/view/header.rs:47-49`, `src/view/panes.rs:460-468`).
- Line 689, `in one frame that refreshes every 5 seconds` No change needed. `refresh` sets `state.next_poll_at = state.now + 5000` (`src/state.rs:997`), and the tick is one second (`src/event.rs:27`).
- Line 711, `` `1 Activity` groups the rows under one heading per group, with the state marker, the bot id, the state word and a time column. `` No change needed. `src/view/panes.rs:741-778` draws the focus mark, the marker, the bot id padded to 17, the state word padded to 12 and the time.
- Line 712, `` `2 Inbox` lists the items waiting on your answer, one row each with the bot, the state, the age and the question. `` No change needed. `src/view/panes.rs:940-978` draws the focus mark, the `!` gutter, the bot id padded to 17, the state word padded to 9, the time padded to 9 and the question.
- Line 714, `` `4 Chat` holds one conversation with one bot. `` No change needed. `src/view/panes.rs:1890-1977`.
- Line 745, `The body holds 17 rows at this size, and the pane's title and its blank line leave 15 for the list, so the two Recurring rows sit one page-step below the Recurring heading. PgDn reaches them.` No change needed. `body_rows` is `rows - 7` (`src/state.rs:856-858`), `page_rows` is `body_rows - 2` (`src/state.rs:861-863`), and the seven bands are `src/view/mod.rs:81-118`.
- Line 716, `The frame below is the Activity tab with rows, at 80 columns by 24 rows:` No change needed for the size. The frame's content is wrong at line 740 only.

#### 6.2 What you see To add

- The listener in the header. Each channel whose listener is down is listed once, sorted, joined with `, `, and drawn right-aligned in the error colour: `listener down: <channel>, <channel>` (`src/view/header.rs:102-117`, `src/view/header.rs:128-131`). The payload field is `listeners`, each row carrying `channel` and `state` of `up` or `down` (`src/model.rs:63-72`).
- The flag keeps its place and the title gives way. When the title and the flag do not both fit the row, the frame draws the flag alone (`src/view/mod.rs:258-289`).
- The first-run page, drawn on the Activity, Inbox and Routines tabs when a status read has landed and names no bot (`src/view/panes.rs:498-500`). The title is `First run · no bot in this repository yet` (`src/view/panes.rs:106`). The body is a blank line, `  <✓> bots CLI       answered the status read`, then `  <✓> status index   built` or `  <✗> status index   not built yet: bots status --rebuild builds it`, then `  <✗> bot            none installed: /bots:create writes the first one`, a blank line, `  bots setup sets up this repository and its first bot.` and `  The tabs fill in once a bot is installed.` (`src/view/panes.rs:590-612`). The test that pins the setup line is `tests/panes/first_run.rs:52-64`.
- The status row's literal: `<n> working · read <age>`, where the count is every row in state `working` across the last good Activity read (`src/view/footer.rs:98-123`).
- The banner's literal: `! <n> pending approval · Alt+2 → inbox` for one item and `! <n> pending approvals · Alt+2 → inbox` for more (`src/view/banner.rs:56-70`). The banner draws nothing while a palette or an overlay is open (`src/view/banner.rs:58-60`).
- The terminal title: `bots`, or `! <n> waiting - bots` when items wait, written on entry and restored on exit (`src/app.rs:49-55`, `src/app.rs:103-107`, `src/terminal.rs:44-49`).

### 6.3 Keys

#### 6.3 Keys Wrong today

- Line 870, `Both shapes draw one numbered list. A decision lists Approve once, Deny and Type an answer…, and a choice lists each option, Deny and Type an answer….` Wrong for a decision that carries a grant. Such a decision lists `Approve once`, `Approve and stop asking for <kind> from <bot> until <time>`, `Deny` and `Type an answer…` (`src/state.rs:2892-2920`, `src/state.rs:2922-2943`). The grant row is offered only when the item carries no `kind`, its grant kind is not `other`, and the overlay is not typing (`src/state.rs:2898-2912`).
- Lines 850 to 868, the answer overlay table. Incomplete, it has no row for the grant row's confirm line. `Enter` on the confirm line sends the standing approval (`src/keys.rs:585-592`, `src/state.rs:3038-3049`) and `Esc` goes back to the grant row (`src/keys.rs:593-600`, `src/state.rs:3050-3065`).
- Lines 850 to 868, the answer overlay table. Incomplete, it has no `Ctrl+L` or `Ctrl+Z` row. Both bind in the overlay context with no condition: `Ctrl+L redraw` (`src/keys.rs:708`) and `Ctrl+Z suspend` (`src/keys.rs:716`).
- Lines 790 to 802, the command menu table. Incomplete, it has no `Ctrl+L` or `Ctrl+Z` row. Both bind in the palette context with no condition: `Ctrl+L redraw` (`src/keys.rs:328`) and `Ctrl+Z suspend` (`src/keys.rs:336`).
- Lines 806 to 813, the help panel table. Incomplete, it has no `Ctrl+L` or `Ctrl+Z` row. Both bind in the help context with no condition: `Ctrl+L redraw` (`src/keys.rs:408`) and `Ctrl+Z suspend` (`src/keys.rs:416`).
- Lines 826 to 839, the Chat typing table. Incomplete, it has no `Ctrl+L` or `Ctrl+Z` row. Both bind in the chat context with no condition: `Ctrl+L redraw` (`src/keys.rs:928`) and `Ctrl+Z suspend` (`src/keys.rs:936`).
- Lines 841 to 848, the bot picker table. Incomplete, it has no `Ctrl+L` or `Ctrl+Z` row. The same two rows bind in the chat context (`src/keys.rs:928`, `src/keys.rs:936`).
- Line 753 and line 766, `with no overlay and no command menu`. Incomplete, the help panel also takes the keys. The stack is `[Help]` while the panel is open, so no main or inbox row binds (`src/state.rs:1252-1273`).
- Line 788, `` `Enter` opens on every tab that draws rows `` Wrong for the Chat tab. The Chat tab's stack is `[Main]` or `[Chat]`, never `[List]`, and `Enter` there starts typing (`src/state.rs:1266-1270`, `src/keys.rs:487-493`).
- Line 804, `The panel fills the body` Incomplete. The panel takes the body's whole height and the body's width less two columns, capped at 100 (`src/view/mod.rs:122-127`).
- Line 815, `it lists the labels bound on that tab, with the ways out named once at the top.` Incomplete. The panel lists the tab's own labels, then `Command menu` on every tab, `Answering a prompt` on the Inbox tab, and `Typing a message` and `Choosing a bot` on the Chat tab (`src/state.rs:1495-1553`). The three ways out, `Ctrl+D exit`, `Ctrl+L redraw` and `Ctrl+Z suspend`, are named once in the first group (`src/state.rs:1501`).
- Line 751, `Every key below is bound in one context, and a key outside its context does nothing.` No change needed. `resolve_in` walks the context stack and returns `None` when no row matches (`src/keys.rs:1195-1215`).
- Line 878, `` `[`, `]`, `?`, `/`, `j`, `k`, `r` and the tab keys are text while you type, so press `Esc` first to change tabs. A paste into the message keeps its line feeds and never sends it, while a paste into a typed answer joins its lines with spaces. `` No change needed. `overlay_on_paste` maps `\r` and `\n` to one space (`src/state.rs:3365-3384`), and `chat_on_paste` keeps the line feeds (`src/state.rs:3511-3530`).

#### 6.3 Keys To add

- The grant row's label: `Approve and stop asking for <kind> from <bot> until <time>`, where the time is `HH:MM UTC` within a day and `YYYY-MM-DD HH:MM UTC` beyond it (`src/state.rs:2925-2937`, `src/model.rs:565-576`). The grant lasts one hour, so the row reads `until <HH:MM UTC>` (`src/state.rs:30`).
- The grant confirm line: `confirm  Approve this and stop asking for <kind> from <bot> until <time>?` (`src/view/overlay.rs:85-99`, drawn through `field("confirm", ...)` at `src/view/overlay.rs:267` with `LABEL_WIDTH = 9` at `src/view/overlay.rs:28`).
- The status while the confirm line is open: `status   waiting for Enter · nothing is written yet` (`src/view/overlay.rs:379-383`).
- `Enter` on the confirm line sends `bots answer --scope always --expires 1 --repo <checkout> -- <id> approve` (`src/state.rs:3038-3049`, `src/cli.rs:98-104`, `src/state.rs:30`). `Esc` writes nothing and puts the cursor back on the grant row (`src/state.rs:3050-3065`).
- The command menu's confirm line: `confirm  Send bots <verb> -- <bot>? Nothing is sent before Enter or y.` (`src/view/mod.rs:154-166`). A line the panel cannot hold whole falls back to the compact form without the `confirm  ` label, and a line that fits neither is hidden, so the next key sends nothing (`src/view/mod.rs:168-206`).
- The command menu's border: ` <matches> matches ` while no row is armed, ` <selected> of <matches> ` while one is, and ` 0 matches ` when the filter matches nothing (`src/view/mod.rs:380-387`). The title is ` Commands ` (`src/view/mod.rs:387`).
- The overlay panel's title: ` Approval ` for a decision and ` Question ` for a choice (`src/view/overlay.rs:345-349`).
- The overlay's scroll counts: ` ↑<n> ` on the top border and ` ↓<n> ` on the bottom border, each drawn only when lines are hidden on that side (`src/view/overlay.rs:353-358`).
- The `Ctrl+L` and `Ctrl+Z` rows for the five contexts the guide's tables leave them out of: overlay (`src/keys.rs:708`, `src/keys.rs:716`), palette (`src/keys.rs:328`, `src/keys.rs:336`), help (`src/keys.rs:408`, `src/keys.rs:416`) and chat (`src/keys.rs:928`, `src/keys.rs:936`).

### 6.4 Answer an item from the Inbox tab

#### 6.4 Answer an item from the Inbox tab Wrong today

- Line 889, `` The overlay's last line is its `status` field, and it reads one of five things: `ready`, `typing · single-key shortcuts paused`, `sending…  keys locked`, the refusal's first stderr line or `This item is no longer open. Esc closes.` `` Wrong, there are six. While the grant row's confirm line is open the status reads `waiting for Enter · nothing is written yet` (`src/view/overlay.rs:379-383`). The other five are `src/view/overlay.rs:70-79`.
- Line 891, `Three refusals move the overlay to gone instead: item-unknown, item-expired and item-answered-differently.` Incomplete. A refusal whose item is no longer listed as open also moves the overlay to gone (`src/state.rs:3341-3356`).
- Line 893, `` The prompt draws the command it sent above its status line as `Re-run: bots answer --scope <once|deny> --repo <checkout> -- <id> <text>` `` Incomplete. A standing grant adds `--expires <hours>` and its scope word is `always`, so the line reads `Re-run: bots answer --scope always --expires 1 --repo <checkout> -- <id> <text>` (`src/cli.rs:98-104`, `src/cli.rs:206-212`, `src/cli.rs:235-243`).
- Line 893, `The prompt draws the command it sent above its status line` Incomplete. The line is drawn only when the failure left the outcome unknown, which is a timeout or a cancel, because `overlay.rerun` is set from `error.rerun` and that is `Some` only on those two paths (`src/state.rs:3336-3338`, `src/cli.rs:533-555`).
- Line 887, `` `y` approves once, `n` denies, `1` to `9` picks that option and `t` starts a typed answer that `Enter` sends. `` No change needed. `src/state.rs:3000-3012`, `src/state.rs:3066-3075`.
- Line 889, `While a send is out every answer key is a no-op.` No change needed. `answerable` is false unless the phase is `Idle` or `Refused` and no answer is pending (`src/state.rs:2995-2998`).
- Line 889, `A landed answer closes the overlay and puts the outcome word on the row: denied for a deny, approved for an approve and answered for a typed line or a picked option.` No change needed. `src/state.rs:1149-1152`, `src/view/panes.rs:801-812`.
- Line 893, `An answer has a 30-second deadline and it is not a kill. The screen stops waiting and reports bots-ui: answer timed out after 30s, it may have landed, and the answer may still land.` No change needed. `answer_timeout` is 30 seconds (`src/cli.rs:80`), and the line is `bots-ui: {call} timed out after {}s, it may have landed` (`src/cli.rs:533-541`).
- Line 893, `` A panel too short to show it hides the line behind the `↓n` count until `PgDn` pages to it. `` No change needed. `src/view/overlay.rs:353-358`.
- Line 895, `The panel is capped at 100 columns and 17 rows, and it draws the question and each option as its own line. A line break in the question is written as ?, and text wraps at word breaks to the panel width so nothing is cut.` No change needed. `overlay_rect` caps the width at 100 and the height at 17 (`src/view/overlay.rs:57-59`), `printable` maps every control character to `?` (`src/theme.rs:257-268`), and `wrap` breaks at the last space that fits (`src/state.rs:3767-3800`).

#### 6.4 Answer an item from the Inbox tab To add

- The sixth status word and when it draws: `waiting for Enter · nothing is written yet` (`src/view/overlay.rs:379-383`).
- A standing grant's outcome word is `approved`, the same as an approve once (`src/state.rs:1150`, `src/view/panes.rs:808`).
- The gone class and the second path into it: `item-unknown`, `item-expired` and `item-answered-differently` (`src/state.rs:3341-3343`), and any other refusal whose item is no longer listed as open (`src/state.rs:3344-3356`).
- The grant's re-run line: `Re-run: bots answer --scope always --expires 1 --repo <checkout> -- <id> <text>` (`src/cli.rs:98-104`, `src/cli.rs:235-243`).
- The overlay scroll. `PgUp` and `PgDn` page the view by the panel's own height and drop a cursor whose row the page left behind (`src/state.rs:3277-3295`). A digit on a row out of view moves the cursor there and sends nothing (`src/state.rs:3010-3020`). `Enter` on a row out of view pages toward it and sends nothing (`src/state.rs:3022-3034`). `Enter` on a confirm line out of view pages toward it and sends nothing (`src/state.rs:3043-3049`). Opening the confirm line moves the view the least it takes to show the grant row and the whole line, and where both do not fit the confirm line comes into view from its first line (`src/state.rs:3227-3250`).
- The panel's view height: the panel is 17 rows at 80x24, its inner height is 15, and the status row takes one, so 14 content lines show at once (`src/view/overlay.rs:57-59`, `src/view/overlay.rs:168-176`).

### 6.5 Chat from the Chat tab

#### 6.5 Chat from the Chat tab Wrong today

- Line 901, `` With no bot chosen the pane reads `No bot chosen. Press b to choose one.` `` Wrong, the literal carries two leading spaces: `  No bot chosen. Press b to choose one.` (`src/view/panes.rs:64`).
- Line 902, `the named conversations that hold one of the chosen bot's messages under it` Incomplete. The picker lists the bot's named conversations from `bots chat --list --json --repo <checkout> -- <bot>` (`src/cli.rs:152-176`, `src/state.rs:1885-1907`), and a chosen conversation adds `--conversation <name>` to the read and to the send (`src/cli.rs:143-144`, `src/cli.rs:184-185`). The guide never names the flag.
- Line 903, `In a pane of 6 rows or more the composer sits between two rules, the top one reading ── <bot> ───, and the draft row starts > . Outside typing it reads > (Enter to type), an empty draft while typing shows the dim hint Enter sends, and the draft wraps to at most 5 rows. A smaller pane keeps the one row, [<bot>] > (Enter to type) in main mode and [<bot>] > <draft> while typing.` No change needed. `chat_composer_framed` needs `body_rows() >= 6` and a chosen bot (`src/state.rs:3541-3549`), the prefix is `> ` or `[<bot>] > ` (`src/view/panes.rs:1581-1585`), the hint is `Enter sends` (`src/view/panes.rs:1555-1563`), the rule is `── <bot> ───` (`src/view/panes.rs:1698-1704`), and the draft draws at most five rows (`src/state.rs:3575-3582`).
- Line 908, `A send that exits 0, 1 or 5 appended a reply, so the pane reads the conversation again. A send that exits 2 or 4 appended nothing, so the line goes back into the draft and its first stderr line shows in the status row.` No change needed. `src/state.rs:3408-3466`.
- Line 910, `The pane reads the conversation when the tab opens, when you choose a bot, every 5 seconds while the tab is open and after each send, each with a 10-second deadline, and it reads the conversation list when the picker opens.` No change needed. `read_timeout` is 10 seconds (`src/cli.rs:79`), and the poll is 5 seconds (`src/state.rs:997`).
- Line 912, `A send in flight stays bound to the bot and the conversation it was sent to, so that bot's title carries sending… <t> and its transcript ends with working… <t> until the reply lands, and switching bots leaves the new bot's title without either. The picker selects by bot id, so a status refresh that adds or removes a bot keeps the selection on the same bot.` No change needed. `src/view/panes.rs:1305-1310`, `src/view/panes.rs:1508-1520`, `src/state.rs:1965-1981`.
- Line 906, `The first visit chooses the bot for you when the status read lists one and opens the picker when it lists more.` No change needed. `src/state.rs:1918-1940`.

#### 6.5 Chat from the Chat tab To add

- The picker's title: `Chat · choose a bot` (`src/view/panes.rs:1291-1293`).
- The picker's note under the rows: `  The bot you pick is the default bot of its own conversation.` (`src/view/panes.rs:70`, drawn at `src/view/panes.rs:1413-1416`).
- The two row shapes: a bot row is `  <bot>` or `› <bot>` when marked, and a conversation row is `    <name>` or `  › <name>` when marked (`src/view/panes.rs:1321-1358`).
- The `--conversation <name>` flag on the transcript read and on the send (`src/cli.rs:143-144`, `src/cli.rs:184-185`).
- The chat pane's own lines: `  No messages yet.` (`src/view/panes.rs:67`), `  Press Enter, type a line and press Enter to send it to <bot>.` (`src/view/panes.rs:1943-1947`), `  No bots installed.` (`src/view/panes.rs:61`), `  No messages yet. The last read failed.` (`src/view/panes.rs:58`) and `  Messages from the last successful read stay on screen.` (`src/view/panes.rs:73`).
- The bare composer's hidden-row count: `+<n>` at the right of the one row when the draft wraps past it (`src/view/panes.rs:1662-1681`).
- The chat title: `Chat · <bot> · <n> messages`, with ` · sending… <t>` appended while a send is out and ` · stale <age>` while the read is stale (`src/view/panes.rs:1300-1316`).

### 6.6 Plain output and small terminals

#### 6.6 Plain output and small terminals Wrong today

- Line 924, `` `*` is `working`, `+` is `done`, `x` is `failed`, `-` is `stopped`, `o` is `scheduled`, `r` is `recurring`, `>` is the focus mark and `-` is the rule. `` Incomplete, two glyphs are missing. `!` is `needs_you` and `?` is `unknown`, so the eight ASCII markers are `*+x!-or?` in table order (`src/theme.rs:55-64`, `src/theme.rs:299-317`).
- Line 926, `` `bots ui` passes `--mono` when `NO_COLOR` is set `` Wrong for an empty value. The verb adds `--mono` only when `NO_COLOR` is a string that is not empty (`.skilled/bin/bots.cjs:3061-3062`), and the binary's own rule is the same (`src/lib.rs:101-108`).
- Line 924, `A last pass over the frame replaces whatever is left, so the footer separator draws  - , the command menu and overlay borders draw +, - and |, and a symbol with no fallback of its own draws ?. No path that draws can leave a byte at or above 0x80 on the screen.` No change needed. `ascii_symbol` maps `·` to `-`, `─` to `-`, `│` to `|`, every other box-drawing character to `+` and anything else to `?` (`src/theme.rs:299-317`), and the pass runs over the whole frame (`src/view/mod.rs:221-231`).
- Line 926, `In Mono all thirteen colours reset.` No change needed. `Colors::all` returns thirteen colours (`src/theme.rs:201-217`), and `MONO` resets every one (`src/theme.rs:340-352`).
- Line 928, `The screen draws in a terminal of at least 24 columns and 8 rows. Below either bound the frame draws one line, Too small · Ctrl+D exit, and nothing else. Ctrl+D is the only key bound there. At 24 by 8 the seven bands draw with a one-row body. At 119 columns the list draws across the whole width, and at 120 columns or wider a 47-column detail column draws beside a │ rule.` No change needed. `MIN_COLS = 24` and `MIN_ROWS = 8` (`src/view/mod.rs:34-37`), `TOO_SMALL = "Too small · Ctrl+D exit"` (`src/view/mod.rs:40`), the body is `rows - 7` (`src/view/mod.rs:81-118`), `WIDE = 120` and `DETAIL_WIDTH = 47` (`src/view/panes.rs:36-42`).
- Line 930, `The Chat tab's first footer line is 67 columns and its second is 55. The chat keys all carry the same priority, so below 67 columns they drop from the right: Enter type first, then PgUp/PgDn page, then ↑↓ scroll. The Inbox line is 70 columns, and Enter open is the first label it loses below that width.` No change needed. The labels and their order are `src/keys.rs:14-120` and `src/keys.rs:487-560`, the separator is ` · ` (`src/view/footer.rs:27`), and the priority order is `src/keys.rs:1281-1298`.

#### 6.6 Plain output and small terminals To add

- `--bell`, which the guide never names. It rings the terminal bell once when a read finds more open inbox items than the read before, and it is off by default (`src/lib.rs:60-61`, `src/lib.rs:135`, `src/app.rs:175-190`). `bots ui --bell` forwards it (`.skilled/bin/bots.cjs:3064`), and the usage line is `  ui [--ascii] [--bell]` (`.skilled/bin/bots.cjs:170`).
- The two missing ASCII glyphs: `!` for `needs_you` and `?` for `unknown` (`src/theme.rs:55-64`).
- The `--mono` condition on both paths: the binary draws mono when `NO_COLOR` is set to a value that is not empty or when `TERM` is `dumb` (`src/lib.rs:101-108`), and the verb adds `--mono` only for a non-empty `NO_COLOR` (`.skilled/bin/bots.cjs:3061-3062`).

### 6.7 When it will not open

#### 6.7 When it will not open Wrong today

- Line 945, `bots: ui-unavailable: no .skilled/crates/bots-tui in <path>. The screen ships only in a source checkout, so build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` Wrong, the line is short. The merged line ends `. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data` (`.skilled/bin/bots.cjs:3030`).
- Line 946, `bots: ui-not-built: no bots-ui binary at <path>. Build it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` Wrong, the line is short. The merged line ends `. Meanwhile bots status, bots activity, bots inbox and bots routines show the same data` (`.skilled/bin/bots.cjs:3044`).
- Line 952, `None of the three names the CLI reads that show the same data.` Wrong. Two of the three name them in the line itself, `ui-unavailable` and `ui-not-built` (`.skilled/bin/bots.cjs:3030`, `.skilled/bin/bots.cjs:3044`). Only `ui-contract-mismatch` does not (`.skilled/bin/bots.cjs:3055`).
- Line 947, `bots: ui-contract-mismatch: <path> speaks contract <code>, this verb speaks contract <n>. Rebuild it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml` No change needed. The merged line is `bots: ui-contract-mismatch: ${bin} speaks contract ${speaks}, this verb speaks contract ${contract}. Rebuild it with cargo build --release --manifest-path .skilled/crates/bots-tui/Cargo.toml`, and `speaks` is `unknown` when the version line does not parse (`.skilled/bin/bots.cjs:3049-3057`).
- Line 942, `Each one exits 4 and starts nothing.` No change needed. `.skilled/bin/bots.cjs:3031`, `:3045` and `:3056`.
- Line 950, `A binary that does not start at all prints bots: ui did not start: <reason> and the verb exits 1.` No change needed. `.skilled/bin/bots.cjs:3066-3068`.
- Line 938, `the Skilled tree holds no .skilled/crates/bots-tui` No change needed. The check is `fs.existsSync(crateDir)` on `<skilledTree>/.skilled/crates/bots-tui` (`.skilled/bin/bots.cjs:3028-3032`).

#### 6.7 When it will not open To add

- The two full refusal lines with the sentence naming the four reads, `bots status`, `bots activity`, `bots inbox` and `bots routines` (`.skilled/bin/bots.cjs:3030`, `.skilled/bin/bots.cjs:3044`).
- The contract-mismatch line is the one that names no read, so the sentence "run those four while the screen is down" still applies to it (`.skilled/bin/bots.cjs:3055`).
- The hang-up. When the terminal hangs up, the screen quits by itself within three seconds with exit code 129, which is 128 plus SIGHUP, and it needs no SIGTERM (`src/terminal.rs:262`, `src/state.rs:888`, `tests/pty_smoke.rs:1235-1263`, `tests/pty_smoke.rs:1067`).
- The screen's own exit codes: 0 for a second `Ctrl+C` or `Ctrl+D` or a closed input, 1 for a lost thread or a terminal error, 2 for a usage error, 101 for a panic, and 128 plus N for signal N (`src/lib.rs:2`, `src/lib.rs:228-234`, `src/state.rs:888`, `src/app.rs:128-130`).
