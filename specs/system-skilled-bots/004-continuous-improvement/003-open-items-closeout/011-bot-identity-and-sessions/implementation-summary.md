---
title: "Implementation Summary"
description: "Chat sessions now carry titles you can rename, a bot can carry a unique alias it is shown and addressed by, and a per-bot AGENTS.md shapes every run and chat. This is the runtime half; it names the payload fields and the rename verb the crate half draws."
trigger_phrases:
  - "bot identity and sessions implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/011-bot-identity-and-sessions"
    last_updated_at: "2026-12-06T10:00:00Z"
    last_updated_by: "crate-half"
    recent_action: "Closed the crate review r2 findings and AC-016"
    next_safe_action: "Coordinator merges both halves and resolves P2-6"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-011-bot-identity-and-sessions"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 011-bot-identity-and-sessions |
| **Completed** | 2026-12-06: the runtime half, the crate half and both review rounds; the P2-6 guide line is the coordinator's at merge |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Your chat sessions now read by what they were about: `bots chat <bot> --list` shows each conversation's first message as its title, and `--rename` gives it the name you choose. A bot can carry an `alias` you address it by and read in every reply, and a `bots/<id>/AGENTS.md` beside its `BOT.md` sets its personality for every run and chat.

### Phase 11: bot-identity-and-sessions

A title costs nothing to keep: it is worked out from the first human message each time a conversation is read, cut at a word to 60 characters, and dropped when that message holds a stored secret. Only your rename writes anything, a small file beside the conversation that a reset, delete or prune removes with it. The conversation file itself never changes for a title.

An alias is a second name with the id's characters. An id always wins when an address is read, so an alias can never take another bot's messages, and the checker refuses one two bots share or one equal to an id. Records, memory and approvals stay keyed by the id, so changing an alias orphans nothing.

`AGENTS.md` sits just before the body in every freshly composed prompt, after the memory, so the task stays last and closest to the model. It is capped at 8,192 bytes, passes the body's secret check, and is covered by the definition approval: if a run edits it, the next unattended run refuses `definition-drifted` until you approve the change.

### The Terminal Screen (Crate Half)

The screen now calls a bot what you call it. Wherever it names a bot, the bots column and its tiles, the Activity, Inbox and Routines rows, a reply's line, the welcome block, the ask row, the message line, the pane title and the notices, it draws the alias, and the id stays one look away as `<alias> (<id>)` in the picker, the detail heads and the Chat fields. A compact tile is the shortest unique part of the name you see, so `helper` and `hal` read `HE` and `HA`.

