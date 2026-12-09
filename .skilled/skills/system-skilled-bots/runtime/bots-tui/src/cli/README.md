---
title: "bots-tui src/cli: the bots CLI client of the bots-ui screen"
description: "The one folder that runs the bots CLI: the program and the argv of every bots verb, the start, wait and kill of a read, the parse of a payload and the read and write calls."
trigger_phrases:
  - "bots-tui cli client"
  - "bots CLI child process reads and writes"
  - "argv, deadline and failure line of a bots call"
version: 1.0.1.0
---

# bots-tui src/cli: the bots CLI client of the bots-ui screen

---

## 1. OVERVIEW

`cli/` owns every child process the screen starts. A function here builds an argv, starts the bots CLI, waits for it under a deadline the program carries and turns what comes back into a payload, a warning or an error. No other module builds a bots-CLI `Command`, so the deadline, the quit flag and the failure line behave the same for a read, a write and a chat send.

`argv.rs` holds the program and the argv of every verb. `child.rs` starts, waits for and kills a child, `parse.rs` turns stdout and stderr into payloads, lines and refusal names, `read.rs` holds the reads and the merged refresh and `write.rs` holds the answers, the operator verbs, the conversation rename and the chat send. `mod.rs` declares the five modules and re-exports what the rest of the crate names.

The folder composes text and starts processes. It draws nothing and holds no state, so a caller passes the state's error types in and gets one back. A call reports the line a reader sees rather than a bare exit code, and a read returns the payload with the first stderr line as its warning.

The crate modules this folder may name are `ids`, `model`, `state` and the crate root, as the import table in `tests/architecture.rs` has it. `parse.rs` takes the wire shapes from `model` and the calls take `Surface`, `BotId` and `ItemId` from `ids` and the outcome types from `state`. `crate::CONTRACT` is the version every parse checks. The same table allows this module no `ratatui` path.

---

## 2. DIRECTORY TREE

```text
cli/
├── mod.rs      # declares the five modules and re-exports the calls
├── argv.rs     # the program and the argv of every verb
├── child.rs    # starts, waits for and kills a child
├── parse.rs    # stdout and stderr turned into payloads, lines and refusals
├── read.rs     # the read calls and the merged refresh
├── write.rs    # the answers, the operator verbs, the rename and the chat send
└── README.md
```

---

## 3. KEY FILES

| File | Key items |
|---|---|
| `mod.rs` | The five module declarations, the re-exports, `test_dir` with its `TestDir` guard, `test_program` |
| `argv.rs` | `Program`, `Program::production`, `read_argv`, `answer_argv`, `verb_argv`, `chat_transcript_argv`, `chat_transcript_in_argv`, `chat_list_argv`, `chat_rename_argv`, `chat_send_argv`, `chat_send_in_argv`, `verb`, `rerun_command` |
| `child.rs` | `Stop`, `ReadOutput`, `CHAT_SEND_COUNT`, `command`, `poll_step`, `wait_for`, `wait_with`, `read_output` |
| `parse.rs` | `parse_payload`, `parse_transcript`, `parse_transcript_as`, `parse_conversations`, `check_version_for`, `no_payload_for`, `exit_line`, `first_line`, `refusal_name`, `run_helper` |
| `read.rs` | `RefreshDocument`, `RefreshPart`, `read`, `read_refresh`, `chat_transcript`, `chat_transcript_in`, `chat_list` |
| `write.rs` | `answer`, `send_verb`, `send_verb_unbounded`, `rename`, `answer_detached`, `send_verb_detached`, `chat_send`, `chat_send_in`, `without_progress`, `cli_line` |

`mod.rs` holds no call of its own. It declares the five modules and re-exports the calls, and it re-exports `check_version_for`, `exit_line` and `no_payload_for` to the crate so a sibling module can compose the same line.

### The program and its argv

