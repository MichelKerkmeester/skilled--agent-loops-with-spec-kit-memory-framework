---
title: "bots-tui tests/fixtures: the fake bots CLI and its payloads"
description: "The bash stand-in the answer flow, chat, cli client, end-to-end and pty smoke tests run in place of the real bots CLI, and the canned JSON payloads it prints."
trigger_phrases:
  - "bots-tui fake bots CLI"
  - "bots-tui test payloads"
version: 1.0.0.0
---

# bots-tui tests/fixtures: the fake bots CLI and its payloads

---

## 1. OVERVIEW

`fixtures/` holds the program the `answer_flow`, `chat`, `cli_client`, `end_to_end` and `pty_smoke` targets run in place of the real bots CLI, and the JSON payloads that program prints. The `panes` and `render_keys` targets draw from built states and never run it. `bots` is a bash script. It reads no index, opens no state folder and starts no schedule, so a test drives the screen through every read and every answer with no runtime behind it.

The folder sits under `tests/`, beside `common/`. `common/fixture.rs` names the script in its `FIXTURE` constant and builds a `Program` that runs it through `bash`. `pty_smoke.rs` names the same path in a constant of its own. The payloads are read directly as well, through `include_str!` in `panes/support.rs` and by path in `chat/support.rs`, so a frame test parses the same bytes the fake CLI prints.

---

## 2. DIRECTORY TREE

```text
fixtures/
├── bots                       # the fake bots CLI, a bash script the CLI-driven targets run
└── payloads/                  # the canned JSON payloads the script prints and the frame tests parse
```

---

## 3. THE FAKE CLI

The usage line is the script's own:

```text
bash bots [--fixture-log FILE] [--fixture-scenario NAME] VERB [ARGS...]
```

Both flags are read before the verb and only before it. The loop stops at the first argument that is neither flag, so a flag written after the verb reaches the verb as an argument. `--fixture-scenario` defaults to `ok`.

`--fixture-log FILE` makes the script record the call. It appends the remaining arguments as one line before anything can fail or stall, so a test still sees what was asked for. A scenario that holds or fails adds its own lines to the same file:

| Line | Written when |
|---|---|
| `<verb> <args>` | Every call, first. |
| `fixture-fds stdout=open stderr=open` | `hold-answer` or `slow-hold-answer` on `answer`, before the wait. Each field reads `open` or `null`. |
| `fixture-answer-started` | The same scenarios, before the wait. |
| `fixture-answer-done` | The same scenarios, once `release-answer` exists beside the log or after 10 s. |
| `fixture-read-held` | `slow-hold-answer` on a read while `hold-reads` exists beside the log, before it waits. |
| `fixture-chat-pgid <pgid> <pid>` | `chat --message`, before the stdin read. |
| `fixture-chat-fds stdout=open` | `chat --message`, before the stdin read. The field reads `open` or `null`. |
| `fixture-chat-stdin <text>` | `chat --message`, after the stdin read. |
| `fixture-chat-done` | `chat-slow` on `chat --message`, after the reply is appended. |

The fd lines test `/dev/fd/1` and `/dev/fd/2` against `/dev/null` on the descriptor itself, never inside a command substitution, which would make stdout a pipe of its own. Each probe tries up to five times and reads `null` from any try that matches: on macOS a stat of `/dev/fd/N` fails now and then while another process stats the same N, and `-ef` reads that failed stat as "not the same file". A false `null` would need the same device and inode, so the retry cannot hide an open descriptor.

A `chat --message` send also appends to `chat-appended.jsonl`, in the folder that holds the log. Each send writes a human message and the bot reply, both with `schemaVersion` 1 and an id built from the line count. A later `chat --transcript` call reads that file back. It takes `chat-transcript.json` minus its closing bracket lines, splices the appended lines in as array entries and closes the array, so a test sees what it sent on the next call. With no log there is no append file, and the transcript is the payload unchanged.

An `inbox` read that carries `--with` answers the refresh document instead of the inbox payload. It runs itself once per part, the inbox part first and then one part per named verb, each without the log, so the call is logged once. Each part holds the exit code, stdout and stderr that verb's own `--json` call would give, with every string JSON-escaped.

---

