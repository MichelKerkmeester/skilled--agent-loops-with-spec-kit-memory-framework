---
title: "BOT-085 -- A scrolled conversation keeps its place and Jump to bottom returns"
description: "This scenario proves that a forty-message conversation opens on its newest turn under an `↑ N earlier messages · PgUp` marker, that `Esc` and `PgUp` scroll the window off the bottom a page at a time, nineteen display lines and then seventeen, each page keeping one line of the window in view, and draw `↓ M newer messages · Jump to bottom · End` on its last row, that a reply landing while the window is scrolled keeps the window off the newest line and still offers the jump, that `End` returns the window to the newest reply and puts the marker away, and that the wheel scrolls the transcript one line per notch."
version: 1.0.4.0
---

# BOT-085 -- A scrolled conversation keeps its place and Jump to bottom returns

This document is the execution contract for `BOT-085`. It names the keys, the two transcript markers and the rows they stand on, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, makes a throwaway world holding one chat bot, and seeds the chat with the crate's forty-message conversation, written one JSON message per line into that world's own state root. The operator opens the screen at 100 columns by 30 rows: the title on the pane's rule names the conversation's own title and counts forty messages, the window is far shorter than the conversation, so it opens on the newest turns and its first row names what it hides, `↑ N earlier messages · PgUp`, with the newest operator line among those turns after a second separator, a blank row under it and the two newest turns under that.

The operator presses `Esc` to leave the composer and `PgUp` twice. The first press moves the window nineteen display lines, so the first line the window drew is still drawn on its last row, and every press after it moves seventeen, each page keeping one line in view so no line is a page away from the ones drawn. The earlier count falls with every press, and the window's last row becomes the jump marker, `↓ M newer messages · Jump to bottom · End`, with a blank row above it.

The operator presses `Enter`, types `ping` and presses `Enter`. The send goes out, and because the window is still scrolled the working line stands at the transcript's end rather than in view, so the title on the pane's rule is where the send is read: the count still reads `40 messages` until the screen's next poll brings the sent line into the transcript, and the frame that poll lands on counts `41 messages` with the working word after it, cut to `work…` because the conversation's own title takes the room. `Esc` and `PgUp` move the window further up, and the stand-in executor answers after twelve seconds. When the reply lands the window keeps its scroll and still draws the older turns it was reading, and the jump marker still offers `Jump to bottom`.

The operator presses `End`. The jump marker goes because the scroll is zero, the window ends on the reply's own facts line with the five rows the whole-turn cut leaves standing above the earlier marker, and the earlier marker counts thirty-eight turns rather than the thirty-seven it counted at the start, because the two messages that landed are short ones and the window takes whole turns up from its last row, so the same rows now reach one turn further back. A wheel notch up then scrolls the transcript one line and brings the jump marker back without a count, because that scroll hid only the newest turn's facts line; a notch down puts it away again.

### Why This Matters

