---
title: "BOT-086 -- The conversation fixtures render their transcript rows as built"
description: "This scenario proves that each conversation transcript the crate ships as a fixture, seeded one JSON message per line into the world's own state root, draws the rows the built screen draws: markdown as structure with no marker reaching a cell, fenced code coloured per tag with Alt+H putting the colour away, long paragraphs wrapped between words, CJK and emoji holding two cells with no drift in the rows below, the failed, parked and redacted turns on their own marks with the fields panel naming the redacted secret, and a reply with nothing to say drawing its mark and `(empty reply)` over the blank rows its own text keeps."
version: 1.0.2.6
---

# BOT-086 -- The conversation fixtures render their transcript rows as built

This document is the execution contract for `BOT-086`. It names the six fixtures, the keys and the rows each one draws, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, makes a throwaway world holding one chat bot, and defines a `seed` shell function that converts one of the crate's conversation fixtures into the one-JSON-message-per-line file the runtime stores. Six fixtures live at `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/conversations/`: `markdown-every-block.json` (6 messages: headings at three levels, bold, italic, inline code, a link, nested bullets, a numbered list, a task list, a blockquote, a table, a rule and a fenced `bash` block), `code-languages.json` (12 messages: fenced blocks tagged `rust`, `python`, `typescript`, `yaml`, `bash`, `json` and `diff`, one untagged log block and one curl line over 120 characters), `long-wrapped.json` (40 messages of single paragraphs over 400 characters), `cjk-and-emoji.json` (8 messages of Japanese, Chinese, Korean and Arabic text, a ZWJ family emoji, a flag, a skin tone, keycaps, a long CJK line with no space and a code block with CJK comments), `failed-turn.json` (12 messages: a failed reply, the same request sent again and answered, a parked `needs you:` reply and a reply holding `[redacted: deploy-token]`) and `empty-reply.json` (6 messages: one reply with empty text and one holding only blank lines and spaces).

For each fixture the operator seeds the world, opens the screen at 100 columns by 50 rows, reads the rows the transcript draws, and leaves with `Ctrl+D` twice. Every fixture draws inside the chat pane's rule, under the title on its top rule that names the conversation and counts its messages, on the marks, hangs and facts lines the turn builder builds, with the transcript window opening on the newest turns under an `↑ N earlier messages · PgUp` marker whenever the conversation is longer than its window. After the last fixture the operator reads the transcript as JSON, which prints the six messages of the last seeded file.

### Why This Matters

The fixtures are the crate's own long, realistic conversations, written so that one file exercises a whole renderer at once: a reply that draws its heading but drops a bullet, or colours five code tags and misses the sixth, or wraps a real paragraph but cuts a word at the column, passes short unit strings and fails exactly where an operator reads. Seeding the file the runtime stores, rather than sending messages one by one, puts the same record the CLI writes in front of the same read the screen makes, so the rows prove the whole path from the JSONL file to the cells. The odd turns matter as much as the pretty ones: a failed reply, a parked question and a redacted secret each draw a mark and a panel row an operator acts on, and a reply with nothing to say must still draw the mark and the muted placeholder that say a reply came.

---

## 2. SCENARIO CONTRACT

- Objective: Prove each of the six conversation fixtures, seeded into the world's state root, draws the transcript rows the built screen draws: markdown as structure, code coloured per tag with the `Alt+H` toggle leaving the text unchanged, long paragraphs wrapped between words, wide characters holding two cells with no drift, the failed, parked and redacted turns on their own marks with the fields panel naming the secret, and an empty reply drawing its mark with `(empty reply)` after it.
- Real user request: `Seed each conversation fixture the crate ships into my bot's chat, one at a time, and show me the transcript rows each one draws.`
- Prompt: `Seed each conversation fixture the crate ships into my bot's chat, one at a time, and show me the transcript rows each one draws.`
- Expected execution process: build the binary, make the world with one chat bot, define the seed function, then for each of the six fixtures seed the world, open the screen at 100 columns by 50 rows, read the rows, leave with `Ctrl+D` twice, and read the transcript as JSON after the last one.
- Expected signals: the pane titles `pb-chat · give me the sprint 47 wrap-up before the retro · 6 messages`, `pb-chat · Morning! I picked up the webhook ingest ticket. Can you… · 12 messages`, `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages`, `pb-chat · did the nightly build for the payments service finish? · 12 messages` and `pb-chat · how did the release branch hold up overnight? · 6 messages`, and the wide fixture's rule `pb-chat · おはようございます。今日はリリース判定の日なので、まず朝会のメモを共有します 🇯🇵 …` with its count cut at 100 columns; headings drawn without their hashes, bullets on the sheet's `◦`, task rows on the sheet's `✓` and `○`, the blockquote behind its `▎` bar, the table as aligned columns over a rule and the `---` as a rule; the seven code tags each coloured by its kind with no fence row and no language tag on screen, and `Alt+H` taking the colour off and back on with every character unchanged; the long paragraphs breaking only between words; CJK, the flag, the family emoji, the keycaps and the skin tone each two cells wide with the rows below undrifted and the no-space line broken at forty-six characters a row; `✗ failed: executor exited 1`, `● needs you: Deploy to staging now? (item 20261130T101500Z-1a2b3c4d)` and the fields panel rows `title         did the nightly build for the payments service finish?` and `redacted      deploy-token`; `• (empty reply)` for both replies with nothing to say and the blank rows kept under the whitespace reply; `exit=0` and a transcript of six messages from the last read.
- Desired user-visible outcome: the operator sees each fixture read from its file and drawn as the built screen draws it, and can compare any row against the fixture's own text.
- Pass/fail: PASS if each pane title that fits the rule counts its messages, the wide fixture's rule carries the start of its title, the rows its turn names draw as named, and each scrolled window fills its 42 rows, under the earlier marker its block names or, where the window stands at the top of its conversation, on two blank rows with the first turn on the third, one `PgUp` ending on a line the window drew before the key. FAIL if a `#`, a bullet `-` or `*`, a backtick, a fence row, a `[x]` or `[ ]`, a table `|` or a `>` reaches a cell, a wrap cuts a word, a wide row shifts the rows under it, a mark draws on the wrong state, a scrolled window draws fewer than its 42 rows, a `PgUp` steps over the line its window drew before the key or an `Up` or a `Down` moves the text by other than one line, the fields panel names another secret or another title, a pane title counts another number, or the read holds another count.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Seed each conversation fixture the crate ships into my bot's chat, one at a time, and show me the transcript rows each one draws.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **The conversation is seeded, not written.** The block defines a `seed` function that converts one fixture into the file the runtime stores, `<stateRoot>/local%2Fbots-playbook/conversations/pb-chat.jsonl`, one JSON message per line, so the screen reads a whole conversation without a send per message. Every seeded human message records the actor the fixture was written with, `ada`, in its `by` key, and the pane draws the stored name rather than the login of whoever ran the screen. Nothing here reads a live state root.

