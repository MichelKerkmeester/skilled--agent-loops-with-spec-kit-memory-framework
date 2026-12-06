---
title: "BOT-079 -- A long markdown reply draws its blocks, scrolls and rewraps"
description: "This scenario proves that one chat send answered with a long markdown document draws its heading, nested bullets, ordered items, task items and fenced code as structure rather than as markers, that the window ends on the reply's newest row, that `Up` and `PgUp` scroll it while `↑ 1 earlier message · PgUp` and `↓ Jump to bottom · End` name the two ends and `End` returns, and that a narrower terminal rewraps the reply with the bullet hangs kept."
version: 1.0.3.0
---

# BOT-079 -- A long markdown reply draws its blocks, scrolls and rewraps

This document is the execution contract for `BOT-079`. It names the keys, the rows and the reply it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, makes a throwaway world holding one chat bot, and writes the stand-in executor's answer from the crate's `markdown-every-block` fixture, so the next send is answered with that file's second bot message: `### Worker Queue Rollout`, one paragraph, three bullets with one nested under the first, three ordered items, a three-item task list and one fenced `bash` block. The operator opens the screen at 120 columns by 44 rows, types `how is the rollout tracked?` and presses `Enter`. The reply lands and draws as structure: the heading without its hashes, the sheet's `◦` in place of every bullet and task marker, the ordered rows keeping their own numbers, and the fenced line as one code row with no fence of its own. The operator resizes the terminal to 80 columns by 24 rows, scrolls with `Up` and `PgUp` until the jump marker stands over the composer, returns with `End`, and resizes once more to 60 columns by 24 rows, where the reply rewraps and every wrapped row hangs under the item it belongs to.

### Why This Matters

A reply that arrives with its `###`, `-` and backticks still in the cells cannot be read at the pace it was written, and a reply that arrives as one long row makes the operator do the wrapping. Markdown drawn as structure is the difference between an answer an operator can scan for the one row they need and one they have to decode, and the wrap is what keeps that structure at the width the operator actually has. The two end markers are the only way to tell which end of a long answer is on screen: without `↑ 1 earlier message · PgUp` and `↓ Jump to bottom · End` the window looks complete while it hides a turn, and `End` is the one key that says the newest row is back. A bullet whose continuation falls to the pane's left edge comes apart on the screen at exactly the width where structure matters most.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a long markdown reply draws as headings, nested bullets, ordered items, task items and code, that its window ends on the newest row, that `Up`, `PgUp` and `End` scroll and return it with both markers, and that a narrower terminal rewraps it with the hangs kept.
- Real user request: `Ask my bot how the rollout is tracked, then let me read its long answer scrolled and rewrapped.`
- Prompt: `Ask my bot how the rollout is tracked, then let me read its long answer scrolled and rewrapped.`
- Expected execution process: build the binary, make the world with one chat bot, write the fixture's second bot message into the stand-in's reply file, open the screen at 120 columns by 44 rows, type `how is the rollout tracked?` and press `Enter`, read the landed reply, resize to 80 columns by 24 rows, scroll with `Up` and `PgUp`, return with `End`, resize to 60 columns by 24 rows, leave with `Ctrl+D` twice, then read the transcript as JSON.
- Expected signals: the pane's title on its top rule, `pb-chat · 0 messages · working`, with the working line `⠋ pb-chat is working… 0s` under it; the operator's turn `❯ how is the rollout tracked?` with `  <account> → pb-chat · now` under it; the reply's heading `• Worker Queue Rollout` with no hash, its bullets on `◦` with the nested one two cells further in, its ordered rows `  1.`, `  2.` and `  3.`, its task rows `◦ [x]` and `◦ [ ]`, the code row `  node scripts/queue/drain.js --tenant canary --dry-run`, and the reply's facts line `  pb-chat · now` as the newest row; `  ↑ 1 earlier message · PgUp` on the window's first row and `  ↓ Jump to bottom · End` on its last once scrolled, and no jump marker after `End`; the wrapped rows `  owns its own gate:`, `      every hour` and `    WORKER_QUEUE_V2` at 60 columns; `exit=0` and a transcript of two messages whose roles are `human` then `bot`.
- Desired user-visible outcome: the operator reads a long answer as the document it was written as, knows when the window hides a turn, gets back to the newest row with one key, and keeps the structure when the terminal narrows.
- Pass/fail: PASS if the reply draws its blocks as structure with the newest row last, both end markers stand while the window is scrolled and the jump marker leaves after `End`, the reply rewraps with every hang kept at 60 columns, and the read after exit holds two messages in order. FAIL if a marker character reaches a row, a continuation loses its hang, the newest row is not drawn when the reply lands, a marker is missing or names another end, `End` leaves the window scrolled, or the read holds another count or order.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Ask my bot how the rollout is tracked, then let me read its long answer scrolled and rewrapped.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **Executor stand-in.** `pui` and `pbots` put `$W/bin` and the shipped test executor first on `PATH`, so `runtime: {kind: cli-codex}` resolves to the script the world writes at `$W/bin/codex`, which prints `$W/reply.md` and never calls a model. Every send is answered with the whole fixture reply, so the answer is the same on every run and no turn waits on a model.

