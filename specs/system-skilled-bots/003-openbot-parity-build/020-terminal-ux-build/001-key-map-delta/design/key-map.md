---
title: "Design: Terminal screen key-map delta for phase 20"
description: "The key-map delta of phase 20: every key the 16 key-changing rows of the terminal UX research and the five phone items of 020.009 change or add, the rulings of the approved map it reverses, the clash check, the phone table, the label priority, the first-reply decision and the approval record."
trigger_phrases:
  - "key map delta phase 20"
  - "terminal ux key map delta"
  - "orca phone key map"
importance_tier: "important"
contextType: "implementation"
version: 1.0.0.0
---

# Terminal screen key-map delta for phase 20

This file is a delta. It lists only the keys and labels that change, against the approved map at `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md`. That map stays as it is and stays approved, and every key it binds keeps its meaning unless a line of section 1 names it. Line numbers below written as `AM:<n>` point into that map.

The delta covers two sets and nothing else. The first is the 16 key-changing rows of section 7 of `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research/research/research.md`. The second is the five phone items that `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md` section 11.3 named for it, written here as PH-01 to PH-05. The operator's requirement of 2026-12-02 binds the phone items, verbatim: "Our app should also work seamlessly when opened as terminal in orca mobile app".

| Item | What it asks | Where it lands |
|------|--------------|----------------|
| PH-01 | A tab switch the phone reaches as `More` and one key | `Tab` and `Shift+Tab`, section 1 |
| PH-02 | Label priority at 46 columns that keeps the act keys | Sections 1 and 5 |
| PH-03 | A guard so a drag in the composer does not walk the history | Section 1 |
| PH-04 | Whether a prompt opens on its first reply | Section 6, decided with no key change |
| PH-05 | OX-13 of the 020.009 research, fewer footer labels at once | Sections 1 and 5 |

Already made, a note and not a row: the approve guard the operator folded into VR-10 of 020.009 (Q082). `y` approves only when the approval panel shows the ask, and the key stays `y`.

Every key here is pressed by the operator. No key starts, queues, schedules or answers a run of one bot on behalf of another, and no key reopens the build goal's D1 to D6.

A new mode or context this delta adds is exclusive, the way a panel is today (AM:59). Inside it only the keys section 1 lists for it bind, plus the three rows that hold in every context but `too-small`: `Ctrl+D`, `Ctrl+L` and `Ctrl+Z` (AM:93, AM:95, AM:96). The new ones are `detail`, the history search line, the transcript search line, the theme list, the transcript viewer and the file list. The search results after `Enter` in a transcript search are not a mode: they are a state of `main` on the Chat tab, and the other rows of that context keep their meaning there.

---

## 1. THE KEY TABLE

One line per changed or new key. `Today` is the key that does the job now, or `None`. Labels say where they draw: `line 1` and `line 2` are the two footer lines, and `help only` means the help panel lists the label and no footer draws it.

