# Review Iteration 004

## Dispatcher

- Mode: review, lineage `vibe-2`, session `fanout-vibe-2-1795942815799-kltu0c`, generation 1, lineageMode `new`.
- Frontier node: `F-1-007` (depth 1 of 3), dimension `security`.
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus through the trust-boundary half: the crate builds every argv the CLI parses, so the two phases' parsers are one surface, and the finding below is a file the crate creates for a child's stderr without bounding who can read it.
- Sources read: `.skilled/crates/bots-tui/src/{cli,terminal,theme,state}.rs`, `.skilled/crates/bots-tui/src/view/{header,footer,panes,overlay}.rs`, `.skilled/bin/bots.cjs:225-230,425-450,1975-2020`, `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts`, `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/screen-refuses-without-binary.md`, `review/seeded-findings.json`.

## Files Reviewed

- `.skilled/crates/bots-tui/src/cli.rs:83-162,449-545`
- `.skilled/crates/bots-tui/src/terminal.rs:26-30,120-230`
- `.skilled/crates/bots-tui/src/theme.rs:257-267,389-394`
- `.skilled/crates/bots-tui/src/state.rs:374-430,745-815,1840-1855`
- `.skilled/crates/bots-tui/src/view/header.rs:60-125`
- `.skilled/crates/bots-tui/src/view/footer.rs:70-85`
- `.skilled/crates/bots-tui/src/view/panes.rs:251,353,480,548,589,788-791,854-898,1032,1081-1175,1235-1239,1375-1396`
- `.skilled/crates/bots-tui/src/view/overlay.rs:56-158`
- `.skilled/bin/bots.cjs:225-230,425-450,1975-2020`
- `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts:29,84-137`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **A chat send's stderr file is world-readable in the shared temp directory** -- `.skilled/crates/bots-tui/src/cli.rs:476` -- `chat_send` creates the file that receives the child's stderr with `OpenOptions::new().write(true).create_new(true).open(&stderr_path)` and no `.mode(...)`, so the file takes the process default of 0o666 less the umask, typically 0o644. The path comes from `chat_stderr_path` at `cli.rs:449-462`, which joins `std::env::temp_dir()` (`cli.rs:455`) with a name built from the pid, the nanos and a counter. `create_new(true)` is `O_CREAT|O_EXCL`, so a pre-planted symlink cannot redirect the write and the file is never truncated onto an existing one; the exposure is the read side, not the write side. The content is the child's stderr, which for `bots chat --message` carries the refusal or failure line the screen then draws as a notice (`state.rs:805-809`, `footer.rs:78`), so it names the bot and the reason. The window is the length of one send, and the file is removed on both the spawn-error path (`cli.rs:494`) and the normal path (`cli.rs:519`).
   Finding class: security
   Scope proof: `cli.rs:449-462,474-520` are in `review-scope-files.txt`.
   Affected surface hints: `.skilled/crates/bots-tui/src/cli.rs`
   Case: a chat send runs on a shared build host while another local user watches `/tmp`. The child writes `bots: bot-unknown: <id>` or a run failure reason to a 0o644 file for the length of the send, and the other user reads it.

## Traceability Checks

| Protocol | Status | Evidence | Summary |
|----------|--------|----------|---------|
| `spec_code` | pass | `cli.rs:83-130` against `bots.cjs:425-450` | Every argv the crate builds ends its options with `--` before a positional, and the CLI's parser refuses a value that starts with `-` unless the option is free text (`bots.cjs:225-230`), so neither side can turn a bot id, an item id or a draft into a flag. |
| `checklist_evidence` | partial | `review/seeded-findings.json` rows F005, F007, F008, F009, F010, F013 | Six of the 24 seeded rows reached and confirmed; 18 not yet reached. No seeded row names the crate. |

## Integration Evidence

- `.skilled/bin/bots.cjs:225-230` `missingValue` and `:425-450` `parseArgs` reviewed against `.skilled/crates/bots-tui/src/cli.rs:83-130`. The crate puts `--` before every positional (`answer_argv:100`, `chat_transcript_argv:114`, `chat_send_argv:127`), and the CLI refuses a flag-looking value for any option that is not free text, so `--repo -x` is a usage error on both sides. `lib.rs:139` refuses a value starting with `--`; `bots.cjs:227` refuses one starting with `-`. The crate is the stricter of the two, so no value it builds can be read as a flag.
- `.skilled/crates/bots-tui/src/theme.rs:257-267` `printable` reviewed against every text site in `view/`. It replaces `char::is_control` and the bidi overrides `U+202A..U+202E` and `U+2066..U+2069` with `?`, and every untrusted string in `panes.rs` and `overlay.rs` passes through it, including the child's stderr warning, which reaches the footer through `state.rs:805-809` and `footer.rs:78`. `header.rs:64-98` builds only fixed words and numbers, so it needs no call.
- `.skilled/bin/bots.cjs:1977` `BOTS_UI_BIN` reviewed as an execution path. It is a documented test seam, exercised at `runtime/tests/cli-ui.vitest.ts:29,84-137` and named in `manual-testing-playbook/terminal-screen/screen-refuses-without-binary.md:64,119`, and it resolves a path the invoking user already controls, so it crosses no privilege boundary.

