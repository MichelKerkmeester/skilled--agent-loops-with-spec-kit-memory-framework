---
title: "Terminal screen captures"
description: "The current captures of the bots-ui terminal screen, with the tree, the binary version, the font and the time they were taken."
trigger_phrases:
  - "terminal screen captures"
  - "bots ui screenshots"
  - "bots ui terminal captures"
importance_tier: "normal"
contextType: "reference"
version: 1.3.1.0
---

# Terminal screen captures

Head: a2e3ffb31c732caf0ecad031cfdd4414e55749d4
tree: clean
bots-ui: bots-ui 0.1.0 contract 1, release build sha256 857f2ef695db958294a7300fb94518fc70d95966875296af51e31605e987aecb
taken: 2026-12-11, one run from 11:14 to 11:16 UTC, with shots 01 and 103 retaken minutes later from the same binary
font: JetBrainsMono Nerd Font 15, line height 1.33, the fallbacks Menlo, Apple Symbols, Arial Unicode and Apple Color Emoji
window: skipped

This set retakes every frame from `a2e3ffb31c7`, a clean crate, so the run record names that head alone. Since the 2026-12-08 set the screen changed in ways these pictures show: the tab strip carries the read age of the shown tab only, a tab whose read failed draws the error in place of a Loading line, and the Inbox footer leaves out `Enter open` and `↑↓ select` when there is no row to open (shots 07 and 09). The screen also keeps what the earlier set showed: a working row shows how long its run has worked, the bots column names a working bot's age and a bot that needs a look, the help panel lists `Alt+S health`, the command menu lists an `answer <bot>: <question>` entry for each waiting item, a failed run of a chat bot offers `a ask` in the footer, and `Alt+S` opens a health page that reads `never-run` as calm. The set holds 116 desktop and 16 phone shots, taken from one release binary built at that head with `cargo build --release --locked`. Shot 01 missed its loading text on the first pass and passed on a retake. Shot 103 drew correctly, but the `@` file list ranks this checkout's own files, and the repository has gained files that now rank above `payloads/status-stale.json`, so the retake waited for the list's key line `↑↓ move · Enter insert · Esc close` in place of that file name. Every frame became a picture through `render_wide.py`, the renderer this change keeps in its spec folder (`specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/scratch/capture/render_wide.py`), and its coverage report finds a face for every character the frames draw. The fixtures carry fixed dates, so the relative times on screen, such as `12d ago`, count from the day of the run and move with it. Every shot starts the screen with `--nerd-font`, so the bot icon on the input frame and the other icons draw. The flag is added by the harness, so the Args column leaves it out. The frames are drawn in JetBrainsMono Nerd Font, which holds those icons, and a glyph the face lacks falls back to Menlo, Apple Symbols, Arial Unicode and then Apple Color Emoji. The [contact sheet](./contact-sheet.html) shows every published picture on one page: these 132 frames and the 36 component pictures, 168 images for 168 PNG files.

Folders: `desktop/` and `mobile/`. A capture goes in `mobile/` when its grid is a phone grid, otherwise in `desktop/`. A real-window shot, when a set takes one, sits in `desktop/` too, with a `window-` filename prefix. This set took no window shots, so the Window column is `-` throughout.

The screen opens on the Chat tab with the input focused, so every Activity, Inbox and Routines shot switches tab first with `Alt+1` to `Alt+3` (`key M-1` in the Steps column). A Chat shot that needs the bot `hello` leaves the input with `Esc` and picks it with `b`. Shots 23, 24, 26 and 28 show the welcome block for loading, a refused read, a ready bot and no bot. Shot 29, chat-no-bot, stays gone: start-up always chooses a bot, so the screen does not reach it. A typed line that is sent types one character per step, because the screen reads a fast burst of characters as a paste and holds the `Enter` after it. In Steps, `<Esc>` stands for the escape byte of a mouse report and `<U+200B>` for a zero-width space.

Shot 56 leaves the input with `Esc` and waits for it to read `Enter to type` before it presses `?`, so the help panel lists the keys of the Chat tab at rest, `Alt+S health` among them. A `?` pressed while the input is typing lists the typing keys first.

