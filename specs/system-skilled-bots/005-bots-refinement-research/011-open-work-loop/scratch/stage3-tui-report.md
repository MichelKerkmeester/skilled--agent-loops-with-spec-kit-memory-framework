# Stage 3 — terminal app verification (throwaway checkout)

Checkout: `/private/tmp/claude-501/s/216155293241/scratchpad/live-check-tui` at `78cc20c682b`.
Playbook: `.skilled/skills/system-skilled-bots/manual-testing-playbook/`.
Scenario selection: `specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/scratch/stage2-mapping.md`.

## Method

- Every screen was driven from a detached tmux session (`tmux new-session -d -x N -y M`, `send-keys`, `capture-pane -p`), so every frame below is real terminal text from the release binary.
- Every scenario got its own throwaway world under `.stage3/<id>/world` inside the checkout: `checkout/` (git repo with `bots/config.json`), `state/` (fresh `SKILLED_BOTS_STATE_ROOT`), `skilled/`, `acct/` (`HOME`), `bin/` (stand-in executors, first on `PATH`).
  The world builder is `.stage3/mkworld.sh`; it writes `$W/pbots` and `$W/pui` launchers that run the bots CLI and `bots-ui` with `env -u AI_SESSION_CHILD`, the world's `SKILLED_BOTS_STATE_ROOT`, `HOME=$W/acct` and the stub executor folder first on `PATH`.
- The UI binary is the built one, `$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui --repo <world>/checkout --skilled-tree <repo>`, which is what `node .skilled/bin/bots.cjs ui` execs (`bots.cjs:3828`).
- No file under `.skilled` was edited. No git command that writes was run.

### Build

```
$ cargo build --release --locked --manifest-path /private/tmp/claude-501/s/216155293241/scratchpad/live-check-tui/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml
    Finished `release` profile [optimized] target(s) in 0.06s
build exit=0
```

First (cold) run of the same command: `Finished release profile [optimized] target(s) in 11.41s`, exit 0.

```
$ ./.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui --version
bots-ui 0.1.0 contract 1
exit=0
```

### Environment artifacts to read past

- A bots CLI chat send started from this agent's own shell is refused by the recursion guard, so a *CLI* seed fails with `failed: recursion-guard-ancestry` even where the scenario expects the stand-in's own failure. Every send driven from inside the tmux screen ran the stand-in normally (the tmux server is not an executor ancestor), so the screen turns are unaffected.
- This build prints a failed chat send's notice as `bots: chat --message exited 1: <request-id> quarantined: <cause>` (the quarantine line), not the stand-in's stderr text. That is shipped behaviour (`cli_line` prefers the quarantine line, BOT-199) and it differs from what BOT-089 quotes; see the defect rows.

---

## 1. BOT-199 — the chat notice prefers the quarantine cause

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/quarantine-cause-line.md`
Behavior mapped: "Quarantine cause line appears" (`feature-catalog/terminal-screen/terminal-screen.md`).

Pass rule: the focused test passes with the quarantine line selected and exits 0.

### Commands

```
$ mkdir -p .stage3/bot199/state
$ env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT="$PWD/.stage3/bot199/state" cargo test --locked \
    --manifest-path "$PWD/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml" \
    quarantine_line_is_preferred_over_last_chat_warning
   Compiling bots-tui v0.1.0 (/private/tmp/.../runtime/bots-tui)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 12.59s
     Running unittests src/lib.rs (.../bots_tui-3fe2326a1898cc03)

running 1 test
test cli::tests::quarantine_line_is_preferred_over_last_chat_warning ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 666 filtered out; finished in 0.00s
TEST_EXIT=0
```

### Screen evidence (a real quarantined send's notice row)

Captured during the BOT-089 run, where the send's request was quarantined with cause `crash`:

```
      │   ✗ bots: chat --message exited 1: rq-b810b96cf2cb37ead5591f22d172d12d quarantined: crash · Enter sends it again
      │   ╭─ pb-chat ───────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ run the report                                                                                        │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
```

The row names the actionable cause (`quarantined: crash`) rather than a generic saved-chat warning, which is what the scenario's expected line asserts.

### Verdict: PASS

`test cli::tests::quarantine_line_is_preferred_over_last_chat_warning ... ok`, `1 passed`, exit 0, and the asserted line `bots: abc123 quarantined: target-mismatch` is the one the test pins (`runtime/bots-tui/src/cli/mod.rs:718-726`).

---

## 2. BOT-100 — one key opens the next question, and an answer moves on

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/next-waiting-and-advance.md`
Behaviors mapped: "An answer draft is kept per item", "Terminal waiting count updates while an answer is pending".

### Setup

```
$ ./.stage3/mkworld.sh "$PWD/.stage3/bot100/world" "$PWD"
world: /private/tmp/.../live-check-tui/.stage3/bot100/world
== bot files: pb-chat (chat), pb-ask-a, pb-ask-b (STUB:decide=Ship the notes for team A? / B?)
$ world/pbots enable pb-chat   -> enable pb-chat exit=0
$ world/pbots enable pb-ask-a  -> enable pb-ask-a exit=0
$ world/pbots enable pb-ask-b  -> enable pb-ask-b exit=0

$ world/pbots run pb-ask-a
bots: pb-ask-a run 20261210T203839Z-2c39701f is waiting on a decision: item 20261210T203839Z-2c39701f. See bots inbox.
exit=5
$ sleep 1
$ world/pbots run pb-ask-b
bots: pb-ask-b run 20261210T203841Z-34fecc0a is waiting on a decision: item 20261210T203841Z-34fecc0a. See bots inbox.
exit=5

$ world/pbots inbox
open	20261210T203839Z-2c39701f	pb-ask-a	other	bot	-	created 2026-12-10T20:38:40.085Z	expires 2026-12-17T20:38:40.085Z
	Ship the notes for team A?
open	20261210T203841Z-34fecc0a	pb-ask-b	other	bot	-	created 2026-12-10T20:38:41.902Z	expires 2026-12-17T20:38:41.902Z
	Ship the notes for team B?
```

