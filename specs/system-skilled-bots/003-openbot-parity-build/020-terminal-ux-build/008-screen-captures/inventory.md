---
title: "Inventory: Phase 8: screen-captures"
description: "Every screen and UI state of the bots-ui terminal app, derived from the crate source, with how each is reached, its size, its source line and whether it is shot."
trigger_phrases:
  - "screen captures inventory"
  - "bots-ui screen inventory"
importance_tier: "normal"
contextType: "general"
---

# Inventory

Every screen and UI state the bots-ui crate draws, derived from the crate source at the Base sha in implementation-summary.md. A row whose Shot cell reads yes has a shot in captures/before. A row that reads unreachable names why no scenario or key sequence reaches it. The chat-typing, chat-sending and chat-working rows draw the chat composer, the input line under the transcript (src/state.rs:3541).

## Before set

| Row | State | Reached by | Size | Source | Shot |
| --- | --- | --- | --- | --- | --- |
| B01 | activity-loading | scenario `activity=slow`, args `-`, env `-`, steps `wait 4 bots ; nosettle`, expect `Loading…  bots activity --json` | 140x40 | src/view/panes.rs:432, src/view/panes.rs:558 | yes |
| B02 | activity-error | scenario `activity=fail`, args `-`, env `-`, steps `-`, expect `bots: activity --json exited 1: index locked` | 140x40 | src/view/panes.rs:451, src/view/panes.rs:559 | yes |
| B03 | activity-stale | scenario `-`, args `-`, env `-`, steps `wait Needs you ; scenario activity=fail ; key r ; wait stale`, expect `Activity · stale` | 140x40 | src/view/panes.rs:465, src/view/panes.rs:565 | yes |
| B04 | activity-empty | scenario `activity=empty`, args `-`, env `-`, steps `-`, expect `No activity yet.` | 140x40 | src/view/panes.rs:95, src/view/panes.rs:561 | yes |
| B05 | activity-rows | scenario `-`, args `-`, env `-`, steps `-`, expect `Activity · 7 groups · 10 rows` | 140x40 | src/view/panes.rs:562, src/view/panes.rs:681 | yes |
| B06 | inbox-loading | scenario `inbox=slow`, args `-`, env `-`, steps `key M-2 ; wait 4 bots ; nosettle`, expect `Loading…  bots inbox --json` | 140x40 | src/view/panes.rs:432, src/view/panes.rs:872 | yes |
| B07 | inbox-error | scenario `inbox=fail`, args `-`, env `-`, steps `key M-2`, expect `bots: inbox --json exited 1: index locked` | 140x40 | src/view/panes.rs:451, src/view/panes.rs:873 | yes |
| B08 | inbox-stale | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; scenario inbox=fail ; key r ; wait stale`, expect `Inbox · stale` | 140x40 | src/view/panes.rs:465, src/view/panes.rs:879 | yes |
| B09 | inbox-empty | scenario `inbox=empty`, args `-`, env `-`, steps `key M-2`, expect `No open or expired items.` | 140x40 | src/view/panes.rs:101, src/view/panes.rs:875 | yes |
| B10 | inbox-rows | scenario `-`, args `-`, env `-`, steps `key M-2`, expect `Inbox · 2 open · 1 expired` | 140x40 | src/view/panes.rs:876, src/view/panes.rs:932 | yes |
| B11 | routines-loading | scenario `routines=slow`, args `-`, env `-`, steps `key M-3 ; wait 4 bots ; nosettle`, expect `Loading…  bots routines --json` | 140x40 | src/view/panes.rs:432, src/view/panes.rs:1170 | yes |
| B12 | routines-error | scenario `routines=fail`, args `-`, env `-`, steps `key M-3`, expect `bots: routines --json exited 1: index locked` | 140x40 | src/view/panes.rs:451, src/view/panes.rs:1171 | yes |
| B13 | routines-stale | scenario `-`, args `-`, env `-`, steps `key M-3 ; wait every 6h ; scenario routines=fail ; key r ; wait stale`, expect `Routines · stale` | 140x40 | src/view/panes.rs:465, src/view/panes.rs:1177 | yes |
| B14 | routines-empty | scenario `routines=empty`, args `-`, env `-`, steps `key M-3`, expect `No routine yet.` | 140x40 | src/view/panes.rs:52, src/view/panes.rs:1173 | yes |
| B15 | routines-rows | scenario `-`, args `-`, env `-`, steps `key M-3`, expect `Routines · 2 routines` | 140x40 | src/view/panes.rs:1174, src/view/panes.rs:1215 | yes |
| B16 | first-run | scenario `status=empty activity=empty inbox=empty routines=empty`, args `-`, env `-`, steps `-`, expect `First run · no bot in this repository yet` | 140x40 | src/view/panes.rs:106, src/view/panes.rs:617 | yes |
| B17 | header | scenario `-`, args `-`, env `-`, steps `-`, expect `bots · 4 bots · index` | 140x40 | src/view/header.rs:83, src/view/header.rs:124 | yes |
| B18 | header-status-failed | scenario `status=fail`, args `-`, env `-`, steps `-`, expect `status failed` | 140x40 | src/view/header.rs:90, src/view/header.rs:134 | yes |
| B19 | header-stale | scenario `status=file:status-stale.json`, args `-`, env `-`, steps `-`, expect `stale` | 140x40 | src/view/header.rs:96, src/view/header.rs:49 | yes |
| B20 | header-listener-down | scenario `status=file:status-listener-down.json`, args `-`, env `-`, steps `-`, expect `listener down` | 140x40 | src/view/header.rs:116 | yes |
| B21 | tabs-bar | scenario `-`, args `-`, env `-`, steps `-`, expect `[1 Activity]  2 Inbox   3 Routines   4 Chat` | 140x40 | src/view/tabs.rs:32, src/view/tabs.rs:63 | yes |
| B22 | banner | scenario `-`, args `-`, env `-`, steps `-`, expect `! 2 pending approvals · Alt+2 → inbox` | 140x40 | src/view/banner.rs:68, src/view/banner.rs:79 | yes |
| B23 | chat-loading | scenario `chat-transcript=slow`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter ; nosettle`, expect `Loading…  bots chat hello --transcript --json` | 140x40 | src/view/panes.rs:1922 | yes |
| B24 | chat-error | scenario `chat-transcript=fail`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter`, expect `No messages yet. The last read failed.` | 140x40 | src/view/panes.rs:1938 | yes |
| B25 | chat-stale | scenario `-`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; scenario chat-transcript=fail ; key r ; wait Messages from the last successful read stay on screen.`, expect `Messages from the last successful read stay on screen.` | 140x40 | src/view/panes.rs:1528 | yes |
| B26 | chat-empty | scenario `chat-transcript=chat-empty`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter`, expect `Press Enter, type a line and press Enter to send it to hello.` | 140x40 | src/view/panes.rs:1941, src/view/panes.rs:1943 | yes |
| B27 | chat-rows | scenario `-`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter`, expect `what changed on main since yesterday?` | 140x40 | src/view/panes.rs:1955, src/view/panes.rs:1960 | yes |
| B28 | chat-no-bots | scenario `status=empty activity=empty inbox=empty routines=empty`, args `-`, env `-`, steps `key M-4`, expect `No bots installed.` | 140x40 | src/view/panes.rs:1971 | yes |
| B29 | chat-no-bot | scenario `-`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Escape`, expect `No bot chosen. Press b to choose one.` | 140x40 | src/view/panes.rs:1973 | yes |
| B30 | chat-picker-bots | scenario `-`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot`, expect `› archive` | 140x40 | src/view/panes.rs:1320, src/view/panes.rs:1410 | yes |
| B31 | chat-picker-conversations | scenario `-`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key b ; wait standup`, expect `standup` | 140x40 | src/view/panes.rs:1338, src/view/panes.rs:1364 | yes |
| B32 | chat-typing | scenario `-`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter`, expect `> Enter sends` | 140x40 | src/view/panes.rs:1559, src/view/panes.rs:1585 | yes |
| B33 | chat-sending | scenario `chat-transcript=file:chat-sending.json chat-message=chat-slow`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter ; wait is the release ready? ; key Enter ; type hi ; key Enter ; nosettle`, expect `sending…` | 140x40 | src/view/panes.rs:1306, src/view/panes.rs:1828 | yes |
| B34 | chat-working | scenario `chat-transcript=file:chat-sending.json chat-message=chat-slow`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter ; wait is the release ready? ; key Enter ; type hi ; key Enter ; nosettle`, expect `· hello · working…` | 140x40 | src/view/panes.rs:1517 | yes |
| B35 | chat-unanswered | scenario `chat-transcript=file:chat-unanswered.json`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter`, expect `no reply yet` | 140x40 | src/view/panes.rs:1434 | yes |
| B36 | chat-parked | scenario `chat-transcript=file:chat-parked.json`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter`, expect `needs you: Ship the release?` | 140x40 | src/view/panes.rs:1439, src/view/panes.rs:1495 | yes |
| B37 | chat-failed | scenario `chat-transcript=file:chat-failed.json`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter`, expect `failed: executor exited 1` | 140x40 | src/view/panes.rs:1441, src/view/panes.rs:1495 | yes |
| B38 | chat-redacted | scenario `chat-transcript=file:chat-redacted.json`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter`, expect `[redacted: release-token]` | 140x40 | src/view/panes.rs:1495, src/view/panes.rs:1878 | yes |
| B39 | chat-earlier-newer | scenario `-`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; type one ; key Enter ; wait 6 messages ; type two ; key Enter ; wait 8 messages ; type three ; key Enter ; wait 10 messages ; type four ; key Enter ; wait 12 messages ; key Escape ; key Up`, expect `↑ 3 earlier messages · PgUp` | 140x40 | src/view/panes.rs:1485, src/view/panes.rs:1493 | yes |
| B40 | overlay-approval | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once`, expect `Approve once` | 140x40 | src/view/overlay.rs:345, src/state.rs:2924 | yes |
| B41 | overlay-question | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Down ; wait Which channel? ; key Enter ; wait Question`, expect `Question` | 140x40 | src/view/overlay.rs:347, src/view/overlay.rs:232 | yes |
| B42 | overlay-typing | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once ; key t ; wait type answer ; type ship it`, expect `typing · single-key shortcuts paused` | 140x40 | src/view/overlay.rs:73, src/view/overlay.rs:274 | yes |
| B43 | overlay-sending | scenario `answer=hold-answer`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait keys locked`, expect `keys locked` | 140x40 | src/view/overlay.rs:74 | yes |
| B44 | overlay-refused | scenario `answer=refuse-not-approved`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait not-approved`, expect `not-approved` | 140x40 | src/view/overlay.rs:75 | yes |
| B45 | overlay-gone | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Down ; key Down ; wait Delete the old runs? ; key Enter ; wait This item is no longer open.`, expect `This item is no longer open. Esc closes.` | 140x40 | src/view/overlay.rs:76, src/view/overlay.rs:282 | yes |
| B46 | overlay-grant-row | scenario `inbox=file:inbox.grant.json`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter ; wait Approve and stop asking for post`, expect `Approve and stop asking for post from hello until` | 140x40 | src/state.rs:2932, src/view/overlay.rs:247 | yes |
| B47 | overlay-grant-confirm | scenario `inbox=file:inbox.grant.json`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter ; wait Approve and stop asking for post ; key 2 ; wait waiting for Enter`, expect `waiting for Enter · nothing is written yet` | 140x40 | src/view/overlay.rs:267, src/view/overlay.rs:381 | yes |
| B48 | inbox-approved | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once ; key y ; wait approved ; nosettle`, expect `approved` | 140x40 | src/view/panes.rs:807, src/view/panes.rs:964 | yes |
| B49 | inbox-denied | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter ; wait n deny ; key n ; wait denied ; nosettle`, expect `denied` | 140x40 | src/view/panes.rs:808, src/view/panes.rs:964 | yes |
| B50 | inbox-answered | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter ; wait t type ; key t ; wait type answer ; type yes please ; key Enter ; wait answered ; nosettle`, expect `answered` | 140x40 | src/view/panes.rs:809, src/view/panes.rs:964 | yes |
| B51 | inbox-expired-note | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; wait Expired items stay listed`, expect `Expired items stay listed and cannot be answered.` | 140x40 | src/view/panes.rs:923, src/view/panes.rs:45 | yes |
| B52 | palette | scenario `-`, args `-`, env `-`, steps `key / ; wait Commands`, expect `Commands` | 140x40 | src/view/mod.rs:387 | yes |
| B53 | palette-filter | scenario `-`, args `-`, env `-`, steps `key / ; wait Commands ; type run ; wait /run`, expect `/run` | 140x40 | src/view/mod.rs:405 | yes |
| B54 | palette-confirm-panel | scenario `-`, args `-`, env `-`, steps `key / ; wait Commands ; type run ; wait › run ; key Enter ; wait Send bots run`, expect `confirm  Send bots run -- hello?` | 140x40 | src/view/mod.rs:444, src/view/mod.rs:163 | yes |
| B55 | palette-confirm-compact | scenario `-`, args `-`, env `-`, steps `key / ; wait Commands ; type run ; wait › run ; key Enter ; wait Send bots run`, expect `Send bots run -- hello? Nothing is sent before Enter or y.` | 140x12 | src/view/mod.rs:460, src/view/mod.rs:158 | yes |
| B56 | help-panel | scenario `-`, args `-`, env `-`, steps `key ? ; wait Keys · Activity tab`, expect `Keys · Activity tab` | 140x40 | src/state.rs:1563, src/view/mod.rs:480 | yes |
| B57 | row-filter | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key / ; wait Commands ; type filter hello ; key Enter`, expect `filter hello` | 140x40 | src/view/panes.rs:476, src/state.rs:2135 | yes |
| B58 | row-filter-miss | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key / ; wait Commands ; type filter zzz ; key Enter`, expect `Nothing matches zzz.` | 140x40 | src/view/panes.rs:483 | yes |
| B59 | detail-wide | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release?`, expect `Enter opens the overlay.` | 140x40 | src/view/panes.rs:1001, src/view/panes.rs:1011 | yes |
| B60 | no-row-selected | scenario `activity=empty`, args `-`, env `-`, steps `-`, expect `No row selected.` | 140x40 | src/view/panes.rs:579, src/view/panes.rs:112 | yes |
| B61 | status-working | scenario `-`, args `-`, env `-`, steps `-`, expect `1 working · read` | 140x40 | src/view/footer.rs:119, src/view/footer.rs:205 | yes |
| B62 | status-failure-line | scenario `status=fail`, args `-`, env `-`, steps `-`, expect `bots: status --json exited 1: index locked` | 140x40 | src/view/footer.rs:114, src/view/footer.rs:205 | yes |
| B63 | status-rerun | scenario `answer=hang`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait landed Re-run: 40`, expect `landed Re-run:` | 260x40 | src/view/footer.rs:139, src/view/footer.rs:152 | yes |
| B64 | status-notice | scenario `-`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter ; key Enter ; type hi​ ; key Enter`, expect `Removed 1 hidden character before sending.` | 140x40 | src/state.rs:3388, src/view/footer.rs:169 | yes |
| B65 | status-exit-hint | scenario `-`, args `-`, env `-`, steps `wait Needs you ; key C-c ; nosettle`, expect `Second Ctrl+C quits` | 140x40 | src/state.rs:1242, src/view/footer.rs:145 | yes |
| B66 | footer-main | scenario `-`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter`, expect `Alt+1..4 tabs · [ ] cycle · ↑↓ scroll · PgUp/PgDn page · Enter type` | 140x40 | src/view/footer.rs:190, src/keys.rs:768 | yes |
| B67 | footer-inbox | scenario `-`, args `-`, env `-`, steps `key M-2`, expect `Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page · Enter open` | 140x40 | src/view/footer.rs:190, src/keys.rs:492 | yes |
| B68 | footer-list | scenario `-`, args `-`, env `-`, steps `-`, expect `Alt+1..4 tabs · [ ] cycle · ↑↓ jk select · PgUp/PgDn page` | 140x40 | src/view/footer.rs:190, src/keys.rs:444 | yes |
| B69 | footer-overlay | scenario `-`, args `-`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter`, expect `↑↓ move · 1-9 pick · t type · n deny · y approve once · Esc close` | 140x40 | src/view/footer.rs:190, src/keys.rs:583 | yes |
| B70 | footer-palette | scenario `-`, args `-`, env `-`, steps `key /`, expect `↑↓ select · type to filter · Bksp delete · Enter select · Esc close` | 140x40 | src/view/footer.rs:190, src/keys.rs:264 | yes |
| B71 | footer-too-small | scenario `-`, args `-`, env `-`, steps `-`, expect `Too small · Ctrl+D exit` | 24x7 | src/view/mod.rs:223, src/keys.rs:432 | yes |
| B72 | footer-chat | scenario `-`, args `-`, env `-`, steps `key M-4 ; wait Chat · choose a bot ; key Down ; key Down ; key Enter ; key Enter`, expect `type message · Enter send · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear` | 140x40 | src/view/footer.rs:190, src/keys.rs:784 | yes |
| B73 | footer-help | scenario `-`, args `-`, env `-`, steps `key ?`, expect `↑↓ scroll · PgUp/PgDn page · Esc/? close` | 140x40 | src/view/footer.rs:190, src/keys.rs:384 | yes |
| B74 | narrow | scenario `-`, args `-`, env `-`, steps `-`, expect `Activity · 7 groups · 10 rows` | 100x30 | src/view/panes.rs:284, src/view/panes.rs:681 | yes |
| B75 | wide | scenario `-`, args `-`, env `-`, steps `-`, expect `skilled-scratch/hello` | 140x40 | src/view/panes.rs:285, src/view/panes.rs:795 | yes |
| B76 | floor-too-small | scenario `-`, args `-`, env `-`, steps `-`, expect `Too small · Ctrl+D exit` | 23x8 | src/view/mod.rs:221, src/view/mod.rs:223 | yes |
| B77 | tight-activity | scenario `-`, args `-`, env `-`, steps `-`, expect `Activity · 7 groups · 1…` | 24x8 | src/view/panes.rs:365, src/view/panes.rs:681 | yes |
| B78 | tight-inbox | scenario `-`, args `-`, env `-`, steps `key M-2`, expect `Inbox · 2 open · 1 expi…` | 24x8 | src/view/panes.rs:365, src/view/panes.rs:891 | yes |
| B79 | tight-routines | scenario `-`, args `-`, env `-`, steps `key M-3`, expect `[3 Routines]` | 24x8 | src/view/footer.rs:76, src/view/footer.rs:195 | yes |
| B80 | tight-chat | scenario `-`, args `-`, env `-`, steps `key M-4 ; wait › archive ; key Down ; key Down ; key Enter`, expect `[hello] > (Enter to typ…` | 24x8 | src/view/panes.rs:1583, src/view/panes.rs:1586 | yes |
| B81 | no-color | scenario `-`, args `-`, env `NO_COLOR=1`, steps `-`, expect `bots · 4 bots · index` | 140x40 | src/lib.rs:101, src/theme.rs:169 | yes |
| B82 | term-dumb | scenario `-`, args `-`, env `TERM=dumb`, steps `-`, expect `bots · 4 bots · index` | 140x40 | src/lib.rs:103, src/theme.rs:169 | yes |
| B83 | ascii-activity | scenario `-`, args `--ascii`, env `-`, steps `-`, expect `Activity - 7 groups - 10 rows` | 140x40 | src/view/mod.rs:228, src/theme.rs:300 | yes |
| B84 | ascii-inbox | scenario `-`, args `--ascii`, env `-`, steps `key M-2`, expect `Inbox - 2 open - 1 expired` | 140x40 | src/view/mod.rs:228, src/theme.rs:300 | yes |
| B85 | ascii-routines | scenario `-`, args `--ascii`, env `-`, steps `key M-3`, expect `Routines - 2 routines` | 140x40 | src/view/mod.rs:228, src/theme.rs:300 | yes |
| B86 | ascii-chat | scenario `-`, args `--ascii`, env `-`, steps `key M-4 ; wait Chat - choose a bot ; key Down ; key Down ; key Enter`, expect `Chat - hello - 4 messages` | 140x40 | src/view/mod.rs:228, src/theme.rs:300 | yes |
| B87 | ascii-overlay | scenario `-`, args `--ascii`, env `-`, steps `key M-2 ; wait Ship the release? ; key Enter`, expect `Type an answer.` | 140x40 | src/theme.rs:301, src/view/mod.rs:228 | yes |