Shots 97 to 104 cover the input and transcript work: the history search (`Ctrl+R`), the transcript search with its matches (`Ctrl+F`), the transcript viewer (`Ctrl+O`), the earlier-messages line naming the newest operator line above the window while scrolled, the dim queued line under a working send, the `@` file list open and narrowed, and the Chat tab in the Light theme. The `@` file list lists the folder the screen was started in, which for this set is the capture harness's own folder, so its paths are the harness files. The external editor hand-off (`Ctrl+G`) leaves the screen for the editor, so it has no shot.

A picture whose state ends in `-light` (shots 92 and 104) is drawn on Light's own page, a near-white background with dark default text, because the Light theme leaves the page colour to a light terminal. Every other picture is drawn on the dark default page.

Shots 105 to 111 draw the six fixture conversations the scenarios lane seeded, one per conversation and one scrolled up in the markdown one. All seven were taken in the same run as the rest. Each serves its conversation as the Chat transcript (`chat-transcript=file:conv-<name>.json`), renamed to the bot the screen opens on, `archive`, because the screen refuses a transcript that names another conversation. Their renderer looks in Arial Unicode and then Apple Color Emoji, so the CJK, the Arabic and the rocket emoji of shot 108 draw. Arabic draws in isolated forms from left to right, which says nothing about a real terminal.

Shot 112 serves a status payload that gives two bots an alias, `daily` for `digest` and `night-owl` for `nightly-report`, so the bots column and the Activity rows draw the alias in place of the id. Shot 113 presses `t` on the Chat tab, which opens the rename prompt for the conversation on screen. The loading shots 01, 06 and 11 hold the merged refresh as well as their own read, because the screen's first full read is one inbox call that names the other surfaces.

Shots 114 to 117 came in with the 2026-12-08 set. Shot 114 opens the health page with `Alt+S` in the default fixture world, where `hello` and `digest` are held by a waiting question and `archive` has a launchd job that is not loaded, so the page draws three blocks and not the calm line. Shot 115 opens the command menu and types `answer`, which leaves the two `answer <bot>: <question>` entries, one for each waiting item. Shots 116 and 117 serve a status payload in which `hello`'s last run failed with `crash (environment)`, as `refresh-failed-ask.json` and `status-failed-ask.json`, which `make-failed-ask.cjs` in the harness folder writes from the fixture CLI's own refresh, the way shot 112's alias payloads are made. With `hello` chosen on the Chat tab the footer offers `a ask` (shot 116), and after `a` the input holds the unsent line `Run 20261125T211304Z-e7d1c0a5 failed: crash (environment). What went wrong?` (shot 117).

Shot 94 sets `TMUX` empty, so the copy goes out as OSC 52 rather than to the capture's own tmux buffer, which no client reads.

