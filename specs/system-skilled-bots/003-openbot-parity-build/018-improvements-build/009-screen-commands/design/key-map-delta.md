---
title: "Design: Screen commands key-map delta"
description: "The keys and palette writes phase 9 adds to the terminal screen, and the operator's approval of them."
trigger_phrases:
  - "screen commands key map delta"
  - "bots ui new keys"
importance_tier: "important"
contextType: "implementation"
version: 1.0.0.0
---

# Screen commands key-map delta

> Superseded on 2026-11-29 by the parity key map, `016-improvement-research/004-claude-code-ui-parity/design/key-map.md` (Q042). The screen builds to that map. This file stays as the record of the earlier approval.

This delta adds the keys and palette writes phase 9 binds to the approved terminal key map in `003-terminal-screen/001-ux-and-component-map/design/key-map.md`. A key not in it is not bound by this phase. It follows the approved parity key map and interaction spec of `016.004`.

---

## 1. NEW KEYS

| Key | Context | Action | Drawn label | Row |
|-----|---------|--------|-------------|-----|
| `/` | `main`, on every tab | Open a filter line for the visible list. Typing narrows it to rows whose bot id contains the text | `/ filter` | IO-25 |
| `r` | `main`, `inbox` | Refresh the visible tab now | `r refresh` | IO-25 |
| `j` | `list` | Move the selection down one row, as `Down` does | `j/k select` | IO-25 |
| `k` | `list` | Move the selection up one row, as `Up` does | `j/k select` | IO-25 |
| `?` | `main`, `inbox` | Open the help view, which lists every key of the current context | `? help` | IO-25 |
| `Enter` | `list`, on the Activity and Routines tabs | Drill into the selected row | `Enter open` | IO-25 |

`?` opens the command palette today, as `Ctrl+P` does. This delta moves `?` to the help view, and `Ctrl+P` keeps opening the palette. `Enter` already opens an item on the Inbox tab, and the delta adds the same key on Activity and Routines.

---

## 2. PALETTE WRITES

| Palette command | Runs | Confirm line | Row |
|-----------------|------|--------------|-----|
| run | `bots run -- <bot id>` | One line naming the verb and the bot id. `y` runs it, any other key closes | IO-12 |
| pause | `bots pause -- <bot id>` | One line naming the verb and the bot id. `y` runs it, any other key closes | IO-12 |
| resume | `bots resume -- <bot id>` | One line naming the verb and the bot id. `y` runs it, any other key closes | IO-12 |
| enable | `bots enable -- <bot id>` | One line naming the verb and the bot id. `y` runs it, any other key closes | IO-12 |
| disable | `bots disable -- <bot id>` | One line naming the verb and the bot id. `y` runs it, any other key closes | IO-12 |

Each write goes through the screen's write worker, as the answer flow does. The palette's read commands, open item and go to bot, need no confirm line.

---

## 3. THE APPROVAL RECORD

The operator approves this delta, and the record names the key set it covers so a later addition is visibly a new approval rather than a silent one.

| Field | Value |
|-------|-------|
| **Approved** | Met |
| **Approved by** | The operator, who answered "Approve as listed (Recommended)" through AskUserQuestion when asked to approve `/`, `r`, `j`, `k`, `?`, Enter on Activity and Routines, and the five palette writes behind a confirm line |
| **Approved on** | 2026-11-29 |
| **Key set approved** | The six keys in section 1 and the five palette writes in section 2 |
| **Recorded in** | This table, `acceptance-criteria.md` REQ-006's row and decision Q040 of `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md` |

A key added after 2026-11-29 is outside this approval.