> **The size matters.** Open the screen at 120 columns by 44 rows: the whole exchange is 28 transcript rows and a shorter body would hide its first rows behind the earlier marker. Resize to 80 columns by 24 rows for the scroll turns, because the window needs to be shorter than the transcript for a scroll to have anywhere to go, and then to 60 columns by 24 rows for the wrap turn, because the reply's widest row is 68 cells and the 72-cell text column at 80 columns still holds it.

> **A send is fast.** The stand-in answers in well under a second, so the working line is drawn for a frame at most and a slow eye may never catch it. The reply, the markers, the wrap and the read are the pass; the working line is read from the frame that catches it.

> **The send's own audit line.** A send that exits 0 still writes the executor audit line, because the child's stdout is not echoed, and the screen draws it as a notice row above the composer's top rule: `✗ [executor-audit] child stdout 818 bytes, not echoed · Enter send again`, where 818 is this reply's own byte count. Record the row this run draws. It reports an audit and not a refusal, so it changes no message and no count, and `Enter` there sends nothing because the draft is empty.

### Commands

Run from the repository root in a POSIX shell. One block, four steps: the block builds the binary and the world once, writes the stand-in and its reply, opens the screen, and reads the transcript once the screen has exited. The second block removes the world.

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
# 2. Write the long markdown reply the stand-in answers with, and the stand-in itself.
"$NODE" -e 'const t=JSON.parse(require("fs").readFileSync(process.argv[1]));const b=t.messages.filter(m=>m.role==="bot");process.stdout.write(b[1].text)' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/conversations/markdown-every-block.json" > "$W/reply.md"
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0.0-standin"; exit 0; fi\ncat >/dev/null\ncat "%s/reply.md"\n' "$W" > "$W/bin/codex" && chmod +x "$W/bin/codex"
# 3. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 4. Read what the scenario changed: the two messages the send appended.
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the question is typed and the long reply lands

- Keys: type `how is the rollout tracked?`, then press `Enter` once, then wait for the reply.
- Expected: while typing, the composer draws the draft as it was typed, `❯ how is the rollout tracked?`, between its two rules.
- Expected: while the send is out, the pane's title on the top rule adds the working word and the working line stands on the transcript's first row, its mark one of `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` and its elapsed label counting whole seconds since the send.

```text
pb-chat · 0 messages · working

⠋ pb-chat is working… 0s
```

- Expected: when the reply lands, the pane's title reads `pb-chat · 2 messages` and the operator's turn draws first, on `❯`, with its sender line two columns in. The reply opens on `•`, and its heading draws without the `###` it was written with.

```text
❯ how is the rollout tracked?
  <account> → pb-chat · now

• Worker Queue Rollout

  The rollout runs in three passes, and each pass owns its own gate:

  ◦ Shadow traffic mirrors real jobs with no side effects
    ◦ Compare queue depth against the legacy worker every hour
  ◦ Canary tenants get the new queue behind WORKER_QUEUE_V2
```

- Expected: `<account>` is the operator's own account name, the name `bots` records in the message's `by` key, so the line reads the login of whoever ran the screen and not a fixed word. The age reads `now` because a turn under a minute old never counts seconds.
- Expected: the inline code `WORKER_QUEUE_V2` draws in the code look with no backticks around it, and the nested bullet's `◦` stands two cells further in than its parent's, its text under the parent's text.
- Expected: the ordered rows keep their own `1.`, `2.` and `3.` after the turn's two-cell lead, and the task rows keep their `[x]` and `[ ]` as text after the `◦`. The fenced block draws one code row per line of the block, with no fence row of its own and no `bash` tag.

```text
  The drain command the runbook ships is the one to use:

  node scripts/queue/drain.js --tenant canary --dry-run
  pb-chat · now
```