Screen opened at 140x40: `tmux new-session -d -s bot100 -x 140 -y 40` then `send-keys "$W/pui" Enter`.

### Turn 1 — open on Chat with two questions waiting

```
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                                          read 0s ago
   Bots 3                     │   pb-ask-a · 0 messages
                              │   │ ❯   Message pb-ask-a                                                                                │
                              │     main  ·  0 messages  ·  Enter send  Ctrl+J new line  Esc leave                     ● 2 waiting on you
 Enter send   Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit
```

`2 Inbox (2)` and `Message pb-ask-a` as the scenario names.

### Turn 2 — `Alt+N` (tmux `M-n`) opens the oldest question from the Chat tab

```
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat                                                                          read 4s ago
   Bots 3                     │ ╭─ Inbox · 2 need you ─────────────────────────────╮ ╭─ pb-ask-a · Wants your approval ───────────────────╮
    P  pb-ask-b ●     11s ago │ │ Permission needed 2                              │ │ Ship the notes for team A?                         │
       ● Ship the notes for … │ │   ● Ship the notes for team B?           11s ago │ │                                                    │
                              │ │     pb-ask-b                                     │ │ asked 13s ago · 21:38                              │
    P  pb-ask-a ●     13s ago │ │   ● Ship the notes for team A?           13s ago │ │ expires in 6d · 17 Dec 21:38                       │
       ● Ship the notes for … │ │     pb-ask-a                                     │ │ other · asks because its bot always asks           │
    P  pb-chat ○              │ │                                                  │ │                                                    │
       No run yet             │ │                                                  │ │ Enter answers it.                                  │
                              │ ╰──────────────────────────────────────────────────╯ ╰────────────────────────────────────────────────────╯
                              │  ─────────────────────────────────────────────────────────────────────────────────────────────────────────
                              │  Permission needed  pb-ask-a · 13s ago
                              │  Ship the notes for team A?
                              │    1. Approve once
                              │    2. Deny
                              │    3. Type an answer…
                              │  other · asks because its bot always asks
 ↑↓ move   1-9 pick   t type   n deny   y approve once   Esc close   Enter pick   Ctrl+D exit
```

The Inbox tab is active with the prompt docked under the list, naming `pb-ask-a`.

### Turn 3 — `Alt+N` in the prompt moves on and wraps

```
$ send-keys M-n
    P  pb-ask-b ●     15s ago │ │ Permission needed 2                              │ │ Ship the notes for team B?                         │
                              │  Permission needed  pb-ask-b · 15s ago
$ send-keys M-n
    P  pb-ask-b ●     16s ago │ │ Permission needed 2                              │ │ Ship the notes for team A?                         │
                              │  Permission needed  pb-ask-a · 18s ago
```

### Turn 3b — a half-typed answer is kept per item

```
$ send-keys t ; send-keys "half"
                              │  Permission needed  pb-ask-a · 22s ago
                              │  Ship the notes for team A?
                              │    1. Approve once
                              │    2. Deny
                              │    3. Type an answer…
                              │  other · asks because its bot always asks
                              │  typing · single-key shortcuts paused
                              │  > half
 type answer   Enter send   Bksp delete   Esc close   ←→ Home End move   Ctrl+D exit

$ send-keys M-n            # walks to pb-ask-b
                              │  Permission needed  pb-ask-b · 21s ago
                              │  Ship the notes for team B?
 ↑↓ move   1-9 pick   t type   n deny   y approve once   Esc close   Enter pick   Ctrl+D exit

$ send-keys M-n            # back to pb-ask-a, draft still there
                              │  Permission needed  pb-ask-a · 26s ago
                              │  Ship the notes for team A?
                              │  typing · single-key shortcuts paused
                              │  > half

$ send-keys Escape          # closes the prompt
 Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit

$ send-keys M-n             # reopens pb-ask-a with the item's own draft
                              │  Permission needed  pb-ask-a · 29s ago
                              │  Ship the notes for team A?
                              │  typing · single-key shortcuts paused
                              │  > half
```

The `half` draft follows `pb-ask-a` across the walk and survives the close/reopen. **Behavior PASS.**

### Turn 4 — the waiting count while an answer is pending

`y` cannot be pressed on this prompt as the scenario says: after Turn 3b the prompt sits in typing mode, where `y` is a letter.

```
$ send-keys y
                              │  typing · single-key shortcuts paused
                              │  > halfy
 bots   1 Activity   2 Inbox (2)   3 Routines   4 Chat     <- count unchanged, nothing approved
```

Clearing the draft and reopening the prompt returns it to shortcut mode, which is the reachable path:

```
$ send-keys BSpace x5
                              │  typing · single-key shortcuts paused
                              │  >
$ send-keys Escape ; send-keys M-n
                              │  Permission needed  pb-ask-a · 42s ago
                              │  Ship the notes for team A?
 ↑↓ move   1-9 pick   t type   n deny   y approve once   Esc close   Enter pick   Ctrl+D exit
```

`y` pressed, then twelve frames captured at 150 ms:

| frame | tab bar |
|---|---|
| f1 | `bots 1 Activity 2 Inbox (2) 3 Routines 4 Chat read 1s ago` |
| f2 | `bots 1 Activity 2 Inbox (1) 3 Routines 4 Chat read 1s ago` |
| f3–f11 | `2 Inbox (1)` |
| f12 | `2 Inbox (1)`, prompt now `Permission needed  pb-ask-b · 44s ago` |

```
                              │  Permission needed  pb-ask-b · 44s ago
                              │  Ship the notes for team B?
 ↑↓ move   1-9 pick   t type   n deny   y approve once   Esc close   Enter pick   Ctrl+D exit
```

