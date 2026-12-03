---
title: "Approval question: key-map delta for phase 20"
description: "The four AskUserQuestion questions the coordinator asks the operator to approve or strike the rows of the phase 20 key-map delta, with K1 and the first-reply reopening carried as options."
trigger_phrases:
  - "key map delta approval question"
  - "phase 20 key map approval"
importance_tier: "important"
contextType: "implementation"
---

# Approval question: key-map delta for phase 20

The coordinator asks these four questions in one AskUserQuestion call. Each question groups rows of `design/key-map.md` section 1, and every operator choice is an option. `Approve` keeps every row of the group and `Strike` strikes the whole group. AskUserQuestion adds an `Other` choice to every question by itself, so this file defines no `Other` option. To strike some rows of a group and keep the rest, the operator answers `Other` with the row ids, because a group of up to nine rows cannot carry an option per row within four options. Each question's text tells the operator so. An `Other` answer replaces the chosen option, so in question 2 it also states the K1 choice, and in question 4 it states whether a prompt opens on its first reply. Where it does not, the first option's default stands. A struck row goes on the `Struck rows:` line of section 7 of `design/key-map.md`.

The operator's requirement of 2026-12-02 is the reason for the phone rows: "Our app should also work seamlessly when opened as terminal in orca mobile app".

### Question 1

- **Header:** `Typing keys`
- **Question:** Approve the typing rows of the key-map delta? TX-02 readline keys (`Ctrl+A`, `Ctrl+E`, `Ctrl+W`, `Ctrl+K`, `Ctrl+Y`, `Alt+B`, `Alt+F`, `Alt+D`). TX-05 `Ctrl+R` history search. TX-06 `Enter` queues one line while a reply is out. TX-11 `Shift+Enter` and `Alt+Enter` add a line feed where the terminal reports the modifier. Where it does not they send the draft: `Shift+Enter` in macOS Terminal and in tmux without `extended-keys`, and `Alt+Enter` in a terminal that does not send Option as Meta. A backslash then `Enter` adds a line in every terminal, and `Ctrl+J` stays a new-line key. TX-13 `Ctrl+S` draft stash. TX-15 `Ctrl+G` external editor. TX-27 `Backspace` removes a whole paste chip. TX-28 `@` at a word start opens a file list. PH-03 a draft guard: `Up` and `Down` walk the message history only in an empty composer or an unedited recalled line, so a drag on the phone never replaces typed text. To strike only some rows, choose `Other` and name their ids.
- **Options:**
  - `Approve`: every row of this group builds as section 1 writes it.
  - `Strike`: no row of this group builds.

### Question 2

- **Header:** `Reading keys`
- **Question:** Approve the reading rows? TX-12 `Home` and `End` jump to the first and the newest message on the Chat tab. TX-16 `Ctrl+F` transcript search with `n` and `N`. TX-17 `Alt+T` theme list with live preview. TX-18 `Ctrl+O` full-screen transcript viewer. TX-19 `Alt+H` toggles code highlighting. K1: if TX-16 and the TX-24 row of question 3 both build, which `Esc` acts first on the Chat tab when search results are open after a drill? The first option closes the search first and the second returns to the drill origin first. To strike only some rows, choose `Other`, name their ids and say which `Esc` goes first.
- **Options:**
  - `Approve, search Esc first`: every row of this group builds, and there `Esc` closes the search before it returns to the drill origin.
  - `Approve, drill Esc first`: every row of this group builds, and there `Esc` returns to the drill origin first.
  - `Strike`: no row of this group builds, and K1 does not arise.

### Question 3

- **Header:** `Navigation`
- **Question:** Approve the navigation rows? PH-01 `Tab` and `Shift+Tab` switch tabs, so the phone switches in 2 taps instead of 5. TX-03 `d` opens a row's detail over the body below 120 columns, and `d` or `Esc` closes it. TX-24 `Esc` returns to the tab and row a drill left. TX-26 under the `--mouse` flag the wheel scrolls and a click selects a tab or a row. On the phone the flag costs the tap that opens the keyboard. To strike only some rows, choose `Other` and name their ids.
- **Options:**
  - `Approve`: every row of this group builds as section 1 writes it.
  - `Strike`: no row of this group builds.

### Question 4

- **Header:** `Footer`
- **Question:** Approve the footer rows? PH-02 new label tiers, so at 46 columns `Enter open`, `Enter type`, `n deny` and `y approve once` stay drawn. PH-05 (OX-13) `[ ] cycle`, `PgUp/PgDn page` and `Ctrl+C exit` move to the help panel, so line 1 of Activity reads `Alt+1..4 tabs · Tab cycle · ↑↓ jk select`. Decided in the design and shown here: `Ctrl+C` stays unbound in the new modes, where `Esc` closes (K2). A prompt keeps opening with no chosen reply (PH-04, ADR-006), so a double tap on `Enter` cannot approve and the first reply stays 2 taps. The second option reopens that decision. To strike only PH-02 or only PH-05, choose `Other`, name it and say whether a prompt opens on its first reply.
- **Options:**
  - `Approve`: PH-02 and PH-05 build, and a prompt keeps opening with no chosen reply.
  - `Approve, open on first reply`: PH-02 and PH-05 build, and ADR-006 reopens so a prompt opens on its first reply: the first `Enter` picks it and the first `↓` moves to the second reply. The delta gains that row and is asked again.
  - `Strike`: neither PH-02 nor PH-05 builds.

### Rows per question

| Question | Rows |
|----------|------|
| 1 | TX-02, TX-05, TX-06, TX-11, TX-13, TX-15, TX-27, TX-28, PH-03 |
| 2 | TX-12, TX-16, TX-17, TX-18, TX-19 |
| 3 | PH-01, TX-03, TX-24, TX-26 |
| 4 | PH-02, PH-05 |

Every row of section 1 of `design/key-map.md` is in exactly one question. PH-04 has no row, because section 6 decides it with no key change, and its reopening rides on the second option of question 4. K1 rides on the options of question 2.

### The operator's answer

The coordinator asked the four questions as written on 2026-12-03. The operator chose `Approve` for question 1, `Approve, search Esc first` for question 2, `Approve` for question 3 and `Approve` for question 4. No row is struck. K1 is decided: the search `Esc` acts first. A prompt keeps opening with no chosen reply, so ADR-006 stands. The answers are Q086 to Q089 of `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`.