| Today | Key | Context | Action and label | Row |
|-------|-----|---------|------------------|-----|
| `Home` | `Ctrl+A` | `chat` typing, `overlay` typing | Move the caret to the start of its line. Label `Ctrl+A/E line ends`, help only | TX-02 |
| `End` | `Ctrl+E` | `chat` typing, `overlay` typing | Move the caret to the end of its line. Label `Ctrl+A/E line ends`, help only | TX-02 |
| None | `Ctrl+W` | `chat` typing, `overlay` typing | Delete the word before the caret. Label `Ctrl+W delete word`, help only | TX-02 |
| None | `Ctrl+K` | `chat` typing, `overlay` typing | Delete from the caret to the line end. Label `Ctrl+K delete to end`, help only | TX-02 |
| None | `Ctrl+Y` | `chat` typing, `overlay` typing | Put back the text the last `Ctrl+K` or `Ctrl+W` removed. Label `Ctrl+Y put back`, help only | TX-02 |
| `Left`, `Right` by character | `Alt+B`, `Alt+F` | `chat` typing, `overlay` typing | Move the caret one word back or forward, where the terminal sends Option as Meta. Without it macOS sends a plain character, which is inserted as text. Label `Alt+B/F word`, help only | TX-02 |
| None | `Alt+D` | `chat` typing, `overlay` typing | Delete the word after the caret, under the same setting. Without it there is no fallback key, and `Ctrl+K` deletes to the line end as the nearest. Label `Alt+D delete next word`, help only | TX-02 |
| None, no detail below 100 columns | `d` | `list`, below 100 columns | Open the selected row's detail over the body. From 100 columns `d` does nothing, because the side column already draws the detail. Label `d detail`, help only | TX-03 |
| None | `d` | `main`, Chat tab | Open the chat fields as a docked panel at every width (PD-6). Label `d detail`, help only | TX-03 |
| None | `d`, `Esc` | `detail`, a new context | Close the detail and return to the row that opened it. Label `d/Esc close`, line 1 | TX-03 |
| None | `Ctrl+R` | `chat` typing | Open the history search line over the seeded in-memory history and set the draft aside. Label `Ctrl+R search history`, help only | TX-05 |
| None | Printable keys | the history search line | Add the character to the search text and show the newest history line holding it. Label `type to search`, line 1 | TX-05 |
| None | `Backspace` | the history search line | Remove the last character of the search text. Label `Bksp delete`, help only | TX-05 |
| None | `Ctrl+R` | the history search line | Step to the next older match. Label `Ctrl+R older`, line 1 | TX-05 |
| None | `Enter` | the history search line | Put the match in the draft and close the search line, sending nothing. Label `Enter use`, line 1 | TX-05 |
| None | `Esc` | the history search line | Close the search line and restore the draft as it stood. Label `Esc cancel`, line 1 | TX-05 |
| Unbound while a send is out | `Enter` | `chat` typing, a send out, no line queued | Hold the draft as one queued line to the same bot and conversation, drawn dim under the working line, and send it when the operator's own send returns. With a line already queued, `Enter` does nothing, the draft stays and the label is not drawn. The queued line is sent as typed and no key edits it. Label `Enter queue`, line 1 | TX-06 |
| `Ctrl+J`, and `Shift+Enter` arrives as `Enter` and sends | `Shift+Enter` | `chat` typing, where the terminal sends disambiguated keys | Insert a line feed at the caret. The screen asks for disambiguated keys through crossterm's keyboard enhancement flags where the terminal supports them. It pops them on exit, on `Ctrl+Z` and before the `Ctrl+G` editor runs and pushes them again on return. Where the terminal does not grant them `Shift+Enter` arrives as plain `Enter` and sends the draft, as in macOS Terminal and in tmux without `extended-keys`. Label `Shift+Enter new line`, help only, and help lists it only when the terminal granted the flags | TX-11 |
| `Ctrl+J`, and `Alt+Enter` sends today | `Alt+Enter` | `chat` typing | Insert a line feed at the caret. It works wherever the terminal sends `ESC` then `CR` for it, which Orca's `Alt` key does. Where Option is not sent as Meta, macOS sends a plain `CR` and the draft is sent. Label `Alt+Enter new line`, help only | TX-11 |
| `Ctrl+J` | A backslash then `Enter` | `chat` typing, the character before the caret is a backslash | Remove that backslash and insert a line feed, in every terminal. Cost: a draft whose caret sits just after a backslash cannot be sent with `Enter`. `Left` then `Enter`, or a space after the backslash, sends it. Label `\ Enter new line`, help only | TX-11 |
| None | `Home` | `main`, Chat tab | Jump to the first message. Label `Home End jump`, help only | TX-12 |
| `PgDn` until the newest | `End` | `main`, Chat tab | Jump to the newest message and follow new ones again. The marker under a scrolled window names `End`. Label `Home End jump`, help only | TX-12 |
| None | `Ctrl+S` | `chat` typing | With no stash, move the draft to the stash and empty the composer. With a stash and an empty draft, restore it. With a stash and a draft, swap the two. The composer frame title shows a dim `stash` while it holds text. Label `Ctrl+S stash`, help only | TX-13 |
| None | `Ctrl+G` | `chat` typing | Write the draft to a temporary file, suspend the screen as `Ctrl+Z` does, run `VISUAL` or else `EDITOR` on it, read the file back as the draft and delete it. With neither variable set the status row says so. Label `Ctrl+G editor`, help only | TX-15 |
| None | `Ctrl+F` | `main`, Chat tab | Open the transcript search line. Label `Ctrl+F search`, help only | TX-16 |
| None | Printable keys | the transcript search line, typing | Add the character to the search text and highlight every match. Label `type to search`, line 1 | TX-16 |
| None | `Backspace` | the transcript search line, typing | Remove the last character of the search text. Label `Bksp delete`, line 1 | TX-16 |
| None | `Enter` | the transcript search line, typing | Jump to the nearest match and leave typing, keeping the highlights. Label `Enter jump`, line 1 | TX-16 |
| None | `Esc` | the transcript search line, typing | Close the search and restore the scroll. Label `Esc close`, line 1 | TX-16 |
| None | `n`, `N` | `main`, Chat tab, the search results after `Enter` | Move to the next match and to the previous one. Label `n N match`, line 1, first on the line | TX-16 |
| None | `Esc` | `main`, Chat tab, the search results after `Enter` | Close the search and restore the scroll. Label `Esc end search`, line 1 | TX-16 |
| None, the theme is set by a flag only | `Alt+T` | `main` | Open the theme list. Without Option as Meta the key arrives as a plain character that `main` ignores, and the fallback is the `--theme` launch flag. Label `Alt+T theme`, help only | TX-17 |
| None | `Up`, `Down` | the theme list | Move the cursor and preview that theme. Label `↑↓ preview`, line 1 | TX-17 |
| None | `Enter` | the theme list | Keep the previewed theme. Label `Enter keep`, line 1 | TX-17 |
| None | `Esc` | the theme list | Restore the theme the screen opened with. Label `Esc restore`, line 1 | TX-17 |
| None | `Ctrl+O` | `main`, Chat tab | Open a full-screen read-only view of the whole transcript. Label `Ctrl+O transcript`, help only | TX-18 |
| None | `Up`, `Down`, `PgUp`, `PgDn`, `Home`, `End` | the transcript viewer | Scroll by a line or a window, or jump to the first or the newest message. Labels `↑↓ scroll`, `PgUp/PgDn page` and `Home End jump`, line 1 | TX-18 |
| None | `Esc`, `Ctrl+O` | the transcript viewer | Close the viewer and restore the Chat scroll. Label `Esc/Ctrl+O close`, line 1 | TX-18 |
| None | `Alt+H` | `main`, Chat tab | Toggle code highlighting off and on. Without Option as Meta it has no fallback in this delta. Label `Alt+H highlight`, help only | TX-19 |
| `Alt+1..4`, `[` or `]`, with no way back | `Esc` | `main`, `inbox`, a drill pending | Return to the tab and row the drill left. The tab bar shows the origin as a short crumb until then. With no drill pending `Esc` still does nothing (PD-6). Label `Esc back`, line 1 | TX-24 |
| None, the screen reads no mouse event | Wheel | on by default, off under `--no-mouse` (Q122) | Scroll the list, the transcript or the panel under the pointer one step. No footer label. Help lists `wheel scroll` while the mouse is captured | TX-26 |
| None | Click | on by default, off under `--no-mouse` (Q122) | Select the tab or the row under the pointer, keeping the drawn window. Help lists `click select` and the terminal's selection key (`Fn`, `Option` or `Shift`-drag) while the mouse is captured | TX-26 |
| The screen opened on Activity | None, start-up | every start | Open on the Chat tab with the composer focused on the bot last chatted with in this repository, else the only bot, else the first, so typing and `Enter` talk to it at once. With no bot the welcome block names `/bots:create` (Q123, Q128) | TX-26 |
| None, `Alt+1..4` bound in `main` and `inbox` only | `Alt+1..4` | `chat` typing | Pick the Activity, Inbox, Routines or Chat tab and keep the draft. A terminal sends the key as `Esc` then the digit. A plain digit stays text, so a message may start with `1` to `4` (Q128). Label `Alt+1..4 tabs`, help only | TX-26 |
| `Backspace`, one character | `Backspace` | `chat` typing, the caret just after a paste chip | Remove the whole chip. Label `Bksp delete`, as today | TX-27 |
| None, `@` is text | `@` | `chat` typing, at a word start | Insert `@` and open a file list that narrows as the operator types. Label `@ file`, help only | TX-28 |
| None | Printable keys, `Backspace` | the file list | Edit the text after `@` in the draft and narrow the list. A space, or a `Backspace` that removes the `@`, closes the list. No new label | TX-28 |
| None | `Up`, `Down` | the file list | Move the highlight. Label `↑↓ move`, line 1 | TX-28 |
| None | `Enter` | the file list | Replace the `@` and its text with the highlighted relative path as draft text, sending nothing. With no match the list shows `no files` and `Enter` closes it, keeps the typed text and sends nothing. While the list is open `Enter` never sends, so a draft that holds `@name` is sent after `Esc` or a space closes the list. Label `Enter insert`, line 1 | TX-28 |
| None | `Esc` | the file list | Close the list and keep the typed `@` and its text. Label `Esc close`, line 1 | TX-28 |
| `Alt+1..4`, `[`, `]` | `Tab` | `main`, `inbox` | Select the next tab, wrapping from the last to the first, as `]` does. `Tab` and `Ctrl+I` are one byte, and nothing binds `Ctrl+I`. Label `Tab cycle`, line 1 | PH-01 |
| `[` | `Shift+Tab` | `main`, `inbox` | Select the previous tab, wrapping from the first to the last, as `[` does. Label `Shift+Tab cycle`, help only | PH-01 |
| `Enter`, its label in the last tier | `Enter` | every context where it acts | Same action. Every `Enter` label (`Enter open`, `Enter type`, `Enter send`, `Enter queue`, `Enter choose`, `Enter pick`, `Enter select`, `Enter confirm` and the `Enter` labels above) moves to tier 2 of section 5 | PH-02 |
| `y`, `n`, their labels in the last tier | `y`, `n` | `overlay`, list | Same action. `y approve once` and `n deny` move to tier 2 of section 5 | PH-02 |
| Movement labels in the last tier | The same keys | every context | Same action. Labels that start with `↑↓` or `←→`, and `Tab cycle`, `Ctrl+R older` and `n N match`, move to tier 5 of section 5 | PH-02 |
| `Up`, `Down` walk the draft rows and then the history, whatever the draft holds | `Up`, `Down`, a typed draft | `chat` typing | The draft guard. `Up` and `Down` walk the history only when the composer is empty, or when it holds a recalled line the operator has not edited (AM:114, AM:115). With a typed draft they move the caret between the draft's rows and do nothing on its first or last row, so a one-row draft stays as it is. Any change to the text after a recall, a paste included, makes it a typed draft, and a caret move does not. A drag on the phone then never replaces typed text. In an empty composer it walks the history, and `Ctrl+U` clears the recalled line or `Down` walks back past the newest line to the empty composer. A draft that is blank after trimming, only spaces or line feeds, counts as empty, the blank test `Ctrl+U` uses. A draft of several blank rows still moves the caret by rows first. A draft that arrives by the history search `Enter`, a stash restore or the editor's return counts as typed, since none is a recall by `Up` or `Down`. After a stray walk `Down` past the newest line is the cheaper way out: `Ctrl+U` on a recalled line that is not the newest keeps that line as the newest history line (AM:121), which reorders the history, and `Down` reorders nothing. No new label, `↑↓ history` stays | PH-03 |
| `[`, `]`, label `[ ] cycle` on line 1 | `[`, `]` | `main`, `inbox` | Same action. Label `[ ] cycle`, help only | PH-05 |
| `PgUp`, `PgDn`, label `PgUp/PgDn page` on line 1 | `PgUp`, `PgDn` | `list`, and `main` on the Chat tab | Same action. Label `PgUp/PgDn page`, help only | PH-05 |
| `Ctrl+C`, label `Ctrl+C exit` on line 2 | `Ctrl+C` | `main`, `inbox` | Same action, still two presses. Label `Ctrl+C exit`, help only | PH-05 |