The Chat pane's title names the conversation, `helper · Standup notes · 2 messages`, and the picker lists a named conversation by its title. A title is cleaned again before it draws, so an escape or a direction override in a hand-edited title shows as plain text, and a long or wide one is cut to the pane. `t` opens a rename prompt above the message line; `Enter` runs the CLI's `--rename` and the pane follows, `Esc` runs nothing, and a refusal shows its reason on the notice row. Typing `@` and a letter lists the bots' aliases and ids ahead of the files.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `runtime/lib/conversation.ts` | Modified | Titles (`autoTitle`, `readTitle`, `conversationTitle`, `renameConversation`), title on list and search, title removed with its conversation; `resolveBotAddress`, `addressedBot`, `botAliases`, `botDisplayName` |
| `runtime/lib/definition.ts` | Modified | The `alias` key (`alias-invalid`), `readAgentsFile` with `AGENTS_MD_MAX_BYTES` |
| `runtime/lib/dispatch.ts` | Modified | `agentsHeader` and the `agents` block before the body in `buildBotPrompt` |
| `runtime/lib/runner.ts` | Modified | Reads `AGENTS.md`, refuses on its reasons, scans it for secrets, passes it to the prompt |
| `runtime/lib/run-context.ts` | Modified | `agents-md-too-large` and `agents-md-unreadable`, class `author` |
| `runtime/lib/approval.ts` | Modified | `agentsDigest` written on approval and compared on every unattended run |
| `runtime/lib/status.ts` | Modified | `alias` on bot rows, `aliases` on the checkout scope |
| `runtime/lib/channel-{telegram,slack,signal,whatsapp}.ts` | Modified | `@<alias>` resolved to the id after the roster gate, then stored and queued under the id |
| `runtime/lib/channel-terminal.ts` | Modified | The reply shows the alias |
| `.skilled/bin/bots.cjs` | Modified | `--rename`, title column, search label, list JSON fields, positional alias, alias in the reply head, notices, loop prompt and banner |
| `scripts/bot-check.cjs` | Modified | `duplicate-alias`, `alias-id-clash`, `PASS: alias`, the `agents-md` findings |
| `runtime/tests/bot-identity.vitest.ts` | Created | 15 tests: titles, rename, alias, checker, status, `AGENTS.md` |
| `runtime/tests/channel-transports.vitest.ts` | Modified | `@<alias>` on all four network transports |
| `runtime/tests/{status,conversation,cli-chat,definition,channel-conformance}.vitest.ts` | Modified | Brought to the new fields; the conformance test reads `addressedBot(` after the roster gate |
| `USER-GUIDE.md`, `ARCHITECTURE.md`, `runtime/lib/README.md` | Modified | Titles, rename, alias, `AGENTS.md`, the key list now 21 |
| `feature-catalog/conversations/bot-identity-and-titles.md` | Created | The catalog entry, with the root entry and two related entries updated |
| `skilled-bot-creation/references/bot-definition.md`, `skilled-bot-creation/README.md`, `assets/bot-template.txt` | Modified | The `alias` key and the `AGENTS.md` file |
| `manual-testing-playbook/bot-identity/*.md` (8) and the root playbook | Created / Modified | BOT-160 to BOT-167 |

All paths above are under `.skilled/skills/system-skilled-bots/` except `.skilled/bin/bots.cjs`.

The crate half, under `.skilled/skills/system-skilled-bots/runtime/bots-tui/`:

| File | Action | Purpose |
|------|--------|---------|
| `src/state/identity.rs` | Created | `trusted_aliases`, `rebuild_aliases` (the map on `State::aliases`), `bot_alias`, `bot_name`, `bot_name_with_id`, `conversation_title`, `shown_title`, `RenamePrompt` |
| `src/model.rs` | Modified | `alias` on status rows and list payloads, `aliases` on the checkout, `title` and `titleSource` on list entries |
| `src/text/mod.rs` | Modified | `title_line` and `TITLE_MAX_CHARS` |
| `src/state/{mod,messages,status,chat}.rs` | Modified | The rename effect and reply, `Source::Rename`, the at-sign bot rows, the quiet once-per-message list read |
| `src/update/{mod,chat}.rs` | Modified | `open_rename`, `rename_key`, `on_renamed`, `list_owed_conversations` |
| `src/keys/{mod,chat}.rs`, `src/keys/tests.rs` | Modified | The `t title` row |
| `src/cli/{argv,write,mod}.rs`, `src/data.rs`, `src/app.rs` | Modified | `chat_rename_argv`, `rename`, `Job::Rename`, the alias in the desktop notices |
| `src/components/*.rs`, `src/screens/{chat,inbox,routines}.rs`, `src/layout/{chat,overlay}.rs` | Modified | Every site that names a bot, the pane title, the picker rows, the prompt row and the notice row |
| `tests/chat/identity.rs` | Created | 29 cases |
| `tests/fixtures/payloads/chat-list.json`, the goldens, `design/chat-mockups.md` and its packet copy | Modified | The additive fields and the `t title` label |
| `README.md` and the module READMEs, `USER-GUIDE.md` section 6, `skilled-bot-status/references/terminal-screen.md`, two catalog entries, four playbook pages that quote the status bar | Modified | The alias, the title, the `t` key and the at-sign rows |
| `manual-testing-playbook/bot-identity/screen-*.md` (10) and the root playbook | Created / Modified | BOT-170 to BOT-179 |

### Payload Contract For The Crate Half

Every change is additive: the crate's serde structs ignore unknown fields, so no crate fixture changes for the runtime half, and the transcript is unchanged.