- Expected: the reply's facts line `  pb-chat · now` is the transcript's newest row, and the body starts at its top at this size, so the window ends where the conversation ends rather than on a blank row. No row of this reply is wider than the 100-cell text column at 120 columns, so nothing wraps here; Turn 5 proves the wrap at a narrower width.
- Expected: the notice row above the composer's top rule carries the send's audit line, `✗ [executor-audit] child stdout 818 bytes, not echoed · Enter send again`, and the composer's own row reads `❯   Message pb-chat` again because the draft was sent.

### Turn 2 -- the terminal narrows to 80 columns and the window names the turn it hides

- Keys: resize the terminal window to 80 columns by 24 rows. No key is pressed.
- Expected: the transcript window is now shorter than the conversation, so the window draws the reply from its first row and names the one turn it leaves above it. The marker counts turns rather than rows, so one hidden turn reads `1 earlier message`.
- Expected: the marker takes the window's first row with a blank row under it, and the reply's own rows keep their shapes, because its widest row is 68 cells and the text column at this width is 72.
- Expected: no jump marker stands yet, because the window is at its bottom and the scroll is zero. The reply's later rows are outside a window this short, so the rows on screen are its opening rows.

```text
  ↑ 1 earlier message · PgUp

• Worker Queue Rollout

  The rollout runs in three passes, and each pass owns its own gate:
```

### Turn 3 -- Up and PgUp scroll the window and add the jump marker

- Keys: press `Esc`, then `Up` twice, then `PgUp`.
- Expected: `Esc` leaves the composer, so the status bar names `Alt+1..4 tabs` first in place of `Enter send`, then `↑↓ scroll`, `Enter type`, `/ commands`, `? help`, `b bot` and `t title`, since no draft is waiting to be sent.
- Expected: each `Up` moves the window one display line and `PgUp` moves it one window, and the jump marker takes the window's last row with a blank row above it, because the marker is the button that returns to the newest row and it says so.
- Expected: the reply's rows above the marker do not move, because the window anchors on a turn's first row and this one reply is longer than the window. The scroll is read from the two markers and from the window's own rows ending where they end, not from new text arriving.

```text
  ↑ 1 earlier message · PgUp
```

- Expected: the jump marker stands on the window's last row, and its count of newer messages is zero, so it drops the count and names the key alone.

```text
  ↓ Jump to bottom · End
```

### Turn 4 -- End returns to the newest row

- Keys: press `End`.
- Expected: the jump marker leaves the window, because the window is back at its bottom, and the reply's rows run on under the earlier marker again.

```text
  ↑ 1 earlier message · PgUp

• Worker Queue Rollout

  The rollout runs in three passes, and each pass owns its own gate:
```

- Expected: the key acts on the transcript and not on the draft, because the composer was left in Turn 3. A press of `End` while the composer holds the keys ends the draft line first, and jumps only when the caret already stands at the line's end.

### Turn 5 -- the terminal narrows to 60 columns and the reply rewraps

- Keys: resize the terminal window to 60 columns by 24 rows. No key is pressed.
- Expected: the text column narrows to 52 cells, so the rows wider than that wrap, and every wrapped row keeps the reply's columns: a paragraph and an item's first row start two cells in, a top-level bullet's continuation four cells in, and the nested bullet's six, so no continuation falls back to the pane's left edge.

```text
  The rollout runs in three passes, and each pass
  owns its own gate:
```

```text
    ◦ Compare queue depth against the legacy worker
      every hour
```

```text
  ◦ Canary tenants get the new queue behind
    WORKER_QUEUE_V2
```

- Expected: the inline code `WORKER_QUEUE_V2` takes the whole continuation row in the code look with no backticks, so the marker the reply was written with never reaches a cell.

### Expected

- The pane's title on its top rule, `pb-chat · 0 messages · working`, with the working line `⠋ pb-chat is working… 0s` under it for the frames the send is out.
- The operator's turn `❯ how is the rollout tracked?` with the sender line `  <account> → pb-chat · now`, then the reply opening on `•` under the heading `• Worker Queue Rollout`, with the bullets on `◦`, the nested bullet two cells further in, the ordered rows keeping their own numbers and the task rows keeping `[x]` and `[ ]`.
- The code row `  node scripts/queue/drain.js --tenant canary --dry-run` with no fence row and no language tag, and the reply's facts line `  pb-chat · now` as the newest row of the transcript.
- The notice row's state recorded, whether it stands empty or shows the executor audit line with `Enter send again`, and the status bar naming `Enter type` once the composer is left.
- `  ↑ 1 earlier message · PgUp` on the window's first row and `  ↓ Jump to bottom · End` on its last once scrolled, with the jump marker gone after `End`.
- The wrapped rows `  owns its own gate:` two cells in, `      every hour` six cells in and `    WORKER_QUEUE_V2` four cells in, at 60 columns.
- `exit=0` and one transcript object holding two messages whose roles are `human` then `bot`.