> **The size matters.** Open the screen at 100 columns by 50 rows and keep it there for every fixture. The pane holds 46 text rows at this size, the terminal's rows less the tab strip, the status bar and the pane's own two rules, and its text column is 94 cells: the terminal's 100 less a one-cell margin each side and the pane's rule and one blank column at each side. A turn's own text draws in 92 of them, under its mark or its two-cell hang, so every wrap point and every count below is the one this size gives. The framed composer takes three of the 46 rows and one blank row sets the transcript off from it, so the transcript window is 42 rows. A window the operator scrolls draws 38 conversation lines between its marker rows, so one press of `PgUp` moves the text 37 lines, one less than the window draws, and the first line the window drew before the key is the last line it draws after. A `PgUp` from the window at rest ends on the first conversation line that window drew, and every press stops at the fixture's own highest scroll. A shorter window changes which rows the turns name, and a terminal under 24 columns or 8 rows draws `Too small · Ctrl+D exit` alone.

> **The ages are the clock's.** The facts line under a seeded turn counts that message's own timestamp against the operator's clock, so the ages in the blocks below are the counts the fixtures stand at on the day the blocks were copied, five and six days back; on a later day each count grows, and a clock that stands before the fixtures draws the `in Nd` form instead. Record the ages this run draws. `now` is the age of a turn that lands under a minute before the frame, so a seeded turn never draws it.

### Commands

