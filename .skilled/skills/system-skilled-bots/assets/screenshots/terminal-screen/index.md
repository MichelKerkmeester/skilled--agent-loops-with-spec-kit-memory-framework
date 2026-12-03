---
title: "Terminal screen captures"
description: "The current captures of the bots-ui terminal screen, with the head, the binary version and the font they were taken in."
trigger_phrases:
  - "terminal screen captures"
  - "bots ui screenshots"
importance_tier: "normal"
contextType: "reference"
version: 1.0.4.0
---

# Terminal screen captures

Head: a39b6ebe74a5c226927e5638f8a5921733ab0e87
bots-ui: bots-ui 0.1.0 contract 1
font: SF Mono Medium 15, line height 1
window: skipped

Folders: `desktop/` and `mobile/`. A capture goes in `mobile/` when its grid is a phone grid, otherwise in `desktop/`. A real-window shot, when a set takes one, sits in `desktop/` too, with a `window-` filename prefix. The after set took no window shots, so the Window column is `-` throughout.

| Shot | State | Args | Env | Steps | Size | Settle | Emulated | Window |
|---|---|---|---|---|---|---|---|---|
| 01 | activity-loading | - | - | `wait 4 bots ; nosettle` | 140x40 | nosettle | desktop/01-activity-loading.png | - |
| 02 | activity-error | - | - | `-` | 140x40 | settled | desktop/02-activity-error.png | - |
| 03 | activity-stale | - | - | `wait Needs you ; scenario activity=fail ; key r ; wait stale` | 140x40 | settled | desktop/03-activity-stale.png | - |
| 04 | activity-empty | - | - | `-` | 140x40 | settled | desktop/04-activity-empty.png | - |
| 05 | activity-rows | - | - | `-` | 140x40 | settled | desktop/05-activity-rows.png | - |
| 06 | inbox-loading | - | - | `key M-2 ; wait 4 bots ; nosettle` | 140x40 | nosettle | desktop/06-inbox-loading.png | - |
| 07 | inbox-error | - | - | `key M-2` | 140x40 | settled | desktop/07-inbox-error.png | - |
| 08 | inbox-stale | - | - | `key M-2 ; wait Ship the release? ; scenario inbox=fail ; key r ; wait stale` | 140x40 | settled | desktop/08-inbox-stale.png | - |
| 09 | inbox-empty | - | - | `key M-2` | 140x40 | settled | desktop/09-inbox-empty.png | - |
| 10 | inbox-rows | - | - | `key M-2` | 140x40 | settled | desktop/10-inbox-rows.png | - |
| 11 | routines-loading | - | - | `key M-3 ; wait 4 bots ; nosettle` | 140x40 | nosettle | desktop/11-routines-loading.png | - |
| 12 | routines-error | - | - | `key M-3` | 140x40 | settled | desktop/12-routines-error.png | - |
| 13 | routines-stale | - | - | `key M-3 ; wait every 6h ; scenario routines=fail ; key r ; wait stale` | 140x40 | settled | desktop/13-routines-stale.png | - |
| 14 | routines-empty | - | - | `key M-3` | 140x40 | settled | desktop/14-routines-empty.png | - |
| 15 | routines-rows | - | - | `key M-3` | 140x40 | settled | desktop/15-routines-rows.png | - |
| 16 | first-run | - | - | `-` | 140x40 | settled | desktop/16-first-run.png | - |
| 17 | header | - | - | `-` | 140x40 | settled | desktop/17-header.png | - |
| 18 | header-status-failed | - | - | `-` | 140x40 | settled | desktop/18-header-status-failed.png | - |
| 19 | header-stale | - | - | `-` | 140x40 | settled | desktop/19-header-stale.png | - |
| 20 | header-listener-down | - | - | `-` | 140x40 | settled | desktop/20-header-listener-down.png | - |
| 21 | tabs-bar | - | - | `-` | 140x40 | settled | desktop/21-tabs-bar.png | - |
| 22 | banner | - | - | `-` | 140x40 | settled | desktop/22-banner.png | - |
| 23 | chat-loading | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter ; nosettle` | 140x40 | nosettle | desktop/23-chat-loading.png | - |
| 24 | chat-error | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/24-chat-error.png | - |
| 25 | chat-stale | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; scenario chat-transcript=fail ; key r ; wait Messages from the last successful read stay on screen.` | 140x40 | settled | desktop/25-chat-stale.png | - |
| 26 | chat-empty | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/26-chat-empty.png | - |
| 27 | chat-rows | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/27-chat-rows.png | - |
| 28 | chat-no-bots | - | - | `key M-4` | 140x40 | settled | desktop/28-chat-no-bots.png | - |
| 29 | chat-no-bot | - | - | `key M-4 ; wait choose a bot ; key Escape` | 140x40 | settled | desktop/29-chat-no-bot.png | - |
| 30 | chat-picker-bots | - | - | `key M-4 ; wait choose a bot` | 140x40 | settled | desktop/30-chat-picker-bots.png | - |
| 31 | chat-picker-conversations | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key b ; wait standup` | 140x40 | settled | desktop/31-chat-picker-conversations.png | - |
| 32 | chat-typing | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter` | 140x40 | settled | desktop/32-chat-typing.png | - |
| 33 | chat-sending | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter ; wait is the release ready? ; key Enter ; type hi ; key Enter ; nosettle` | 140x40 | nosettle | desktop/33-chat-sending.png | - |
| 34 | chat-working | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter ; wait is the release ready? ; key Enter ; type hi ; key Enter ; nosettle` | 140x40 | nosettle | desktop/34-chat-working.png | - |
| 35 | chat-unanswered | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/35-chat-unanswered.png | - |
| 36 | chat-parked | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/36-chat-parked.png | - |
| 37 | chat-failed | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/37-chat-failed.png | - |
| 38 | chat-redacted | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/38-chat-redacted.png | - |
| 39 | chat-earlier-newer | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter ; type one ; key Enter ; wait 6 messages ; type two ; key Enter ; wait 8 messages ; type three ; key Enter ; wait 10 messages ; type four ; key Enter ; wait 12 messages ; key Escape ; key Up ; key Up ; key Up` | 140x40 | settled | desktop/39-chat-earlier-newer.png | - |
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
| 50 | inbox-answered | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait t type ; key t ; wait type answer ; type yes please ; key Enter ; wait answered ; nosettle` | 140x40 | nosettle | desktop/50-inbox-answered.png | - |
| 51 | inbox-expired-note | - | - | `key M-2 ; wait Ship the release? ; wait Expired items stay listed` | 140x40 | settled | desktop/51-inbox-expired-note.png | - |
| 52 | palette | - | - | `key / ; wait Commands` | 140x40 | settled | desktop/52-palette.png | - |
| 53 | palette-filter | - | - | `key / ; wait Commands ; type run ; wait /run` | 140x40 | settled | desktop/53-palette-filter.png | - |
| 54 | palette-confirm-panel | - | - | `key / ; wait Commands ; type run ; wait ❯ run ; key Enter ; wait Send bots run` | 140x40 | settled | desktop/54-palette-confirm-panel.png | - |
| 55 | palette-confirm-compact | - | - | `key / ; wait Commands ; type run ; wait ❯ run ; key Enter ; wait Send bots run` | 140x12 | settled | desktop/55-palette-confirm-compact.png | - |
| 56 | help-panel | - | - | `key ? ; wait Command menu` | 140x40 | settled | desktop/56-help-panel.png | - |
| 57 | row-filter | - | - | `key M-2 ; wait Ship the release? ; key / ; wait Commands ; type filter hello ; key Enter` | 140x40 | settled | desktop/57-row-filter.png | - |
| 58 | row-filter-miss | - | - | `key M-2 ; wait Ship the release? ; key / ; wait Commands ; type filter zzz ; key Enter` | 140x40 | settled | desktop/58-row-filter-miss.png | - |
| 59 | detail-wide | - | - | `key M-2 ; wait Ship the release?` | 140x40 | settled | desktop/59-detail-wide.png | - |
| 60 | no-row-selected | - | - | `-` | 140x40 | settled | desktop/60-no-row-selected.png | - |
| 61 | status-working | - | - | `-` | 140x40 | settled | desktop/61-status-working.png | - |
| 62 | status-failure-line | - | - | `-` | 140x40 | settled | desktop/62-status-failure-line.png | - |
| 63 | status-rerun | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait y approve once ; key y ; wait landed Re-run: 40` | 260x40 | settled | desktop/63-status-rerun.png | - |
| 64 | status-notice | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter ; key Enter ; type hi​ ; key Enter` | 140x40 | settled | desktop/64-status-notice.png | - |
| 65 | status-exit-hint | - | - | `wait Needs you ; key C-c ; nosettle` | 140x40 | nosettle | desktop/65-status-exit-hint.png | - |
| 66 | footer-main | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/66-footer-main.png | - |
| 67 | footer-inbox | - | - | `key M-2` | 140x40 | settled | desktop/67-footer-inbox.png | - |
| 68 | footer-list | - | - | `-` | 140x40 | settled | desktop/68-footer-list.png | - |
| 69 | footer-overlay | - | - | `key M-2 ; wait Ship the release? ; key Enter` | 140x40 | settled | desktop/69-footer-overlay.png | - |
| 70 | footer-palette | - | - | `key /` | 140x40 | settled | desktop/70-footer-palette.png | - |
| 71 | footer-too-small | - | - | `-` | 24x7 | settled | desktop/71-footer-too-small.png | - |
| 72 | footer-chat | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter ; key Enter` | 140x40 | settled | desktop/72-footer-chat.png | - |
| 73 | footer-help | - | - | `key ?` | 140x40 | settled | desktop/73-footer-help.png | - |
| 74 | narrow | - | - | `-` | 100x30 | settled | desktop/74-narrow.png | - |
| 75 | wide | - | - | `-` | 140x40 | settled | desktop/75-wide.png | - |
| 76 | floor-too-small | - | - | `-` | 23x8 | settled | desktop/76-floor-too-small.png | - |
| 77 | tight-activity | - | - | `-` | 24x8 | settled | desktop/77-tight-activity.png | - |
| 78 | tight-inbox | - | - | `key M-2` | 24x8 | settled | desktop/78-tight-inbox.png | - |
| 79 | tight-routines | - | - | `key M-3` | 24x8 | settled | desktop/79-tight-routines.png | - |
| 80 | tight-chat | - | - | `key M-4 ; wait ❯ archive ; key Down ; key Down ; key Enter` | 24x8 | settled | desktop/80-tight-chat.png | - |
| 81 | no-color | - | NO_COLOR=1 | `-` | 140x40 | settled | desktop/81-no-color.png | - |
| 82 | term-dumb | - | TERM=dumb | `-` | 140x40 | settled | desktop/82-term-dumb.png | - |
| 83 | ascii-activity | --ascii | - | `-` | 140x40 | settled | desktop/83-ascii-activity.png | - |
| 84 | ascii-inbox | --ascii | - | `key M-2` | 140x40 | settled | desktop/84-ascii-inbox.png | - |
| 85 | ascii-routines | --ascii | - | `key M-3` | 140x40 | settled | desktop/85-ascii-routines.png | - |
| 86 | ascii-chat | --ascii | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter` | 140x40 | settled | desktop/86-ascii-chat.png | - |
| 87 | ascii-overlay | --ascii | - | `key M-2 ; wait Ship the release? ; key Enter` | 140x40 | settled | desktop/87-ascii-overlay.png | - |

