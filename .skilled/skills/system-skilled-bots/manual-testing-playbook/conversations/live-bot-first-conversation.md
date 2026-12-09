---
title: "BOT-087 -- The first live conversation through the screen"
description: "This scenario proves that a first chat send from the composer to a real model draws the working line with a counting elapsed label, lands one non-empty bot turn under the pane's title `pb-live · Reply with one short sentence: what is a terminal UI? · 2 mes…`, which carries the bot, the conversation's title and the count, cut where the 80 columns run out, and leaves a two message transcript and a dispatch receipt that names the route `llmgateway/glm-5.3-flash`."
version: 1.0.4.0
---

# BOT-087 -- The first live conversation through the screen

This document is the execution contract for `BOT-087`. It names the keys, the rows and the record it proves, and it gives one bash block an operator runs from a plain terminal.

---

## 1. OVERVIEW

The operator builds the release binary, makes a throwaway world holding one bot whose runtime is `cli-pi` with `model: glm-5.3-flash`, and opens the screen with a scratch state root pinned inside that world. The screen opens on the Chat tab with the bot chosen and the composer holding the keys, so the operator types `Reply with one short sentence: what is a terminal UI?` and presses `Enter` with no other key first. The call behind that send is a real model call, so the working line stands where the reply will land while it counts whole seconds. When the call returns, one bot turn lands under the operator's, the pane's title counts two messages, and the reads after exit hold the same two messages in the conversation file and the composed route in the dispatch receipt beside the run record.

Under the frame the send is one `bots chat pb-live --message -` run. That child writes `· pb-live · working…` on its stderr and the reply as `pb-live › <reply>` on its stdout, and the screen draws neither, because its own working line and its own turn carry both. The screen drops that progress line, and it keeps no line of the executor's own as the send's warning: a send's notice carries only the first line the bots CLI wrote itself, marked `bots: `, so a send that lands clean draws no notice row at all.

### Why This Matters

Every other chat scenario in this group answers from the shipped stub executor, which replies `stub done` inside one frame. That stub proves the rows and the count, and it cannot prove the working line, because the line stands for less than a tick. It also cannot prove that the bot reaches a model at all: a send that dies on a missing credential, a refused model id or an absent provider route draws a refusal that a stub never draws. The difference matters because the working line is the only row that tells a slow bot from a stuck screen, and an operator who cannot tell those apart either waits on a dead send or sends again over a live one. A real call also puts the evidence where it belongs: the conversation, the run record and the dispatch receipt are written under the root the world pins, and the receipt carries the selector the runtime composed, so the operator can read back which route answered without trusting the pane. That is the difference between a screen that answers and a screen that answers through the provider the bot named.

---

## 2. SCENARIO CONTRACT

