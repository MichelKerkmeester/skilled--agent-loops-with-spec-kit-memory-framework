---
title: "Terminal screen"
description: "Draws the bots runtime as one terminal screen with four tabs, reads the CLI's JSON verbs and answers a needs-you item without leaving the screen."
trigger_phrases:
  - "terminal screen"
  - "bots ui"
  - "bots ui tabs"
  - "answer a bot from the terminal screen"
version: 1.0.32.0
---

# Terminal screen

## 1. OVERVIEW

Draws the bots runtime as one terminal screen with four tabs, reads the CLI's JSON verbs and answers a needs-you item without leaving the screen.

`bots ui` opens the screen in the checkout it runs from. The screen reads `status`, `activity`, `inbox` and `routines` through `--json` and opens no state file of its own, so what it draws is what the CLI reports. A refresh that finds the inbox and another surface due answers them from one `inbox --json --with` call, and the chat tab keeps its own child. An operator who wants to see what every bot is doing, or answer a question a bot parked, stays in one window instead of running four verbs and reading four documents.

---

## 2. HOW IT WORKS

### The verb and the binary

`bots ui` resolves the screen binary at `.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui` inside the skilled tree and refuses before it touches the terminal when the crate folder or the binary is missing. The two refusals are `ui-unavailable` and `ui-not-built`, each exit 4 and each naming the `cargo build --release --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` command that fixes it and the four reads that show the same data meanwhile: `bots status`, `bots activity`, `bots inbox` and `bots routines`. At a terminal and outside a bot run, `ui-not-built` is first an offer: the verb prints `cargo build --release --locked --manifest-path <crate>/Cargo.toml` and runs it only after a typed `yes`, and a declined or failed build ends with the refusal as before. A third refusal, `ui-contract-mismatch`, fires when `bots-ui --version` reports a payload contract other than `PAYLOAD_CONTRACT`, the number the CLI reads, so a screen built against another contract never starts.

On macOS, `bots ui --download` installs the prebuilt binary instead of building it. It names the manifest and the binary it will download, the check and the place, asks one typed `yes` and installs the binary from the release tagged `bots-ui-contract-<n>` only when the release speaks the CLI's contract, the binary's SHA-256 matches the release manifest and `gh attestation verify` ties it to the repository's release workflow run from `main`. The checksum catches corruption or one swapped file; the manifest shares the release's trust, so only the attestation catches a replaced release. A refusal prints `ui-checksum-mismatch`, `ui-release-target-missing`, `ui-contract-mismatch`, `ui-attestation-unavailable`, `ui-attestation-timeout`, `ui-attestation-failed`, `ui-download-insecure`, `ui-install-failed`, `ui-download-failed`, `ui-download-declined` or `ui-download-needs-terminal`, installs nothing and exits 4. `BOTS_UI_RELEASE_URL` names a mirror or a folder holding the same files. The `Bots UI Release` workflow's read-only build job builds both macOS targets, writes the manifest and verifies each asset with the same call; its publish job, the only one that can write, attests each binary and uploads, and runs only when a maintainer starts it with `publish` set. The typed yes waits out a terminal whose input is non-blocking, so a yes typed at a real terminal is read rather than failing with `EAGAIN`.

The chat transcript, the conversation list and the inbox with grants are held to a frozen shape per payload contract by `payload-contract.vitest.ts`, which prints them from a real CLI: a shape change fails until the shape file is updated, and a crate sample that holds a key the runtime no longer prints fails at once.

The verb passes `--repo` and `--skilled-tree` to the binary, adds `--mono` when `NO_COLOR` is set, adds `--ascii` when the operator runs `bots ui --ascii`, adds `--bell`, `--bell-failed`, `--no-mouse` or `--no-motion` when the operator runs `bots ui` with that flag, and passes `--theme <name>` when the operator runs `bots ui --theme <name>`, refusing a name other than `system`, `dark`, `light` or `mono`. The binary also reads `NO_COLOR` and `TERM` itself, so it draws mono when `NO_COLOR` is set to a value that is not empty or when `TERM` is `dumb`, and it takes `--bell` to post one notification, or ring the bell, for each waiting item no earlier notice named, naming its bot and question, and `--bell-failed` to post one for each failed run as well. The verb returns the binary's own exit code, 128 plus the signal number when a signal ended it and 1 when the binary did not start. It runs before the runtime loads, so a screen that cannot start never depends on the modules a run needs.

