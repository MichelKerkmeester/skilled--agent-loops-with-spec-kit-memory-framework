---
title: "BOT-068 -- Mono and ASCII sources"
description: "This scenario proves that `NO_COLOR` with a value, `TERM=dumb`, the `--mono` flag and a piped stdout each draw the whole frame with no colour while keeping every glyph, weight and label and offering `Mono` alone in the theme list, that a forced mono wins over the theme `--theme dark` names, that `NO_COLOR` set to an empty value is not mono by itself, that a piped screen also captures no mouse, and that `--ascii` draws the ASCII table's fallbacks in place of every symbol."
version: 1.0.5.0
---

# BOT-068 -- Mono and ASCII sources

This document is the execution contract for `BOT-068`. It names the five ways the screen decides between colour and mono, the `--ascii` table that replaces every symbol, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator opens the screen seven ways. Four of them force mono, and on each the frame draws with no colour while keeping every glyph, weight and label: `NO_COLOR=1 pui`, a launch with `TERM=dumb`, `pui --mono`, and a piped `pui | cat` whose bytes the operator checks for colour sequences. The fifth launch, `NO_COLOR= pui` with an empty value, is not mono by itself, so colour comes back and the theme list names all four themes again. On the four mono launches the operator presses `Esc` to leave the composer, then `Alt+T`, and the list offers `Mono` alone. On the piped run the screen writes into a pipe instead of a terminal, and the operator reads the bytes: no sequence that sets a colour, and no mouse capture. A sixth launch with `--theme dark --mono` shows a forced mono winning over the theme the flag names, and a seventh with `--ascii` swaps every symbol for its fallback: `❯` as `>`, `·` as `-`, `─` as `-`, each pane corner as `+`, each side as `|`, the arrows as `^` and `v`. The block ends with a checkout read, which holds no change.

### Why This Matters

An operator on a dumb terminal, inside a pipe or over a link that drops colour must still read the same frame, so every meaning the palette carries has to survive in a weight, a glyph or a word. A screen that lost its labels when it lost its colour would be a screen that lied about what it could do. The empty `NO_COLOR` matters because scripts export the variable without a value and a launch that treated that as a request would take colour away from an operator who never asked. The ASCII pass matters because a terminal whose font holds no box drawing must still draw a frame whose every cell is a byte it can show.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the four mono sources each draw the frame with no colour and offer `Mono` alone in the theme list, that mono wins over a theme `--theme` names, that an empty `NO_COLOR` alone is not mono, that a piped screen also captures no mouse, and that `--ascii` draws the ASCII table's fallbacks.
- Real user request: `Show me every way the screen gives up colour and still reads the same, and the mode that swaps its symbols for ASCII.`
- Prompt: `Show me every way the screen gives up colour and still reads the same, and the mode that swaps its symbols for ASCII.`
- Expected execution process: build the binary, open the screen five ways and read the theme list after `Esc` and `Alt+T` on the mono ones, pipe one run into a byte check, open the screen with `--theme dark --mono` and with `--ascii`, then read the checkout.
- Expected signals: the four mono launches each draw the frame with no colour and the list as `Theme` and `❯ Mono`; the piped bytes hold no sequence that sets a colour and no `^[[?1000h`; the empty `NO_COLOR` launch draws colour and the list as `Theme`, `❯ System`, `  Dark`, `  Light` and `  Mono`; the forced mono launch offers `❯ Mono` alone although `--theme dark` named a theme; the `--ascii` frame draws `+` corners and `-` rules on each pane, `^v` for the arrows on the status bar, and `>` marks.
- Desired user-visible outcome: the operator sees a screen that reads the same with no colour, knows exactly which launches take the colour away, and has a frame whose every symbol the plainest terminal can draw.
- Pass/fail: PASS if the four mono launches each draw no colour with `❯ Mono` alone, the piped bytes hold no colour sequence and no capture sequence, the empty `NO_COLOR` launch draws colour with all four themes listed, the forced mono launch ignores its theme, and the `--ascii` frame draws the named fallbacks. FAIL if a mono launch draws colour, the piped bytes hold a colour or capture sequence, the empty `NO_COLOR` launch offers `Mono` alone, `--theme dark` puts a colour back, or an `--ascii` cell holds a symbol the table does not name.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show me every way the screen gives up colour and still reads the same, and the mode that swaps its symbols for ASCII.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor. The turns also need a terminal that draws colour and takes keys: Turn 5 compares a colour frame against the mono ones.

> **No live state.** The world holds one chat bot of its own under a throwaway folder, and `pbots` and `pui` both read that folder's state root, so nothing here touches the operator's own bots.

> **The size matters.** Resize the terminal to 80 columns by 24 rows before the first turn. The status bar line Turn 7 quotes is asserted at that size, the piped first frame then fills the byte check on its own, and the theme list needs the room.