The Inbox label drops from `(2)` to `(1)` as the answer enters flight and never counts the pending answer, and the `pb-ask-b` prompt opens by itself. **Behavior PASS.**

### Turn 5 — the last answer leaves nothing waiting

`y` on the `pb-ask-b` prompt, fourteen frames at 200 ms:

| frame | tab bar | status bar (right end) |
|---|---|---|
| g1 | `2 Inbox (1)` | `↑↓ move  1-9 pick  t type  n deny  y approve once  Esc close  Enter pick  Ctrl+D exit` |
| g2 | `2 Inbox` | `Esc close   Ctrl+D exit` |
| g3–g14 | `2 Inbox` | `Enter open  Alt+1..4 tabs  ↑↓ select  / commands  ? help  Ctrl+D exit   nothing waits on you` |

`nothing waits on you` held from g3 through g14 (2.4 s of frames), with no prompt open.

```
$ send-keys C-d ; sleep 0.6 ; send-keys C-d
$ world/pbots inbox
bots: no open or expired needs-you items
A bot that needs an answer appears here.
exit=0
```

### Verdict: FAIL — behavior holds, scenario text is wrong at Turn 4

The two mapped behaviors pass on the screen. The scenario's own pass rule cannot be met as written:

- **Exact step:** Turn 4, "press `y` on the `pb-ask-a` prompt" immediately after Turn 3b.
- **Actual behaviour:** Turn 3b leaves the prompt in typing mode (`typing · single-key shortcuts paused`, `> half`), so `y` appends a letter and the count stays `2 Inbox (2)`. Only an empty draft puts the prompt back on its shortcuts.
- **One-line fix:** In Turn 4 replace "press `y` on the `pb-ask-a` prompt" with "clear the draft with `Backspace`, press `Esc` and `Alt+N` to reopen the prompt on its shortcuts, then press `y`".

---

## 3. BOT-089 — a failed send's line returns only to its conversation

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-failed-line-stays-with-its-conversation.md`
Behavior mapped: "The resend key is scoped to its conversation".

### Setup

```
$ .stage3/mkworld.sh .stage3/bot089/world $PWD   -> world: .../.stage3/bot089/world
$ bots/pb-chat/BOT.md = cli-codex, "Answer the chat."
$ world/bin/codex = stand-in: --version answers; reads stdin; sleep 4; echo "partial output" >&2; exit 1
$ world/pbots enable pb-chat
enable exit=0
$ world/pbots chat pb-chat --conversation side --message "hello side" >/dev/null 2>&1
seed exit=1
```

The seed fails (the CLI's own recursion guard fires from this agent's shell), which the scenario explicitly allows: "Its run fails too, which is fine: the file now exists."

Screen at 120x30:

```
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat                                                      read 0s ago
      │   pb-chat · 0 messages
      │   │ ❯   Message pb-chat                                                                                     │
 Enter send   Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit
```

### Turn 2 as written (`type`, `Enter`, `Esc`, `b`) stops the send

```
$ send-keys "run the report" ; sleep 0.25 ; send-keys Enter ; sleep 0.5
      │     main  ·  0 messages  ·  Enter queue  Ctrl+J new line  Esc stop                         ● 1 waiting on you
 Enter queue   Ctrl+J new line   Esc stop   ? every key   Ctrl+D exit

$ send-keys Escape ; send-keys b ; sleep 0.7
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat                                                      read 0s ago
      │   pb-chat · run the report · 2 messages · working
      │   ▎ run the report
      │     michelkerkmeester → pb-chat · now
      │   ⊘ stopped by you
      │     pb-chat · now
      │   ⠇ pb-chat · stopping… 3s
```

`Esc` while a send is out is `Esc stop` (`runtime/bots-tui/src/keys/chat.rs:176-182`, `When::Typing, When::Sending -> Action::StopSend`), and `b` only binds where the composer is at rest (`keys/chat.rs:118-126`, `Context::Main`). So the switch cannot beat the reply through the keys the scenario gives.

### The reachable path: let it fail, then switch

```
$ send-keys "run the report" ; sleep 0.25 ; send-keys Enter ; sleep 0.5 ; sleep 5.5
      │   ✗ bots: chat --message exited 1: rq-b810b96cf2cb37ead5591f22d172d12d quarantined: … · Enter sends it again
      │   ╭─ pb-chat ───────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ run the report                                                                                        │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     main  ·  2 messages  ·  Enter send  Ctrl+J new line  Esc leave                         ● 1 waiting on you
 Enter send   Ctrl+J new line   Esc leave   Ctrl+D exit                                                ✗ pb-chat failed
```

On the originating conversation the line is back in the draft **with** the resend key.

```
$ send-keys Escape ; send-keys b
      │   choose a bot
      │   ❯ pb-chat
      │       hello side (side)
$ send-keys Down
      │     pb-chat
      │     ❯ hello side (side)
$ send-keys Enter ; sleep 2
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat                                                      read 2s ago
      │   pb-chat · hello side · 2 messages
      │   ▎ hello side
      │     michelkerkmeester → pb-chat · now
      │   ✗ failed: recursion-guard-ancestry
      │     pb-chat · now
      │   bots: chat --message exited 1: rq-b810b96cf2cb37ead5591f22d172d12d quarantined: crash
      │   ╭─ pb-chat ───────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯ Enter to type                                                                                         │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     main  ·  2 messages  ·  Enter type  / commands                                         ● 1 waiting on you
 Alt+1..4 tabs   ↑↓ scroll   Enter type   a ask   / commands   ? help   b bot   t title   Ctrl+D exit
```

On `side`: the seeded line draws, the composer stays at rest at `❯ Enter to type`, the notice row still names the failure and carries **no** `· Enter sends it again`.

```
$ send-keys Enter          # focus the composer on side
      │     main  ·  2 messages  ·  Enter send  Ctrl+J new line  Esc leave
$ send-keys Up
      │   │ ❯ run the report                                                                                        │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