`Program` is what a call runs and how long it may run: `program`, the `leading` arguments that come before the verb, the `repo` passed as `--repo` on every call, `read_timeout` and `answer_timeout`. `Program::production` runs `node <skilled tree>/.skilled/bin/bots.cjs` with a 10 second read deadline and a 30 second write deadline.

Each argv builder starts from `leading`, adds the verb and its flags, passes `--repo` and ends the options with `--` before an id or a bot, so an id is never read as a flag. `read_argv` carries the verb of a surface. `answer_argv` carries `--scope` and adds `--expires` for a standing grant, because the runtime refuses a grant that names no length. The chat builders split by what the call reads: `--transcript`, `--transcript --conversation` and `--list` for a read, while a send passes `--message -` so the draft travels on stdin and never appears in a process table.

`verb` maps a surface to the word its call runs, and `rerun_command` turns the argv of a write into the line an operator would type: the program's own leading arguments are dropped, `bots` takes their place and every remaining word is quoted only when it has to be.

### One child

`command` builds the command every call starts from: stdin is null, so no call can wait on a terminal the screen already owns, and the environment is inherited unchanged, so the child reads the same variables the screen does.

`poll_step` backs the wait off from 10 to 25 and then to 50 milliseconds, because a read that lasts a few hundred milliseconds needs fewer checks while the first checks stay quick for a child that ends at once. `wait_for` polls the child so a deadline and the quit flag are both seen, and `wait_with` takes the sleep so a test sees each step. A round never sleeps past the deadline, so a kill lands within one step of it. A wait that fails kills the child and reports the no-code exit rather than leaking it. `Stop` says how a child stopped: the code it exited with, the deadline or the quit flag.

`read_output` is the one path every read takes, so a deadline, a quit and a killed process group behave the same for a refresh as for one surface. The child leads its own process group and the whole group is killed past the deadline, because a grandchild that still holds the pipes would keep the readers blocked. Two reader threads drain the pipes to the end inside one scope, so a payload larger than the pipe buffer cannot block the child while it writes, and the call returns once both have drained. Every failure line names the whole call.

### Parsing what came back

`parse_payload` reads one surface's stdout and rejects a document whose contract version is newer than this build reads. The chat surface is an error here, because a transcript is read for one bot. `parse_transcript`, `parse_transcript_as` and `parse_conversations` also refuse a document that names another conversation or another bot, so a stale reply never lands on the wrong pane.

`check_version_for` and `no_payload_for` compose the line a call reports when a document is too new or does not parse. `exit_line` composes a failure from the exit code and the first stderr line. `first_line` is the first non-blank line of a stream, which is the line a warning carries. `refusal_name` reads a kebab-case name out of a `bots: ` line and returns none for any other message, so a usage error is never mistaken for a refusal.

`run_helper` runs a tool outside the bots CLI, such as a clipboard tool or a link opener, with the input on its stdin when one is given, and it names the program in the error whether it was missing, failed to start or exited.

### Reads

`read` runs one surface under the read deadline. `read_refresh` sends one `inbox --with ...` call that answers every surface the caller names, with the inbox first, so a refresh costs one process rather than one per surface. A part that fails keeps its failure on its own surface and the other parts still land. A document that does not parse or a child that fails gives every surface the same error, because none of them was answered. A merged read that passes its deadline reads the inbox alone once, so a slow part never keeps the needs-you items off the inbox.

`chat_transcript`, `chat_transcript_in` and `chat_list` read the chat side through the same path and the same deadline, and each one parses its own document.

### Writes

`write_call` is the one path an answer and an operator verb share. The child is never killed: a kill could land between the item write and the print and turn a landed answer into a reported failure, so a write that passes its deadline or sees the quit flag reports that it may have landed and carries the command that re-runs it. `answer` waits with the program's write deadline, `send_verb` does the same for one operator verb and `send_verb_unbounded` waits with no deadline because a bot run lasts as long as its own bound.