Unchanged on purpose: `Ctrl+U` keeps its approved clear-draft action, `Ctrl+J` stays a new-line key, `Tab` stays unbound in `chat`, `overlay`, `palette` and `help` and `Ctrl+Enter` stays unbound. `Up` and `Down` keep their approved meaning in an empty composer and in an unedited recalled line, and the PH-03 guard limits them with a typed draft.

Tests the build child of PH-03 needs, named here and written by that child. `ph_03_drag_burst_keeps_typed_draft` seeds a history of two sent lines and sends 32 `Up` to a one-row typed draft. Before any `Down` it finds the draft, the caret and `history_index` unchanged. Then it sends 32 `Down` and finds them unchanged again. The check after the `Up` run is the one that proves the guard, because on today's code the first `Up` sets the draft aside and recalls the newest line, and the `Down` run would put it back. `ph_03_typed_multirow_draft_moves_caret_only` seeds a history and finds `Up` on the first row of a typed draft doing nothing. `ph_03_empty_composer_walks_history` finds `Up` in an empty composer recalling the newest sent line. `ph_03_unedited_recall_keeps_walking` finds a second `Up` recalling the line before it. `ph_03_edited_recall_stops_walking` finds `Up` doing nothing once a recalled one-row line is edited. `ph_03_paste_counts_as_edit` finds the same after a paste into a recalled line. Four of the six fail on today's code: the drag burst, the typed multi-row draft, the edited recall and the paste. `ph_03_empty_composer_walks_history` and `ph_03_unedited_recall_keeps_walking` are pins. They pass today and guard the build against blocking too much, so nobody should expect them red first. Two existing tests assert the behaviour PH-03 reverses, and the PH-03 child rewrites both: `history_recalls_and_restores_the_draft` in `src/state.rs` types `dra` and expects `Up` to recall `two`, and `ui_18_up_on_the_first_row_recalls_history` in `tests/chat.rs` expects `Up` on a typed two-row draft to recall `old`. PD-12 of the 020 parent names the `ph_NN_` prefix for a phone row's tests.