```

`Up` still recalls the line from the bot's history, on purpose.

```
$ send-keys C-d ; sleep 1
 Enter send   Ctrl+J new line   Esc leave   Ctrl+D exit       Second Ctrl+D quits and drops the unsent draft to pb-chat
$ send-keys C-d ; sleep 2

$ world/pbots chat pb-chat --transcript --json
{ "conversationId": "pb-chat", "messages": [
   { "role": "human", "text": "run the report", "by": "michelkerkmeester" },
   { "role": "bot",   "text": "failed: crash", "runId": "20261210T204031Z-4bca0784" } ] }
exit=0

$ world/pbots chat pb-chat --conversation side --transcript --json
{ "conversationId": "side", "messages": [
   { "role": "human", "text": "hello side" },
   { "role": "bot",   "text": "failed: recursion-guard-ancestry" } ] }
exit=0

$ env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT="$PWD/.stage3/bot089/teststate" cargo test --locked \
    --manifest-path "$PWD/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml" \
    tx_06_a_failed_send_draws_no_resend_key_on_another_conversation
test tx_06_a_failed_send_draws_no_resend_key_on_another_conversation ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 215 filtered out; finished in 0.01s
resend scope test exit=0
```

The line is written to `pb-chat`'s own conversation only; `side` holds just its seeded pair, and its draft is empty.

### Verdict: FAIL — behavior holds, scenario text is wrong in Turn 2 (and Turn 3's notice line and Turn 2's expected caption)

- **Exact step:** Turn 2, "At once press `Esc`, then `b`".
- **Actual behaviour:** the send keeps the composer's keys, where `Esc` is `Esc stop`; the press ends the run (`⊘ stopped by you`, `⠇ pb-chat · stopping…`) and the picker never opens. The failure therefore cannot land while another conversation is on screen through this key sequence.
- **One-line fix:** In Turn 2 replace "At once press `Esc`, then `b`" with "Wait for the notice row (about four seconds), then press `Esc`, `b`, `Down` and `Enter` to choose `side`", and drop the scenario's "SKIP if the failure landed before the switch" guard.
- **Second drift, Turn 3:** the expected notice `bots: chat --message exited 1: partial output` reads in this build as `bots: chat --message exited 1: rq-<id> quarantined: crash` — the quarantine line replaces the executor's stderr text. Fix: expect `bots: chat --message exited 1: <request-id> quarantined: <cause>`.
- **Third drift, Turn 2 expected caption:** `pb-chat · 2 messages` now draws as `pb-chat · hello side · 2 messages`, because the pane title carries the conversation's own title (`runtime/bots-tui/README.md:266`). Fix: expect `pb-chat · hello side · 2 messages`.

---

## 4. BOT-085 — a scrolled conversation keeps its place

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/chat-scroll-and-jump-to-bottom.md`
Behavior mapped: "PgUp and PgDn work while typing".

### Setup

```
$ .stage3/mkworld.sh .stage3/bot085/world $PWD ; pb-chat = cli-codex
$ world/pbots enable pb-chat        -> enable exit=0
$ CONV="$W/state/local%2Fbots-playbook/conversations" ; mkdir -p "$CONV"
$ node -e '<the block's date-shifting one-liner>' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/conversations/long-wrapped.json" > "$CONV/pb-chat.jsonl"
seed exit=0 ; 40 lines
$ printf 'new reply while you read\n' > "$W/reply.md" ; stand-in written to "$W/bin/codex" (sleep 12, cat reply.md)
```

Screen at 100x30:

```
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                      read 0s ago
   pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages
     ↑ 282 lines above · PgUp · Three open questions before tomorrow: do we hold the collaborati…

   ▎ All sensible. Lock it in, and send me the final checklist at 08:00 tomorrow.
     ada → pb-chat · 4d ago

   ● Locked. Final checklist lands at 08:00 with the rc4 suite result, the canary error budget
     number, the rollback rehearsal verdict, and the known-issues publication state, each marked
     true or pending. One watch item for tomorrow: Priya's sync fix review is the only thing
     standing between us and a quiet freeze, and it closes tonight unless the reviewer raises
     the conflict-copy edge case again.
     pb-chat · 4d ago
   ╭─ pb-chat ──────────────────────────────────────────────────────────────────────────────────╮
   │ ❯   Message pb-chat                                                                        │
   ╰────────────────────────────────────────────────────────────────────────────────────────────╯
     main  ·  40 messages  ·  Enter send  Ctrl+J new line  Esc leave
```

### Turn 2 — `Esc`, then two `PgUp`

```
$ send-keys Escape
 Alt+1..4 tabs   ↑↓ scroll   Enter type   / commands   ? help   b bot   t title   Ctrl+D exit
$ send-keys PPage
   pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages
     ↑ 266 lines above · PgUp · Good. Prep the handoff notes for whoever is on call during the r…

   ▎ percent through the weekend, does the deprecation warning ship in this release or the next,
     ↓ 1 newer message · Jump to bottom · End
$ send-keys PPage
   pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages
     ↑ 250 lines above · PgUp · Good. Prep the handoff notes for whoever is on call during the r…

     ↓ 3 newer messages · Jump to bottom · End
```

### The mapped behavior — `PgUp` and `PgDn` while a draft is typed

```
$ send-keys Enter ; send-keys "ping"
     ↑ 250 lines above · PgUp · Good. Prep the handoff notes for whoever is on call during the r…
     ↓ 3 newer messages · Jump to bottom · End
   │ ❯ ping

$ send-keys PPage            # PgUp while typing
     ↑ 234 lines above · PgUp · Book the release retro for Monday and draft the agenda.
     ↓ 5 newer messages · Jump to bottom · End
   │ ❯ ping

$ send-keys NPage            # PgDn while typing
     ↑ 250 lines above · PgUp · Good. Prep the handoff notes for whoever is on call during the r…
     ↓ 3 newer messages · Jump to bottom · End
   │ ❯ ping

$ send-keys NPage
     ↑ 266 lines above · PgUp · Good. Prep the handoff notes for whoever is on call during the r…
     ↓ 1 newer message · Jump to bottom · End
   │ ❯ ping

$ send-keys NPage            # back at the newest line
   pb-chat · Morning. Release week for 2.14.0 starts today, so let's get… · 40 messages
   │ ❯ ping
```