A conversation that outgrows its window is the ordinary case for a chat a team has used for a week, and the scroll is the only thing that lets an operator read it. The first failure is a window that jumps to the newest line whenever a reply lands: an operator reading back through an answer loses the line they were on, and the answer interrupts the reading it was meant to serve. The second failure is a scrolled window that draws no marker: the operator cannot tell whether the turn above is the first one or the fourteenth, and cannot find the way back to the newest line. The two markers answer both, and they count turns rather than rows, so what a reader sees is a count of messages, which is what a conversation is made of. `End` returning the window and pinning it again is the third fact, because a jump that leaves the window scrolled is a key that has done half its job.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the transcript window opens on the newest turn of a long conversation under an earlier marker, that `PgUp` scrolls it off the bottom and draws the jump marker, that a reply landing while it is scrolled does not move it, that `End` returns it to the newest reply and puts the jump marker away, and that a wheel notch scrolls one line and offers the same jump.
- Real user request: `Scroll back through this long conversation, show me a reply landing without my window jumping, and get me back to the newest line in one key.`
- Prompt: `Scroll back through this long conversation, show me a reply landing without my window jumping, and get me back to the newest line in one key.`
- Expected execution process: build the release binary, make the world with one chat bot, seed the crate's forty-message fixture into the world's state root and write a stand-in executor that answers after twelve seconds, open the screen at 100 columns by 30 rows, press `Esc` and `PgUp` twice, read both markers, press `Enter`, type `ping`, press `Enter`, press `Esc` and `PgUp` while the send is out, wait for the poll that brings the sent line into the transcript and read the title and the jump marker there, read the window after the reply lands, press `End`, roll the wheel one notch up and one notch down, leave with `Ctrl+D` twice, then read the transcript.
- Expected signals: the pane's title `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages`, naming the bot, the conversation's own title and the count; `  ↑ 37 earlier messages · PgUp · Three open questions before tomorrow: do we hold the collabo…` on the window's first row with a blank row under it, the count and then the newest operator line above the window. Two `PgUp` presses moving the window nineteen display lines and then seventeen, each keeping one line in view, and lowering that count to `35` and then `33`; `  ↓ M newer messages · Jump to bottom · End` on its last row with a blank row above it once the window is scrolled; the same title counting `41 messages` with the working word cut to `work…` at the rule's end on the poll that lands while the send is out, then counting `42 messages` once both messages land; the window still on the older turns it was reading across the landing, with the reply below it; the newest rows `❯ ping`, `  <account> → pb-chat · 1m ago`, `• new reply while you read` and `  pb-chat · 1m ago` ending the window after `End`, with the five rows the cut leaves standing above the earlier marker and no notice row above the composer; the earlier marker back at `  ↑ 38 earlier messages · PgUp` after `End`; `  ↓ Jump to bottom · End` with no count after one wheel notch; `exit=0` and a transcript of 42 messages whose last two are a `human` `ping` and a `bot` `new reply while you read`.
- Desired user-visible outcome: the operator reads a long conversation without losing their place, can tell what the window hides at either end, gets back to the newest line with one key, and finds the same one-line scroll on the wheel.
- Pass/fail: PASS if the window opens on the newest turn under the earlier marker, `PgUp` scrolls it off the bottom a page at a time, nineteen lines and then seventeen, keeping one line of the window in view so no line falls between two pages, and draws the jump marker with its count, a reply landing while it is scrolled keeps the window off the newest line and keeps the jump marker, `End` returns the window to the newest reply, ends it on that reply's own facts line with the air above the earlier marker, and puts the marker away, the wheel scrolls one line and offers the jump without a count, and the transcript read holds 42 messages in order. FAIL if the window opens anywhere but the newest turn, either marker is missing or names the other end, a `PgUp` pair leaves a message drawn on neither page, the window jumps to the reply when it lands, `End` leaves the window scrolled, the window ends on a blank row rather than the newest facts line, a wheel notch moves more than one line, or the transcript read holds another count or order.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Scroll back through this long conversation, show me a reply landing without my window jumping, and get me back to the newest line in one key.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **The conversation is seeded, not written.** The block copies the crate's `long-wrapped.json` fixture into the world's own state root, one JSON message per line, so the screen reads a conversation of forty messages without a send per message. It dates each seeded message four days and twelve hours back, a minute apart, so every seeded facts line reads `4d ago` on any run instead of drifting with the fixture's fixed November timestamps. The base sits twelve hours into the fourth day because the seed adds a minute per message: a base of four whole days would leave every message after the first under four days old, and the formatter rounds down to its largest whole unit, so those lines would read `3d ago`. Twelve hours of margin keeps every one of them on `4d` for a run that lasts under twelve hours. Every one of those messages records its own sender, `ada`, in its `by` key, and the one line the operator sends is recorded with the operator's own account name, so the two kinds of facts line are told apart on the screen. Nothing here reads a live state root.

> **Executor stand-in.** The scenario writes its own executor at `$W/bin/codex`, ahead of the shipped stub on PATH, because the shipped stub answers at once and this scenario needs a send that stays out long enough to scroll away from. The stand-in answers `--version`, reads the prompt from stdin and discards it, waits twelve seconds and prints `$W/reply.md`, so no model is called. Twelve is chosen so the reply cannot land before the poll that brings the send's own line into the transcript: that poll is due within five seconds of the last key, so a twelve-second send leaves it seven seconds of room.

> **The size matters.** Open the screen at 100 columns by 30 rows and keep it there. The pane's text is 26 rows, because a pane keeps the terminal's rows less the tab strip, the status bar and its own two rules. The framed composer takes three of those rows and a blank row sets the transcript off from it, so the transcript window is 22 rows against a conversation of far more, which is what puts a marker at each end. A scrolled window of twenty-two rows spends two of them on the earlier marker and the blank under it, one on the jump marker and one on the blank above it, so eighteen draw the conversation's own lines and one notch moves the text by exactly one of those lines. A page keeps the last of those eighteen lines in view and draws the seventeen above it, which is why a page from a scrolled window is seventeen lines while a page up from rest is nineteen, the twenty conversation lines the window at rest draws less the one it keeps. A conversation short enough to fit that window whole is the one shape that reads from the top with its air under its lines. A shorter window gives fewer rows and a different count in the earlier marker, and a window of two rows or fewer gives its rows to messages alone and draws no marker. The wheel needs the mouse captured, which the default launch does.