- Objective: Prove a first chat send from the composer to a real model draws the working line with a counting elapsed label, lands one non-empty bot turn under the pane's title that counts two messages, and leaves a transcript of two messages plus the route `llmgateway/glm-5.3-flash` in the state the world holds, with no bots state written to the operator's real root.
- Real user request: `Talk to my bot for real from the screen, show me its answer, and show me the evidence that says which model it called.`
- Prompt: `Talk to my bot for real from the screen, show me its answer, and show me the evidence that says which model it called.`
- Expected execution process: build the binary, make the world with the live bot, run the three preconditions on the `pi` CLI, open the screen on the Chat tab with the composer holding the keys, type the question, press `Enter` once, watch the working line and then the reply land, leave with `Ctrl+D` twice, then read the transcript as JSON and the state of the world from the shell.
- Expected signals: the composer row `❯   Message pb-live` inside its rounded frame, under the pane's title `pb-live · 0 messages`. The pane's title `pb-live · 0 messages · working` and the working line `⠋ pb-live · working… <elapsed> · Esc to stop` while the call is out, with an elapsed count that grows. The operator's turn, then one bot turn opening on `●` with a non-empty first line and the facts line `  pb-live · now`, under the pane's title `pb-live · Reply with one short sentence: what is a terminal UI? · 2 mes…`, the bot, the title the list read takes from the question and the count, cut where the 80 columns run out. `Second Ctrl+D quits` on the first exit key. `exit=0` on the transcript read with two messages whose `"role"` values are `human` then `bot`. `exit=0` on both state listings, with the identity folder inside each, and one `llmgateway/glm-5.3-flash` line from the route search.
- Desired user-visible outcome: the operator watches a real model answer without the screen going quiet, then reads the same exchange in the saved conversation and the route the run used, with their own bots state untouched.
- Pass/fail: PASS if a non-empty bot reply lands in the pane with the pane's title counting two messages, the transcript read exits zero with two messages whose roles are `human` then `bot`, and the state under the world yields the route `llmgateway/glm-5.3-flash`. FAIL if no reply lands, the reply is empty, the pane's title or the transcript counts another number, the transcript holds another order or role, the route is absent from the world, or the conversation, record or receipt landed outside the world. The wording of the reply is not graded.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Talk to my bot for real from the screen, show me its answer, and show me the evidence that says which model it called.`

> **A real terminal only.** Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor.

> **A live model.** `pb-live` declares `runtime: {kind: cli-pi, model: glm-5.3-flash}`, and the cli-pi command builder maps that id to the provider `llmgateway` and composes the two segment selector `llmgateway/glm-5.3-flash`, so each send is one short model call to that route. The reply takes several seconds, which is what makes the working line readable, and the call needs network access. What the model answers is not graded beyond being non-empty.

> **Scratch state root.** `penv` pins `SKILLED_BOTS_STATE_ROOT` to `$W/state`, and `$W/checkout/bots/config.json` names `$W/state` and `$W/skilled`, so the conversation, the run record, the receipts and the run folder all land inside the world. `HOME` is left exactly as it is, because the child authenticates from the operator's own Pi config directory, which the runtime's env filter passes through. So a real login is used, and `pi` may write its own session files where it keeps them, while no bots state is read from or written to the operator's real root. The one argument outside the world is `--skilled-tree`, which only tells the screen where `bots.cjs` lives.

> **Preconditions.** Run these in the shell that will run the screen, and record each: `command -v pi` prints a path; `pi auth check --provider llmgateway` prints `ready`; and `pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'` prints `1`, so that provider's catalog carries the model this bot names. Judge the send itself by its output text and never by an exit code alone, because the cli-pi packet recorded the same unauthenticated dispatch exiting `0` on one run and `1` on another, and a run that prints `No API key found for the selected model` never reached a model.

> **The size matters.** Open the screen at 80 columns by 24 rows, which leaves 20 text rows in the pane, the terminal's rows less 4 for the tab strip, the status bar, the pane's caption row and one blank row. From 9 text rows the composer stands in its rounded frame, the top edge opening on `pb-live` at its left end. At 8 text rows or fewer, as at 92x12 and 24x8, it is one bare row with no frame. Under 24 columns or 8 rows the screen draws `Too small · Ctrl+D exit` alone, so the rows this scenario reads need the room.

### Commands

Run from the repository root in a POSIX shell. One block, three turns: the block builds the binary and the world once, opens the screen, then reads the transcript and the state once the screen has exited. The second block removes the world.

```bash
# 1. Build the binary once, then a throwaway world with one live chat bot.
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
UI="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-live" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-live\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {maxIterations: 1, maxDurationMinutes: 5, timeoutSeconds: 180}\n---\nYou are a test chat bot. Answer the chat message briefly. Do not run tools or edit files.\n' > "$W/checkout/bots/pb-live/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "live chat bot"
penv() { env SKILLED_BOTS_STATE_ROOT="$W/state" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
command -v pi; echo "exit=$?"
pi auth check --provider llmgateway; echo "exit=$?"
pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "exit=$?"
pbots enable pb-live >/dev/null 2>&1; echo "exit=$?"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
# 3. Read what the scenario changed: the two messages, then the state and the route the run used.
pbots chat pb-live --transcript --json; echo "exit=$?"
ls "$W/state"; echo "exit=$?"
ls "$W/skilled/.skilled/skills/.state/system-skilled-bots"; echo "exit=$?"
grep -rho 'llmgateway/glm-5.3-flash' "$W/state" | sort -u; echo "exit=$?"
```

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

### Turn 1 -- the screen opens on the chat with the composer holding the keys

