# Captures: after

Head: 2a9388c5ad0f7fac43cebe9bb1411d8e4cc9d806
bots-ui: bots-ui 0.1.0 contract 1
window: skipped

| Shot | State | Args | Env | Steps | Size | Settle | Emulated | Window |
|---|---|---|---|---|---|---|---|---|
| 01 | activity-loading | - | - | `key M-1 ; wait 4 bots ; nosettle` | 140x40 | nosettle | emulated/01-activity-loading.png | - |
| 02 | activity-error | - | - | `key M-1` | 140x40 | settled | emulated/02-activity-error.png | - |
| 03 | activity-stale | - | - | `key M-1 ; wait Needs you ; scenario activity=fail ; key r ; wait stale` | 140x40 | settled | emulated/03-activity-stale.png | - |
| 04 | activity-empty | - | - | `key M-1` | 140x40 | settled | emulated/04-activity-empty.png | - |
| 05 | activity-rows | - | - | `key M-1` | 140x40 | settled | emulated/05-activity-rows.png | - |
| 06 | inbox-loading | - | - | `key M-2 ; wait 4 bots ; nosettle` | 140x40 | nosettle | emulated/06-inbox-loading.png | - |
| 07 | inbox-error | - | - | `key M-2` | 140x40 | settled | emulated/07-inbox-error.png | - |
| 08 | inbox-stale | - | - | `key M-2 ; wait Ship the release? ; scenario inbox=fail ; key r ; wait stale` | 140x40 | settled | emulated/08-inbox-stale.png | - |
| 09 | inbox-empty | - | - | `key M-2` | 140x40 | settled | emulated/09-inbox-empty.png | - |
| 10 | inbox-rows | - | - | `key M-2` | 140x40 | settled | emulated/10-inbox-rows.png | - |
| 11 | routines-loading | - | - | `key M-3 ; wait 4 bots ; nosettle` | 140x40 | nosettle | emulated/11-routines-loading.png | - |
| 12 | routines-error | - | - | `key M-3` | 140x40 | settled | emulated/12-routines-error.png | - |
| 13 | routines-stale | - | - | `key M-3 ; wait every 6h ; scenario routines=fail ; key r ; wait stale` | 140x40 | settled | emulated/13-routines-stale.png | - |
| 14 | routines-empty | - | - | `key M-3` | 140x40 | settled | emulated/14-routines-empty.png | - |
| 15 | routines-rows | - | - | `key M-3` | 140x40 | settled | emulated/15-routines-rows.png | - |
| 16 | first-run | - | - | `key M-1` | 140x40 | settled | emulated/16-first-run.png | - |
| 17 | header | - | - | `key M-1` | 140x40 | settled | emulated/17-header.png | - |
| 18 | header-status-failed | - | - | `key M-1` | 140x40 | settled | emulated/18-header-status-failed.png | - |
| 19 | header-stale | - | - | `key M-1` | 140x40 | settled | emulated/19-header-stale.png | - |
| 20 | header-listener-down | - | - | `key M-1` | 140x40 | settled | emulated/20-header-listener-down.png | - |
| 21 | tabs-bar | - | - | `key M-1` | 140x40 | settled | emulated/21-tabs-bar.png | - |
| 22 | banner | - | - | `key M-1` | 140x40 | settled | emulated/22-banner.png | - |
| 23 | chat-loading | - | - | `wait Loading the conversation. ; nosettle` | 140x40 | nosettle | emulated/23-chat-loading.png | - |
| 24 | chat-error | - | - | `-` | 140x40 | settled | emulated/24-chat-error.png | - |
| 25 | chat-stale | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; scenario chat-transcript=fail ; key r ; wait Messages from the last successful read stay on screen.` | 140x40 | settled | emulated/25-chat-stale.png | - |
| 26 | chat-empty | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | emulated/26-chat-empty.png | - |
| 27 | chat-rows | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | emulated/27-chat-rows.png | - |
| 28 | chat-no-bots | - | - | `-` | 140x40 | settled | emulated/28-chat-no-bots.png | - |
| 30 | chat-picker-bots | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot` | 140x40 | settled | emulated/30-chat-picker-bots.png | - |
| 31 | chat-picker-conversations | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key b ; wait standup` | 140x40 | settled | emulated/31-chat-picker-conversations.png | - |
| 32 | chat-typing | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter` | 140x40 | settled | emulated/32-chat-typing.png | - |
| 33 | chat-sending | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait is the release ready? ; key Enter ; type h ; wait ❯ h ; type i ; wait ❯ hi ; key Enter ; nosettle` | 140x40 | nosettle | emulated/33-chat-sending.png | - |
| 34 | chat-working | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait is the release ready? ; key Enter ; type h ; wait ❯ h ; type i ; wait ❯ hi ; key Enter ; nosettle` | 140x40 | nosettle | emulated/34-chat-working.png | - |
| 35 | chat-unanswered | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | emulated/35-chat-unanswered.png | - |
| 36 | chat-parked | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | emulated/36-chat-parked.png | - |
| 37 | chat-failed | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | emulated/37-chat-failed.png | - |
| 38 | chat-redacted | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | emulated/38-chat-redacted.png | - |
| 39 | chat-earlier-newer | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; type a ; wait ❯ a ; key Enter ; wait 6 messages ; type b ; wait ❯ b ; key Enter ; wait 8 messages ; type c ; wait ❯ c ; key Enter ; wait 10 messages ; type d ; wait ❯ d ; key Enter ; wait 12 messages ; key Escape ; key Up ; key Up ; key Up` | 140x40 | settled | emulated/39-chat-earlier-newer.png | - |
| 40 | overlay-approval | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once` | 140x40 | settled | emulated/40-overlay-approval.png | - |
| 41 | overlay-question | - | - | `key M-2 ; wait Ship the release? ; key Down ; wait Which channel? ; key Enter ; wait Question` | 140x40 | settled | emulated/41-overlay-question.png | - |
| 42 | overlay-typing | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once ; key t ; wait type answer ; type ship it` | 140x40 | settled | emulated/42-overlay-typing.png | - |
| 43 | overlay-sending | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait keys locked` | 140x40 | settled | emulated/43-overlay-sending.png | - |
| 44 | overlay-refused | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait not-approved` | 140x40 | settled | emulated/44-overlay-refused.png | - |
| 45 | overlay-gone | - | - | `key M-2 ; wait Ship the release? ; key Down ; key Down ; wait Delete the old runs? ; key Enter ; wait This item is no longer open.` | 140x40 | settled | emulated/45-overlay-gone.png | - |
| 46 | overlay-grant-row | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve and stop asking for post` | 140x40 | settled | emulated/46-overlay-grant-row.png | - |
| 47 | overlay-grant-confirm | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve and stop asking for post ; key 2 ; wait waiting for Enter` | 140x40 | settled | emulated/47-overlay-grant-confirm.png | - |
| 48 | inbox-approved | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once ; key y ; wait approved ; nosettle` | 140x40 | nosettle | emulated/48-inbox-approved.png | - |
| 49 | inbox-denied | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait n deny ; key n ; wait denied ; nosettle` | 140x40 | nosettle | emulated/49-inbox-denied.png | - |
| 50 | inbox-answered | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait t type ; key t ; wait type answer ; type y ; wait > y ; key Enter ; wait answered ; nosettle` | 140x40 | nosettle | emulated/50-inbox-answered.png | - |
| 51 | inbox-expired-note | - | - | `key M-2 ; wait Ship the release? ; wait Expired items stay listed` | 140x40 | settled | emulated/51-inbox-expired-note.png | - |
| 52 | palette | - | - | `key Escape ; key / ; wait Commands` | 140x40 | settled | emulated/52-palette.png | - |
| 53 | palette-filter | - | - | `key Escape ; key / ; wait Commands ; type r ; wait ❯ r ; type u ; wait ❯ ru ; type n ; wait /run` | 140x40 | settled | emulated/53-palette-filter.png | - |
| 54 | palette-confirm-panel | - | - | `key Escape ; key / ; wait Commands ; type r ; wait ❯ r ; type u ; wait ❯ ru ; type n ; wait ❯ run ; key Enter ; wait Send bots run` | 140x40 | settled | emulated/54-palette-confirm-panel.png | - |
| 55 | palette-confirm-compact | - | - | `key Escape ; key / ; wait Commands ; type r ; wait ❯ r ; type u ; wait ❯ ru ; type n ; wait ❯ run ; key Enter` | 140x12 | settled | emulated/55-palette-confirm-compact.png | - |
| 56 | help-panel | - | - | `key Escape ; key ?` | 140x40 | settled | emulated/56-help-panel.png | - |
| 57 | row-filter | - | - | `key M-2 ; wait Ship the release? ; key / ; wait Commands ; type f ; wait /f ; type i ; wait /fi ; type l ; wait /fil ; type t ; wait /filt ; type e ; wait /filte ; type r ; wait /filter ; type   ; wait /filter ; type h ; wait /filter h ; type e ; wait /filter he ; type l ; wait /filter hel ; type l ; wait /filter hell ; type o ; wait /filter hello ; key Enter` | 140x40 | settled | emulated/57-row-filter.png | - |
| 58 | row-filter-miss | - | - | `key M-2 ; wait Ship the release? ; key / ; wait Commands ; type f ; wait /f ; type i ; wait /fi ; type l ; wait /fil ; type t ; wait /filt ; type e ; wait /filte ; type r ; wait /filter ; type   ; wait /filter ; type z ; wait /filter z ; type z ; wait /filter zz ; type z ; wait /filter zzz ; key Enter` | 140x40 | settled | emulated/58-row-filter-miss.png | - |
| 59 | detail-wide | - | - | `key M-2 ; wait Ship the release?` | 140x40 | settled | emulated/59-detail-wide.png | - |
| 60 | no-row-selected | - | - | `key M-1` | 140x40 | settled | emulated/60-no-row-selected.png | - |
| 61 | status-working | - | - | `key M-1` | 140x40 | settled | emulated/61-status-working.png | - |
| 62 | status-failure-line | - | - | `key M-1` | 140x40 | settled | emulated/62-status-failure-line.png | - |
| 63 | status-rerun | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait landed Re-run: 40` | 260x40 | settled | emulated/63-status-rerun.png | - |
| 64 | status-notice | - | - | `wait Message archive ; type h ; wait ❯ h ; type i ; wait ❯ hi ; type <U+200B> ; wait ❯ hi ; key Enter` | 140x40 | settled | emulated/64-status-notice.png | - |
| 65 | status-exit-hint | - | - | `key M-1 ; wait Needs you ; key C-c ; nosettle` | 140x40 | nosettle | emulated/65-status-exit-hint.png | - |
| 66 | footer-main | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | emulated/66-footer-main.png | - |
| 67 | footer-inbox | - | - | `key M-2` | 140x40 | settled | emulated/67-footer-inbox.png | - |
| 68 | footer-list | - | - | `key M-1` | 140x40 | settled | emulated/68-footer-list.png | - |
| 69 | footer-overlay | - | - | `key M-2 ; wait Ship the release? ; key Enter` | 140x40 | settled | emulated/69-footer-overlay.png | - |
| 70 | footer-palette | - | - | `key Escape ; key /` | 140x40 | settled | emulated/70-footer-palette.png | - |
| 71 | footer-too-small | - | - | `-` | 24x7 | settled | emulated/71-footer-too-small.png | - |
| 72 | footer-chat | - | - | `wait Message archive` | 140x40 | settled | emulated/72-footer-chat.png | - |
| 73 | footer-help | - | - | `key Escape ; key ?` | 140x40 | settled | emulated/73-footer-help.png | - |
| 74 | narrow | - | - | `key M-1` | 100x30 | settled | emulated/74-narrow.png | - |
| 75 | wide | - | - | `key M-1` | 140x40 | settled | emulated/75-wide.png | - |
| 76 | floor-too-small | - | - | `-` | 23x8 | settled | emulated/76-floor-too-small.png | - |
| 77 | tight-activity | - | - | `key M-1` | 24x8 | settled | emulated/77-tight-activity.png | - |
| 78 | tight-inbox | - | - | `key M-2` | 24x8 | settled | emulated/78-tight-inbox.png | - |
| 79 | tight-routines | - | - | `key M-3` | 24x8 | settled | emulated/79-tight-routines.png | - |
| 80 | tight-chat | - | - | `-` | 24x8 | settled | emulated/80-tight-chat.png | - |
| 81 | no-color | - | NO_COLOR=1 | `key M-1` | 140x40 | settled | emulated/81-no-color.png | - |
| 82 | term-dumb | - | TERM=dumb | `key M-1` | 140x40 | settled | emulated/82-term-dumb.png | - |
| 83 | ascii-activity | --ascii | - | `key M-1` | 140x40 | settled | emulated/83-ascii-activity.png | - |
| 84 | ascii-inbox | --ascii | - | `key M-2` | 140x40 | settled | emulated/84-ascii-inbox.png | - |
| 85 | ascii-routines | --ascii | - | `key M-3` | 140x40 | settled | emulated/85-ascii-routines.png | - |
| 86 | ascii-chat | --ascii | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | emulated/86-ascii-chat.png | - |
| 87 | ascii-overlay | --ascii | - | `key M-2 ; wait Ship the release? ; key Enter` | 140x40 | settled | emulated/87-ascii-overlay.png | - |
| 88 | welcome-one-bot | - | - | `-` | 140x40 | settled | emulated/88-welcome-one-bot.png | - |
| 89 | chat-held | - | - | `wait not a bot in this repository ; key Escape` | 140x40 | settled | emulated/89-chat-held.png | - |
| 90 | chat-notice-row | - | - | `wait Message archive ; type h ; wait ❯ h ; type i ; wait ❯ hi ; key Enter` | 140x40 | settled | emulated/90-chat-notice-row.png | - |
| 91 | chat-start | - | - | `wait Message archive` | 140x40 | settled | emulated/91-chat-start.png | - |
| 92 | theme-list-light | - | - | `wait Message archive ; key Escape ; key M-t ; wait Theme ; key Down ; key Down` | 140x40 | settled | emulated/92-theme-list-light.png | - |
| 93 | chat-markdown | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait fn cache_key` | 140x40 | settled | emulated/93-chat-markdown.png | - |
| 94 | chat-selection | - | SSH_CONNECTION=shot TMUX= | `wait Three merges ; type <Esc>[<0;37;8M ; type <Esc>[<32;60;8M ; type <Esc>[<32;80;8M ; type <Esc>[<0;80;8m` | 140x40 | settled | emulated/94-chat-selection.png | - |
| 95 | chat-jump-to-bottom | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; type a ; wait ❯ a ; key Enter ; wait 6 messages ; type b ; wait ❯ b ; key Enter ; wait 8 messages ; type c ; wait ❯ c ; key Enter ; wait 10 messages ; type d ; wait ❯ d ; key Enter ; wait 12 messages ; key Escape ; key PgUp` | 140x40 | settled | emulated/95-chat-jump-to-bottom.png | - |
| 96 | chat-fields-docked | - | - | `wait Message archive ; key Escape ; key d ; wait Detail` | 140x40 | settled | emulated/96-chat-fields-docked.png | - |
| 97 | chat-history-search | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; key C-r ; wait history: ; type m ; wait history: m ; type a ; wait history: ma ; type i ; wait history: mai ; type n ; wait history: main` | 140x40 | settled | emulated/97-chat-history-search.png | - |
| 98 | chat-transcript-search | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; key C-f ; wait search: ; type m ; wait search: m ; type a ; wait search: ma ; type i ; wait search: mai ; type n ; wait search: main ; key Enter` | 140x40 | settled | emulated/98-chat-transcript-search.png | - |
| 99 | chat-transcript-viewer | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; key C-o` | 140x40 | settled | emulated/99-chat-transcript-viewer.png | - |
| 100 | chat-sticky-header | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; type a ; wait ❯ a ; key Enter ; wait 6 messages ; type b ; wait ❯ b ; key Enter ; wait 8 messages ; key Escape ; key Up ; key Up ; key Up ; key Up` | 140x24 | settled | emulated/100-chat-sticky-header.png | - |
| 101 | chat-queued | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait is the release ready? ; key Enter ; type h ; wait ❯ h ; type i ; wait ❯ hi ; key Enter ; wait hello is working ; type t ; wait ❯ t ; type h ; wait ❯ th ; type a ; wait ❯ tha ; type n ; wait ❯ than ; type k ; wait ❯ thank ; type s ; wait ❯ thanks ; key Enter ; nosettle` | 140x40 | nosettle | emulated/101-chat-queued.png | - |
| 102 | chat-file-list | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; type @ ; wait Enter insert` | 140x40 | settled | emulated/102-chat-file-list.png | - |
| 103 | chat-file-list-narrowed | - | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; wait Enter send ; type @ ; wait Enter insert ; type s ; wait ❯ @s ; type t ; wait ❯ @st ; type a ; wait ❯ @sta ; type t ; wait ❯ @stat` | 140x40 | settled | emulated/103-chat-file-list-narrowed.png | - |
| 104 | chat-rows-light | --theme light | - | `wait Message archive ; key Escape ; key b ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | emulated/104-chat-rows-light.png | - |