> **The title names the conversation.** The pane's rule carries the bot, the conversation's own title and the count, as `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages`. The title is the CLI's automatic one: the first human message of the file, cut at a word under sixty characters and ended with `…`, so it comes from the seed's first line and no model call decides it. A caption longer than the pane's rule is cut to the rule with `…`, which is why the working word draws as `work…` in Turn 3.

> **No notice row, because the audit line is dropped.** A send that exits 0 still writes the executor's audit note to its own stderr, because the child's stdout is not echoed, but the screen drops that note before it can become the warning a notice row would draw: it reports how much child output the run kept back, which is a diagnostic of a send that went through and never a failure to show. A clean send therefore draws no notice row anywhere above the composer's top rule, so that rule stays the first row of the composer and the transcript keeps every row it had.

### Commands

Run from the repository root in a POSIX shell. One block, four steps: the block builds the binary and the world once, seeds the conversation and the stand-in, opens the screen, and reads the transcript once the screen has exited. The second block removes the world.

```bash
# 1. Build the binary once, then a throwaway world with one chat bot.
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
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
# 2. Seed the conversation with the crate's forty-message fixture, one JSON line per message, then write the reply the stand-in answers with and the stand-in itself.
CONV="$W/state/local%2Fbots-playbook/conversations"; mkdir -p "$CONV"; "$NODE" -e 'const t=JSON.parse(require("fs").readFileSync(process.argv[1]));const base=Date.now()-4*86400000-12*3600000;t.messages.forEach((m,i)=>console.log(JSON.stringify({...m,at:new Date(base+i*60000).toISOString()})))' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/conversations/long-wrapped.json" > "$CONV/pb-chat.jsonl"
printf 'new reply while you read\n' > "$W/reply.md"
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0.0-standin"; exit 0; fi\ncat >/dev/null\nsleep 12\ncat "%s/reply.md"\n' "$W" > "$W/bin/codex" && chmod +x "$W/bin/codex"
# 3. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 4. Read what the scenario changed.
pbots chat pb-chat --transcript --json > "$W/transcript.json"; echo "exit=$?"
"$NODE" -e 'const o=JSON.parse(require("fs").readFileSync(process.argv[1],"utf8"));console.log(o.messages.length);for(const m of o.messages.slice(-2))console.log(m.role, JSON.stringify(m.text))' "$W/transcript.json"
wc -l < "$W/state/local%2Fbots-playbook/conversations/pb-chat.jsonl"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the conversation opens on its newest turn under the earlier marker

- Action: run `pui` and wait for the first status read and the chat read to land.

```text
  ↑ 37 earlier messages · PgUp · Three open questions before tomorrow: do we hold the collabo…

• My recommendations. On the flag: hold at five percent through the weekend, because the
  cohort is still small enough that a bump to ten adds signal but also adds blast radius
  during hours when the full team is not online, and Monday's hundred percent push is the
  right moment for a bigger step. On the deprecation warning: ship it in this release, since
  the format removal is two releases out, warning now gives downstream users two full cycles
  to migrate, and suppressing it just moves the pain into 2.16 with less runway. On the
  metrics review: give it to Dana, who covered support triage this week, sees the ticket side
  of the story, and presents Tuesday at 14:00 with the rollup dashboard, the canary timeline,
  and the support ticket delta attached.
  pb-chat · 4d ago

❯ All sensible. Lock it in, and send me the final checklist at 08:00 tomorrow.
  ada → pb-chat · 4d ago

• Locked. Final checklist lands at 08:00 with the rc4 suite result, the canary error budget
  number, the rollback rehearsal verdict, and the known-issues publication state, each marked
  true or pending. One watch item for tomorrow: Priya's sync fix review is the only thing
  standing between us and a quiet freeze, and it closes tonight unless the reviewer raises
  the conflict-copy edge case again.
  pb-chat · 4d ago