- Action: in the shell where step 1 defined `pui`, run `pui`, and look at the Chat tab once the first reads have landed.
- Expected: the screen opens on the Chat tab, and the caption on the pane's first row reads `pb-live · 0 messages`, the chosen bot's id and the count of a conversation that holds no message. The tab strip above the body draws the brand and the four tabs, and no rule row sits under it.
- Expected: the welcome block stands inside the pane under its title while the transcript holds no turn, its send line reading `send to pb-live` under the key `type + Enter`, so the block names the send before the operator makes one.
- Expected: the composer's row, inside its rounded frame, reads `❯   Message pb-live`, the words a composer draws only while it holds the keys, and the frame's top edge opens `╭─ pb-live ─` at its left. Typing goes to `pb-live` with no key pressed first.

```text
pb-live · 0 messages

❯   Message pb-live
```

The welcome block stands between the two, so the block above quotes the caption that sits on the pane's first row and the composer row rather than four adjacent rows.

### Turn 2 -- the question goes out to the model and one answer lands

- Action: with the composer focused, type `Reply with one short sentence: what is a terminal UI?` and press `Enter` once, then watch the pane until the reply lands. The `?` at the end is a letter here, because `?` opens help only while the draft holds no text.
- Expected: while typing, the composer draws the draft as it was typed, `❯ Reply with one short sentence: what is a terminal UI?`, and the words `Message pb-live` give way to it, because those words say what the next key does and the draft is what it acts on.
- Expected: while the call is out, the pane's title reads `pb-live · 0 messages · working` and the transcript holds one row, the working line where the reply will land: `⠋ pb-live · working… <elapsed> · Esc to stop`. The title carries no middle field yet, because a conversation is titled by its first human line and the list read that brings that title has not run, so the bot and the count stand alone. The mark steps through `⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏` every 250 ms and the label counts whole seconds since the send, so a live call shows `0s`, then `1s`, `2s` and up. Record the largest count you see: a screen that reaches only `0s` never drew a second tick.
- Expected: the composer keeps the keys but draws no hint while the send is out, because `Enter` is unbound until the send returns.

```text
pb-live · 0 messages · working

⠋ pb-live · working… <elapsed> · Esc to stop
```

- Expected: when the call returns, the operator's turn draws first, opening on `▎` with the question as typed and the facts line `  <account> → pb-live · now` under it, where `<account>` is the operator's own account name and the age reads `now` because a turn under a minute old never counts seconds.
- Expected: one bot turn follows, opening on `●` with a non-empty text that answers the question in one or two sentences, and its facts line reads `  pb-live · now`, two leading columns then the bot and the age. A turn that opens on `✗` instead is a failed run, because a bot text beginning `failed: ` draws the failed mark.
- Expected: the caption on the pane's first row reads `pb-live · Reply with one short sentence: what is a terminal UI? · 2 mes…` once the re-read lands, so the count follows the conversation and not the pane. The question is this conversation's title, because the list read titles a conversation by its first human line and the pane draws that title between the bot and the count. The caption row holds 72 cells of title at 80 columns, so the caption ends on the pane's own `…` and the `2` in front of it is the count.

```text
pb-live · Reply with one short sentence: what is a terminal UI? · 2 mes…

▎ Reply with one short sentence: what is a terminal UI?
  <account> → pb-live · now

● <the model's one or two sentences>
  pb-live · now
```

- Expected: a body this short keeps its newest rows at the bottom of the transcript, so these rows stand just above the composer rather than at the top of the pane.
- Expected: the notice row, the row directly above the composer's top rule, stands empty. A landing send draws no line there: the progress line the child prints is dropped, the `[executor-audit] child stdout <N> bytes, not echoed` note the run writes on stderr is a diagnostic of a send that went through and is dropped too, and only a line the bots CLI wrote itself, which starts `bots: `, may stand on the row. Record whether the row stands empty, and record its exact words if it does not, because a line of the executor's own there is a failure of the send's notice path.

### Turn 3 -- the screen is left and the run is read back