`PgUp` scrolls the transcript up a page and `PgDn` walks it back to the newest line, and the `ping` draft is on the composer row at every frame. The jump marker appears and goes with the scroll.

```
$ env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT=.stage3/tests/state085 cargo test --locked \
    --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml \
    composer_page_keys_scroll_and_keep_the_draft
test composer_page_keys_scroll_and_keep_the_draft ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; ... filtered out; finished in 0.00s
EXIT085=0
```

### Verdict: PASS

Turns 1 and 2 drew the markers, the counts (`282` → `266` → `250`) and the jump counts (`1`, `3`) the scenario names, the typing behaviour holds, and the focused test reports `composer_page_keys_scroll_and_keep_the_draft ... ok` with exit 0.

Not driven in this pass (outside the mapped behavior): Turn 3's send-and-landing under the scrolled window, Turn 4's `End`, and Turn 5's wheel notches and transcript read.

---

## 5. BOT-067 — themes and the theme list

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/themes-and-theme-list.md`
Behavior mapped: "Alt+T opens the Theme list over Inbox and leaves Inbox active".

### Setup

```
$ .stage3/mkworld.sh .stage3/bot067/world $PWD ; pb-chat = cli-codex
$ world/pbots enable pb-chat   -> enable exit=0
$ tmux new-session -d -s bot067 -x 80 -y 24 ; send-keys "$W/pui" Enter
pane: 80x24
```

### Turn 4 — the refused theme

```
$ .skilled/.../target/release/bots-ui --theme neon
bots-ui: unknown theme: neon (system, dark, light or mono)
usage: bots-ui --repo <path> --skilled-tree <path> [--mono] [--ascii] [--bell] [--bell-failed] [--no-mouse] [--no-motion] [--nerd-font] [--theme system|dark|light|mono] | --version
exit=2
```

Both lines are on stderr, exit 2, before any terminal is opened.

### Turn 5 — `Esc`, `Alt+2`, `Alt+T`

```
$ send-keys Escape
 Alt+1..4 tabs  ↑↓ scroll  Enter type  / commands  ? help  b bot  Ctrl+D exit
$ send-keys M-2
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                  read 1s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ Nothing needs you                                                          │
$ send-keys M-t
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                  read 3s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ Nothing needs you                                                          │
 │ A bot that needs an answer appears here.                                   │
 │                                                                            │
 ╰────────────────────────────────────────────────────────────────────────────╯
  ────────────────────────────────────────────────────────────────────────────
  Theme
  ❯ System
    Dark
    Light
    Mono

 ↑↓ preview   Enter keep   Esc restore   Ctrl+D exit
```

The list docks under a rule row, draws `Theme` over `System`, `Dark`, `Light`, `Mono`, the cursor is on the launch theme `System`, and the Inbox pane is still the body, so Inbox stayed the active tab.

### Turns 6–8 — preview, restore, keep

```
$ send-keys Down   -> ❯ Dark   ; SGR set unchanged from System (the dark sheet is the system sheet)
$ send-keys Down   -> ❯ Light
$ send-keys Down   -> ❯ Mono   ; SGR set: bold/dim/reverse only, no colour anywhere
$ send-keys Up     -> ❯ Light  ; whole-frame inks: 38;2;99;99;99 quiet, 48;2;208;208;208 fill
```

Captured SGR sets per frame (`tmux capture-pane -p -e`), proving the arrow repaints the whole screen rather than the list alone:

```
frame_system (❯ System): 38;2;175;175;175  48;2;38;38;38  48;2;95;95;95
frame_down1  (❯ Dark):   38;2;175;175;175  48;2;38;38;38  48;2;95;95;95
frame_down3  (❯ Mono):   0;1;7  0;2  1;7  2      (no colour)
frame_light  (❯ Light):  38;2;99;99;99  48;2;208;208;208  48;2;228;228;228
```

```
$ send-keys Escape
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                  read 0s ago
 ╭────────────────────────────────────────────────────────────────────────────╮
 │ Nothing needs you                                                          │
 │ A bot that needs an answer appears here.                                   │
 ╰────────────────────────────────────────────────────────────────────────────╯
 Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
restored SGR: 38;2;175;175;175  48;2;95;95;95        <- back to the system sheet
```

```
$ send-keys M-t ; send-keys Down ; send-keys Down ; send-keys Enter
  Theme
    System
    Dark
  ❯ Light
    Mono
 ↑↓ preview   Enter keep   Esc restore   Ctrl+D exit
$ (after Enter)
 Enter open   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
kept SGR: 38;2;29;111;184  38;2;8;8;8  38;2;99;99;99  48;2;208;208;208   <- Light kept
```

### Turn 9 — `NO_COLOR=1` offers Mono alone

```
$ send-keys C-d ; send-keys C-d
$ send-keys "NO_COLOR=1 $W/pui" Enter ; send-keys Escape ; send-keys M-t
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                  read 2s ago
   pb-chat · 0 messages
  Theme
  ❯ Mono
 ↑↓ preview   Enter keep   Esc restore   Ctrl+D exit
nocolor SGR: 0;1;7  0;2  0  1;7  1  2          (no colour in the frame)
```

### Verdict: PASS

`Alt+T` opens the `Theme` list over Inbox and leaves Inbox active, the cursor opens on the launch theme, `Down`/`Up` repaint the whole frame, `Esc` restores the opening sheet, `Enter` keeps `Light`, `NO_COLOR=1` draws `❯ Mono` alone, and the refusal prints both lines with exit 2. The three `--theme` send-and-compare turns (1–3) were covered by their ink evidence through the list previews (dark, light, mono) rather than through three separate launches.

---

## 6. BOT-075 — every size draws its own frame

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/short-and-narrow-terminals.md`
Behavior mapped: "Narrow status row remains readable".