```

- Expected: the title on the pane's rule reads `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages`: the bot, the conversation's own automatic title, then the count the seeded file holds, and the tab strip above it names `Activity`, `Inbox`, `Routines` and `Chat`, with Chat the active tab and the age of the screen's read at the strip's right end.
- Expected: the window is shorter than the conversation, so it opens on the newest turns and names what it hides: its first row reads `  ↑ 37 earlier messages · PgUp · Three open questions before tomorrow: do we hold the collabo…`, and the row under it is blank. The count is the turns entirely above the window rather than the rows they take, so it is a count of messages, and the words after the second separator are the newest operator line among those cut turns, clipped to the row. The count follows the window: it is 37 here, because the marker's row and the blank under it leave twenty of the window's twenty-two rows for whole turns, and the next turn above would not fit in what is left. A shorter terminal opens on an earlier turn and counts more.
- Expected: the two newest turns are the last rows of the window: the operator's line `❯ All sensible. Lock it in, and send me the final checklist at 08:00 tomorrow.` on the prompt mark, its facts line two columns in, then a blank row, then the reply opening on `•` with its continuation rows hanging two columns in. The turn above them is the bot's long `• My recommendations.` answer, so the three turns in view and the thirty-seven the marker counts make up the conversation's forty.
- Expected: the facts line under a seeded turn names the sender the file records, so it reads `  ada → pb-chat · 4d ago`: the block dates every seeded message four days and twelve hours back, a minute apart, so the age formatter's largest whole unit for each of them is `4d` and the row reads the sender, the separator and that age, two columns in under the turn's mark.
- Expected: the reply's own facts line `  pb-chat · 4d ago` is the transcript's newest row, and at this size the whole turns the window takes fill it exactly, so that row stands on the window's last row, above the one blank row that sets the transcript off from the composer's top rule. The window takes whole turns up from its last row, so the rows a cut leaves over stand above its lines whenever the next turn above is too tall for the rows left, and Turn 4 draws that shape.
- Expected: the composer's one row reads `❯   Message pb-chat`, because the screen opened on the Chat tab and the composer took the keys, and no `Jump to bottom` row stands anywhere, because the scroll is zero.

### Turn 2 -- Esc and two PgUp scroll the window off the bottom and draw the jump marker

- Action: press `Esc`, then press `PgUp` twice.

```text
  ↑ N earlier messages · PgUp
```

```text
  ↓ M newer messages · Jump to bottom · End
```

- Expected: `Esc` leaves the composer, so its row reads `❯ Enter to type` and the status bar names the resting Chat keys again, `Alt+1..4 tabs` first and `Ctrl+D exit` last.
- Expected: the first `PgUp` moves the window nineteen display lines, because it keeps the first line the window drew on its last row, and every press after it moves seventeen, one page of eighteen conversation rows less the one line it keeps in view, so the window still fills every row it has and no line falls between two pages. The scroll stops only where the conversation's first line reaches the topmost row that draws a conversation line, so two presses cannot pass the beginning.
- Expected: the earlier count falls, because each press pushes lines off the window's top, and a message stops counting the moment its facts line, the last line of its turn, goes with them: it reads `35` after the first press and `33` after the second, and every count names the messages whose facts line stands above the window's first drawn line rather than the rows those messages take. The marker still stands on the window's first row with a blank row under it, its count and then the newest operator line among the messages it counts, clipped to the row.
- Expected: the window's last row becomes the jump marker, `  ↓ M newer messages · Jump to bottom · End`, with a blank row above it, because a scrolled window of this height gives the marker its own two rows so no line of the conversation is drawn against it. M counts the messages whose first line is still below the window, so it grows with every press: it reads `2` after the first press and `4` after the second, and a count of one reads `1 newer message`.
- Expected: the window is cut by line rather than at the start of a turn, so every row it has draws a line of the transcript and its first conversation row may be the middle of a message, drawn without that message's mark, or the blank row between two turns. At this seed and size the first press opens on the middle of a message, `and the final hundred percent push is Monday morning, not the weekend, so the on-call`, and the second opens on the blank row between two turns with `• The nightly ran against the release branch at 01:00 and came back clean, with two notes` under it, and both counts still name only the messages whose facts line stands above the window's first drawn line, so a message a cut leaves half on screen is on screen and is not counted. Turn 3 and Turn 5 draw that cut.
- Expected: nothing else moves: the pane's title still counts forty messages, the tab does not change, no draft appears and no notice row stands, because no send has run yet.

### Turn 3 -- a send goes out while the window is scrolled and the reply does not move it

- Action: press `Enter`, type `ping`, press `Enter`, then press `Esc`, then press `PgUp`, then wait for the next poll to land, which draws the sent line within five seconds of the last key, and then wait for the stand-in to answer, which sleeps twelve seconds.

```text
pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 41 messages · work…
```

- Expected: the title stands on the pane's rule above the transcript at every scroll, so the send is read there while the transcript's end is out of view: it names the count and adds the working word for as long as the send is out. The caption is longer than the rule at this size, so the rule cuts its end: on the frame the poll lands on, the row reads `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 41 messages · work…`, and the cut word is still the screen's word that the send is out.
- Expected: the count is `40` on every frame drawn before the poll and `41` on the frame it lands on, because the conversation file holds the line the send appended from the moment the send starts but the title counts what the newest transcript read held, and the transcript is read on the poll rather than at the send: the poll is due within five seconds of the last key, so it lands while this twelve-second send is out. Record the count on the frame the poll lands on, and read a `40` before it as the count the last read held rather than as a missing line.
- Expected: the working line itself stands at the transcript's end, below the window rather than in it: its row is the spinner mark, a space, then `pb-chat is working… 0s`, with the mark stepping `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` a frame every 250 ms and the seconds climbing to `12s` while the stand-in sleeps. Quote it from a frame that catches it, and do not read its absence from this window as a missing line.
- Expected: the composer's row holds the prompt `❯` alone after the send, because a send that is out draws no words, and `Esc` then returns the resting row `❯ Enter to type`.
- Expected: `PgUp` moves the window one page of seventeen lines further up, so it stays off the bottom: its first drawn row is the middle of a message, `Thursday noon. So two items are true, three are pending, and every pending one has a`, and the jump marker still stands on the last row, counting `7` on the frame the poll lands on and `6` on a frame drawn before it, because the page left six messages' first lines below the window and the sent line is the seventh. The first drawn row is the same from the press to the poll, which is how that read is seen not to move a scrolled window.

- Action: wait under the scrolled window until the reply lands.

```text
  ↓ M newer messages · Jump to bottom · End