- Action: press `Ctrl+D` twice, the second press while the exit hint stands, then run the reads of step 3 in the shell.
- Expected: the first `Ctrl+D` draws `Second Ctrl+D quits` on the status bar and the screen stays open, and the second closes the screen with the shell prompt back. The draft is empty after a landed send, so the hint is that short form rather than `Second Ctrl+D quits and drops the unsent draft to pb-live`.
- Expected: the transcript read prints one JSON object with `exit=0`, carrying `"version": 1`, `"conversationId": "pb-live"` and a `messages` array of two entries in the order they were appended.
- Expected: the first entry carries `"role": "human"`, a `"text"` equal to the question typed, the operator's own account name in `"by"` and `"runId": null`, because a human message belongs to no run. The second carries `"role": "bot"`, a non-empty `"text"`, `"by": "bot"` and a `"runId"` naming the run the message answered.
- Expected: `ls "$W/state"` prints `exit=0` with the identity folder `local%2Fbots-playbook` among the entries, so the conversation, the run record and the receipts sit under the root the world pinned.
- Expected: `ls "$W/skilled/.skilled/skills/.state/system-skilled-bots"` prints `exit=0` with the same identity folder, so the run folder landed in the skilled tree the world's config names and not in the checkout you ran from.
- Expected: the route search prints `exit=0` with the single line `llmgateway/glm-5.3-flash`, because `sort -u` folds the matches. The match lives in the dispatch receipt the runtime wrote beside the run record, in that receipt's `args`, which is where the composed selector is written. The run record's own `posture.model` names the bare `glm-5.3-flash` the bot declared, so a reader who opens only the record finds the bare id while the receipt carries the route.

### Expected

- The composer row `❯   Message pb-live` on the first landed frame, with the pane's title `pb-live · 0 messages` and the welcome send line naming `pb-live`.
- The pane's title `pb-live · 0 messages · working` and the working line `⠋ pb-live · working… <elapsed> · Esc to stop` for the frames the call is out, with an elapsed count that reaches past `0s`.
- The operator's turn, then one non-empty bot turn opening on `●` with the facts line `  pb-live · now`, under the pane's title `pb-live · Reply with one short sentence: what is a terminal UI? · 2 mes…`, the bot, the conversation's title and the count cut to the pane.
- The notice row standing empty after the landed send, with no line the executor wrote on it.
- `Second Ctrl+D quits` on the first press, the shell prompt after the second, and `exit=0` with two messages, `human` then `bot`, from the transcript read.
- `exit=0` from both state listings, with the identity folder `local%2Fbots-playbook` inside each, and one `llmgateway/glm-5.3-flash` line from the route search.

### Evidence

Copy the frame that catches the working line with its elapsed count and the working title, and note the largest count it reached. Copy the frame with both turns, the facts line `  pb-live · now` and the caption on the pane's first row `pb-live · Reply with one short sentence: what is a terminal UI? · 2 mes…`, and note whether the notice row stood empty. Copy the whole transcript object with `exit=0`, and note the account name the human message carries against the operator's own login and the run id the bot message carries. Copy the three precondition outputs. Copy both state listings and the route line with their exits, and name the receipt file the route was found in when you open it: the route sits in `args`, beside the read-only tool allowlist the run's `sandbox: read-only` adds.

### Pass / Fail

- **Pass**: the composer holds the keys on `pb-live`, the working line draws with an elapsed count that grows, a non-empty bot reply lands with the pane's title reading `pb-live · Reply with one short sentence: what is a terminal UI? · 2 mes…` and the notice row empty, the transcript read exits zero with two messages whose roles are `human` then `bot`, and the state under the world yields `llmgateway/glm-5.3-flash`.
- **Fail**: the send draws no turn, the reply is empty or missing, the working line never counts past `0s`, the pane's title counts another number, the facts line names another bot, the transcript holds another count, order or role, the route is absent from `$W/state`, or the conversation, record or receipt landed outside the world.
- **Skip**: only when there is no interactive terminal, when `cargo` is missing, when the release binary fails to build, when `pi` is not on `PATH`, when `pi auth check --provider llmgateway` does not print `ready`, when `pi --list-models glm-5.3-flash` lists no `llmgateway` row, or when the host has no network access, naming the missing piece as the blocker and the environment as the cause.

### Failure Triage