| Surface | Exact shape |
|---------|-------------|
| `bots chat <bot> --list --json` | `{"version": 1, "botId": string, "alias": string \| null, "conversations": [{"conversationId": string, "lastMessageAt": string, "title": string \| null, "titleSource": "operator" \| "auto" \| null}]}` |
| `bots chat <bot> --search <text> --json` | `{"version": 1, "botId": string, "query": string, "hits": [{"conversationId": string, "title": string \| null, "message": <message record>}]}`; only `title` on each hit is new |
| `bots status --json` bot row | gains `"alias": string \| null` |
| `bots status --json` checkout scope | gains `"aliases": {"<botId>": "<alias>"}`, only bots that carry one |
| `bots chat <bot> --transcript --json` | unchanged: `{"version", "conversationId", "messages"}`, pinned by the contract golden |
| Text list line | `<conversationId>  <channel>  <lastMessageAt>  <title>`; the title column is absent when the title is null |
| Rename too long | `title-too-long` with detail `<n> of 80 characters` or `<n> of 320 code units` |
| Text search line | `<conversationId> [<title>]  <at>  <role>  <excerpt>`; ` [<title>]` is absent when the title is null |
| Withheld titles | When the vault cannot be read, `--list` and `--search` exit 0 with every `title` and `titleSource` null and print `bots: titles withheld: the secret vault could not be read (<reason>)` on stderr |

The rename verb is `bots chat --rename <title> [--conversation <id>] --repo <checkout> -- <bot>`. It prints `renamed <id>: <title>` and exits 0. An empty title exits 2 with usage; `title-too-long` (over 80 characters), `title-secret` and `conversation-missing` print `bots: <reason>: <detail>` and exit 4. A rename is refused inside a bot run. Without `--conversation` it renames the bot's own CLI conversation, named after the bot id. `<bot>` may be an alias.
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The four ADRs came first and were checked against the code. Each behaviour then got a test that failed (`evidence/red/bot-identity-red.txt`, 15 failed; `evidence/red/channel-alias-red.txt`, 4 failed) before its change made it pass. The first full suite run caught one more case: a conformance test pins that each network transport reads the address only after the roster gate, and the alias lookup had moved ahead of it, so it now runs after the gate through `addressedBot`. BOT-160 to BOT-167 were then run by `pi-worker.sh` DeepSeek workers, eight at a time, on the stub and on pi GLM 5.3 Flash. Three first runs were judged against scenario text that was wrong, and each was fixed and run again (`evidence/scenario-runs.md`). The gate ran under `suite-lock.sh` (`evidence/gates.txt`).

### Review r1

Review r1 returned REVISE with one P1 and six P2. Each behaviour fix got a test that failed first (`evidence/r1/red-identity.txt`, 5 failed) and passes after (`evidence/r1/green-identity.txt`, 20 passed).

- **P1-1:** the chat loop's opening line derived its title with an empty secret map, so a first message holding a value stored later showed in the banner. The line is now built by `chatOpeningLine`, which checks the title through `titleSecrets`, the same values the list uses.
- **P2-1:** a folder, link or unreadable `AGENTS.md` made the approval throw `EISDIR`. `agentsDigest` now records such a path as `unreadable`, so drift still fires and the run refuses `agents-md-unreadable`.
- **P2-2:** title cuts and the rename length now count user-perceived characters (`Intl.Segmenter`), so a cut never splits a surrogate pair or an emoji sequence.
- **P2-3:** titles drop format characters (`\p{Cf}`: bidi overrides and isolates, direction marks, zero-width space, byte-order mark) but keep the zero-width joiner and non-joiner. The stored message is unchanged.
- **P2-4:** `--list` and `--search` no longer refuse when the vault cannot be read. They answer with every title withheld and print `bots: titles withheld: the secret vault could not be read (<reason>)` on stderr.
- **P2-5:** `bot-definition.md` now says the runtime never writes `AGENTS.md` but a run with write access could, which is why the approval covers it. The ARCHITECTURE pointers on the title and alias lines point at the declarations, and the `conversation.ts` declaration pointers my alias functions shifted were moved with them.
- **P2-6:** a behavioural test on all four network transports: an actor the roster does not name sends `@<alias>`, nothing is queued and the chat hears the roster reply. Disabling the Telegram gate makes it fail (`evidence/r1/roster-alias-mutation.txt`).