```

- Expected: a transcript read that lands while the window is scrolled keeps the window on the lines it shows, so the reply's own lines never enter it and the newest line stays below. The two rows the working line gives back at the transcript's end leave the window two lines further back rather than on the reply, and its first drawn row after the landing is `afternoon with the success bar we agreed. Known-issues page live: partially, the draft`.
- Expected: the jump marker still stands, and it is what names the way back: its count names the messages whose first line is still below the window, so it rises as the lines that land and the rows the working line gives back pass below the window. It reads `7` before the landing and `9` after it, and it does not change sides or leave the last row.
- Expected: the title reads `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 42 messages` once both land, with no working word left at its end, which is how a scrolled operator knows the reply arrived without seeing it.
- Expected: no notice row stands above the composer's top rule: the send wrote the executor's audit note to its stderr, and the screen drops that note, because it reports how much child output the run kept back and that is a diagnostic of a send that went through rather than a failure to show. The composer's top rule is therefore the first row of the composer, and the window keeps all twenty-two of its rows, so both markers count against a full window.

### Turn 4 -- End returns the window to the newest reply

- Action: press `End`, or click the jump marker with the mouse, which does the same.

```text





  ↑ 38 earlier messages · PgUp · Three open questions before tomorrow: do we hold the collabo…

❯ All sensible. Lock it in, and send me the final checklist at 08:00 tomorrow.
  ada → pb-chat · 4d ago

• Locked. Final checklist lands at 08:00 with the rc4 suite result, the canary error budget
  number, the rollback rehearsal verdict, and the known-issues publication state, each marked
  true or pending. One watch item for tomorrow: Priya's sync fix review is the only thing
  standing between us and a quiet freeze, and it closes tonight unless the reviewer raises
  the conflict-copy edge case again.
  pb-chat · 4d ago

❯ ping
  <account> → pb-chat · 1m ago

• new reply while you read
  pb-chat · 1m ago