---

## 2. RULINGS THIS DELTA REVERSES

Each ruling below is in the approved map. The approval of section 7 covers each one by name.

| Ruling in the approved map | What the delta does | Row |
|----------------------------|---------------------|-----|
| AM:247, `Esc` in `main` and `inbox` is not bound | `Esc` returns to the drill origin while a drill is pending, and does nothing with none. TX-03's `Esc` binds in the new context `detail`, not in `main` or `inbox` | TX-24, TX-03 |
| AM:248, `Tab` and `Shift+Tab` are not bound | Both select a tab in `main` and `inbox`. `Tab` stays unbound in `palette`, so the research's ruling against `Tab` to accept a menu row holds | PH-01 |
| AM:249, `Shift+Enter` is not bound | `Shift+Enter` and `Alt+Enter` insert a line feed in `chat` typing where the terminal reports the modifier. Elsewhere both still send the draft. `Ctrl+Enter` stays unbound | TX-11 |
| AM:252, `Ctrl+R` is not bound | `Ctrl+R` opens the history search in `chat` typing. A double `Esc` and `Ctrl+D` as delete stay out | TX-05 |
| AM:253, the mouse is not bound | The wheel and a click bind while the mouse is captured, on by default and off under `--no-mouse` (Q122). `q`, `Delete` and `Ctrl+Tab` stay unbound | TX-26 |
| AM:171 (line 171 of the approved map), every printable key is text in a typed line | Two cases leave the rule in `chat` typing: `@` at a word start opens the file list, and a backslash before `Enter` becomes a line feed. In a typed answer and the menu's filter line every printable key stays text | TX-28, TX-11 |
| AM:114 and AM:115, `Up` on the first draft row and `Down` on the last put a sent line in the draft | With a typed draft neither walks the history. Both still do in an empty composer and in an unedited recalled line | PH-03 |
| AM:221 to AM:235 and AM:217, the footer lines and the priority rule of UI-24 | Section 5 replaces the priority tiers and moves `[ ] cycle`, `PgUp/PgDn page` and `Ctrl+C exit` to help only in the contexts section 1 names. The rule of AM:28 that a bound key is drawn in its footer or listed in help still holds | PH-02, PH-05 |

The one-meaning rule of AM:167 holds. Where a key gains a second job in one context, a condition splits the two, so each key still has one meaning per context and mode:

- TX-06: `Enter` in `chat` typing sends while no send is out and queues while one is out.
- TX-27: `Backspace` in `chat` typing removes the whole chip when the caret is just after one, and one character otherwise.
- PH-03: `Up` and `Down` in `chat` typing walk the history when the composer is empty or holds an unedited recalled line, and with a typed draft move the caret between draft rows only.
- PD-6: `Esc` closes `detail` in `detail`, returns to the drill origin in `main` and `inbox` while a drill is pending, and does nothing there with none.
- TX-16: `n` and `N` bind only while transcript search results are open, so they never meet `n deny`, which binds in `overlay` only.

AM:250 holds: `PgUp` and `PgDn` while typing a message stay unbound.

---

## 3. THE CLASH CHECK

Each new key, and each key that gains a case, against the 84 rows of `specs/system-skilled-bots/003-openbot-parity-build/016-improvement-research/004-claude-code-ui-parity/design/key-map.md` in the same context. A clash is two rows that would give one key two meanings in one context and mode. A clash is listed here for the operator and the writer of this file resolves none.

| Key | Context | Approved rows with that key in that context | Result |
|-----|---------|---------------------------------------------|--------|
| `Ctrl+A`, `Ctrl+E`, `Ctrl+W`, `Ctrl+K`, `Ctrl+Y` | `chat` typing, `overlay` typing | None. The control rows of `chat` typing are `Ctrl+U`, `Ctrl+J`, `Ctrl+C`, `Ctrl+D`, `Ctrl+L` and `Ctrl+Z`, and those of `overlay` typing are `Ctrl+C`, `Ctrl+D`, `Ctrl+L` and `Ctrl+Z` | No clash |
| `Alt+B`, `Alt+F`, `Alt+D` | `chat` typing, `overlay` typing | None. The `Alt` rows are `Alt+1` to `Alt+4`, in `main`, `inbox` and `chat` typing | No clash |
| `d` | `list`, and `main` on the Chat tab | None. `Ctrl+D` is another key | No clash |
| `d`, `Esc` | `detail` | None, the context is new | No clash |
| `Ctrl+R` | `chat` typing | None | No clash, a reversal of AM:252 |
| Printable keys, `Backspace`, `Ctrl+R`, `Enter`, `Esc` | the history search line | None, the mode is new and exclusive | No clash |
| `Enter` | `chat` typing, a send out | AM:112, `Enter` sends with no send in flight | No clash, split by the send condition |
| `Shift+Enter`, `Alt+Enter` | `chat` typing | AM:112, `Enter` sends | No clash once the screen reads the modifier on `Enter`. Today the event mapping drops it, so `Alt+Enter` sends. In a terminal without disambiguated keys `Shift+Enter` still arrives as plain `Enter` and sends |
| A backslash then `Enter` | `chat` typing | AM:111, printable keys are text, and AM:112, `Enter` sends | No clash, a reversal of AM:171 split by the character before the caret |
| `Home`, `End` | `main`, Chat tab | None. `Home` and `End` bind only in `chat` typing and `overlay` typing | No clash |
| `Ctrl+S` | `chat` typing | None. Raw mode turns off terminal flow control, so `Ctrl+S` reaches the screen | No clash |
| `Ctrl+G` | `chat` typing | None | No clash |
| `Ctrl+F`, `Ctrl+O`, `Alt+H` | `main`, Chat tab | None | No clash |
| Printable keys, `Backspace`, `Enter`, `Esc` | the transcript search line | None, the mode is new and exclusive | No clash |
| `n`, `N` | `main`, Chat tab, search results | None. `n deny` binds in `overlay` only | No clash |
| `Esc` | `main`, Chat tab, search results | None in the approved map. TX-24 also binds `Esc` in `main` while a drill is pending | Clash K1, decided by the operator: the search `Esc` acts first (Q087) |
| `Alt+T` | `main` | None | No clash |
| `Up`, `Down`, `Enter`, `Esc` | the theme list | None, the context is new | No clash |
| `Up`, `Down`, `PgUp`, `PgDn`, `Home`, `End`, `Esc`, `Ctrl+O` | the transcript viewer | None, the context is new | No clash |
| `Esc` | `main`, `inbox`, a drill pending | None. AM:247 leaves it unbound | No clash, a reversal of AM:247 |
| Wheel, click | on by default, off under `--no-mouse` | None, the approved map binds no mouse event | No clash, a reversal of AM:253 |
| `Backspace` | `chat` typing, the caret after a chip | AM:120, `Backspace` deletes one character | No clash, split by the caret condition |
| `@` | `chat` typing, at a word start | AM:111, printable keys are text | No clash, a reversal of AM:171 |
| Printable keys, `Backspace`, `Up`, `Down`, `Enter`, `Esc` | the file list | None, the mode is new and exclusive | No clash |
| `Tab`, `Shift+Tab` | `main`, `inbox` | None. AM:248 leaves both unbound | No clash, a reversal of AM:248 |
| `Up`, `Down`, a typed draft | `chat` typing | AM:114, AM:115, `Up` and `Down` move the caret or recall history | No clash, a change of those two rows split by the draft state |
| `Ctrl+C` | each new mode and context | None. No row of the 16 or of PH-01 to PH-05 binds `Ctrl+C` there | Item K2, decided below: it stays unbound |

Both items are decided: K1 by the operator and K2 in the design.