Run from the repository root in a POSIX shell. One block, eight steps: the block builds the binary and the world once, defines the seed function, opens the screen once per fixture, and reads the transcript once the last screen has exited. The second block removes the world.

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
seed() { CONV="$W/state/local%2Fbots-playbook/conversations"; mkdir -p "$CONV"; "$NODE" -e 'const t=JSON.parse(require("fs").readFileSync(process.argv[1]));for(const m of t.messages)console.log(JSON.stringify(m))' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/conversations/$1" > "$CONV/pb-chat.jsonl"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# 2. Turn 1: seed the markdown fixture, then open the screen. Press Ctrl+D twice to leave.
seed markdown-every-block.json
pui
# 3. Turn 2: seed the code fixture and open the screen again.
seed code-languages.json
pui
# 4. Turn 3: seed the long-wrapped fixture.
seed long-wrapped.json
pui
# 5. Turn 4: seed the CJK and emoji fixture.
seed cjk-and-emoji.json
pui
# 6. Turn 5: seed the failed-turn fixture.
seed failed-turn.json
pui
# 7. Turn 6: seed the empty-reply fixture.
seed empty-reply.json
pui
# 8. Read what the last screen drew: the six messages the empty-reply fixture holds.
pbots chat pb-chat --transcript --json; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

The rows below quote the transcript rows as the screen draws them at 100 columns by 50 rows. Every drawn row pads its text out to the pane's text width, which is what keeps the pane's right rule in its column. The blocks drop that padding along with the pane's rule column and the blank column inside it at each side, and they drop the pane's empty rows wherever they stand. A conversation that cannot fit its window keeps those empty rows above its lines, so its last line, the newest turn's facts line or the `↓ N newer messages` marker, stands on the transcript's last row, the row above the blank one over the composer. Only a conversation that fits its window whole keeps its empty rows under its lines and ends where its text does. Rows the turn does not read stand between the quoted rows where the blocks show a gap.

A window the operator scrolls, which the `PgUp` presses below show, fills all 42 of its rows and is cut by line rather than at the start of a turn: the earlier marker takes the first row, one blank row follows it, the conversation's own 38 lines fill the rest, and the blank row over the `↓ N newer messages · Jump to bottom · End` marker closes the window. A window that stands at the top of its conversation draws no earlier marker: its first row and the row under it are blank and the conversation opens on the third. The cut can land inside a turn, so a scrolled window's first conversation row can be the middle of a message with no mark in front of it. One `Up` moves the text down a line, so an earlier line enters at the top and every other line stands one row lower, and one `Down` moves it back up a line, so the frame one step above rest returns to rest. At the top of the conversation `Up` moves nothing. The `↑` count names the messages whose facts line stands above the window's first line, and the `↓` count names the messages whose first line still stands below it.

### Turn 1 -- the markdown fixture draws every block kind as structure

- Keys: run `seed markdown-every-block.json`, run `pui`, wait for the two reads, read the rows the window opens on, press `Esc` and then `PgUp` twice (the first press ends on a frame under `↑ 1 earlier message` and the second stops at the top of the conversation), read the rows there, then press `Ctrl+D` twice.
- Expected: the title on the pane's top rule reads `pb-chat · give me the sprint 47 wrap-up before the retro · 6 messages`, the conversation's own title standing between the bot and the count. The window opens on the newest turns under the marker that names the four it hides and the operator line above them.

```text
  ↑ 4 earlier messages · PgUp · nice. how is the rollout of the new worker queue being tracke…

❯ any numbers on queue latency from last week?
  ada → pb-chat · 6d ago

• Latency held steady while shadow mode ran beside the legacy worker:

  Percentile  Legacy worker  Queue v2
  ───────────────────────────────────
  p50         120 ms         96 ms
  p95         410 ms         350 ms
  p99         980 ms         890 ms

  ────────────────────────────────────────────────────────────────────────────────────────────

  These are staging shadows, so treat the p99 gap as noise until the canary week closes. I
  will post the canary table here once it fills in.
  pb-chat · 6d ago
```

- Expected: the table draws as aligned columns under its header, `Percentile  Legacy worker  Queue v2`, over a `─` rule of 35 cells, with `|` in no cell; the `---` the reply typed draws as one rule across the 92-cell text column; the reply's paragraph breaks only between words, and the facts line under the reply is the transcript's newest row.
- Expected: after `Esc` and the first `PgUp`, the window ends on the line the at-rest window opened its conversation with, so its first conversation row is the blank line the reply keeps under `Highlights`, its last is `❯ any numbers on queue latency from last week?`, its earlier marker reads `  ↑ 1 earlier message · PgUp · @pb-chat give me the sprint 47 wrap-up before the retro`, and the `  ↓ 1 newer message · Jump to bottom · End` marker closes the pane. The window fills all 42 rows at that step too, its 38 conversation lines between the marker rows.
- Expected: after the second `PgUp`, the window stands at the top of the conversation, where nothing is above it, so no earlier marker draws: its first row and the row under it are blank and the first turn opens on the third row. The window fills all 42 rows and is cut by line, so the first four turns draw and the fourth is cut inside its checklist after `○ Production canary tenants selected`, which leaves the drain command it closes with and its fenced `bash` block below the window, with two blank rows and the `  ↓ 2 newer messages · Jump to bottom · End` marker closing the pane. The heading rows draw without the hashes they were written with: `Sprint 47 Digest` on the reply's own mark, `Highlights` two cells in, `Worker Queue Rollout` on the later reply's mark, three levels and no `#` anywhere.

```text


❯ @pb-chat give me the sprint 47 wrap-up before the retro
  ada → pb-chat · 6d ago

• Sprint 47 Digest

  Highlights

  The release pipeline stayed green all week, and the flaky auth suite finally settled after
  we pinned vite@5.4.2 in the lockfile. Full notes live in the team handbook
  (https://example.com/docs).

  ▎ Retro theme of the sprint: fewer handoffs, smaller diffs.
  pb-chat · 6d ago

❯ nice. how is the rollout of the new worker queue being tracked?
  ada → pb-chat · 6d ago

• Worker Queue Rollout

  The rollout runs in three passes, and each pass owns its own gate:

  ◦ Shadow traffic mirrors real jobs with no side effects
    ◦ Compare queue depth against the legacy worker every hour
  ◦ Canary tenants get the new queue behind WORKER_QUEUE_V2
  ◦ Full cutover flips the default once canaries hold for 48h

  The steps the on-call owns, in order:

  1. Watch the shadow-diff dashboard during peak hours
  2. Promote two canary tenants and confirm job latency
  3. Announce the cutover window in the ops channel

  Checklist for this week:

  ✓ Shadow mode enabled in staging
  ✓ Latency report reviewed by the platform team
  ○ Production canary tenants selected


  ↓ 2 newer messages · Jump to bottom · End
```

- Expected: `release pipeline` draws in the bold ink, `flaky` in the italic ink and `vite@5.4.2` and `WORKER_QUEUE_V2` in the code ink, each as its own word with no `**`, `*` or backtick in a cell. The link draws its text and then its target, `team handbook (https://example.com/docs).`, with no square bracket in the row.
- Expected: every bullet draws the sheet's `◦`, never the `-` the reply typed, and the nested item's `◦` stands two cells further in than its parent's, its text under its parent's text. The ordered rows keep their own `1.`, `2.` and `3.` after the turn's two-cell lead, and the task rows draw the sheet's `✓` and `○` in place of the boxes, `✓ Shadow mode enabled in staging`, with no `[x]` or `[ ]` in a cell.
- Expected: the blockquote draws behind the sheet's `▎` bar, `▎ Retro theme of the sprint: fewer handoffs, smaller diffs.`, with no `>` in the row. The fenced `bash` block at the second reply's end stands below the window's reach at this height; the fence never draws a row of its own, which Turn 2 shows at every tag the fixtures carry.
- Expected: the facts line under a seeded human turn names the sender the file records, so it reads `  ada → pb-chat · 6d ago`: `ada` is the actor every fixture carries in its `by` key, and the age is the count the clock gives that message's timestamp. The reply's own facts line reads `  pb-chat · 6d ago`.

### Turn 2 -- the code fixture colours every tag and Alt+H puts the colour away

- Keys: run `seed code-languages.json`, run `pui`, read the rows the window opens on, press `Esc`, then `Alt+H`, then `Alt+H` again, then `PgUp`, then `PgUp` again (the window stops at the top), then press `Ctrl+D` twice.
- Expected: the title on the pane's top rule reads `pb-chat · Morning! I picked up the webhook ingest ticket. Can you… · 12 messages`, the conversation's automatic title cut short with its own ellipsis and the count kept after it. The window opens on the last four turns under the marker that names the eight it hides. The untagged log block draws each log line as code in the one block look, and the longest of them, `2026-11-30T13:58:07Z ERROR ingest::worker giving up after 5 attempts job=checkout-session-4471`, is 94 cells, so it wraps hard between characters after `checkout-session-44`. The `diff` block draws its rows with the removed line and the added line each in their own ink, and the `json` block draws its braces and strings in the JSON looks, every fence row and every language tag gone.

```text
  ↑ 8 earlier messages · PgUp · Ops keeps asking for retry knobs they can edit without a rebu…

❯ Staging just failed its smoke test after the deploy.
  Can you pull what the worker logged around 13:58?
  ada → pb-chat · 5d ago

• Here is the tail of the staging log.
  The retries burn through and the job gives up right after the config reload:

  2026-11-30T13:58:02Z WARN ingest::worker retry attempt 3 failed status=500
  2026-11-30T13:58:04Z WARN ingest::worker retry attempt 4 failed status=500
  2026-11-30T13:58:07Z ERROR ingest::worker giving up after 5 attempts job=checkout-session-44
  71

  The reload clobbers max_attempts with a zero from the partial file.
  This patch clamps it:

  --- a/crates/ingest/src/worker.rs
  +++ b/crates/ingest/src/worker.rs
  @@ -41,4 +41,4 @@ impl Worker {
       fn on_reload(&mut self, cfg: &WorkerConfig) {
  -        self.max_attempts = cfg.retry.max_attempts;
  +        self.max_attempts = cfg.retry.max_attempts.max(1);
           self.backoff_base_ms = cfg.retry.base_delay_ms;
       }
  pb-chat · 5d ago

❯ Merged, and staging is green again.
  Last thing for the runbook: what body does the events endpoint actually accept?
  ada → pb-chat · 5d ago

• The parser takes these four fields and silently ignores anything else, so senders can
  attach extra context freely:

  {
    "kind": "webhook.delivered",
    "source": "checkout",
    "dedupeKey": "session-4471",
    "deliveredAt": "2026-11-30T14:12:00Z"
  }
  pb-chat · 5d ago
```

- Expected: with the colouring off, every run of every block on screen takes the one block look and every character stays where it was; with it back on, the inks return. The text never changes.
- Expected: after the first `PgUp`, the earlier marker names the three above and the `typescript`, `yaml` and `bash` blocks draw. The cut lands on the blank line the python reply keeps after its code block, so the two blank rows under the marker are the window's own row and that line, and the reply's `The jitter term keeps the pollers from waking up in lockstep.` row is the first text row the window draws, with no turn mark in front of it, while its `def`, `delay` and `return` rows stand above the window. The curl line is 253 cells, so it wraps hard between characters into three rows of the 92-cell measure, and this window draws all three. This window cuts after the opening row of the next turn, `❯ Staging just failed its smoke test after the deploy.`, and the `  ↓ 3 newer messages · Jump to bottom · End` marker closes the pane. Each row keeps its own kind of code across the break.

```text
  ↑ 3 earlier messages · PgUp · The scheduler job is Python though.


  The jitter term keeps the pollers from waking up in lockstep.
  pb-chat · 6d ago

❯ Frontend side, the delivery chart keeps crashing whenever an event arrives malformed.
  What does the guard in the dashboard client look like?
  ada → pb-chat · 6d ago

• The dashboard narrows the payload before the chart ever touches it.

  export function isWebhookEvent(value: unknown): value is WebhookEvent {
    if (typeof value !== 'object' || value === null) return false;
    return (value as { kind?: unknown }).kind === 'webhook.delivered';
  }

  Events that fail the guard fall through to the dead-letter table instead of the chart.
  pb-chat · 6d ago

❯ Ops keeps asking for retry knobs they can edit without a rebuild.
  Can you wire those into the worker config?
  ada → pb-chat · 5d ago

• The worker already reads its knobs from /etc/ingest/worker.yaml.

  retry:
    base_delay_ms: 250
    max_attempts: 5
    ceiling_ms: 30000
    jitter_ratio: 0.25

  After a reload, ops smoke-tests the endpoint with this call:

  curl -sS -X POST 'https://ingest.internal.example.com/api/v1/events?source=webhook&dedupeKey
  =checkout-session-4471&window=PT30S&traceparent=00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa
  0ba902b7-01' -H 'content-type: application/json' --data @payload.json
  pb-chat · 5d ago

❯ Staging just failed its smoke test after the deploy.

  ↓ 3 newer messages · Jump to bottom · End
```

- Expected: after the second `PgUp`, the window stands at the top of the conversation, where nothing is above it, so no earlier marker draws and its first two rows are blank. The `rust` and `python` blocks draw whole. The rust block draws its keywords, its string-free body and its numbers each in their own ink, and the python block does the same for its def line. The cut lands inside the third reply, so its opening line draws and the guard it introduces stands below the window, with `  ↓ 6 newer messages · Jump to bottom · End` closing the pane.

```text


❯ Morning! I picked up the webhook ingest ticket.
  Can you show me the retry helper the Rust ingest service uses? I want the new worker to
  match it.
  ada → pb-chat · 6d ago

• Here is the helper the ingest service ships today.
  Attempts cap at five, and the delay doubles per attempt with a thirty second ceiling.
  A quarter of the delay is added back as jitter.

  pub(crate) fn backoff_delay(attempt: u32) -> Duration {
      let base_ms = 250u64;
      let capped = base_ms.saturating_mul(1u64 << attempt.min(7)).min(30_000);
      Duration::from_millis(capped + rand::rng().random_range(0..=capped / 4))
  }

  Copy it as-is. Those constants are the contract both services share.
  pb-chat · 6d ago

❯ The scheduler job is Python though.
  Port it with the same knobs so ops tunes both services from one place.
  ada → pb-chat · 6d ago

• Same shape for the scheduler job.
  It reads the same RETRY_BASE_MS, RETRY_MAX_ATTEMPTS and RETRY_CEILING_MS variables as the
  Rust service.

  def backoff_delay(attempt: int, base_ms: int = 250, ceiling_ms: int = 30_000) -> float:
      delay = min(base_ms * (1 << min(attempt, 7)), ceiling_ms)
      return delay + random.uniform(0, delay / 4)

  The jitter term keeps the pollers from waking up in lockstep.
  pb-chat · 6d ago

❯ Frontend side, the delivery chart keeps crashing whenever an event arrives malformed.
  What does the guard in the dashboard client look like?
  ada → pb-chat · 6d ago

• The dashboard narrows the payload before the chart ever touches it.

  ↓ 6 newer messages · Jump to bottom · End
```

- Expected: the code rows keep the indent they came with inside the reply's two-cell hang, and no block draws a row for its fence or a cell for its tag. Every code line stays one row when it fits the 92-cell text column and wraps hard between characters when it does not, never dropping a character.

### Turn 3 -- the long fixture wraps its paragraphs with no cut word

- Keys: run `seed long-wrapped.json`, run `pui`, wait for the two reads, read the rows the window opens on, then press `Ctrl+D` twice.
- Expected: the title on the pane's top rule reads `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages`. The window opens on the newest turns under the marker that names the thirty-five it hides: the handoff reply under its `•`, then the two exchanges below it, so five messages draw and every break lands on the space between two words.

```text
  ↑ 35 earlier messages · PgUp · Good. Prep the handoff notes for whoever is on call during t…

• Handoff notes are drafted and cover the weekend window from Friday 18:00 to Monday 09:00.

  Rollout state at handoff: canary should sit at twenty percent with the error budget green,
  and the final hundred percent push is Monday morning, not the weekend, so the on-call
  watches rather than acts unless a threshold trips.

  The three thresholds that page immediately are the error rate, the sync conflict ratio, and
  crash-free sessions below ninety-nine percent; the performance board breaches only drop the
  indexer flag, which the on-call can do with one config flip, no deploy.

  Everything else, including the rollback pin, is documented step by step in the runbook
  linked at the top of the notes, and the escalation order is on-call, then me, then you.
  pb-chat · 5d ago

❯ Three open questions before tomorrow: do we hold the collaborative-editing flag at five
  percent through the weekend, does the deprecation warning ship in this release or the next,
  and who owns the post-release metrics review on Tuesday? Give me your recommendation on
  each.
  ada → pb-chat · 5d ago

• My recommendations. On the flag: hold at five percent through the weekend, because the
  cohort is still small enough that a bump to ten adds signal but also adds blast radius
  during hours when the full team is not online, and Monday's hundred percent push is the
  right moment for a bigger step. On the deprecation warning: ship it in this release, since
  the format removal is two releases out, warning now gives downstream users two full cycles
  to migrate, and suppressing it just moves the pain into 2.16 with less runway. On the
  metrics review: give it to Dana, who covered support triage this week, sees the ticket side
  of the story, and presents Tuesday at 14:00 with the rollup dashboard, the canary timeline,
  and the support ticket delta attached.
  pb-chat · 5d ago

❯ All sensible. Lock it in, and send me the final checklist at 08:00 tomorrow.
  ada → pb-chat · 5d ago

• Locked. Final checklist lands at 08:00 with the rc4 suite result, the canary error budget
  number, the rollback rehearsal verdict, and the known-issues publication state, each marked
  true or pending. One watch item for tomorrow: Priya's sync fix review is the only thing
  standing between us and a quiet freeze, and it closes tonight unless the reviewer raises
  the conflict-copy edge case again.
  pb-chat · 5d ago
```

- Expected: a wrapped row hangs two cells in, under the reply's `•` or the operator turn's `❯`, and no row carries a word cut at the column or a hyphen the writer never typed. The operator's own turn stands on the page with no fill behind it, so nothing on screen marks its width.

### Turn 4 -- the wide fixture holds its two-cell columns

- Keys: run `seed cjk-and-emoji.json`, run `pui`, read the rows the window opens on, press `Esc` and then `PgUp` once (the window stops at the top), read the rows there, then press `Ctrl+D` twice.
- Expected: the title on the pane's top rule reads `pb-chat · おはようございます。今日はリリース判定の日なので、まず朝会のメモを共有します 🇯🇵 …` and the rule closes with its own cells right after it: the conversation's title alone is wider than the rule, so the `8 messages` count is cut at this width and the bot's name and the start of the title are what the rule carries, cut with its `…`. The window opens on the last five turns under the marker that names the three it hides. The long CJK line with no space breaks at the column, forty-six characters of CJK per row, and the rows under it start at the same two-cell hang, so no row drifts.

```text
  ↑ 3 earlier messages · PgUp · 好的，先把仪表盘的渲染问题定位出来。

• 分页参数的问题确认了。类型断言把字符串放了过去，所以它一路流到了查询构造层。

  // ページサイズは数値であること
  export function normalizePageSize(raw: unknown, fallback = 20): number {
    const parsed = Number(raw);
    // 未設定や NaN のときは既定値に戻す
    if (!Number.isFinite(parsed) || parsed <= 0) return fallback;
    return Math.min(Math.trunc(parsed), 100); // 上限は API の制約に合わせる
  }

  呼び出し側でこの関数を通せば直ります。キャッシュのキーは変えていないので、再ビルドだけで反映
  されます。
  pb-chat · 6d ago

❯ ممتاز، شكراً على التوضيح. سأفتح طلب السحب الآن.
  QA also asked whether the event feed survives right-to-left text. Can you check the layout
  before I merge?
  ada → pb-chat · 6d ago

• レイアウトは方向に依存しない作りなので、右から左の文章でも崩れません。確認用に、空白を含まな
  い長い行を貼っておきます。

  本日確認した範囲では日本語と中国語と韓国語が混在した長い文章が空白なしで続いても折り返し位置
  は崩れず行の高さも一定に保たれることが分かりましたが幅の狭い端末では単語の途中で改行される可
  能性が残っています

  この行は折り返しの計算が文字単位か単語単位かを見分けるのに使えます。
  pb-chat · 6d ago

❯ Perfect, thanks. Two things before the merge: the changelog entry and the PR description.
  两者都写日文和英文吗？
  ada → pb-chat · 6d ago

• 両方とも二言語で書きます。日本語の見出しのあとに英語の一行要約を置く形です。
  PR の説明も同じ構成にして、レビュー依頼を出しておきます。承認が出たら 16
  時までにマージできます 🚀
  pb-chat · 6d ago
```

- Expected: the reply's last row reads `  時までにマージできます 🚀`, the rocket ending that row two cells wide with nothing after it; a wide cell never splits across two rows. The Arabic turn above draws its characters one cell each in the order they are stored.
- Expected: after `Esc` and one `PgUp`, the window stands at the top of the conversation, where nothing is above it, so no earlier marker draws and its first two rows are blank. The first two exchanges draw whole, and the third reply is cut after its opening paragraph, so its long no-space line stands below the window and `  ↓ 2 newer messages · Jump to bottom · End` closes the pane. The flag, the ZWJ family emoji, the keycaps and the skin tone each draw two cells, and the family emoji holds its row beside `整理しました` with no break.

```text


❯ おはようございます。今日はリリース判定の日なので、まず朝会のメモを共有します 🇯🇵
  어제 머지된 PR 은 세 개였고, 스테이징 확인까지 끝난 것은 두 개입니다.
  残りはダッシュボードの描画崩れだけで、QA からは今日中に直してほしいと言われています。
  ada → pb-chat · 6d ago

• 整理しました 👨‍👩‍👧‍👦
  朝会のメモは三件です。1️⃣ リリース候補の切り出し、2️⃣ ダッシュボードの描画崩れ、3️⃣
  監視アラートのしきい値の見直し。
  今日は 2️⃣ を先に片付けましょう。担当は二人なので、レビュー待ちを減らすほうが早いです 👍🏽
  pb-chat · 6d ago

❯ 好的，先把仪表盘的渲染问题定位出来。
  我改过缓存那边的配置，文件名里带重音符号：café，部署脚本按字节比较文件名，所以要留意 NFC 和
  NFD 的差别。
  用 git log 看昨天的提交，分页大小被写成了字符串。
  ada → pb-chat · 6d ago

• 分页参数的问题确认了。类型断言把字符串放了过去，所以它一路流到了查询构造层。

  // ページサイズは数値であること
  export function normalizePageSize(raw: unknown, fallback = 20): number {
    const parsed = Number(raw);
    // 未設定や NaN のときは既定値に戻す
    if (!Number.isFinite(parsed) || parsed <= 0) return fallback;
    return Math.min(Math.trunc(parsed), 100); // 上限は API の制約に合わせる
  }

  呼び出し側でこの関数を通せば直ります。キャッシュのキーは変えていないので、再ビルドだけで反映
  されます。
  pb-chat · 6d ago

❯ ممتاز، شكراً على التوضيح. سأفتح طلب السحب الآن.
  QA also asked whether the event feed survives right-to-left text. Can you check the layout
  before I merge?
  ada → pb-chat · 6d ago

• レイアウトは方向に依存しない作りなので、右から左の文章でも崩れません。確認用に、空白を含まな
  い長い行を貼っておきます。

  ↓ 2 newer messages · Jump to bottom · End
```

- Expected: the code block in the reply between them keeps its CJK comments two cells wide, and the `café` row keeps the accented name one cell per letter with the CJK around it on the same row, no column drift in the rows below.

### Turn 5 -- the failed fixture draws its three marks and names the redacted secret

- Keys: run `seed failed-turn.json`, run `pui`, read the rows the window opens on, press `Esc`, then `d`, read the fields panel, press `Esc` to close it, then press `Ctrl+D` twice.
- Expected: the title on the pane's top rule reads `pb-chat · did the nightly build for the payments service finish? · 12 messages`. The whole conversation fits the 42-row window, so no marker counts what is above it: the window opens on the first of the twelve turns, with the failed turn, the parked turn and the redacted reply all in view. The failed reply opens on the failed mark and keeps its words; the parked reply opens on the needs-you mark and keeps its question and its item id; the redacted reply draws as text with the bracketed token in it.

```text
❯ did the nightly build for the payments service finish?
  ada → pb-chat · 6d ago

• Yes. Nightly build 2026.11.30-01 wrapped up at 09:58: all 412 tests green and the image is
  pushed to the registry.
  pb-chat · 6d ago

❯ nice. run the integration suite against the staging database and tell me if the migration
  applies clean
  ada → pb-chat · 6d ago

• Integration suite passed on staging: 57 checks green, and migration 0042_add_refund_table
  applied in 1.8s with no warnings.
  pb-chat · 6d ago

❯ good. now deploy the payments service to staging so I can demo the refund flow
  ada → pb-chat · 6d ago

✗ failed: executor exited 1
  pb-chat · 6d ago

❯ good. now deploy the payments service to staging so I can demo the refund flow
  ada → pb-chat · 6d ago

• Retry succeeded. The payments service is deployed to staging, three replicas are healthy,
  and the refund flow smoke test passed, so you are clear to demo.
  pb-chat · 6d ago

❯ ship the refund flow to staging for the demo too
  ada → pb-chat · 6d ago

● needs you: Deploy to staging now? (item 20261130T101500Z-1a2b3c4d)
  pb-chat · 6d ago

❯ why did the first deploy stall?
  ada → pb-chat · 6d ago

• Looked into why the first deploy stalled: the executor pulled credentials as [redacted:
  deploy-token], hit the health-check gate and backed off. The retry cleared it, so no action
  is needed.
  pb-chat · 6d ago
```

- Expected: with `d`, the fields panel docks under a rule and names the conversation, its title, its count and its newest reply, and the redacted line carries the secret's name from the bracketed token, `redacted      deploy-token`, with the label padded to the panel's thirteen-cell column. `d` or `Esc` closes the panel.

```text
  Detail

  conversation  pb-chat
  title         did the nightly build for the payments service finish?
  default bot   pb-chat
  messages      12
  last reply    pb-chat · 10:18
  run           20261130T101805Z-f27b8d41
  redacted      deploy-token
```

- Expected: `last reply` names the newest bot message's bot and the UTC minute that message was written at, `pb-chat · 10:18`, and `run` names that message's run id, both taken from the file the seed wrote.

### Turn 6 -- the empty fixture draws its placeholder over blank rows

- Keys: run `seed empty-reply.json`, run `pui`, wait for the two reads, read the rows the window opens on (the whole conversation fits its window, so no marker draws), then press `Ctrl+D` twice.
- Expected: the title on the pane's top rule reads `pb-chat · how did the release branch hold up overnight? · 6 messages`. The empty reply draws the reply mark and the muted `(empty reply)` after it, with its facts line under it; the whitespace reply draws the same placeholder on its own mark, then the two blank rows its blank line and its two-space line give, and its facts line under them.

```text
❯ how did the release branch hold up overnight?
  ada → pb-chat · 6d ago

• Green. Two fixes merged, the flaky auth suite passed three runs straight, and staging
  deployed at 08:52.
  pb-chat · 6d ago

❯ which pull requests still need a reviewer?
  ada → pb-chat · 6d ago

• (empty reply)
  pb-chat · 6d ago

❯ any flaky tests left in the last CI run?
  ada → pb-chat · 6d ago

• (empty reply)


  pb-chat · 6d ago
```

- Expected: the two rows between the whitespace reply's mark and its facts line hold only the reply's two-cell hang and the line's own two spaces, so the block shows them as the blank-looking rows they are. No reply draws a word of its own where it had none, `(empty reply)` is the only text after each mark, and the pane title still counts six.

### Expected

- Every pane title that fits the rule names its conversation and counts its messages: `pb-chat · give me the sprint 47 wrap-up before the retro · 6 messages`, `pb-chat · Morning! I picked up the webhook ingest ticket. Can you… · 12 messages`, `pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages`, `pb-chat · did the nightly build for the payments service finish? · 12 messages` and `pb-chat · how did the release branch hold up overnight? · 6 messages`; the wide fixture's rule reads `pb-chat · おはようございます。今日はリリース判定の日なので、まず朝会のメモを共有します 🇯🇵 …`, its count cut at 100 columns.
- The markdown fixture draws headings without hashes, bullets on `◦`, the nested item two cells further in, the ordered rows on their own numbers, the task rows on the sheet's `✓` and `○`, the blockquote behind its `▎` bar, the table as aligned columns over a rule and the `---` as one rule, with the bold, italic and code words in their own inks and no marker in a cell.
- The code fixture draws the `rust`, `python`, `typescript`, `yaml`, `bash`, `json` and `diff` blocks each in their own colouring, the untagged log block in the one block look, no fence row and no tag on screen, code lines kept at their indent and wrapped hard between characters at the 92-cell measure, and `Alt+H` taking the colour off and back on with the text unchanged.
- The long fixture breaks its paragraphs only between words, every continuation row two cells in, with the `  ↑ 35 earlier messages · PgUp` marker over the five messages it shows.
- The wide fixture draws CJK, the flag, the family emoji, the keycaps and the skin tone two cells wide, the family emoji unbroken beside its text, the long no-space line broken at forty-six CJK characters a row with no drift in the rows below, and the rocket ending its reply's last row.
- Each scrolled window fills all 42 rows, its 38 conversation lines between the earlier marker row and the blank row over the jump marker, and is cut by line, so a row can be the middle of a turn with no mark in front of it. A `PgUp` moves a scrolled window 37 lines, one less than the 38 it draws, so the first line it drew before the key is the last line it draws after. The markdown, wide and second code frames stand at the top of their conversations, so each opens on two blank rows with its first turn on the third. The markdown fixture's first `PgUp` frame opens on `↑ 1 earlier message` and closes on `↓ 1 newer message`, the code fixture's first `PgUp` frame opens on `↑ 3` and closes on `↓ 3`, and the three top frames close on `↓ 2`, `↓ 6` and `↓ 2` newer messages.
- The failed fixture draws `✗ failed: executor exited 1`, `● needs you: Deploy to staging now? (item 20261130T101500Z-1a2b3c4d)` and the redacted reply as text, with no earlier marker because all twelve messages fit the window, and the fields panel naming `title         did the nightly build for the payments service finish?`, `messages      12`, `run           20261130T101805Z-f27b8d41` and `redacted      deploy-token`.
- The empty fixture draws `• (empty reply)` for the empty reply and again for the whitespace reply, with the whitespace reply's two blank rows kept between its mark and its facts line.
- The transcript read after the last screen prints `exit=0` and six messages: the three human questions and the three bot replies of the empty-reply fixture, with the empty text and the whitespace text stored unchanged.

### Evidence

Copy the frame each turn names: the markdown fixture's open rows and its rows after each of the two `PgUp` presses; the code fixture's open rows, its `Alt+H` state twice, and its rows after each of the two `PgUp` presses; the long fixture's open rows with its pane title; the wide fixture's open rows, its title row, and its rows after one `PgUp`; the failed fixture's open rows and the fields panel with its `title` and `redacted      deploy-token` rows in it; the empty fixture's open rows with both `• (empty reply)` rows. Note the ages and the earlier counts this run draws, and copy the whole transcript object with `exit=0` from step 8. On every scrolled frame, copy each marker row and the rows beside it, with the two blank first rows of any frame that stands at the top of its conversation. On the code fixture's first `PgUp` frame, press `Up` once and confirm one older line enters at the top, every other line stands one row lower, and the window still fills all 42 rows. On a frame that stands at the top of its conversation, `Up` moves nothing.

### Pass / Fail

- **Pass**: every pane title that fits the rule names its conversation and counts its messages, the wide fixture's rule carries the start of its title with the rule cells closing after it, every row each turn names draws as named, the `Alt+H` toggle changes no character, the fields panel names `redacted      deploy-token` and the conversation's title, each scrolled window fills all 42 rows, under the earlier marker its block names or, where the window stands at the top of its conversation, on two blank rows with the first turn on the third, one `PgUp` ends on a line the window drew before the key, one `Up` on a frame below the top moves its text down one row, and the read prints `exit=0` with the six messages of the last seeded fixture.
- **Fail**: a `#`, a bullet `-` or `*`, a backtick, a fence row, a `[x]` or `[ ]`, a table `|` or a `>` stands in a cell where the sheet draws its own mark, a wrap cuts a word or a wide cell, a row below a wide row drifts, a mark draws on the wrong state, a scrolled window draws fewer than its 42 rows, puts a turn's mark on a row that does not open the turn, a `PgUp` from a scrolled window moves its text by other than 37 lines, an `Up` or a `Down` moves it by other than one line, or an `Up` at the top of a conversation moves it at all, the fields panel names another secret, another title or another count, a pane title counts another number, or the read holds another count or order.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, or when the release binary fails to build, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the phase 003 spec before running any turn.
2. `bots: bot-unknown: pb-chat`: the checkout does not define the bot the config read names. Read `$W/checkout/bots/pb-chat/BOT.md` and the `exit=` of the enable step.
3. The pane's title reads `pb-chat · 0 messages` or the welcome block draws: the seed wrote no lines the read could parse. Read `$W/state/local%2Fbots-playbook/conversations/pb-chat.jsonl` and run the seed's `node` conversion by hand for the fixture the turn names.
4. A `#`, a bullet `-` or `*`, a backtick or a `[x]` reaches a cell: the pane drew the turn's text rather than its render. Read the `md` field of the row's `TextLine` and the branch of the reply line that takes it.
5. A paragraph row cuts a word or a wide cell: the wrap broke at the column instead of the last space. Read the wrap that walks glyphs and the text column it walks at.
6. The rows under a wide row start at another column: the width table gave a character the wrong cells. Read the width the pane measures and the row the hang pads.
7. The earlier count differs from the turn's number: the window is another height than 42 rows, or it stands at another scroll step than the one the block names. Read the terminal's own size, then the composer rows and the blank row above them that the pane spends, then press `End` and the turn's `PgUp` presses again to reach the step the block quotes.
8. The fields panel shows no `redacted` row: the newest bot message is not the redacted one, so another fixture is still seeded. Run the seed for `failed-turn.json` again, then reopen the screen.
9. The sender line names another account: the pane draws the `by` key the file holds. Read the seeded line's `"by"` in `pb-chat.jsonl` before reading the pane.
10. The wide fixture's rule draws no count: the conversation's title fills the rule at 100 columns, which is designed. Widen the terminal, or read the count on the five fixtures whose titles fit.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/chat-fixture-transcripts-render.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The turn rows: the marks, the two-cell hang, the facts line and the failed and needs-you marks a reply's own text chooses |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | The line a send in flight draws where a reply will land, absent here because no turn is sent |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/markdown.rs` | The role each mark draws in, and the sheet's list glyph that replaces every bullet and task marker |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/highlight.rs` | The per-tag tokenizer and the token looks the fenced blocks draw in |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs` | The chat fields panel, its label column and the redacted line it names |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | The pane title that names the bot and counts its messages, drawn on the pane's top rule |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/scroll_marker.rs` | The earlier and newer markers and the counts they name |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/markdown.rs` | The parse of every block kind, the fenced blocks and the glyph wrap |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | The text column, the transcript lines and the scrolled window the pane draws |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | The order the pane title on the rule, the transcript window, the notice row and the composer draw in |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs` | The transcript read the screen and the shell both make |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/conversations/` | The six seeded transcripts and their README |

The message keys, with `by` carrying the human actor and `by: "bot"` a bot message, are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:153]. The transcript envelope the read prints is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:156]. The `failed: ` and `needs you: ` prefixes a parked or failed run writes are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:157]. The docked chat fields `d` opens on the Chat tab are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:113]. The marks, the hang and the facts line are drawn at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:43`, `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:151` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:73`, and the mark a failed or parked text chooses at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs:191`. The per-mark looks are `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/markdown.rs:29`, the parse is `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/markdown.rs:100`, the fenced block lines `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/markdown.rs:195` and the glyph wrap `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/markdown.rs:415`. The text column and the transcript lines are `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:312` and `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:381`, the window with its markers `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs:454`, the pane title `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs:53`, the fields panel `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs:769` with its redacted line at `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/detail_block.rs:763`, and the transcript read `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/read.rs:284`.

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-086
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/chat-fixture-transcripts-render.md`