```

- Expected: the jump marker leaves, because the scroll is zero again: the newest message is where the jump goes, and this turn lands it. The window ends on the reply's own facts line, the five rows the whole-turn cut leaves of the window's twenty-two standing above the earlier marker, because at 100 columns by 30 rows a transcript that cannot hold its conversation keeps its air above its lines.
- Expected: `<account>` is the operator's own account name, the name the send records in the message's `by` key, so the line reads the login that ran the screen and not a fixed word. The age is the formatter's own for a turn a minute or more old, so both facts lines read `1m ago`; a run that reaches this turn inside the minute draws `now` there instead, because a turn under a minute old never counts seconds.
- Expected: the marker is a button as well as a label, so a click anywhere on it lands here too: it sets the scroll to zero exactly as `End` does, which is the path a mouse-first operator uses.
- Expected: the reply's row is the one the send landed, `• new reply while you read`, with its own facts line under it, and the two rows above are the operator's `❯ ping` turn, so the window shows the newest exchange whole.
- Expected: the earlier marker stands over the turns again, `  ↑ 38 earlier messages · PgUp · Three open questions before tomorrow: do we hold the collabo…`, the same operator line it named at open, five rows down from the window's top because the air stands above it. It counts thirty-eight rather than the thirty-seven of Turn 1, because the two messages that landed are short ones: the window takes whole turns up from its last row, so the same rows now reach one turn further back, and the count is the conversation's forty-two less the four turns in view.
- Expected: the follow is proven by the state it leaves, not by a new message: the scroll is zero, so the window carries the newest line and the next message to land will draw in view rather than below the window.
- Expected: the composer is still at rest, `❯ Enter to type`, because `End` acts on the transcript and not on a draft.

### Turn 5 -- the wheel scrolls the transcript one line and offers the jump

- Action: with the pointer over the transcript, roll the wheel one notch up.

```text
• new reply while you read

  ↓ Jump to bottom · End
```

- Expected: one notch moves the window one display line, so the reply's text row stays and its facts line goes under the window's edge, and the jump marker takes the last row with a blank row above it. The window fills all twenty-two of its rows: the earlier marker on the first, a blank under it, eighteen lines of the conversation, then the blank and the marker, so nothing stands between the jump marker and the blank row that sets the transcript off from the composer's top rule. The first of those eighteen lines is the middle of the bot's `• My recommendations.` answer, `of the story, and presents Tuesday at 14:00 with the rollup dashboard, the canary timeline,`, drawn without that message's mark because this cut counts lines rather than turns, and the marker counts `37`, one fewer than the `38` Turn 4 read, because the message it cuts in half at the top is the one that stood wholly above the window there, and a message counts only while its facts line, the last line of its turn, stands above the window.
- Expected: the marker names no count here, `  ↓ Jump to bottom · End`, because its count names the messages whose first line is still below the window, and this scroll left the reply's own first line in view while it hid only its facts line. A notch further up takes that first line under the window too and the marker reads `1 newer message`, and a few more notches take `ping` with it, so the count climbs each time a message's first line passes below the window.
- Expected: the wheel acts on the open tab rather than on the cell under the pointer, and it scrolls the transcript even while a draft is typed.

- Action: roll the wheel one notch down.

```text
• new reply while you read
  pb-chat · <age>