`answer_detached` and `send_verb_detached` start a write with no pipes and never wait for it, so a write still completes when its overlay has closed and the quit path is not held open.

`chat_send` and `chat_send_in` carry their own shape. The child leads its own process group, so a signal to the screen's group does not stop the run. Its stdout is null because the reply is read from the transcript, and the draft goes to its stdin as one line before stdin closes. Its stderr goes to a temporary file, unique across processes and calls. The send opens a second, read-only handle on that file and unlinks the name before the child starts, so a quit that ends the process mid-send leaves no file behind and no pipe reader has to outlive the screen. The child writes through its own handle, and `read_whole` reads the stream from its start through the screen's handle, both while the run works and once the child exits. Exit 2 and exit 4 are the usage and refusal codes and become errors. Exit 5 means the run parked and appended a reply. Exit 6 means the line was saved and queued behind a bot busy with another run, so the CLI's own first stderr line comes back as the notice. Any other code returns its exit line as a warning. A run drains an executor whose own stderr the CLI echoes onto the same stream, so every one of those lines is taken from `cli_line` first and never from the executor's chatter.

`without_progress` drops the progress line the send prints before its reply and the executor's audit note, so neither becomes the warning the screen draws in the failure ink. The audit note is a diagnostic of a send that went through. `cli_line` then picks the first line the bots CLI wrote itself, which every one of its lines marks with a `bots: ` prefix, so the executor's own warnings on that stream never reach the notice row. A send whose CLI wrote no line at all falls back to the first line of any kind.

---

## 4. BOUNDARIES

| Boundary | Rule |
|---|---|
| Child processes | This is the only folder that builds a bots-CLI `Command`. `data.rs` starts `git ls-files` for the file picker and `external_editor.rs` starts the editor, while `clipboard.rs` and `app.rs` reach a tool outside the CLI through `run_helper`. |
| Threads | `read_output` starts one reader thread per pipe inside a scope, so both drains finish before the read returns. `write_call` starts its stderr reader as a plain thread, so a write can return while its child still runs. `write.rs` holds the only two detached writes, and neither waits. |
| Deadlines | One read deadline and one write deadline live on `Program`, and every call takes its bound from there. A write given no deadline never times out and stops only at the quit flag. |
| Killed versus left running | A read past its deadline or at quit is killed with its process group. A write is left running and reports that it may have landed, because the item may already be written. |
| Cancellation | Every call reads one `&AtomicBool` the screen sets at quit. A read that sees it reports `FailKind::Cancelled`, and a write reports the left-running line. |
| Payload shapes | The only `Deserialize` in the folder is the refresh document it reads itself. The wire shapes come from `model`, and the version every payload carries is checked against `crate::CONTRACT`. |
| Imports | The crate modules this folder may name are `ids`, `model`, `state` and `lib`, as the import table in `tests/architecture.rs` has it. It names no ratatui path. |

Under `#[cfg(test)]`, `mod.rs` also holds `test_dir` and `test_program`: a fresh temporary folder, held by a `TestDir` guard that removes it when the test drops it, and a `Program` pointed at the fixture script under `tests/fixtures/`, with its log path and its scenario. A test therefore runs a scripted child, reads the argv the fixture logged and never touches a live state root.

---

## 5. VALIDATION

Run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --lib
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test architecture
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test cli_client
```

The first command runs the test body in `mod.rs` with the rest of the crate's unit tests, the fixture child included. The second runs the import table this folder must keep. The third checks the argv a read and an answer build and a failed call's stderr line. Expected result: each target prints a `test result: ok` line and cargo exits 0.

---

## 6. RELATED

- [`../README.md`](../README.md) the modules of the bots-ui binary
- [`../../README.md`](../../README.md) the crate: build, run, keys and exit codes
- [`../../tests/README.md`](../../tests/README.md) the integration tests and the fake bots CLI they run
- [the module layout design](../../../../../../../specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md) the design document for the module layout