- **K1, decided.** On the Chat tab, after a drill that landed there, with transcript search results open, `Esc` has two new rows: TX-16 closes the search and TX-24 returns to the drill origin. Question 2 of `design/approval-question.md` asked which `Esc` acts first, and the operator chose `Approve, search Esc first` on 2026-12-03 (Q087). So the first `Esc` closes the search and keeps the drill origin, and the next `Esc` returns to it. The child that builds the second of the two rows builds that order and asks nothing.
- **K2, decided.** The approved map says `Esc` and `Ctrl+C` close, leave or go back one step (AM:167). `Ctrl+C` stays unbound in `detail`, the two search lines, the theme list, the viewer and the file list, so there it does nothing and only `Esc` closes. Why: binding it there is a new key outside the 16 rows and PH-01 to PH-05, which D1 keeps out, and `Esc` already closes each of those modes at the same cost on the phone, `More` and one key. A `Ctrl+C` that does nothing there also cannot carry a second press into the exit guard of `main`. Question 4 tells the operator and needs no answer for it.

Two costs the operator should know, which are not clashes. `Alt+B`, `Alt+F`, `Alt+D`, `Alt+T` and `Alt+H` need the terminal to send Option as Meta. Without it macOS sends a printable character, which a typed line inserts as text and `main` ignores. The fallbacks are `Left` and `Right` for `Alt+B` and `Alt+F`, `Ctrl+K` as the nearest for `Alt+D`, the `--theme` launch flag for `Alt+T` and none for `Alt+H`. The approved `Alt+1..4` carries the same dependence. Under `--mouse` the Orca app sends a drag as wheel reports instead of arrows and a tap no longer opens the soft keyboard, so a drag never reaches the PH-03 guard and typing on the phone takes one more step (`visual-spec.md` section 11.4).

Keys a terminal or a multiplexer may take. crossterm's raw mode is `cfmakeraw`, which clears `IXON`, `ISIG` and `IEXTEN`, so `Ctrl+S` (flow control), `Ctrl+Y` (dsusp on macOS), `Ctrl+O` (discard), `Ctrl+W` (werase) and `Ctrl+R` (reprint) all reach the screen. A multiplexer or an editor's terminal can still take a key before the screen sees it. `Ctrl+A` is the prefix of GNU screen and of a common tmux setup, where `Home` does the same job. Zellij takes `Ctrl+G`, `Ctrl+O` and `Ctrl+S` in its default keys. The VS Code terminal on Linux and Windows takes `Ctrl+F` and `Ctrl+K`. tmux's default prefix `Ctrl+B` is not bound by this delta. The keyboard enhancement flags of TX-11 are popped on exit, on `Ctrl+Z` and before the `Ctrl+G` editor runs. They are pushed again on return, so a shell or an editor never inherits them.

---

## 4. THE PHONE TABLE

The Orca mobile app's terminal at 46x36 in portrait. The key rail holds Paste, `↑`, `↓`, `⌫`, `Enter` and `More`. `More` holds `Esc`, `Tab`, `Ctrl`, `Alt`, `←`, `→`, `Shift+Tab`, `Home`, `End`, `PgUp`, `PgDn` and the Ctrl keys C, D, Z, R, A, E, W, U and L (`visual-spec.md` section 11.1). Taps are counted as `visual-spec.md` section 11.3 counts them: an action opens `More` once, and the leave-the-app row keeps `More` open between its two presses, as section 11.3 counts it. If `More` closes after each key, that row costs four. A real phone settles both in 020.009's task T021.

| Action | Keys and the bytes the app sends | Taps today | Taps after the delta | Row |
|--------|----------------------------------|------------|----------------------|-----|
| Switch tab | Today `More`, `Alt`, tap the screen, the number page, the digit (`Alt+1` is `1b 31`). After: `More`, `Tab` (`09`) or `More`, `Shift+Tab` (`1b 5b 5a`) | 5, or 3 to 4 by `[` and `]` on the keyboard | 2 | PH-01 |
| Select a row | `↑` (`1b 5b 41`) or `↓` (`1b 5b 42`) on the rail, or a drag | 1 | 1 | None |
| Open an item, enter the composer | `Enter` (`0d`) on the rail | 1 | 1 | None |
| Answer an approval | `↓` (`1b 5b 42`) then `Enter` (`0d`). By letter: tap the screen, then `y` or `n`, whose labels now stay drawn at 46 columns | 2 for the first reply, 1 more per reply below it. By letter 2 | The same: 2, and 2 by letter | PH-04, PH-02 |
| Scroll a page | `More`, `PgUp` (`1b 5b 35 7e`) or `PgDn` (`1b 5b 36 7e`) | 2 | 2 | None |
| Jump to the first or the newest message | `More`, `Home` (`1b 5b 48`) or `End` (`1b 5b 46`) | `PgDn` again and again | 2 | TX-12 |
| Type and send | `Enter` to open the composer, the keyboard, `Enter` (`0d`) to send | 2 plus the text | 2 plus the text | None |
| Send the next line while a reply is out | `Enter` (`0d`) queues one line | Wait for the reply | 1 | TX-06 |
| A new line in the composer | Today `More`, `Ctrl`, tap the screen, `j` (`0a`). After: `More`, `Alt`, `Enter` (`1b 0d`) | 4 | 3 | TX-11 |
| A drag in the composer | Each touch move writes as many arrows as rows crossed, up to 32 in one write. A slow drag or its momentum tail writes one arrow at a time | With a typed draft it walks the history into the draft and sets the typed text aside until `Down` passes the newest line | With a typed draft it moves the caret between draft rows or does nothing, so the text stays. In an empty composer it walks the history, which `Ctrl+U` clears | PH-03 |
| Leave a panel or the composer | `More`, `Esc` (`1b`) | 2 | 2 | None |
| Go back after a drill | Today a tab switch. After: `More`, `Esc` (`1b`) | 5 | 2 | TX-24 |
| Leave the app | `More`, then Orca's single `Ctrl+C` key (`03`) twice, by the exit guard | 3, or 4 if `More` closes after each key | The same | None |