### Evidence

Copy the frame with the pane's title on its top rule and the working line under it. Copy the landed frame with the operator's turn, its sender line, the heading, the nested bullet and the ordered rows. Copy the frame with the code row, the reply's facts line and the notice row, and note the byte count the audit line names. Copy the frame at 80 columns by 24 rows with the earlier marker, the frame after the scroll keys with the jump marker, and the frame after `End` where it is gone. Copy the frames at 60 columns by 24 rows with the wrapped paragraph, the wrapped nested bullet and the wrapped top-level bullet, and name the column each continuation starts in. Copy the whole transcript object with `exit=0` and note the account name in the human message's `"by"` against the sender line.

### Pass / Fail

- **Pass**: the reply draws its heading, bullets, ordered items, task items and code as structure with the newest row last, the earlier marker names the one hidden turn with `PgUp`, the jump marker names `Jump to bottom` and `End` while the window is scrolled and leaves after `End`, the reply rewraps at 60 columns with every hang kept, and the read after exit prints `exit=0` with two messages whose roles are `human` then `bot`.
- **Fail**: a `###`, a `-`, an `*` or a backtick reaches a cell, a bullet's continuation starts at the pane's left edge, the newest row is not drawn when the reply lands, either marker is missing or names another end, `End` leaves the window scrolled, or the read holds another count, another order or another role.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the terminal UX build spec before running any turn.
2. `bots: bot-unknown: pb-chat`: the checkout does not define the bot the config read names. Read `$W/checkout/bots/pb-chat/BOT.md` and the `exit=` of the enable step.
3. The reply lands with its `###` and `-` still in the cells: the pane drew the turn's text rather than its render. Read the `md` field of the row's `TextLine` and the branch of the reply line that takes it.
4. The reply opens on `?` instead of `•`: the stored role word is not `bot`, so the pane draws a role this build does not know. Read the bot message's `"role"` in the JSON read.
5. No reply lands at all: the send was refused, or the stand-in exited without printing. Read the notice row, then `$W/reply.md`, then the world's `world: <path>` line to confirm the file the stand-in prints.
6. The earlier marker is missing at 80 columns by 24 rows: the window fits the whole conversation at that height, so the transcript is not longer than its window. Confirm the terminal is 24 rows, not a taller size the resize did not apply.
7. `Up` does not scroll the transcript: the composer still holds the keys, so the key walked the draft's history. Press `Esc` first, then `Up`.
8. `End` only moves the caret: the composer was focused again, and `End` ends the draft line before it jumps. Leave the composer with `Esc`, then press `End`.
9. Nothing wraps at 60 columns: the terminal kept its width. Read the terminal's own width and the pane's text column, which is two cells narrower than the pane and never wider than 100.
10. A bullet's continuation starts at the pane's left edge: the hang was lost in the wrap. Read the item's own column and the wrap that keeps it, and compare it against the nested bullet's six-cell continuation.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-long-markdown-reply.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The operator's turn, the reply line and the facts line under each, with the mark and the hang |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/markdown.rs` | The role each mark draws in, and the sheet's list glyph that replaces every bullet and task marker |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/markdown.rs` | The parse of every block kind, and the wrap that keeps an item's hang under it |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | The working line a send in flight draws with its spinner and elapsed time |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs` | The earlier and newer markers, their counts and the `Jump to bottom`, `End` and `PgUp` words |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | The order the pane's title, the transcript window, the notice row and the composer draw in |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | The text column, the transcript lines and the scrolled window the pane draws |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/conversations/markdown-every-block.json` | The conversation whose second bot message is the reply the stand-in prints |

The reply's mark and the two-column hang are drawn at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:43` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:151`, and the facts line at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:73`. The list glyph is taken at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/markdown.rs:29`, and the wrap that keeps the hang is `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/markdown.rs:387`. The text column and its wrap are `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:312` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:335`, the transcript lines at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:381`, and the window with its two markers at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:454`. The markers themselves are built at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs:26` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs:53`, and the working line at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs:29`.

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-079
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-long-markdown-reply.md`