## 4. SCENARIOS

`--fixture-scenario` picks one behaviour. Any name the header does not list answers normally.

| Scenario | What it does |
|---|---|
| `ok` | Answers normally. This is the default. |
| `slow` | Sleeps two seconds, then answers normally. |
| `hold-answer` | On `answer`, logs how its stdout and stderr are open, waits until `release-answer` exists beside the log, at most 10 s, then answers. |
| `slow-hold-answer` | The `answer` verb holds as in `hold-answer`. Every other verb waits while `hold-reads` exists beside the log, at most 10 s, then answers as `ok`. |
| `fail-VERB` | Exits 1 with `bots: index locked` for that one verb. |
| `refuse-REASON` | Exits 4 with `bots: REASON` when the verb is `answer`. |
| `empty` | The read verbs print empty payloads. |
| `warn` | `inbox` prints its payload plus a did-not-read warning on stderr. |
| `refresh-garbage` | `inbox --with` prints `not json` instead of the document. |
| `chat-empty` | `chat --transcript` prints the empty transcript. |
| `chat-refuse-REASON` | `chat --message` exits 4 with `bots: REASON`. |
| `chat-usage` | `chat --message` exits 2 with an empty-message error. |
| `chat-sleep` | `chat --message` sleeps a minute, then answers. |
| `chat-slow` | `chat --message` sleeps two seconds, then answers. |
| `chat-park` | `chat --message` appends a needs-you reply and exits 5. |
| `chat-fail` | `chat --message` appends a failed reply and exits 1. |
| `chat-child-stderr` | `chat --message` answers 0 after two `Warning:` lines an executor writes. |
| `chat-child-stderr-then-cli` | The same two lines, then a `bots: warning:` line the CLI writes itself, and answer 0. |
| `chat-child-stderr-then-fail` | The same two lines and the same CLI line, then append a failed reply and exit 1. |
| `chat-child-stderr-only-fail` | The same two lines alone, then append a failed reply and exit 1. |

`fail-VERB` and `refuse-REASON` match by prefix, so `fail-status` and `refuse-not-approved` are the forms a test passes.

---

## 5. VERBS

`ok_answer` is the last function the script reaches, and it is the only place a read verb is answered from a payload file under `ok`. The `empty` and `warn` scenarios answer reads before it.

| Verb | What it gives |
|---|---|
| `status` | `payloads/status.json` |
| `activity` | `payloads/activity.json` |
| `inbox` | `payloads/inbox.json` |
| `inbox --with <names>` | The refresh document: the `inbox` part first, then one part per named verb, each the answer that verb's own `--json` call would give |
| `routines` | `payloads/routines.json` |
| `answer` | `bots: answered` on stdout, exit 0 |
| `chat --transcript` | `payloads/chat-empty.json` under `empty` or `chat-empty`, else `payloads/chat-transcript.json` with the appended lines spliced in |
| `chat --message` | Reads one line from stdin. `chat-refuse-*` exits 4 and `chat-usage` exits 2 before anything is appended. Every other scenario appends the human message and the reply to `chat-appended.jsonl`, then exits with the scenario's code |
| anything else | `bots: unknown verb: <verb>` on stderr, exit 2 |

The `empty` scenario answers the read verbs before `ok_answer` runs, from a payload written inline rather than read from a file. The `warn` scenario answers `inbox` from `payloads/inbox.json` plus one stderr line.

`chat --message` exits 0 on a plain reply, 5 on `chat-park`, 1 on `chat-fail`, 4 on `chat-refuse-REASON` and 2 on `chat-usage`. The reply text is `fixture reply` unless the scenario sets another. The `chat-child-stderr` scenarios stand an executor's own stderr after the progress line, where a real send echoes it, so a test reads a warning stream that holds both speakers.

---

## 6. VALIDATION

The fixtures have no check of their own. The crate's tests are the check, and they run from the repository root.

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml
```

Expected result: every target prints a `test result: ok` line and cargo exits 0.

---

## 7. RELATED

- [`../README.md`](../README.md) the crate integration tests
- [`payloads/README.md`](payloads/README.md) the sample payloads the fake CLI prints
- [`../common/README.md`](../common/README.md) the helper that names the fake CLI path