### Setup

```
$ .stage3/mkworld.sh .stage3/bot075/world $PWD ; pb-chat = cli-codex
$ world/pbots enable pb-chat   -> enable exit=0
$ world/pbots run pb-chat
bots: pb-chat run 20261210T203805Z-fbbfd261 completed
run exit=0
$ tmux new-session -d -s bot075 -x 140 -y 40 ; tmux set-option -t bot075 window-size manual
$ send-keys "$W/pui" Enter
pane: 140x40
```

```
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                       read 0s ago
   Bots 1                     │   pb-chat · 0 messages
    P  pb-chat                │
$ send-keys "resize check" ; send-keys Enter
   Bots 1                     │   pb-chat · resize check · 2 messages
 Enter send   Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit                     ✓ pb-chat done
$ send-keys Escape ; send-keys M-1
   Bots 1                     │ ╭─ Activity · 2 rows ──────────────────────────────╮ ╭─ pb-chat ──────────────────────────────────────────╮
    P  pb-chat                │ │ Done 2                                           │ │ done · 17s ago · 21:38                             │
       Run ended 5s ago       │ │   ✓ pb-chat                               5s ago │ │ by michelkerkmeester                               │
```

### Turn 5 — 60 columns, then 40 columns

```
$ tmux resize-window -t bot075 -x 60 -y 24
pane: 60x24
 bots   1 Activity   2 Inbox   3 Routines   4 Chat
 ╭─ Activity · 2 rows ────────────────────────────────────╮
 │ Done 2                                                 │
 │   ✓ pb-chat                                    10s ago │
 │ ❯ ✓ pb-chat                                    22s ago │
 ╰────────────────────────────────────────────────────────╯
 Alt+1..4 tabs  ↑↓ select  / commands  ? help  Ctrl+D exit

$ send-keys d
 ╰────────────────────────────────────────────────────────╯
 d/Esc close   Ctrl+D exit

$ send-keys Escape ; tmux resize-window -t bot075 -x 40 -y 24
pane: 40x24
 1 Activity  2  3  4        read 6s ago
 ╭─ Activity · 2 rows ────────────────╮
 │ Done 2                             │
 │   ✓ pb-chat                14s ago │
 │ ❯ ✓ pb-chat                26s ago │
 ╰────────────────────────────────────╯
 Alt+1..4 tabs  ? help  Ctrl+D exit
```

At 40 columns the row still names `? help` and `Ctrl+D exit`, every pair is a whole label, and no cell holds half a word.

### Verdict: PASS

Status rows keep whole labels at 60 and at 40 columns, `d detail` binds at 60 (`d/Esc close   Ctrl+D exit`), and the Activity pane and its rows draw as the scenario names.

---

## 7. BOT-064 — every tab key reaches its tab and a drill returns to its row

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/tabs-and-navigation.md`
Behaviors mapped: "Parked run appears as needs-you and counts in Inbox", "Read label is per tab's own successful read".

### Setup and the parked item

```
$ .stage3/mkworld.sh .stage3/bot064/world $PWD
$ pb-chat (cli-codex, "Answer the chat.") ; pb-ask (cli-codex, STUB:decide + two STUB:option)
$ world/pbots enable pb-chat   -> enable pb-chat exit=0
$ world/pbots enable pb-ask    -> enable pb-ask exit=0
$ world/pbots chat pb-ask --message "Ask a question."
pb-ask › needs you: Ship the release notes now or wait for review? (item 20261210T203541Z-bbfc88a9)
exit=5
```

### The parked run on screen

```
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat                                  read 0s ago
   pb-ask · Ask a question. · 2 messages
   ▎ Ask a question.
     michelkerkmeester → pb-ask · now
   ● needs you: Ship the release notes now or wait for review? (item 20261210T203541Z-bbfc88a9)
     pb-ask · now
   ╭─ pb-ask ───────────────────────────────────────────────────────────────────────────────────╮
   │ ❯   Message pb-ask                                                                         │
   ╰────────────────────────────────────────────────────────────────────────────────────────────╯
     main  ·  2 messages  ·  Enter send  Ctrl+J new line  Esc leave            ● 1 waiting on you
 Enter send   Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit
```

`Alt+1`:

```
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat                                  read 3s ago
 ╭─ Activity · 1 needs you ─────────────────────╮ ╭─ pb-ask · 1 needs you ────────────────────────╮
 │ Needs you 1                                  │ │ Ship the release notes now or wait for        │
 │ ❯ ● pb-ask                           33s ago │ │ review?                                       │
 │     Ship the release notes now or wait for … │ │ Waiting for your answer · Alt+2 → inbox       │
 │                                              │ │ asked 33s ago · 21:35                         │
 ╰──────────────────────────────────────────────╯ ╰───────────────────────────────────────────────╯
 Enter answer   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

`Alt+2`:

```
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat                                  read 2s ago
 ╭─ Inbox · 1 needs you ────────────────────────╮ ╭─ pb-ask · Waiting for your answer ────────────╮
 │ Waiting for you 1                            │ │ Ship the release notes now or wait for        │
 │ ❯ ● Ship the release notes now or w… 37s ago │ │ review?                                       │
 │     pb-ask                                   │ │   1. ship now                                 │
 │                                              │ │   2. wait for review                          │
```

`Alt+3` → `│ No routine yet`; `Alt+4` → Chat at rest (`Alt+1..4 tabs   ↑↓ scroll   Enter type   …`).
`]`, `[`, `]` from Chat each moved the bar back to Activity, and `Enter` on the needs-you row drilled:

```
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat   from Activity                  read 1s ago
 ╭─ Inbox · 1 needs you ────────────────────────╮ ╭─ pb-ask · Waiting for your answer ────────────╮
 │ Waiting for you 1                            │ │ Ship the release notes now or wait for        │
 │   ● Ship the release notes now or w… 50s ago │ │ review?                                       │
  ────────────────────────────────────────────────────────────────────────────────────────────────
  Question  pb-ask · 50s ago

  Ship the release notes now or wait for review?

    1. ship now
    2. wait for review
    3. Deny
    4. Type an answer…

 ↑↓ move   1-9 pick   t type   n deny   Esc close   Enter pick   Ctrl+D exit
```

First `Esc`:

```
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat   from Activity                  read 4s ago
 ╭─ Inbox · 1 needs you ────────────────────────╮ ╭─ pb-ask · Waiting for your answer ────────────╮
 │ Waiting for you 1                            │ │ Ship the release notes now or wait for        │
 │ ❯ ● Ship the release notes now or w… 58s ago │ │ review?                                       │
 Enter open   Alt+1..4 tabs   Esc back   ↑↓ select   / commands   ? help   Ctrl+D exit
```

Second `Esc`:

```
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat                                  read 1s ago
 ╭─ Activity · 1 needs you ─────────────────────╮ ╭─ pb-ask · 1 needs you ────────────────────────╮
 │ Needs you 1                                  │ │ Ship the release notes now or wait for        │
 │ ❯ ● pb-ask                           59s ago │ │ review?                                       │
 Enter answer   Alt+1..4 tabs   ↑↓ select   / commands   ? help   Ctrl+D exit
```

`r`:

```
 bots   1 Activity   2 Inbox (1)   3 Routines   4 Chat                                  read 1s ago
```
`Ctrl+L` repainted the same frame (`Activity · 1 needs you`, `❯ ● pb-ask   1m ago`, same status bar).
`Alt+4`, `Enter`, `Answer after the review`, `Alt+2`, `Alt+4`:

```
   ● needs you: Ship the release notes now or wait for review? (item 20261210T203541Z-bbfc88a9)
     pb-ask · 1m ago
   ╭─ pb-ask ───────────────────────────────────────────────────────────────────────────────────╮
   │ ❯ Answer after the review                                                                  │
   ╰────────────────────────────────────────────────────────────────────────────────────────────╯
     main  ·  2 messages  ·  Enter send  Ctrl+J new line  Esc leave            ● 1 waiting on you
 Enter send   Ctrl+J new line   Esc leave   Ctrl+D exit
```

The draft survives `Alt+2` and the return to Chat, still typing (`Esc leave` on the bar).

```
$ send-keys C-d ; send-keys C-d
$ world/pbots inbox --json | node -e '<the block's reader>'
20261210T203541Z-bbfc88a9 | open | null
exit=0

$ env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT=.stage3/tests/state064 cargo test --locked \
    --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml \
    the_label_reads_the_shown_tabs_own_read
test components::header::tests::the_label_reads_the_shown_tabs_own_read ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 666 filtered out; finished in 0.00s
EXIT064=0
```

### Verdict: FAIL — behaviors hold, the scenario's expected park line is wrong

Both mapped behaviors hold: the parked run draws as `Activity · 1 needs you` with `❯ ● pb-ask` and counts `2 Inbox (1)`, and the read label comes from the shown tab's own read (`read 0s ago` after `r`; focused test ok, exit 0). The scenario's expected signals are wrong about the shipped text of the command its own block runs:

- **Exact step:** the park line in the command block, `pbots chat pb-ask --message "Ask a question."` versus "Expected signals: the park prints `bots: pb-ask run <run id> is waiting on a decision: item <item id>. See bots inbox.`".
- **Actual behaviour:** the `chat` verb prints its own line, `pb-ask › needs you: Ship the release notes now or wait for review? (item 20261210T203541Z-bbfc88a9)`, with `exit=5` (the `is waiting on a decision` line is what the `run` verb prints, `bots.cjs:3863`).
- **One-line fix:** In the Expected signals and Expected lists, replace the quoted `bots: pb-ask run <run id> is waiting on a decision: …` line with `pb-ask › needs you: Ship the release notes now or wait for review? (item <item id>)`, or change the block to `pbots run pb-ask` if the `run` line is what should be shown.

---

## 8. One chat conversation end to end

### 8a. Through `node .skilled/bin/bots.cjs chat`

```
$ .stage3/mkworld.sh .stage3/chate2e-cli/world $PWD ; pb-chat = cli-codex (fixture stub answers)
$ world/pbots enable pb-chat
enable exit=0

$ world/pbots chat pb-chat --message "first line to the bot"
· pb-chat · working…                                     (stderr)
[executor-audit] child stdout 10 bytes, not echoed        (stderr)
pb-chat › stub done
exit=0

$ world/pbots chat pb-chat --message "second line in the same conversation"
· pb-chat · working…                                     (stderr)
[executor-audit] child stdout 10 bytes, not echoed        (stderr)
pb-chat › stub done
exit=0

$ world/pbots chat pb-chat --transcript --json
{
  "version": 1,
  "conversationId": "pb-chat",
  "messages": [
    { "role": "human", "text": "first line to the bot",                  "by": "michelkerkmeester" },
    { "role": "bot",   "text": "stub done", "runId": "20261210T204151Z-f33f3d91" },
    { "role": "human", "text": "second line in the same conversation",   "by": "michelkerkmeester" },
    { "role": "bot",   "text": "stub done", "runId": "20261210T204153Z-c07d8d39" }
  ]
}
exit=0
```

### 8b. Through the terminal app's Chat tab