### The four tabs

Four tabs read `1 Activity`, `2 Inbox`, `3 Routines` and `4 Chat`. `Alt+1` to `Alt+4` select one and `[` and `]` cycle, wrapping at either end. The tab strip on the first row stands the active tab on a solid accent chip, and in mono draws its label bold, so the strip still reads with colour off. `Alt+N` opens the next item that waits on an answer from any tab, and a prompt it opened moves on to the next waiting item once its answer lands. The Activity list folds Scheduled, Done, Stopped and Recurring to one heading line each when the whole list is taller than its pane, and a folded heading opens while it or one of its rows is selected. A failed or stopped row draws why it ended on a second line where the activity read names a reason, a working row draws what its run is doing, `last <event> <age> ago · <size>`, where the read names its progress, and a done run not yet seen draws its mark and name in bold. A reply taller than the transcript shows from its start with `↓ <n> more lines · Ctrl+O read all` on its last row. The command menu offers `stop`, which sends `bots stop -- <bot>` after its confirm line, and one `answer` entry per waiting item that lands where `Alt+N` would and sends nothing. It matches a filter by word start, then inside a word, then by the first letters of a name's words, so `nw` finds `Alt+N next waiting`, draws every matched letter bold and arms `Enter` only on a word-start match, which for an `answer` entry is its bot's name and never its question. On a failed run of a chat bot, `a` opens the Chat tab on that bot with the unsent line `Run <run id> failed: <reason>. What went wrong?`, setting a draft already in the composer aside as `Ctrl+S` does. Under the `system` theme the screen turns on the terminal's mode-2031 colour-scheme reports and redraws for a light or dark switch the moment one arrives, taking the reports out through a pseudo-terminal it puts in front of crossterm's own, unmodified reader so no key typed around them is lost, and handing the real terminal to the external editor; a terminal that never reports keeps the start-up choice. `--no-motion`, or `BOTS_NO_MOTION=1`, holds the working mark still. A chat reply draws a block quote behind a bar, task items with a done or idle mark, a table aligned under a bold header and a `---` as a rule. The bots column draws from 132 columns, and from 107 to 131 in a compact form of one tile and glyph per bot that keeps the detail pane beside the list; a tile reads the shortest leading part no other listed bot shares, `PA` and `PB` for `pb-alpha` and `pb-beta`, and a first letter and digit where two letters cannot tell two bots apart. It lists every bot the checkout defines, a bot that never ran last with the idle mark `○`, by attention, waiting first, marks a bot whose run ended since it was last shown `new` and counts those bots on the Activity tab, and a click on a bot's line or `Alt+J` and `Alt+K` show a bot. The status bar on the last row names only keys, leads with the selected row's own action and names one exit key, and a markdown link in a reply draws its text and then its target. The Routines tab draws each routine as its name with the start at the row's right end, then `    <does>` with ` · until <until>` appended when present, then `    next in 5d · 1 Dec 00:15` or `    due 1h ago · 1 Dec 00:15` when it has a next fire, then its switch, with ` · last run <outcome>` when a run is recorded or ` · last <n> runs failed` once the streak reaches two, and its missed-slot count, when present, as ` · 1 slot missed` or ` · <n> slots missed`; its detail pane names `nextFire`, `lastRun`, `lastFire` and `missed` beside the fields it already shows.