The bytes are Orca's: `Tab`, `Shift+Tab`, `Esc`, `Enter`, `⌫` and the arrows from `mobile/src/terminal/key-input/terminal-key-definitions.ts:136-169`, `Home`, `End`, `PgUp` and `PgDn` from `mobile/src/terminal/key-input/terminal-accessory-keys.ts:92-119`, and the drag from `mobile/src/terminal/document/surface-input/mouse-input-encoding.ts:202-221`, which repeats one arrow up to 32 times in one string, and `mobile/src/terminal/document/surface-input/surface-touch-gestures.ts:207-212`, which writes one arrow per row crossed in each touch move. All four files are under `specs/system-skilled-bots/context/orca-main/`. Every action in the table is within two taps after the delta except leaving the app, which keeps its guard, and a new line, which takes three.

Keys the table does not list cost more. `More` holds nine Ctrl keys as one key each, C, D, Z, R, A, E, W, U and L, so `Ctrl+R`, `Ctrl+A`, `Ctrl+E` and `Ctrl+W` cost two taps. `Ctrl+F`, `Ctrl+O`, `Ctrl+S`, `Ctrl+G`, `Ctrl+K`, `Ctrl+Y`, `Alt+T` and `Alt+H` each cost four: `More`, `Ctrl` or `Alt`, a tap on the screen for the keyboard, then the letter.

---

## 5. LABEL PRIORITY AT 46, 100 AND 140 COLUMNS

A footer line keeps whole labels by tier, then draws the kept labels in table order, as the screen does today. The delta replaces today's four tiers (`label_priority` in `src/keys.rs`) with six:

| Tier | Labels |
|------|--------|
| 1 | `Ctrl+D exit` |
| 2 | The context's act: every `Enter` label, and `y approve once` and `n deny` in `overlay` |
| 3 | `? help` |
| 4 | The ways out: `Esc close`, `Esc leave`, `Esc back`, `Esc cancel`, `Esc restore`, `Esc end search`, `Esc/? close`, `Esc/Ctrl+O close`, `d/Esc close`, `Ctrl+C close` and `Ctrl+C leave` |
| 5 | Movement: labels that start with `↑↓` or `←→`, and `Tab cycle`, `Ctrl+R older` and `n N match` |
| 6 | Every other label |

PH-05 also moves three labels to help only: `[ ] cycle` and `PgUp/PgDn page` in `main`, `inbox` and `list`, and `Ctrl+C exit` in `main` and `inbox`. `PgUp/PgDn page` stays drawn in `overlay`, `help` and the transcript viewer, where it brings a hidden row into view.

At 100 and at 140 columns every line below fits whole, because the widest is 80 columns, so the two widths draw the same lines. At 140 the side column draws the detail, so `d` does nothing there. At 46 a line keeps what its tiers allow.

| Context | Line | 100 and 140 columns | 46 columns |
|---------|------|---------------------|------------|
| `main`, Activity and Routines | 1 | `Alt+1..4 tabs · Tab cycle · ↑↓ jk select` | The same |
| `main`, Activity and Routines, a drill pending | 1 | `Alt+1..4 tabs · Tab cycle · Esc back · ↑↓ jk select` | `Tab cycle · Esc back · ↑↓ jk select` |
| `main` and `inbox` | 2 | `/ commands · ? help · Ctrl+D exit` | The same |
| `inbox` | 1 | `Alt+1..4 tabs · Tab cycle · ↑↓ jk select · Enter open` | `Tab cycle · ↑↓ jk select · Enter open` |
| `main`, Chat tab | 1 | `Alt+1..4 tabs · Tab cycle · ↑↓ scroll · Enter type`, with no `Enter type` while the composer is held (Q126) | `Tab cycle · ↑↓ scroll · Enter type` |
| `main`, Chat tab | 2 | `/ commands · ? help · b bot · Ctrl+D exit` | The same |
| `main`, Chat tab, search results | 1 | `n N match · Esc end search · Alt+1..4 tabs · Tab cycle · ↑↓ scroll · Enter type` | `n N match · Esc end search · Enter type` |
| `chat`, typing | 1 | `Enter send · Ctrl+J new line · Esc leave · ? every key`, the last only while the draft is empty (Q125); the editing keys are listed in help | The same |
| `chat`, typing, a send out, no line queued | 1 | `type message · Enter queue · ↑↓ history · Bksp delete · Esc leave · Ctrl+U clear` | `Enter queue · ↑↓ history · Esc leave` |
| `chat`, typing | 2 | `Ctrl+D exit` (Q125: `Ctrl+J` moves to line 1, `←→ Home End move` and `Ctrl+C leave` to help) | The same |
| `overlay`, list, a decision item | 1 | `↑↓ move · 1-9 pick · t type · n deny · y approve once · Esc close` | `↑↓ move · n deny · y approve once · Esc close` |
| `overlay`, list, a choice item | 1 | `↑↓ move · 1-9 pick · t type · n deny · Esc close` | `↑↓ move · 1-9 pick · n deny · Esc close` |
| `overlay`, list | 2 | `Enter pick · PgUp/PgDn page · Ctrl+C close · Ctrl+D exit` | `Enter pick · Ctrl+C close · Ctrl+D exit` |
| `overlay`, typing | 1 | `type answer · Enter send · Bksp delete · Esc close` | `type answer · Enter send · Esc close` |
| `palette`, list | 1 | `↑↓ select · type to filter · Bksp delete · Enter select · Esc close` | `↑↓ select · Enter select · Esc close` |
| `detail` | 1 | `d/Esc close` | The same |
| The history search line | 1 | `type to search · Ctrl+R older · Enter use · Esc cancel` | `Ctrl+R older · Enter use · Esc cancel` |
| The transcript search line | 1 | `type to search · Bksp delete · Enter jump · Esc close` | `type to search · Enter jump · Esc close` |
| The theme list | 1 | `↑↓ preview · Enter keep · Esc restore` | The same |
| The transcript viewer | 1 | `↑↓ scroll · PgUp/PgDn page · Home End jump · Esc/Ctrl+O close` | `↑↓ scroll · PgUp/PgDn page · Esc/Ctrl+O close` |
| The file list | 1 | `↑↓ move · Enter insert · Esc close` | The same |
| Each new mode and context | 2 | `Ctrl+D exit` | The same |