1. `error: manifest path ... does not exist`: the crate is missing. Read the crate table in the 020 terminal UX build spec before running any turn.
2. `cli-pi executor unavailable: command -v pi failed`: the child never started, because the `pi` binary is not on the `PATH` the send inherits. Run `command -v pi` in the same shell as the screen, then in a `penv` subshell, because `penv` sets no `PATH` of its own.
3. `No API key found for the selected model`: the child reached pi and pi had no credential for `llmgateway`. Read the run's own output text, never the exit code, then run `pi auth check --provider llmgateway` and log in again before the next send.
4. A refusal or a failed dispatch naming `cli-pi model ... is not in the enforced allowlist`, `executor-kind-not-allowed`, `posture-unhonorable` or `executor-config-invalid`: the bot's runtime or sandbox is refused before any model call. Read `$W/checkout/bots/pb-live/BOT.md` against the roster and the sandbox values the runtime accepts.
5. The caption on the pane's first row stays `pb-live · 0 messages` and no turn draws: the send was refused or it failed before the append. Read the notice row, then the transcript read in the shell, and read the run folder's state log under `$W/skilled/.skilled/skills/.state/system-skilled-bots/`.
6. The operator's turn draws and no reply follows it: the run failed or parked. Read the notice row, then the transcript, where a bot message beginning `failed: ` or `needs you: ` is the outcome the run wrote, and the record's `exit.reason` is the same fact.
7. The reply draws on `✗` instead of `●`: the stored bot text begins `failed: `, so the run failed and the text is that failure. Read the record's `exit.class` and the run's state log rather than sending again.
8. The notice row draws a line the executor wrote, such as `✗ [executor-audit] child stdout <N> bytes, not echoed` or pi's `Warning: No project session found with id '<id>'`, after a send that appended both messages: only the first line the bots CLI wrote itself, which starts `bots: `, may stand there, so an executor line is a failure of the send's notice path. Do not press `Enter` to send again, because the two messages are already there and the empty draft sends nothing. Report the row against the notice's warning path.
9. The reply lands and the route search prints nothing: the search read another root, which almost always means `W` is unset or was reset in a second shell. Re-run `echo "$W"` and the route search in the shell that built the world, then read `PI_MODEL_PROVIDERS` in the fan-out command builder, because a model with no provider mapping is refused before dispatch and a landed reply cannot come from a refused model.
10. The route is present and the run folder is missing from `$W/skilled/.skilled/skills/.state/system-skilled-bots`: the checkout's config did not name the world's skilled tree, so the run landed beside the checkout. Read the `skilledTree` key of `$W/checkout/bots/config.json`.
11. `bots: bot-unknown: pb-live`: the checkout does not define the bot the config read names. Read `$W/checkout/bots/pb-live/BOT.md` and the `exit=` of the enable step.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `conversations/live-bot-first-conversation.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/working_line.rs` | The working line a live call draws for as long as it runs, with the elapsed label in the line, and its test for `hello · working… 3s · Esc to stop` |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs` | The prompt row that names the bot the draft will go to, and stays blank while a send is out |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/pane_title.rs` | The pane title that names the bot, counts its messages and adds the working word, drawn on the pane's first row |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/turn.rs` | The two turn marks, the facts line under each turn and the `now` label a fresh turn carries |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/chat.rs` | The order the pane title, the transcript, the notice row and the composer draw in, with its tests for the title and the facts lines |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` | The send the screen runs, the progress line it drops and the warning it keeps |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/update/chat.rs` | The send, the empty draft that sends nothing and the read the landing issues |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/age.rs` | The elapsed count the working line names |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/state/chat.rs` | The notice row's key |
| `.skilled/bin/bots.cjs` | The chat verb, the progress line, the printed reply and the transcript read |
| `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs` | The cli-pi command, its model provider map and the selector it composes |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | The dispatch receipt, its `args` and the child stdout audit line |
| `.skilled/skills/system-skilled-bots/runtime/lib/state-root.ts` | The pinned state root, the identity folders and the run root |

The send the turns prove is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:152]. The message keys, with `runId: null` on a human message and `by: "bot"` on a bot message, are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:154]. The transcript envelope is [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/010-conversations/002-conversation-runtime-and-chat-verb/spec.md:157]. The spinner frames and the 250 ms tick are [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:114]. The selector the route is composed from is [SOURCE: .skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs:4394].

---

## 5. SOURCE METADATA

- Group: Conversations
- Playbook ID: BOT-087
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `conversations/live-bot-first-conversation.md`