> **Option must be Meta.** `Alt+T` is the only key that opens the list, and the screen binds it as Meta and `t`. Where the terminal sends no Meta for Option the list turns are a Skip: `/`, then the `Alt+T theme` entry, runs the same action from the command menu.

### Commands

Run from the repository root in a POSIX shell. One block, seven turns: the block builds the binary once, opens the screen seven ways, checks the piped bytes, and reads the checkout once every screen has exited. The second block removes the world.

```bash
# 1. Build the binary once, then a throwaway world with one chat bot.
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-chat" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-chat/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# 2. Turn 1: NO_COLOR set to a value forces mono. Esc, then Alt+T, then Ctrl+D twice.
NO_COLOR=1 pui
# 3. Turn 2: TERM=dumb forces mono and leaves the mouse to the terminal.
penv TERM=dumb "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT"
# 4. Turn 3: the --mono flag forces mono and keeps the mouse.
pui --mono
# 5. Turn 4: a piped screen writes its frames into the pipe and captures no mouse.
pui | cat -v | head -c 2000 > "$W/piped.txt"; echo "exit=$?"
if LC_ALL=C grep -Eq '\^\[\[(3[0-7]|4[0-7])m|\^\[\[(38|48);' "$W/piped.txt"; then printf 'colour sequence found\n'; else printf 'no colour sequence\n'; fi
if LC_ALL=C grep -Eq '\^\[\[\?1000h' "$W/piped.txt"; then printf 'mouse capture sequence found\n'; else printf 'no mouse capture sequence\n'; fi
# 6. Turn 5: NO_COLOR set to an empty value is not mono by itself. Esc, then Alt+T, then Ctrl+D twice.
NO_COLOR= pui
# 7. Turn 6: a forced mono wins over the theme --theme names. Esc, then Alt+T, then Ctrl+D twice.
pui --theme dark --mono
# 8. Turn 7: --ascii draws the ASCII table in place of every symbol. Esc, then Alt+T, then Ctrl+D twice.
pui --ascii
# 9. Read what the scenario changed: a checkout with nothing in it.
git -C "$W/checkout" status --porcelain; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- `NO_COLOR` with a value draws the frame with no colour

- Action: launch with `NO_COLOR=1 pui` at 80 columns by 24 rows. Wait until the composer's one row reads `❯   Message pb-chat`, press `Esc`, so the composer reads `❯ Enter to type`, then press `Alt+T` with Option held. Read the list, press `Esc` to close it, then press `Ctrl+D` twice to leave.
- Expected: the whole frame draws with no colour, because `NO_COLOR` set to a value that is not empty is a request for mono, and the environment can only add mono, never take it away. Weights do the work instead: the ` bots` brand and the active tab label stay bold, the active tab draws no chip, and the `❯` marks stay.
- Expected: the list draws `Theme` and one row, `❯ Mono`, because a colourless screen offers the one theme it can draw.
- Expected: while the list holds the keys, the status bar reads `↑↓ preview   Enter keep   Esc restore   Ctrl+D exit`.
- Expected: the welcome block still reads `pb-chat · 1 bot ready` and names the key lines `type + Enter`, `Alt+1 2 3`, `?`, `Esc /` and `click`, because `NO_COLOR` changes no mouse flag: `TERM` is `xterm-256color` and stdout is a terminal.
- Expected: the first `Ctrl+D` press draws `Second Ctrl+D quits` at the status bar's right end, and the second one leaves.

### Turn 2 -- `TERM=dumb` forces mono and leaves the mouse alone

- Action: from the shell, run `penv TERM=dumb "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT"`. The world's `pui` sets `TERM` from the environment, so the launch goes through `penv` to hold `TERM=dumb`. Wait for the composer, press `Esc`, then `Alt+T`. Read the list, press `Esc`, then press `Ctrl+D` twice.
- Expected: the frame draws with no colour and the list offers `❯ Mono` alone, because `env_mono` reads a `TERM` of `dumb` as a request for mono.
- Expected: the welcome block names no `click` line: its key lines are `type + Enter`, `Alt+1 2 3`, `?` and `Esc /` only, because a dumb terminal cannot report the mouse and capture is turned off for it.
- Expected: every glyph and label is the one Turn 1 drew, because mono keeps them.

### Turn 3 -- `--mono` forces mono and keeps the mouse

- Action: launch with `pui --mono`, wait for the composer, press `Esc`, then `Alt+T`. Read the list, press `Esc`, then press `Ctrl+D` twice.
- Expected: the frame draws with no colour and the list offers `❯ Mono` alone, and the frame is the one Turn 1 drew, glyph for glyph and weight for weight.
- Expected: the welcome block names `click` again, because `--mono` changes no mouse flag: `TERM` is `xterm-256color` and stdout is a terminal.

### Turn 4 -- a piped screen writes no colour and captures no mouse

- Action: from the shell, run `pui | cat -v | head -c 2000 > "$W/piped.txt"; echo "exit=$?"`, with no turn inside the screen. `cat -v` renders each escape as caret notation, and `head` keeps the first 2000 bytes. The screen draws into the pipe, so the terminal shows nothing while it runs and the screen may wait for the next change before it draws again: wait five seconds, then press `Ctrl+D` twice to leave it, and the shell prints `exit=0` once the pipe has closed.
- Expected: the block prints `exit=0`, then `no colour sequence` and `no mouse capture sequence`.
- Expected: the check names the only forms a colour takes, because a bare `^[[3` is not one: every colour the terminal layer writes is an extended sequence beginning `^[[38;` or `^[[48;`, the 16 words included. The resets a draw ends with, `^[[39m` and `^[[49m`, put the terminal's own ink back and are not colour, and a cursor move such as `^[[3;1H` is not ink at all. The crate's own piped test reads the sequences the same way.
- Expected: the bytes that are present are the mode switches, the title, cursor moves and weight changes such as `^[[1m`, and the first frame's text.
- Expected: capture is off because stdout is not a terminal, so the first capture sequence `^[[?1000h` is never written.

### Turn 5 -- an empty `NO_COLOR` is not mono by itself

- Action: from the shell, launch `NO_COLOR= pui`, wait for the composer, press `Esc`, then `Alt+T`. Read the list, press `Esc`, then press `Ctrl+D` twice.
- Expected: the frame draws in colour again, and the list draws `Theme` over `❯ System`, `  Dark`, `  Light` and `  Mono`, with the cursor on `System` because the list opens on the theme the screen draws.
- Expected: the mono sources that forced colour off in Turns 1 to 4 are absent here, so the frame is the one a plain `pui` draws.

### Turn 6 -- a forced mono wins over `--theme dark`

- Action: from the shell, launch `pui --theme dark --mono`, wait for the composer, press `Esc`, then `Alt+T`. Read the list, press `Esc`, then press `Ctrl+D` twice.
- Expected: the frame draws with no colour although `--theme dark` named a theme, because a mono forced by the flag stays and the named theme never puts a colour back.
- Expected: the list offers `❯ Mono` alone, and the frame is the one Turn 1 drew.

### Turn 7 -- `--ascii` draws the ASCII table

- Action: from the shell, launch `pui --ascii`, wait for the composer, and read the composer's frame. Press `Esc`, read the status bar and the composer's prompt, press `Alt+T`, read the list's cursor, press `Esc`, then press `Ctrl+D` twice.
- Expected: the composer's frame draws `+` at all four corners, `-` along its edges and `|` down its sides, in place of `╭`, `╮`, `╰`, `╯`, `─` and `│`, and nothing draws an `=` underline.
- Expected: the status bar reads `Alt+1..4 tabs  ^v scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit`: the keys keep the spaces between them, because the bar separates them with a space and not a glyph, and the last pass maps the `↑` and `↓` of the `↑↓ scroll` label to `^` and `v`. `t title` is not drawn at 80 columns, because the bar keeps only the labels that fit and drops its lowest priority keys first, and the `?` key's own list still names the key.
- Expected: the composer at rest reads `> Enter to type` and the list's cursor row reads `> System`, because the `❯` mark draws `>` and `--ascii` is not a mono source: all four themes stay listed, the rows read `> System`, `  Dark`, `  Light` and `  Mono`, and the cursor stands on the theme the screen draws.
- Expected: the last pass over every cell replaces any symbol the per-site choices left with its fallback from the table, and a symbol with no fallback draws `?`. The table: `·` `-`, `…` `.`, `→` `>`, `←` `<`, `↑` `^`, `↓` `v`, `❯` `>`, `›` `>`, `─` `-`, `│` `|`, `●` `!`, `◑` `*`, `◌` `o`, `⊘` `-`, `⎿` `\`, any other box-drawing run `+`, and anything else `?`.
- Expected: no cell of the frame holds a byte at or above 0x80, because the pass runs after everything else has drawn.

### Expected

- Four mono launches, each drawing the frame with no colour, the list as `Theme` and `❯ Mono`, and every glyph, weight and label of the colour frame kept.
- The `TERM=dumb` launch naming no `click` line, the `--mono` launch naming it.
- The piped check printing `no colour sequence` and `no mouse capture sequence` over its 2000 bytes.
- The empty `NO_COLOR` launch drawing colour, the list as `Theme`, `❯ System`, `  Dark`, `  Light` and `  Mono`.
- `--theme dark --mono` drawing no colour with `❯ Mono` alone.
- The `--ascii` frame drawing `+` corners, `-` rules and `|` sides on its pane, `^v` for the arrows on the status bar, `>` marks, and no byte at or above 0x80 anywhere.
- The checkout holding no change.

### Evidence

Keep the two check lines from the piped run with their `exit=0`, and the piped bytes file. Copy the theme list from each launch: four with `❯ Mono`, one with all four themes listed. Copy the composer's frame, the status bar and the `> System` cursor from the `--ascii` launch. Keep the empty `git status` with its `exit=0`.

### Pass / Fail

- **Pass**: the four mono launches each draw no colour with `❯ Mono` alone and the mouse named as its turn says, the piped check finds neither a colour sequence nor a capture sequence, the empty `NO_COLOR` launch draws colour with all four themes listed, the forced mono launch ignores `--theme dark`, the `--ascii` frame draws the named fallbacks, and the checkout holds no change.
- **Fail**: a mono launch draws colour or offers four themes, the piped bytes hold a `^[[38;`, `^[[48;` or `^[[?1000h` sequence, the empty `NO_COLOR` launch offers `Mono` alone, `--theme dark` puts a colour back, an `--ascii` cell holds a symbol the table does not name, or a launch writes a file.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause. The list turns alone are a Skip when the terminal sends no Meta for Option; the four launch frames, the piped byte check and the `--ascii` frame still run, and `/` then the `Alt+T theme` entry is the other way in.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the 020 terminal UX build spec before running any turn.
2. A mono launch still offers four rows: the mono flag never reached the screen. Confirm `NO_COLOR=1` prefixes `pui`, that the `TERM=dumb` launch went through `penv` and not `pui`, and that stdout is a terminal, since a piped screen forces mono as well.
3. The piped check prints `colour sequence found`: the bytes are not a mono frame's. Confirm the launch was `pui | cat -v` and rebuild the binary, because a stale one may predate the mono flags.
4. The piped check prints `mouse capture sequence found`: capture turned on. Read the two mouse gates and confirm both stdout and stdin are checked.
5. The piped run sits still: the terminal is too small for one frame to fill 2000 bytes, so each one-second tick adds only the reset. Resize to 80 columns by 24 rows before Turn 4.
6. The empty `NO_COLOR` launch offers `❯ Mono` alone: the empty value was read as a request. Confirm the launch is `NO_COLOR= pui` with the value empty and no `--mono` on the line.
7. `--theme dark --mono` draws colour: the forced mono did not survive the theme pick. Read the code that copies a theme name over the screen's theme and confirm it keeps the mono flag.
8. The status bar under `--ascii` still reads `↑↓` in `↑↓ scroll`: the pass did not run. Confirm the launch carried `--ascii` and rebuild the binary.
9. `Alt+T` does nothing: the composer held the keys and `Esc` did not come first, or the terminal sends no Meta for Option. Press `Esc` and try again, or open `/` and run the `Alt+T theme` entry.
10. A `?` sits in a reply's text under `--ascii`: the payload carried a symbol the table has no fallback for, and the last arm drew it. That is the pass working, not a fault; the frame's own labels never draw one.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/mono-and-ascii-sources.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` | The four mono sources and both mouse gates, wired on one path in `main_with_env` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/mod.rs` | The forced mono a theme pick cannot undo |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/look.rs` | The look that drops every colour and keeps both weight sets, and `ThemeName`'s order |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/sheet.rs` | The glyph table and its ASCII stand-ins, and the bold tab weights |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/ascii.rs` | The ASCII symbol table of the last pass |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/mod.rs` | The draw that reads the theme once per frame and runs the ASCII pass over every cell |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs` | `colour_off` and `mouse` taken from the options |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/` | `theme_choices` and the exit hint |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/` | The theme list opening on the drawn theme |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/theme_list.rs` | The `Theme` title, the marked rows and the `❯ Mono` test |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/welcome.rs` | The key lines and the click line that needs the mouse |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/footer_keys.rs` | The status bar's keys, built from the key table, and the status line at its right end |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/rule.rs` | The pane's thin rounded rule and the title on its top edge |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The `❯` prompt and the words at rest and while typing |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/` | The theme list's rows, the `↑↓ scroll` label and `Alt+T` in main |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/end_to_end.rs` | The piped-screen test and the colour scan the byte check mirrors |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes.rs` | The status bar labels `↑↓ preview`, `Enter keep` and `Esc restore` |

The three mono sources that come from the environment and the pipe, and the list then showing Mono only, are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:122], and the same rule stated for a launch that also names a theme is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:246]. The rule that Mono and ASCII keep every glyph and label meaning is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:100].

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-068
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/mono-and-ascii-sources.md`