## Edge Cases

- `create_new(true)` at `cli.rs:478` is the reason the temp file is not a symlink target: `O_EXCL` fails rather than following a planted link, and `chat_send` maps that failure to `FailKind::Spawn` with "chat send did not start". A local user who could predict the pid, nanos and counter could therefore make a send fail rather than redirect it. That is a denial of one send, not a disclosure, and the nanos make the name unpredictable, so it is recorded here rather than filed.
- The crate installs handlers for SIGTERM, SIGHUP and SIGINT only (`terminal.rs:204`). SIGTSTP is not handled, but crossterm's raw mode clears `ISIG`, so `Ctrl+Z` arrives as a key event rather than a suspend and the terminal is never left raw behind a stopped process. `keys.rs` binds no `Ctrl+Z`, so the key is inert. Ruled out below.
- The handler at `terminal.rs:194-196` stores the signal number into an atomic and writes nothing, which is the only async-signal-safe thing it can do. `take_signal` at `:226-231` swaps to 0 so one signal becomes one message.

## Confirmed-Clean Surfaces

- `cli.rs:83-130` all four argv builders: `read_argv` has no positional, and the three that do put `--` before it, so a bot id, an item id or a draft can never be read as a flag.
- `cli.rs:157-162` `command`: stdin is null for every call, so no child can wait on the terminal the screen owns; the environment is inherited unchanged, which is the documented contract rather than a leak.
- `cli.rs:449-462` `chat_stderr_path`: the name carries the pid, the nanos and a per-process counter, so two sends in one process and two processes in one second cannot collide.
- `cli.rs:494,519` the stderr file is removed on the spawn-error path and on the normal path, so a completed or refused send leaves nothing behind.
- `terminal.rs:194-231` the signal handler stores into an atomic and returns, and `take_signal` clears the flag on read.
- `theme.rs:257-267` `printable` covers `char::is_control` and both bidi override ranges, and `theme.rs:389-394` asserts the escape, the newline, the carriage return, the tab and the two bidi forms.
- `view/panes.rs` and `view/overlay.rs`: every untrusted string passes through `printable` before it reaches a `Span`, including the item question, the grant kind and rung, the option list, the chat draft, the message text and the bot id.
- `view/header.rs:64-98` `title` and `flag` build only fixed words, a count and a formatted age, so no untrusted text reaches the header.
- `state.rs:805-809,1845-1849` the child's stderr warning becomes a notice whose text is drawn through `printable` at `footer.rs:78`.

## Ruled Out

- **A bot id, item id or chat draft can be read as a flag by the CLI.** Ruled out: `cli.rs:100,114,127` put `--` before every positional and `bots.cjs:227` refuses a flag-looking value for a non-free-text option.
- **A bot's text can inject a terminal escape.** Ruled out: `theme.rs:257-267` replaces every control character and both bidi override ranges, and every untrusted string in `view/` passes through it.
- **A planted symlink redirects the chat stderr write.** Ruled out: `cli.rs:478` opens with `create_new(true)`, which is `O_EXCL` and fails rather than following a link.
- **`Ctrl+Z` leaves the terminal in raw mode.** Ruled out: `terminal.rs:204` installs no SIGTSTP handler, but crossterm's raw mode clears `ISIG`, so the key never becomes a suspend, and `keys.rs` binds no `Ctrl+Z`.
- **`BOTS_UI_BIN` is an undocumented execution path.** Ruled out: it is exercised at `runtime/tests/cli-ui.vitest.ts:29,84-137` and named in the manual-testing playbook at `screen-refuses-without-binary.md:64,119`.
- **The signal handler is not async-signal-safe.** Ruled out: `terminal.rs:194-196` performs one atomic store and returns.

## Next Focus

- Dimension: traceability
- Frontier node: F-1-007
- Focus area: `.skilled/crates/bots-tui/README.md` §6 FLAGS and §7 KEYS against `lib.rs:105-131` and `keys.rs:1-130`; then the crate's claims about the runtime's verbs against `.skilled/bin/bots.cjs`
- Reason: security closed the crate's trust boundaries with one P2. Traceability is the next uncovered dimension, and the crate README's FLAGS table lists two of the five flags `lib.rs` parses, which is the docs-vs-code drift the operator focus names.
- Rotation status: `F-1-007` correctness and security complete; traceability next.
- Blocked/productive carry-forward: productive — reading the crate's argv builders against the CLI's parser settled the injection question in one pass.
- Required evidence: file:line for every finding; each documented flag, key and exit code read against the parser or table that implements it.

Review verdict: CONDITIONAL