`Alt+S` on the Activity, Inbox, Routines or Chat tab, or the menu's `Alt+S health` entry, opens a health page under the pane, as the help panel docks. It reads the status the screen holds and writes nothing. Each bot whose state word is not `ok` or that carries a detail gets a block in the bots column's order: its name and state word, then the other state words, a missing, unreadable or moved checkout path, the reasons its schedule needs a reinstall, the repair command on a row of its own for the operator to copy and never run, the item that holds it, and each launchd job that is not loaded. Each listener that is down gets one line, and a read with nothing to name reads `Nothing needs a look.`. Every new status field the page reads is optional, so an older runtime's payload still parses. The screen also asks the terminal to report focus and turns the reports off on every way out mouse capture takes. While the terminal reports the screen unfocused, a run that ends stays unseen until the focus comes back, and a `--bell` notice posts only while the screen is unfocused or its focus is unknown. A terminal that never reports focus, tmux without `focus-events on` included, keeps the screen's earlier behaviour.

Each data pane draws one of five states: loading, error, empty, rows and stale. A failed read never blanks a pane that holds rows, because a screen that empties itself on a transient failure tells the operator their bots vanished. Every pane stands in a thin rounded rule with its title on the top edge, and the counts live there: `Activity · 2 need you · 1 working · 1 failed`, `Inbox · 2 need you · 1 expired`, a chat's `<bot> · <n> messages`, and the detail pane's `<bot> · <what it does now>`. The tab strip's right end reads the age of the screen's read as `read <age> ago`, or one flag in its place, in priority order: `status failed` when the read failed, the stale label `stale <age>` when the index is behind, then `listener down: <channels>` naming each channel whose listener is down in sorted order. With no flag, open items in other identities the state root serves take the read age's place as one count, `<n> waiting elsewhere`. The listener flag draws in the error colour and draws nothing while every listener is up. The items waiting on an answer are counted on the Inbox tab as `2 Inbox (2)` and on the Activity title, never on the status bar.

If the initial status read fails, the screen copies that error to Activity, Inbox and Routines, so each pane shows the read error instead of staying in `Loading`. The Chat tab uses the failed status as a refused form and shows the same error rather than saying `No bots in this repository yet.`

The first poll asks for the status payload alone, because a status read is the only one that names the screen's own identity and every other read would draw another checkout's rows until one lands. Every later refresh reads the inbox, Activity, the Routines surface on that tab and then the status payload and the chat surface only when a bot is chosen. Activity is read on every tab because the status bar every tab shares reports a finished run, so a run's finish line draws on the Chat tab too. The input thread sends a tick each second and the reducer issues the reads every 5 seconds while something changes and every 10 seconds once a poll found nothing new. Each tab's `read <age> ago` label uses that tab's own most recent successful read and a tab with no successful read has no age label.

An `awaiting-decision` run appears in Activity as a `needs-you` row and counts as waiting on the Inbox tab. When an answer is sent, the item leaves the waiting count as soon as that answer is in flight. `Alt+T` opens the Theme list while the Inbox tab stays active. The status bar drops lower-priority labels whole when the row is too narrow, keeping every label that remains readable. In Chat, `Enter send` and `? every key` have priority over `Esc leave` at narrow widths. When Inbox is empty, the footer omits `Enter open` and `↑↓ select` before fitting labels to the width.

The answer panel keeps typed draft text per item when it closes or moves to another item. A refusal leaves that item's draft available. `PgUp` and `PgDn` scroll the chat transcript while the composer is typing and preserve its draft and caret. A failed chat line's resend key appears only on the conversation that sent the line, while the line is back in that conversation's draft. When a chat send's stderr has a quarantine cause line, the notice row prefers `bots: <request id> quarantined: <reason>` over an earlier generic warning. `--bell-failed` posts one OSC 9 notification for each newly failed run.

### Names and titles

A bot reads by its alias wherever the screen names it, taken from `alias` on its status row or else `checkout.aliases`, and only when the alias is one the runtime could have written, 1 to 32 lowercase letters, digits and dashes. An alias that is a listed bot's id, or that two listed bots carry, is never drawn and never offered, so the bot reads by its id, as the CLI resolves an id first. The id stays beside it, `<alias> (<id>)`, in the picker's bot row, the detail heads and docks, the answer panel's head, its grant row and grant question, the command menu's confirm line, which reads `Send bots <verb> to <alias> (<id>)?`, and the Chat fields. A compact tile is the shortest unique leading part of the shown name. A conversation's title from `chat --list --json` draws in the Chat pane's title, the picker's conversation row and the Chat fields, cleaned again before it draws and cut by display cells. `t` on the Chat tab opens a rename prompt above the composer that runs `<program> chat --rename <title> [--conversation <name>] --repo <repo> -- <bot>` on the read worker with the 30-second write bound, and a refusal's first stderr line shows on the notice row. The at-sign list offers each bot's alias and id as `@<name>` rows ahead of the files once a letter follows the `@`; typed text no bot name starts with lists the files alone. The rename prompt takes a paste as one line, keeps the end of the typed text in view on a narrow pane, and closes when the conversation on screen changes, so a rename always names the conversation shown when `Enter` is pressed.