| Shot | State | Args | Env | Steps | Size | Settle | Emulated | Window |
|---|---|---|---|---|---|---|---|---|
| 01 | activity-loading | - | - | `key M-1 ; wait Bots 4 ; nosettle` | 140x40 | nosettle | desktop/01-activity-loading.png | - |
| 02 | activity-error | - | - | `key M-1` | 140x40 | settled | desktop/02-activity-error.png | - |
| 03 | activity-stale | - | - | `key M-1 ; wait Needs you ; scenario activity=fail ; key r ; wait stale` | 140x40 | settled | desktop/03-activity-stale.png | - |
| 04 | activity-empty | - | - | `key M-1` | 140x40 | settled | desktop/04-activity-empty.png | - |
| 05 | activity-rows | - | - | `key M-1` | 140x40 | settled | desktop/05-activity-rows.png | - |
| 06 | inbox-loading | - | - | `key M-2 ; wait Bots 4 ; nosettle` | 140x40 | nosettle | desktop/06-inbox-loading.png | - |
| 07 | inbox-error | - | - | `key M-2` | 140x40 | settled | desktop/07-inbox-error.png | - |
| 08 | inbox-stale | - | - | `key M-2 ; wait Ship the release? ; scenario inbox=fail ; key r ; wait stale` | 140x40 | settled | desktop/08-inbox-stale.png | - |
| 09 | inbox-empty | - | - | `key M-2` | 140x40 | settled | desktop/09-inbox-empty.png | - |
| 10 | inbox-rows | - | - | `key M-2` | 140x40 | settled | desktop/10-inbox-rows.png | - |
| 11 | routines-loading | - | - | `key M-3 ; wait Bots 4 ; nosettle` | 140x40 | nosettle | desktop/11-routines-loading.png | - |
| 12 | routines-error | - | - | `key M-3` | 140x40 | settled | desktop/12-routines-error.png | - |
| 13 | routines-stale | - | - | `key M-3 ; wait every 6h ; scenario routines=fail ; key r ; wait stale` | 140x40 | settled | desktop/13-routines-stale.png | - |
| 14 | routines-empty | - | - | `key M-3` | 140x40 | settled | desktop/14-routines-empty.png | - |
| 15 | routines-rows | - | - | `key M-3` | 140x40 | settled | desktop/15-routines-rows.png | - |
| 16 | first-run | - | - | `key M-1` | 140x40 | settled | desktop/16-first-run.png | - |
| 17 | header | - | - | `key M-1` | 140x40 | settled | desktop/17-header.png | - |
| 18 | header-status-failed | - | - | `key M-1` | 140x40 | settled | desktop/18-header-status-failed.png | - |
| 19 | header-stale | - | - | `key M-1` | 140x40 | settled | desktop/19-header-stale.png | - |
| 20 | header-listener-down | - | - | `key M-1` | 140x40 | settled | desktop/20-header-listener-down.png | - |
| 21 | tabs-bar | - | - | `key M-1` | 140x40 | settled | desktop/21-tabs-bar.png | - |
| 22 | banner | - | - | `key M-1` | 140x40 | settled | desktop/22-banner.png | - |
| 23 | chat-loading | - | - | `wait Loading the conversation. ; nosettle` | 140x40 | nosettle | desktop/23-chat-loading.png | - |
| 24 | chat-error | - | - | - | 140x40 | settled | desktop/24-chat-error.png | - |
| 25 | chat-stale | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; scenario chat-transcript=fail ; key r ; wait Messages from the last successful read stay on screen.` | 140x40 | settled | desktop/25-chat-stale.png | - |
| 26 | chat-empty | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/26-chat-empty.png | - |
| 27 | chat-rows | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/27-chat-rows.png | - |
| 28 | chat-no-bots | - | - | - | 140x40 | settled | desktop/28-chat-no-bots.png | - |
| 30 | chat-picker-bots | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot` | 140x40 | settled | desktop/30-chat-picker-bots.png | - |
| 31 | chat-picker-conversations | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key b ; wait standup` | 140x40 | settled | desktop/31-chat-picker-conversations.png | - |
| 32 | chat-typing | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter` | 140x40 | settled | desktop/32-chat-typing.png | - |
| 33 | chat-sending | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait is the release ready? ; key Enter ; type h ; wait ❯ h ; type i ; wait ❯ hi ; key Enter ; nosettle` | 140x40 | nosettle | desktop/33-chat-sending.png | - |
| 34 | chat-working | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait is the release ready? ; key Enter ; type h ; wait ❯ h ; type i ; wait ❯ hi ; key Enter ; nosettle` | 140x40 | nosettle | desktop/34-chat-working.png | - |
| 35 | chat-unanswered | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/35-chat-unanswered.png | - |
| 36 | chat-parked | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/36-chat-parked.png | - |
| 37 | chat-failed | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/37-chat-failed.png | - |
| 38 | chat-redacted | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/38-chat-redacted.png | - |
| 39 | chat-earlier-newer | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; type a ; wait ❯ a ; key Enter ; wait 6 messages ; type b ; wait ❯ b ; key Enter ; wait 8 messages ; type c ; wait ❯ c ; key Enter ; wait 10 messages ; type d ; wait ❯ d ; key Enter ; wait 12 messages ; key Escape ; key Up ; key Up ; key Up` | 140x40 | settled | desktop/39-chat-earlier-newer.png | - |
| 40 | overlay-approval | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once` | 140x40 | settled | desktop/40-overlay-approval.png | - |
| 41 | overlay-question | - | - | `key M-2 ; wait Ship the release? ; key Down ; wait Which channel? ; key Enter ; wait Question` | 140x40 | settled | desktop/41-overlay-question.png | - |
| 42 | overlay-typing | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once ; key t ; wait type answer ; type ship it` | 140x40 | settled | desktop/42-overlay-typing.png | - |
| 43 | overlay-sending | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait keys locked` | 140x40 | settled | desktop/43-overlay-sending.png | - |
| 44 | overlay-refused | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait not-approved` | 140x40 | settled | desktop/44-overlay-refused.png | - |
| 45 | overlay-gone | - | - | `key M-2 ; wait Ship the release? ; key Down ; key Down ; wait Delete the old runs? ; key Enter ; wait This item is no longer open.` | 140x40 | settled | desktop/45-overlay-gone.png | - |
| 46 | overlay-grant-row | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve and stop asking for post` | 140x40 | settled | desktop/46-overlay-grant-row.png | - |
| 47 | overlay-grant-confirm | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve and stop asking for post ; key 2 ; wait waiting for Enter` | 140x40 | settled | desktop/47-overlay-grant-confirm.png | - |
| 48 | inbox-approved | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once ; key y ; wait approved ; nosettle` | 140x40 | nosettle | desktop/48-inbox-approved.png | - |
| 49 | inbox-denied | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait n deny ; key n ; wait denied ; nosettle` | 140x40 | nosettle | desktop/49-inbox-denied.png | - |
| 50 | inbox-answered | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait t type ; key t ; wait type answer ; type y ; wait > y ; key Enter ; wait answered ; nosettle` | 140x40 | nosettle | desktop/50-inbox-answered.png | - |
| 51 | inbox-expired-note | - | - | `key M-2 ; wait Ship the release? ; wait Expired items stay listed` | 140x40 | settled | desktop/51-inbox-expired-note.png | - |
| 52 | palette | - | - | `key Escape ; key / ; wait Commands` | 140x40 | settled | desktop/52-palette.png | - |
| 53 | palette-filter | - | - | `key Escape ; key / ; wait Commands ; type r ; wait ❯ r ; type u ; wait ❯ ru ; type n ; wait /run` | 140x40 | settled | desktop/53-palette-filter.png | - |
| 54 | palette-confirm-panel | - | - | `key Escape ; key / ; wait Commands ; type r ; wait ❯ r ; type u ; wait ❯ ru ; type n ; wait ❯ run ; key Enter ; wait Send bots run` | 140x40 | settled | desktop/54-palette-confirm-panel.png | - |
| 55 | palette-confirm-compact | - | - | `key Escape ; key / ; wait Commands ; type r ; wait ❯ r ; type u ; wait ❯ ru ; type n ; wait ❯ run ; key Enter` | 140x12 | settled | desktop/55-palette-confirm-compact.png | - |
| 56 | help-panel | - | - | `wait Message archive ; key Escape ; wait Enter to type ; key ?` | 140x40 | settled | desktop/56-help-panel.png | - |
| 57 | row-filter | - | - | `key M-2 ; wait Ship the release? ; key / ; wait Commands ; type f ; wait /f ; type i ; wait /fi ; type l ; wait /fil ; type t ; wait /filt ; type e ; wait /filte ; type r ; wait /filter ; type   ; wait /filter ; type h ; wait /filter h ; type e ; wait /filter he ; type l ; wait /filter hel ; type l ; wait /filter hell ; type o ; wait /filter hello ; key Enter` | 140x40 | settled | desktop/57-row-filter.png | - |
| 58 | row-filter-miss | - | - | `key M-2 ; wait Ship the release? ; key / ; wait Commands ; type f ; wait /f ; type i ; wait /fi ; type l ; wait /fil ; type t ; wait /filt ; type e ; wait /filte ; type r ; wait /filter ; type   ; wait /filter ; type z ; wait /filter z ; type z ; wait /filter zz ; type z ; wait /filter zzz ; key Enter` | 140x40 | settled | desktop/58-row-filter-miss.png | - |
| 59 | detail-wide | - | - | `key M-2 ; wait Ship the release?` | 140x40 | settled | desktop/59-detail-wide.png | - |
| 60 | no-row-selected | - | - | `key M-1` | 140x40 | settled | desktop/60-no-row-selected.png | - |
| 61 | status-working | - | - | `key M-1` | 140x40 | settled | desktop/61-status-working.png | - |
| 62 | status-failure-line | - | - | `key M-1` | 140x40 | settled | desktop/62-status-failure-line.png | - |
| 63 | status-rerun | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait landed Re-run: 40` | 260x40 | settled | desktop/63-status-rerun.png | - |
| 64 | status-notice | - | - | `wait Message archive ; type h ; wait ❯ h ; type i ; wait ❯ hi ; type <U+200B> ; wait ❯ hi ; key Enter` | 140x40 | settled | desktop/64-status-notice.png | - |
| 65 | status-exit-hint | - | - | `key M-1 ; wait Needs you ; key C-c ; nosettle` | 140x40 | nosettle | desktop/65-status-exit-hint.png | - |
| 66 | footer-main | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/66-footer-main.png | - |
| 67 | footer-inbox | - | - | `key M-2` | 140x40 | settled | desktop/67-footer-inbox.png | - |
| 68 | footer-list | - | - | `key M-1` | 140x40 | settled | desktop/68-footer-list.png | - |
| 69 | footer-overlay | - | - | `key M-2 ; wait Ship the release? ; key Enter` | 140x40 | settled | desktop/69-footer-overlay.png | - |
| 70 | footer-palette | - | - | `key Escape ; key /` | 140x40 | settled | desktop/70-footer-palette.png | - |
| 71 | footer-too-small | - | - | - | 24x7 | settled | desktop/71-footer-too-small.png | - |
| 72 | footer-chat | - | - | `wait Message archive` | 140x40 | settled | desktop/72-footer-chat.png | - |
| 73 | footer-help | - | - | `key Escape ; key ?` | 140x40 | settled | desktop/73-footer-help.png | - |
| 74 | narrow | - | - | `key M-1` | 100x30 | settled | desktop/74-narrow.png | - |
| 75 | wide | - | - | `key M-1` | 140x40 | settled | desktop/75-wide.png | - |
| 76 | floor-too-small | - | - | - | 23x8 | settled | desktop/76-floor-too-small.png | - |
| 77 | tight-activity | - | - | `key M-1` | 24x8 | settled | desktop/77-tight-activity.png | - |
| 78 | tight-inbox | - | - | `key M-2` | 24x8 | settled | desktop/78-tight-inbox.png | - |
| 79 | tight-routines | - | - | `key M-3` | 24x8 | settled | desktop/79-tight-routines.png | - |
| 80 | tight-chat | - | - | - | 24x8 | settled | desktop/80-tight-chat.png | - |
| 81 | no-color | - | `NO_COLOR=1` | `key M-1` | 140x40 | settled | desktop/81-no-color.png | - |
| 82 | term-dumb | - | `TERM=dumb` | `key M-1` | 140x40 | settled | desktop/82-term-dumb.png | - |
| 83 | ascii-activity | `--ascii` | - | `key M-1` | 140x40 | settled | desktop/83-ascii-activity.png | - |
| 84 | ascii-inbox | `--ascii` | - | `key M-2` | 140x40 | settled | desktop/84-ascii-inbox.png | - |
| 85 | ascii-routines | `--ascii` | - | `key M-3` | 140x40 | settled | desktop/85-ascii-routines.png | - |
| 86 | ascii-chat | `--ascii` | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/86-ascii-chat.png | - |
| 87 | ascii-overlay | `--ascii` | - | `key M-2 ; wait Ship the release? ; key Enter` | 140x40 | settled | desktop/87-ascii-overlay.png | - |
| 88 | welcome-one-bot | - | - | - | 140x40 | settled | desktop/88-welcome-one-bot.png | - |
| 89 | chat-held | - | - | `wait not a bot in this repository ; key Escape` | 140x40 | settled | desktop/89-chat-held.png | - |
| 90 | chat-notice-row | - | - | `wait Message archive ; type h ; wait ❯ h ; type i ; wait ❯ hi ; key Enter` | 140x40 | settled | desktop/90-chat-notice-row.png | - |
| 91 | chat-start | - | - | `wait Message archive` | 140x40 | settled | desktop/91-chat-start.png | - |
| 92 | theme-list-light | - | - | `wait Message archive ; key Escape ; key M-t ; wait Theme ; key Down ; key Down` | 140x40 | settled | desktop/92-theme-list-light.png | - |
| 93 | chat-markdown | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait fn cache_key` | 140x40 | settled | desktop/93-chat-markdown.png | - |
| 94 | chat-selection | - | `SSH_CONNECTION=shot TMUX=` | `wait Three merges ; type <Esc>[<0;37;26M ; type <Esc>[<32;60;26M ; type <Esc>[<32;80;26M ; type <Esc>[<0;80;26m` | 140x40 | settled | desktop/94-chat-selection.png | - |
| 95 | chat-jump-to-bottom | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; type a ; wait ❯ a ; key Enter ; wait 6 messages ; type b ; wait ❯ b ; key Enter ; wait 8 messages ; type c ; wait ❯ c ; key Enter ; wait 10 messages ; type d ; wait ❯ d ; key Enter ; wait 12 messages ; key Escape ; key PgUp` | 140x40 | settled | desktop/95-chat-jump-to-bottom.png | - |
| 96 | chat-fields-docked | - | - | `wait Message archive ; key Escape ; key d ; wait Detail` | 140x40 | settled | desktop/96-chat-fields-docked.png | - |
| 97 | chat-history-search | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; key C-r ; wait history: ; type m ; wait history: m ; type a ; wait history: ma ; type i ; wait history: mai ; type n ; wait history: main` | 140x40 | settled | desktop/97-chat-history-search.png | - |
| 98 | chat-transcript-search | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; key C-f ; wait search: ; type m ; wait search: m ; type a ; wait search: ma ; type i ; wait search: mai ; type n ; wait search: main ; key Enter` | 140x40 | settled | desktop/98-chat-transcript-search.png | - |
| 99 | chat-transcript-viewer | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; key C-o` | 140x40 | settled | desktop/99-chat-transcript-viewer.png | - |
| 100 | chat-sticky-header | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; type a ; wait ❯ a ; key Enter ; wait 6 messages ; type b ; wait ❯ b ; key Enter ; wait 8 messages ; key Escape ; key Up ; key Up ; key Up ; key Up` | 140x24 | settled | desktop/100-chat-sticky-header.png | - |
| 101 | chat-queued | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait is the release ready? ; key Enter ; type h ; wait ❯ h ; type i ; wait ❯ hi ; key Enter ; wait hello · working ; type t ; wait ❯ t ; type h ; wait ❯ th ; type a ; wait ❯ tha ; type n ; wait ❯ than ; type k ; wait ❯ thank ; type s ; wait ❯ thanks ; key Enter ; nosettle` | 140x40 | nosettle | desktop/101-chat-queued.png | - |
| 102 | chat-file-list | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; type @ ; wait Enter insert` | 140x40 | settled | desktop/102-chat-file-list.png | - |
| 103 | chat-file-list-narrowed | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; type @ ; wait Enter insert ; type s ; wait ❯ @s ; type t ; wait ❯ @st ; type a ; wait ❯ @sta ; type t ; wait ❯ @stat` | 140x40 | settled | desktop/103-chat-file-list-narrowed.png | - |
| 104 | chat-rows-light | `--theme light` | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/104-chat-rows-light.png | - |
| 105 | chat-fixture-markdown-every-block | - | - | `wait Message archive` | 140x40 | settled | desktop/105-chat-fixture-markdown-every-block.png | - |
| 106 | chat-fixture-code-languages | - | - | `wait Message archive` | 140x40 | settled | desktop/106-chat-fixture-code-languages.png | - |
| 107 | chat-fixture-long-wrapped | - | - | `wait Message archive` | 140x40 | settled | desktop/107-chat-fixture-long-wrapped.png | - |
| 108 | chat-fixture-cjk-and-emoji | - | - | `wait Message archive` | 140x40 | settled | desktop/108-chat-fixture-cjk-and-emoji.png | - |
| 109 | chat-fixture-failed-turn | - | - | `wait Message archive` | 140x40 | settled | desktop/109-chat-fixture-failed-turn.png | - |
| 110 | chat-fixture-empty-reply | - | - | `wait Message archive` | 140x40 | settled | desktop/110-chat-fixture-empty-reply.png | - |
| 111 | chat-fixture-markdown-earlier | - | - | `wait archive · 6 messages ; key Escape ; key PPage ; key PPage` | 140x40 | settled | desktop/111-chat-fixture-markdown-earlier.png | - |
| 112 | activity-aliases | - | - | `wait Message archive ; key M-1` | 140x40 | settled | desktop/112-activity-aliases.png | - |
| 113 | chat-rename-prompt | - | - | `wait Message archive ; key Escape ; key t` | 140x40 | settled | desktop/113-chat-rename-prompt.png | - |
| 114 | health-page | - | - | `wait Message archive ; key Escape ; key M-s ; wait Health` | 140x40 | settled | desktop/114-health-page.png | - |
| 115 | palette-answer-entry | - | - | `key Escape ; key / ; wait Commands ; type a ; wait /a ; type n ; wait /an ; type s ; wait /ans ; type w ; wait /answ ; type e ; wait /answe ; type r ; wait /answer` | 140x40 | settled | desktop/115-palette-answer-entry.png | - |
| 116 | chat-failed-ask-footer | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday?` | 140x40 | settled | desktop/116-chat-failed-ask-footer.png | - |
| 117 | chat-failed-ask-draft | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait a ask ; key a` | 140x40 | settled | desktop/117-chat-failed-ask-draft.png | - |