BOT-162 now also checks the chat loop's opening line, through `script` so the loop has a terminal, and a list with a broken vault. BOT-162 and BOT-167 were rerun on the stub and on pi; all four runs PASS.

### Review r2

Review r2 passed with three P2 findings and one optional hardening, all done, each behaviour red first (`evidence/r2/red-titles.txt`, 3 failed) and green after (`evidence/r2/green-titles.txt`, 23 passed).

- **N1:** a title and a rename are scanned both as typed and with format characters dropped, so a stored value split by a zero-width space or a soft hyphen can no longer reassemble in a title.
- **N2:** a derived title holds at most 240 UTF-16 code units and a rename at most 320 (`TITLE_MAX_UNITS`, `RENAME_MAX_UNITS`), beside the character counts. A character too long to fit keeps the code points that fit, so a cut still never splits a surrogate pair. A stored title reads back within 320.
- **N3:** the chat loop's comment is back above `chatLoop`, and `chatOpeningLine` has its own.
- **Hardening:** an operator title is checked again each time it is shown and hidden once it holds a value stored since the rename.

No behaviour BOT-162 checks changed, so no scenario was rerun.

### Dash-leading titles

The crate half found that a title starting with `-` could not be set: the screen passes the title as one argument, and the CLI parser refused it with `option --rename needs a value`, because `rename` was not a free-text option. It now is, the way `--message` and `--search` are, so `--rename "-draft notes"` sets the title as typed, while a `--rename` with no value or followed by another of the CLI's flags still exits 2. Red first (`evidence/r3/red-rename-dash.txt`, 1 failed), green after (`evidence/r3/green-rename-dash.txt`, 43 passed). The USER-GUIDE and the feature catalog say a title may start with `-`, and BOT-160 gained the dash-leading rename and the no-value refusal; it was rerun on the stub and on pi, both PASS.

### Crate Review r1

The crate half's review r1 returned REVISE with one P0, one P1 and seven P2. Each behaviour fix got a test that failed first (`evidence/red/crate-r1-red.txt`, 10 failed) and passes after.

- **P0-1:** with `--mouse`, a bots-column click while the rename prompt was open moved the chat to another bot, and `Enter` then renamed the first bot's conversation. The prompt now closes whenever the bot or conversation on screen changes by any path, a click cannot reach a bot row while it is open, and an `Enter` whose prompt no longer matches the conversation shown renames nothing.
- **P1-1:** an alias equal to any listed bot's id, or carried by two listed bots, is no longer drawn or offered; each bot reads by its id, as the CLI resolves an id first.
- **P2-1:** a paste fills the rename prompt as one line, line breaks and tabs becoming one space and other control characters dropped.
- **P2-2:** the prompt row keeps the end of the typed text and its caret in view at any width, and drops its key words first.
- **P2-3:** the picker cuts a long title before ` (<id>)`, so the name `--conversation` takes stays whole.
- **P2-4:** a list read the operator asks for clears the quiet flag even when a quiet title read is already out.
- **P2-5:** kept as built, by coordinator ruling: bot rows lead the at-sign list only when the typed prefix matches a bot name, otherwise the files come first as before. Recorded in ADR-005; no code change.
- **P2-6:** by coordinator ruling, every write confirmation names both: the grant row and grant question read `from <alias> (<id>)`, and the confirm line reads `Send bots <verb> to <alias> (<id>)?`, keeping `Send bots <verb> -- <id>?` for a bot with no alias. ADR-005 says so.
- **P2-7:** the ruling id is gone from the test comment, and `title_line` counts kept characters in one pass.

BOT-171 gained a confirm-line turn and BOT-175 a paste turn and a `--mouse` click turn. Both were rerun on the stub and on pi; all four final runs PASS. The first pi run of BOT-171 failed on timing only, so its bot now writes a longer answer.

### Crate Review r2