### The answer path

`Enter` on the Inbox tab opens the overlay and captures the item id, its options and the item as it stood. Every answer from that overlay carries the captured id, so a refresh that reorders rows cannot retarget the answer. While the Inbox is empty or shows an error, the footer leaves out `Enter open` and `↑↓ select`, because there is no row to open.

| Key | Text sent | Scope |
|-----|-----------|-------|
| `y` | `approve` | `--scope once` |
| `n` | `deny` | `--scope deny` |
| `1` to `9` | The row at that position, which is `approve` on `Approve once` and `deny` on `Deny` | `--scope once`, or `--scope deny` on `Deny` |
| `Enter` in typing | The typed line | `--scope once` |

The call is `<program> answer --scope <once|deny> --repo <repo> -- <item-id> <text>`. The overlay moves to `sending` and the item id goes on the pending list, so every answer key is a no-op until the reply lands. A landed answer closes the overlay and puts the outcome word on the row: `denied` for a deny, `approved` for an approve and `answered` for a typed line or a picked option. The row keeps its word until the next successful inbox read.

A refusal keeps the overlay open with the first stderr line in the panel and on the status bar, and the answer keys are live again with the typed line kept. A refusal named `item-unknown`, `item-expired` or `item-answered-differently` moves the overlay to `gone` instead.

Both shapes draw one numbered list. A decision lists `Approve once`, `Deny` and `Type an answer…`, and a choice lists each option, `Deny` and `Type an answer…`. `Up` and `Down` move a `❯` cursor that starts on no row, and `Enter` picks the row under it. `y` binds on a decision only, so a decision offers `y approve once` and a choice does not. `t` and `n` bind on both shapes. In text mode every single-key shortcut is paused, so an answer may begin with `y` or `n`.

A read has a 10-second deadline and is killed at it. An answer has a 30-second deadline and it is not a kill: the worker stops waiting, reports that the answer may have landed and names the command to re-run it, and leaves the child running, because a kill could land between the item write and the print.

### The size floor

The screen draws in a terminal of at least 24 columns and 8 rows. Below either bound the frame draws one line and nothing else, the longest of `Too small <cols>x<rows> · needs 24x8 · Ctrl+D exit`, `Too small · Ctrl+D exit` from 23 columns and `Ctrl+D exit` alone under that, and the too-small context binds `Ctrl+D` alone. `Ctrl+C` is unbound there.

From 100 columns the list and its detail draw as two panes side by side, each about half the region and each framed by its own rule, and at 100 columns the detail's text is 45 columns wide. Below 100 columns the list takes the whole width, and a pane of at least 28 text rows docks four detail lines at its foot. The overlay and the palette are capped at the body's height, so neither draws past it. A panel too short to hold the confirm line under its entries gives the line the whole view, the body and the two rows under it, so the command the next key sends is read whole.