Every other context keeps the lines of AM:221 to AM:235. At 80 columns line 1 of Activity reads `Alt+1..4 tabs · Tab cycle · ↑↓ jk select`, which replaces the first check that OX-13 wrote in the 020.009 research. The widest line is 80 columns, line 1 of a typed message while a send is out.

What changes at 46 columns: `Enter open` and `Enter type` stay where today `[ ] cycle` kept their room, `n deny` and `y approve once` stay where today `t type` kept their room, and `Enter select` stays in the command menu where `type to filter` did. Line 2 of a typed message keeps `←→ Home End move`, a movement label, where today `Ctrl+J new line` kept its room.

---

## 6. THE FIRST REPLY

Decided: a prompt keeps opening with no chosen reply. No key changes, so this item has no line in section 1.

| Key | Today, and after the delta | If the prompt opened on its first reply |
|-----|----------------------------|-----------------------------------------|
| The first `Enter` | Does nothing, because the cursor is on no row (AM:131) | Picks the first reply, `Approve once` on a decision item |
| The first `↓` | Puts the cursor on the first reply (AM:130) | Puts the cursor on the second reply |

Why. On the phone `Enter` is the rail key that opens the item from the inbox list, so two quick taps on it would approve before the ask is read. The operator already chose a guard against that for `y` in VR-10 (Q082). Opening on the first reply would also turn the habit `↓` then `Enter` into a pick of the second reply.

Cost. The first reply costs two taps, `↓` then `Enter`, where it could cost one. Every other reply costs what it costs today. The 020.009 frames M06, M41, M47 and M53 draw the app's own state, with no chosen reply.

The decision is ADR-006 of `decision-record.md`. It reopens if the operator picks `Approve, open on first reply` in question 4 of `design/approval-question.md`, or if 020.009's task T021 shows on a real phone that the rail's `Enter` cannot land twice before the ask is drawn. Reopened, the first `Enter` and the first `↓` change as the right column of the table above says, and that change becomes a row of section 1 for the operator.

---

## 7. THE APPROVAL RECORD

The operator approves this delta row by row through AskUserQuestion, asked by the coordinator with `design/approval-question.md`. A struck row is removed from section 1 and listed on the `Struck rows:` line, and it does not build: its child skips it and closes its REQ and AC rows `Waived` against the same Q row (PD-17). The answer becomes the next free Q row of `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`, and the operator's ruling on K1 is recorded with it.

A row-level strike arrives as a question's `Other` answer naming the row ids, and K1 arrives as the option chosen in question 2. An `Other` answer to question 2 also states the K1 choice, because it replaces the chosen option. Section 5 assumes every row approved. After the answer a worker rewrites section 5 to drop the labels of each struck row, such as `Tab cycle` with PH-01 or `Ctrl+R older` with TX-05, and to redraw every line a struck PH-02 or PH-05 changes.

Struck rows:

Nothing was struck. The operator approved all four questions on 2026-12-03 (Q086 to Q089), so the line above stays empty and section 5 stands as written.

| Field | Value |
|-------|-------|
| **Approved by** | The operator, through AskUserQuestion, asked by the coordinator with the four questions of `design/approval-question.md` as written: "Approve", "Approve, search Esc first", "Approve" and "Approve" |
| **Approved on** | 2026-12-03 |
| **Key set approved** | The lines of section 1, less any struck row, with the rulings of section 2 and the tiers of section 5 |
| **Q row** | Q086 to Q089 |
| **Answer** | Q086 to Q089 |
| **Approved** | Met |