```
$ tmux new-session -d -s chatui -x 120 -y 40 ; send-keys "$W/pui" Enter
      │   pb-chat · 0 messages
      │   │ ❯   Message pb-chat                                                                                     │
 Enter send   Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit

$ send-keys "hello from the chat tab" ; send-keys Enter ; sleep 0.15
      │   pb-chat · 0 messages · working
 Enter queue   Ctrl+J new line   Esc stop   ? every key   Ctrl+D exit

$ sleep 4
      │   pb-chat · hello from the chat tab · 2 messages
      │     michelkerkmeester → pb-chat · now
      │
      │   ● stub done
      │     pb-chat · now
      │   ╭─ pb-chat ───────────────────────────────────────────────────────────────────────────────────────────────╮
      │   │ ❯   Message pb-chat                                                                                     │
      │   ╰─────────────────────────────────────────────────────────────────────────────────────────────────────────╯
      │     main  ·  2 messages  ·  Enter send  Ctrl+J new line  Esc leave
 Enter send   Ctrl+J new line   Esc leave   ? every key   Ctrl+D exit                                    ✓ pb-chat done

$ send-keys "second line in the chat tab" ; send-keys Enter ; sleep 4
      │   pb-chat · hello from the chat tab · 4 messages
      │   ▎ hello from the chat tab
      │     michelkerkmeester → pb-chat · now
      │   ● stub done
      │     pb-chat · now
      │   ▎ second line in the chat tab
      │     michelkerkmeester → pb-chat · now
      │   ● stub done
      │     pb-chat · now
      │     main  ·  4 messages  ·  Enter send  Ctrl+J new line  Esc leave

$ send-keys C-d ; sleep 0.6 ; send-keys C-d
$ world/pbots chat pb-chat --transcript --json | node -e '<count and last messages>'
count 4
human "hello from the chat tab"
bot "stub done"
human "second line in the chat tab"
bot "stub done"
exit=0
```

### Verdict: PASS (both channels)

Two sends and two replies in one conversation on each channel, replies read on screen and through the transcript read, and the files hold both exchanges in order.

---

## 9. Scenario text defects found

| Scenario | Step | Actual shipped behaviour | One-line fix |
|---|---|---|---|
| BOT-100 | Turn 4, "press `y` on the `pb-ask-a` prompt" after Turn 3b | the prompt is in typing mode with `half` (`typing · single-key shortcuts paused`), so `y` types a letter (`> halfy`) and the count stays `2 Inbox (2)` | clear the draft with `Backspace`, `Esc` and `Alt+N` to reopen the prompt on its shortcuts, then press `y` |
| BOT-089 | Turn 2, "At once press `Esc`, then `b`" | `Esc` while a send is out is `Esc stop`: the run ends (`⊘ stopped by you`) and `b` never opens the picker | wait for the notice row, then press `Esc`, `b`, `Down`, `Enter`, and drop the "SKIP if the failure landed before the switch" guard |
| BOT-089 | Turn 3, expected notice `bots: chat --message exited 1: partial output` | `bots: chat --message exited 1: rq-<id> quarantined: crash` | expect `bots: chat --message exited 1: <request-id> quarantined: <cause>` |
| BOT-089 | Turn 2, expected caption `pb-chat · 2 messages` | `pb-chat · hello side · 2 messages` (the pane title carries the conversation title) | expect `pb-chat · hello side · 2 messages` |
| BOT-064 | Expected signals, park line `bots: pb-ask run <run id> is waiting on a decision: …` for the block's `chat` command | the `chat` verb prints `pb-ask › needs you: <question> (item <item id>)` with `exit=5`; the `is waiting on a decision` line belongs to the `run` verb | quote the `chat` verb's line, or run `pbots run pb-ask` in the block |

---

## 10. Verdict table

| Scenario | Behavior | Verdict |
|---|---|---|
| BOT-199 (`terminal-screen/quarantine-cause-line.md`) | Quarantine cause line appears | PASS |
| BOT-100 (`terminal-screen/next-waiting-and-advance.md`) | An answer draft is kept per item | PASS |
| BOT-100 (`terminal-screen/next-waiting-and-advance.md`) | Terminal waiting count updates while an answer is pending | PASS |
| BOT-100 (`terminal-screen/next-waiting-and-advance.md`) | Scenario text at Turn 4 | FAIL — `y` types into the saved draft; fix in §9 |
| BOT-089 (`conversations/chat-failed-line-stays-with-its-conversation.md`) | The resend key is scoped to its conversation | PASS on the reachable path (draft and resend key stay off `side`, `Up` still recalls, both transcripts and the focused test clean) |
| BOT-089 (`conversations/chat-failed-line-stays-with-its-conversation.md`) | Scenario text at Turn 2 (keys), Turn 3 (notice), Turn 2 (caption) | FAIL — see §9 |
| BOT-085 (`conversations/chat-scroll-and-jump-to-bottom.md`) | PgUp and PgDn work while typing | PASS |
| BOT-067 (`terminal-screen/themes-and-theme-list.md`) | Alt+T opens the Theme list over Inbox and leaves Inbox active | PASS |
| BOT-075 (`terminal-screen/short-and-narrow-terminals.md`) | Narrow status row remains readable | PASS |
| BOT-064 (`terminal-screen/tabs-and-navigation.md`) | Parked run appears as needs-you and counts in Inbox | PASS |
| BOT-064 (`terminal-screen/tabs-and-navigation.md`) | Read label is per tab's own successful read | PASS |
| BOT-064 (`terminal-screen/tabs-and-navigation.md`) | Scenario text: expected park line for the block's `chat` command | FAIL — see §9 |
| Chat end to end (`bots.cjs chat`) | Send, read reply, send again in one conversation | PASS |
| Chat end to end (Chat tab) | Send, read reply, send again in one conversation | PASS |

Totals: 9 behavior rows PASS and 3 scenario-text rows FAIL; the two chat end-to-end channels PASS. The three FAILs are text defects in the scenario files, not shipped-behaviour failures — each of the behaviours those files target holds on the reachable path, and BOT-089 and BOT-064 each need one of the fixes in §9 before the file can be run as written.