A normal quit exits 0, a lost thread or a terminal error exits 1, an argv the binary cannot parse exits 2 and a signal exits 128 plus its number. A terminal that closes without a signal exits 129.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/scripts/bots-ui-release.cjs` | Script | The release manifest, its verify call and the verified download `bots ui --download` runs |
| `.github/workflows/bots-ui-release.yml` | CI | Builds the two macOS binaries, writes and verifies the manifest, and publishes only when started with `publish` |
| `.skilled/bin/bots.cjs` | Script | The `ui` verb: binary resolution, the three refusals and the exit code passthrough |
| `.skilled/skills/system-skilled-bots/runtime/lib/contract.ts` | Shared | `PAYLOAD_CONTRACT`, the number the `ui` verb compares against the binary's `--version` line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/lib.rs` | Shared | The argument parser, the version line and the run entry |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/main.rs` | Shared | Passes argv in and the exit code out |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/app.rs` | Shared | The loop that draws a frame and reads the next message |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/` | Shared | The context stack, the pane states and the chat, help and palette facts the frame reads |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/` | Shared | The reducer and the answer path, with the wheel and click arms |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/` | Shared | The key table, its eleven contexts and the label each row draws |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/identity.rs` | Shared | A bot's alias and shown name, a conversation's title and the rename prompt |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/health.rs` | Shared | The health page's rows: a block per bot that needs a look, a line per listener that is down and the calm line |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/health_page.rs` | Shared | Draws the health page under its rule and pages it |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/style/` | Shared | The style sheet, the System, Dark, Light and Mono themes and the glyph table |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/model.rs` | Shared | The four payload shapes and the chat transcript |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/` | Shared | Runs the bots verbs as child processes, the three chat calls included |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/data.rs` | Shared | The read worker and the chat worker with the job queues they drain |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/event.rs` | Shared | The terminal events and the clock |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/terminal.rs` | Shared | The terminal guard, the focus reports beside mouse capture, and the signal handling |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/` | Shared | The frame bands and the Activity, Inbox, Routines and Chat pane bodies |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/` | Shared | The tab strip, the pane rule, the status bar and the overlay panel |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` | Shared | The crate manifest, the `bots-ui` binary and the MIT licence |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | Vitest | The `ui` verb: the argv it passes, the three refusals and the exit code passthrough |
| `.skilled/skills/system-skilled-bots/runtime/tests/ui-release.vitest.ts` | Vitest | The release manifest, each verify refusal, a verified download from a release folder and the typed yes of `bots ui --download` with its refusals |
| `.skilled/skills/system-skilled-bots/runtime/tests/payload-contract.vitest.ts` | Vitest | The chat transcript, conversation list and inbox with grants held to their frozen shapes and to the crate's samples |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/ui-download-verified-release.md` | Manual playbook | A typed yes installs a verified release binary, and a tampered binary is refused with nothing installed |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/render_keys.rs` | Integration | Every bound key drawn in its frame at both widths and the shell bands, with the header's listener flag |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/panes.rs` | Integration | The pane bodies, their five states and the frames they must match |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/answer_flow.rs` | Integration | The answer path from the fake CLI's argv log: the two scopes, the in-flight lock, the refusals and the quit |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | Integration | The chat tab's frames and the send's exit routing |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/quarantine-cause-line.md` | Manual playbook | A quarantine cause line takes priority over an earlier generic chat warning |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/cli_client.rs` | Integration | The four reads and the answer against the fake CLI |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/end_to_end.rs` | Integration | The scripted loop from the fake CLI to a drawn frame, compared cell for cell with the design |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/pty_smoke.rs` | Integration | The built binary in a pseudo-terminal, approving one item |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/health-page.md` | Manual playbook | `Alt+S` opens the health page, its calm line and the block a held bot gets |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/focus-aware-bell-and-seen.md` | Manual playbook | A run stays new while the screen's tmux pane has lost the focus, and the bell posts only while the pane is unfocused |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/common/` | Test harness | The fixture folder, the call log and the frame loader the targets share |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/bots` | Fixture | The fake bots CLI every test runs instead of the real one |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/payloads/` | Fixture | The sample payloads the fake CLI prints |

---

## 4. SOURCE METADATA

- Group: Terminal Screen
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `terminal-screen/terminal-screen.md`

Related references:
- [../status/status-and-inbox-report.md](../status/status-and-inbox-report.md) - the status and inbox verbs the header, the inbox pane and the banner read
- [../operator-loop/needs-you-items.md](../operator-loop/needs-you-items.md) - the items the inbox pane lists
- [../operator-loop/needs-you-answer.md](../operator-loop/needs-you-answer.md) - the answer the screen records