Phone shots were taken in the same run from the same binary. They sit at 46x36 in portrait and 92x12 in landscape.

| Shot | State | Args | Env | Steps | Size | Settle | Mobile |
|---|---|---|---|---|---|---|---|
| 01 | phone-activity | - | - | `key M-1` | 46x36 | settled | mobile/01-phone-activity.png |
| 02 | phone-inbox | - | - | `key M-2` | 46x36 | settled | mobile/02-phone-inbox.png |
| 03 | phone-routines | - | - | `key M-3` | 46x36 | settled | mobile/03-phone-routines.png |
| 04 | phone-chat | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 46x36 | settled | mobile/04-phone-chat.png |
| 05 | phone-approval | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once` | 46x36 | settled | mobile/05-phone-approval.png |
| 06 | phone-typing | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter` | 46x36 | settled | mobile/06-phone-typing.png |
| 07 | phone-empty | - | - | `key M-1` | 46x36 | settled | mobile/07-phone-empty.png |
| 08 | wide-activity | - | - | `key M-1` | 92x12 | settled | mobile/08-wide-activity.png |
| 09 | wide-inbox | - | - | `key M-2` | 92x12 | settled | mobile/09-wide-inbox.png |
| 10 | wide-routines | - | - | `key M-3` | 92x12 | settled | mobile/10-wide-routines.png |
| 11 | wide-chat | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 92x12 | settled | mobile/11-wide-chat.png |
| 12 | wide-approval | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once` | 92x12 | settled | mobile/12-wide-approval.png |
| 13 | wide-typing | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait Two threads wait on you ; key Enter` | 92x12 | settled | mobile/13-wide-typing.png |
| 14 | wide-empty | - | - | `key M-1` | 92x12 | settled | mobile/14-wide-empty.png |
| 15 | phone-start | - | - | `wait Message archive` | 46x36 | settled | mobile/15-phone-start.png |
| 16 | wide-start | - | - | `wait Message archive` | 92x12 | settled | mobile/16-wide-start.png |