The crate half's review r2 passed with no P0, no P1 and six P2. Four were fixed in `116f91906a2`, one was measured and then fixed in `6cf70587c1d` by coordinator ruling, and one is the coordinator's at merge.

- **P2-1:** the identity tests' last section is named `RENAME SAFETY AND ALIAS TRUST` and its ten cases drop the review-round label (`id_r1_*` became `id_*`). Only the captured raw output `evidence/red/crate-r1-red.txt` names the old cases, and it stays as captured.
- **P2-2:** the shared-alias case expects the at-sign list to open, so its `@ace` check always runs. It passes, so the list does open.
- **P2-3:** `chat_search_line` returns the prompt's own `rename_line` at unbounded width while the rename prompt is open. It only counts the row, so the old 48-cell text is never built.
- **P2-5:** the screen keeps the quiet ten-second pace unless a read fails, a read brings new rows, or a key, paste or write lands, and the fixture minute has none of those (8 calls logged). The budget is now 11 at the quiet pace, and a pace set back to five seconds fails at 13 (`evidence/r2-crate-quiet-pace-mutation.txt`). The quit and the folder removal run before the count is judged.
- **P2-4:** measured first with a throwaway release bench, not committed: at 200 aliased bots a 120x40 chat frame took 12.0 ms, against 0.85 ms with no aliases, so about 11 ms was alias work. By coordinator ruling the trusted aliases are now built once per read into `State::aliases`, after the status rows are final, and `bot_alias` is one lookup. The same frame now takes 0.84 ms. A new case failed first (`evidence/red/crate-r2-alias-map-red.txt`) and the existing alias tests are unchanged.
- **P2-6:** resolved at the merge: the USER-GUIDE Chat tab paragraph now says a title may start with `-`, and the version line takes one bump above both lanes.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| A title is derived on read and only a rename writes a file (ADR-001) | Nothing to migrate, the conversation stays append-only, and a title can never go stale against its first message |
| The transcript envelope keeps its keys (ADR-001) | A closed packet's contract golden pins them; the list carries the title instead |
| An id always wins over an alias, and records stay keyed by the id (ADR-002) | An alias can never take another bot's messages, and renaming one orphans no history |
| The key set is 21, not the "17 to 18" the brief named (ADR-002) | The code already held 20 keys; the docs' 17 was stale, so every list now matches the code |
| `AGENTS.md` sits after the memory and just before the body, inside the definition approval (ADR-003) | The task stays last, and a run that edits its own personality is held until the operator approves it |
| Memory gets no new work (ADR-004) | Each bot already reads its own memory file and the shared one |
| The screen draws the alias in place of the id and keeps `<alias> (<id>)` where a bot is picked or examined (ADR-005) | Lists read by the chosen name without widening, and the id the CLI takes stays one look away |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Red before green | `evidence/red/bot-identity-red.txt` 15 failed, `evidence/red/channel-alias-red.txt` 4 failed; both green after |
| Bots `npm test` under `suite-lock.sh` | 96 files, 1830 passed, exit 0 (baseline 95 files, 1811 passed; +1 file, +19 tests); after review r1: 96 files, 1839 passed, exit 0 (+9 tests); after review r2: 96 files, 1842 passed, exit 0 (+3 tests); after the dash-leading rename fix, on the merged tree: 101 files, 1884 passed, exit 0 (baseline 101 files, 1883 passed; +1 test) |
| `npm run typecheck` | Exit 0 |
| Playbook validator | `scenarios=134 categories=19 operator=128 violations=0` (baseline 126/0); after the dash-leading rename fix, on the merged tree: `scenarios=149 ... violations=0` (baseline 149/0) |
| Scenario runs | 16 final rows PASS on stub and pi, 0 FAIL, 0 SKIP (`evidence/scenario-runs.md`), BOT-162 and BOT-167 by their review r1 runs, BOT-160 by its dash-leading rerun |
| `cargo test --locked` | Not run: no crate file or fixture changed in this half |
| `validate.sh --strict` | Errors 0, Warnings 0, `RESULT: PASSED` |
| Crate red before green | `evidence/red/crate-identity-red.txt` 21 failed; `crate-list-on-landing-red.txt`, `crate-more-sites-red.txt`, `crate-detail-heads-red.txt`, `crate-quiet-list-red.txt`, `crate-welcome-red.txt`, each green after |
| Crate `cargo test --locked` under `suite-lock.sh` | 16 targets, 1198 passed, 0 failed, 1 ignored, exit 0 (baseline 1169 passed, 1 ignored; +29), `evidence/crate-gates.txt` |
| `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` | Both exit 0 |
| Crate playbook validator | `scenarios=155 categories=19 operator=149 violations=0` (baseline 145/0) |
| Crate scenario runs | BOT-170 to BOT-179 on stub and pi, `evidence/scenario-runs.md` crate-half rows |
| Bots `npm test` | Not run for the crate half: no runtime file or fixture it reads changed |
| Crate review r1 red before green | `evidence/red/crate-r1-red.txt` 10 failed, exit 101; all pass after |
| Crate review r1 `cargo test --locked` under `suite-lock.sh` | 16 targets, 1209 passed, 0 failed, 1 ignored, exit 0 (baseline 1198 passed, 1 ignored; +10 review tests, +1 quiet-minute test from the 008 commit) |
| Crate review r1 fmt and clippy `-D warnings` | Both exit 0 |
| Crate review r1 playbook validator | `scenarios=155 categories=19 operator=149 violations=0` |
| Crate review r1 scenario reruns | BOT-171 stub r5 and pi r6, BOT-175 stub and pi r5, all PASS (`evidence/scenario-runs.md`) |
| Crate review r2 red before green | `evidence/red/crate-r2-alias-map-red.txt` 1 failed, exit 101; `evidence/r2-crate-alias-map-green.txt` 40 passed, exit 0 |
| Crate review r2 `cargo test --locked` under `suite-lock.sh` | 16 targets, 1210 passed, 0 failed, 1 ignored, exit 0 (baseline 1209 passed, 1 ignored; +1), `evidence/r2-crate-gates.txt` |
| Crate review r2 fmt, clippy `-D warnings`, playbook validator | fmt 0, clippy 0, `scenarios=155 categories=19 operator=149 violations=0` (baseline 155/0) |
| Crate review r2 quiet-pace mutation | Quiet pace set to five seconds: 13 calls against the budget of 11, exit 101 (`evidence/r2-crate-quiet-pace-mutation.txt`) |
| Crate review r2 alias cost | Release, 200 aliased bots, 120x40 chat frame: 12.0 ms before, 0.84 ms after; 200 `bot_alias` calls 11.2 ms before, 11 µs after |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A channel chat cannot rename its own conversation from the chat.** Rename it from the CLI with `bots chat <bot> --rename <title> --conversation <channel conversation id>`, which `--list` prints.
2. **The alias checker findings are not in the checker's hard-invariant list.** Decided by the coordinator after review r1: they stay out, with no one-defect fixtures, because they already fail the check by name.
3. **A rename from the screen to a title starting with `-` is refused.** The CLI's option parser reads it as an option and prints `option --rename needs a value`, which the screen shows on the notice row. The runtime lane's fix, which adds `rename` to the CLI's free-text options in `.skilled/bin/bots.cjs`, closes this; the screen needs no change, since it already passes the title as one argument. The USER-GUIDE line that names the refusal is left for the coordinator's merge of that fix.
4. **An `AGENTS.md` added after the approval holds every unattended run** until `bots enable`, an install or a hand run approves it. That is the intent, and the refusal names the file.
5. **The alias cost was measured with a throwaway bench, not a committed one.** Command: `cargo test --locked --release --test zz_alias_bench -- --nocapture` over a test that lands 200 aliased bot rows and times 20 chat frames at 120x40. Before the alias map: 200 `bot_alias` calls 11.2 ms and a frame 12.0 ms, against 0.85 ms with no aliases. After it: 11 µs and 0.84 ms. Numbers are in `evidence/r2-crate-gates.txt`. No test pins the frame time, so a later change that recomputes aliases per name would only show in a new measurement.
<!-- /ANCHOR:limitations -->

---