Phone shots record their own head, a39b6ebe74a5c226927e5638f8a5921733ab0e87. They sit at 46x36 in portrait and 92x12 in landscape.

| Shot | State | Args | Env | Steps | Size | Settle | Mobile |
|---|---|---|---|---|---|---|---|
| 01 | phone-activity | - | - | `-` | 46x36 | settled | mobile/01-phone-activity.png |
| 02 | phone-inbox | - | - | `key M-2` | 46x36 | settled | mobile/02-phone-inbox.png |
| 03 | phone-routines | - | - | `key M-3` | 46x36 | settled | mobile/03-phone-routines.png |
| 04 | phone-chat | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter` | 46x36 | settled | mobile/04-phone-chat.png |
| 05 | phone-approval | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once` | 46x36 | settled | mobile/05-phone-approval.png |
| 06 | phone-typing | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter ; wait what changed on main since yesterday? ; key Enter` | 46x36 | settled | mobile/06-phone-typing.png |
| 07 | phone-empty | - | - | `-` | 46x36 | settled | mobile/07-phone-empty.png |
| 08 | wide-activity | - | - | `-` | 92x12 | settled | mobile/08-wide-activity.png |
| 09 | wide-inbox | - | - | `key M-2` | 92x12 | settled | mobile/09-wide-inbox.png |
| 10 | wide-routines | - | - | `key M-3` | 92x12 | settled | mobile/10-wide-routines.png |
| 11 | wide-chat | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter` | 92x12 | settled | mobile/11-wide-chat.png |
| 12 | wide-approval | - | - | `key M-2 ; wait Ship the release? ; key Enter ; wait Approve once` | 92x12 | settled | mobile/12-wide-approval.png |
| 13 | wide-typing | - | - | `key M-4 ; wait choose a bot ; key Down ; key Down ; key Enter ; wait Two threads wait on you ; key Enter` | 92x12 | settled | mobile/13-wide-typing.png |
| 14 | wide-empty | - | - | `-` | 92x12 | settled | mobile/14-wide-empty.png |
