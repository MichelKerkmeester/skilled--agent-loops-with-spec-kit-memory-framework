---
title: "Approval question: key-map delta for phase 20"
description: "The four AskUserQuestion questions the coordinator asks the operator to approve or strike the rows of the phase 20 key-map delta, row by row."
trigger_phrases:
  - "key map delta approval question"
  - "phase 20 key map approval"
importance_tier: "important"
contextType: "implementation"
---

# Approval question: key-map delta for phase 20

The coordinator asks these four questions in one AskUserQuestion call. Each question groups rows of `design/key-map.md` section 1. The operator approves row by row (PD-17): `Approve` keeps every row of the group, and `Strike` strikes the rows the operator names in the answer's note, or the whole group when the note names none. A struck row goes on the `Struck rows:` line of section 7 of `design/key-map.md`.

The operator's requirement of 2026-12-02 is the reason for the phone rows: "Our app should also work seamlessly when opened as terminal in orca mobile app".

### Question 1

- **Header:** `Typing keys`
- **Question:** Approve the typing rows of the key-map delta? TX-02 readline keys (`Ctrl+A`, `Ctrl+E`, `Ctrl+W`, `Ctrl+K`, `Ctrl+Y`, `Alt+B`, `Alt+F`, `Alt+D`). TX-05 `Ctrl+R` history search. TX-06 `Enter` queues one line while a reply is out. TX-11 `Shift+Enter`, `Alt+Enter` and a backslash then `Enter` add a line feed. TX-13 `Ctrl+S` draft stash. TX-15 `Ctrl+G` external editor. TX-27 `Backspace` removes a whole paste chip. TX-28 `@` at a word start opens a file list. PH-03 a drag in the composer scrolls the transcript instead of walking the history.
- **Options:**
  - `Approve`: every row of this group builds as section 1 writes it.
  - `Strike`: the rows named in the note do not build. With no row named, the whole group is struck.

### Question 2

- **Header:** `Reading keys`
- **Question:** Approve the reading rows? TX-12 `Home` and `End` jump to the first and the newest message on the Chat tab. TX-16 `Ctrl+F` transcript search with `n` and `N`. TX-17 `Alt+T` theme list with live preview. TX-18 `Ctrl+O` full-screen transcript viewer. TX-19 `Alt+H` toggles code highlighting. If you approve TX-16 and the TX-24 row of question 3, say in the note which `Esc` acts first on the Chat tab when search results are open after a drill (K1).
- **Options:**
  - `Approve`: every row of this group builds as section 1 writes it.
  - `Strike`: the rows named in the note do not build. With no row named, the whole group is struck.

### Question 3

- **Header:** `Navigation`
- **Question:** Approve the navigation rows? PH-01 `Tab` and `Shift+Tab` switch tabs, so the phone switches in 2 taps instead of 5. TX-03 `d` opens a row's detail over the body below 120 columns, and `d` or `Esc` closes it. TX-24 `Esc` returns to the tab and row a drill left. TX-26 under the `--mouse` flag the wheel scrolls and a click selects a tab or a row. On the phone the flag costs the tap that opens the keyboard.
- **Options:**
  - `Approve`: every row of this group builds as section 1 writes it.
  - `Strike`: the rows named in the note do not build. With no row named, the whole group is struck.

### Question 4

- **Header:** `Footer labels`
- **Question:** Approve the footer rows? PH-02 new label tiers, so at 46 columns `Enter open`, `Enter type`, `n deny` and `y approve once` stay drawn. PH-05 (OX-13) `[ ] cycle`, `PgUp/PgDn page` and `Ctrl+C exit` move to the help panel, so line 1 of Activity reads `Alt+1..4 tabs · Tab cycle · ↑↓ jk select`. For your information, no answer needed: a prompt keeps opening with no chosen reply (PH-04), so a double tap on `Enter` cannot approve, and the first reply stays 2 taps. `Ctrl+C` stays unbound in the new modes, where `Esc` closes (K2).
- **Options:**
  - `Approve`: every row of this group builds as section 1 writes it.
  - `Strike`: the rows named in the note do not build. With no row named, the whole group is struck.

### Rows per question

| Question | Rows |
|----------|------|
| 1 | TX-02, TX-05, TX-06, TX-11, TX-13, TX-15, TX-27, TX-28, PH-03 |
| 2 | TX-12, TX-16, TX-17, TX-18, TX-19 |
| 3 | PH-01, TX-03, TX-24, TX-26 |
| 4 | PH-02, PH-05 |

Every row of section 1 of `design/key-map.md` is in exactly one question. PH-04 has no row, because section 6 decides it with no key change.