```

- Expected: the notch down puts the facts line back and the jump marker goes, because the window is at its bottom and a window at its bottom offers no jump. The window goes back to the whole-turn cut it opened with: the earlier marker counts `38` again and stands five rows down from the window's top, with the air above it that Turn 4 read. `<age>` is the formatter's own for the reply: `now` under a minute, then its unit, so a run that reaches this turn a minute or more after the reply reads `1m ago` and a slower one reads `2m ago` or more.
- Expected: the pane's title still reads `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 42 messages`, the earlier marker still names the messages above the window, and nothing was sent, because a wheel step is not `Enter`.
- Expected: press `Ctrl+D` once to read the exit hint `Second Ctrl+D quits`, then press `Ctrl+D` again inside its two second window to leave the screen for the shell read in the block.

### Expected

- The pane's title `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages` at open, naming the bot, the conversation's own title and the count, with `  ↑ 37 earlier messages · PgUp · Three open questions before tomorrow: do we hold the collabo…` on the window's first row and the two newest turns under a blank row, every seeded facts line reading `4d ago`.
- `Esc` leaving the composer for `❯ Enter to type`, and two `PgUp` presses moving the window nineteen display lines and then seventeen, each keeping one line in view, lowering the earlier count from `37` to `35` and then to `33`.
- `  ↓ M newer messages · Jump to bottom · End` on the window's last row with a blank row above it once the window is scrolled, counting `2` and then `4` newer messages there, and no jump row while the window sits at its bottom.
- A scrolled window filling every row it has, cut by line, so its first conversation row is the conversation's own line at that depth and may be the middle of a message, drawn without that message's mark, or the blank between two turns.
- The same title counting `41 messages` with the working word cut to `work…` at its end while the send is out, then counting `42 messages` with no working word once both messages land, and no notice row above the composer at any point.
- The window still on the older turns it was reading across the landing, with the jump marker still standing and its count grown to `9` as the reply and the rows the working line gave back pass below the window.
- `End` putting the jump marker away with the reply's own facts line ending the window and the five rows the cut leaves standing above the earlier marker, and leaving that marker counting `38` turns, the conversation's forty-two less the four turns in view.
- The rows `❯ ping`, `  <account> → pb-chat · 1m ago`, `• new reply while you read` and `  pb-chat · 1m ago` as the newest exchange.
- `  ↓ Jump to bottom · End` with no count after one wheel notch up, and no marker after one notch down.
- `exit=0` and a transcript read of 42 messages whose last two are a `human` `ping` and a `bot` `new reply while you read`, with the file's own line count reading 42.

### Evidence

Copy the whole frame at six decisive moments: at open, where the title names the conversation and counts forty and the earlier marker counts the messages wholly above the window; after the two `PgUp` presses, where the earlier count has fallen and the jump marker stands on the last row under a blank; while the send is out, where the title counts forty-one with the working word cut to `work…` and the window is still off the bottom; after the reply lands, where the window still draws the older turns it was reading and the jump marker's count has grown to `9`; after `End`, where the newest exchange is whole, the window ends on its facts line with the rows the cut leaves standing above the earlier marker and no jump row stands; and after one wheel notch up, where the jump marker names `Jump to bottom` and `End` with no count on the window's last row. Keep the build's `exit=0`, the seed line, the transcript read with its count and its last two messages, and the file's line count. Note the earlier count from Turn 1 next to the one from Turn 4, and the four turns in view against the forty-two the conversation holds, so the count can be checked as the messages wholly above the window. Note the first conversation row under the earlier marker after one wheel notch, which is the middle of a message and carries no mark of its own. Note the first row under the earlier marker after each `PgUp` press: the middle of a message after the first, the blank between two turns after the second, and a message's own first row under that blank. Note the account name in the last human message's `"by"` against the sender line it drew.

### Pass / Fail

- **Pass**: the window opens on the newest turn under the earlier marker, `PgUp` scrolls it off the bottom a page at a time, nineteen lines and then seventeen, keeping one line of the window in view so no line falls between two pages, and draws the jump marker with its count, a reply landing while it is scrolled keeps the window off the newest line and keeps the jump marker, `End` returns the window to the newest reply, ends it on that reply's own facts line with the air above the earlier marker, and puts the jump marker away, the wheel scrolls one line and offers the jump without a count, and the transcript read prints `exit=0` with 42 messages in order.
- **Fail**: the window opens anywhere but the newest turn, either marker is missing or names the other end, a `PgUp` pair leaves a message drawn on neither page, the window jumps to the reply when it lands, `End` leaves the window scrolled, the window ends on a blank row rather than the reply's own facts line, a wheel notch moves more than one line or moves nothing, a scrolled window leaves a row blank among its lines or drops a whole message off its top on one notch, a marker counts rows rather than messages, or the transcript read holds another count or order.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read `.skilled/skills/system-skilled-bots/runtime/bots-tui/README.md` before running any turn.
2. The pane's title reads `pb-chat` alone with no count, or names the bot without the conversation's title: the transcript read has not landed or it failed, and the title itself comes from the conversation list read. Read the status bar, then run `pbots chat pb-chat --list --json` and `pbots chat pb-chat --transcript --json` in the shell.
3. The transcript is one turn long and no marker stands: the seed wrote to another identity, or the screen read another conversation. Compare the seed path with the `"identity"` value in `$W/checkout/bots/config.json` and with the file the read names.
4. The earlier marker counts rows rather than messages: the count comes from the messages whose facts line stands above the window's first drawn line, so the message a cut leaves half on screen at the window's top is not counted. Read `chat_window` and `chat_scrolled_room` at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:647` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:475`.
5. The window jumps to the reply when it lands: the scrolled keep runs only when the scroll is above zero and the read succeeded. Read `on_fetched` at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs:122` and the keep it takes at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs:157`.
6. No jump marker while the window is scrolled: the marker is drawn only for a scroll above zero, so read `chat_view.scroll_from_bottom` after the key and confirm `PgUp` moved it at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:142`.
7. `End` only moves the caret: the composer holds the keys, and the typing row binds `End` to the line's end before the transcript's. Press `Esc` first, then `End`.
8. One wheel notch moves a page: the transcript's wheel row adds one line per report, so a gesture that sends many reports moves many lines. Roll one detent at a time and read the marker after each.
9. The wheel moves nothing: the mouse is not captured for this launch, or a detail, prompt, menu or theme list is open. Read the `Mouse` section of help, and press `Esc` to close what holds the keys.
10. The reply never lands and the title keeps `work…`: the stand-in never printed. Run `cat "$W/reply.md"` and confirm `$W/bin/codex` is the first executor on PATH.
11. The transcript read prints 41 messages: only the sent line landed. Read `$W/reply.md` and the send's own stderr before reading the scroll turns as failures.
12. The earlier count differs from the `37` and `38` this scenario names: the count is the messages whose facts line stands above the window's first drawn line, so it moves whenever the window's rows move, the terminal is resized, or a line above changes height. Compare the two frames and read `chat_window` at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:647`.
13. The row under the earlier marker is the middle of a message with no mark of its own: that is the scrolled cut, which counts lines rather than turns, so a press or a notch that lands inside a message leaves that message's start above the window. Only a window at rest anchors on a message's first row, so a scrolled window that opens on one is the defect. Read `scrolled_window` at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:517`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-scroll-and-jump-to-bottom.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs` | Draws the earlier marker with its count, its `PgUp` key and the newest operator line above the window, and the jump marker with its count and `End`, shortened to the longest form that fits |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | Builds the transcript's display lines, the whole-turn cut a window at rest draws, the line cut a scrolled window fills every row with, the two marker rows, and the page and line steps the scroll takes from the line the window at rest ends on |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | The scroll the page and line keys take, a page keeping one line of the window in view |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs` | The one row a wheel step takes |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs` | The read that keeps a scrolled window where it was |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | Assembles the chat pane, draws the title on the pane's rule and the window, names the operator line the earlier marker carries, and maps a click on a marker to the end it names |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | Draws a turn's text on its mark and the muted facts line under it |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | Draws the working line's spinner and its elapsed count |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | Draws the pane title's bot, its conversation title, its count and its working word |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/rule.rs` | Draws the title on the pane's top rule and cuts a caption longer than the rule with `…` |
| `.skilled/skills/system-skilled-bots/runtime/lib/conversation.ts` | `autoTitle` reads a conversation's automatic title from its first human message, cut at a word under sixty characters with `…` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | Draws the hint the composer shows at rest and while typing |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs` | Binds `PgUp`, `PgDn`, `Home` and `End` on the Chat tab, and `Esc leave` and `Enter send` in the composer |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/chat.rs` | `tx_26_a_scrolled_transcript_offers_jump_to_bottom` pins the marker above the composer, the click's jump, `End`'s jump and `End`'s caret-first order while typing; `tx_26_every_wheel_notch_moves_the_transcript_one_line` pins that every notch fills the window with one more line and never raises the earlier count or drops it by more than one message; `tx_26_a_wheel_step_scrolls_the_transcript_one_step` pins one line per notch; `tx_22_the_earlier_marker_names_the_operator_line_above_the_window` pins the operator line the earlier marker names, `tx_26_page_up_and_down_leave_no_line_undrawn` pins that every page ends on a line the window before it drew, so no line falls between two pages, and `tx_26_the_first_up_on_a_tall_reply_stays_on_the_lines_in_view` pins that the first `Up` on a reply taller than the window stays on the lines in view |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/conversations/long-wrapped.json` | The forty-message conversation the block seeds and dates, long enough to overflow the transcript window |
| `.skilled/bin/bots.cjs` | `transcriptVerb` prints the stored messages verbatim, which is how the final read counts them |

The earlier marker's words, count, `PgUp` key and named operator line are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs:61]. The jump marker's shortened forms, including the count-free form a scroll inside the newest turn draws, are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs:27]. The window that anchors on a turn's first row at rest and gives the marker its two rows is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:647] and [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:461]. The line cut a scrolled window fills every row with, and the count of the messages whose facts line stands above it, are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:517] and [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:475]. The page keys' scroll, the jump `End` takes and the wheel's one line are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:142], [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs:450] and [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:456]. The read that keeps a scrolled window where it was is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/reads.rs:157]. The facts line under a turn is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:73]. The working line's words and elapsed count are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs:50]. The pane title's bot, conversation title, count and working word are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs:90] and [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs:107]. The cut the pane's rule makes to a long caption is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/rule.rs:50]. The conversation's automatic title is [SOURCE: .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts:1164]. The click on a marker is [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs:168] and [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/mod.rs:657]. The keys are [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:43], [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:88] and [SOURCE: .skilled/skills/system-skilled-bots/runtime/bots-tui/src/keys/chat.rs:151].

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-085
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-scroll-and-jump-to-bottom.md`
