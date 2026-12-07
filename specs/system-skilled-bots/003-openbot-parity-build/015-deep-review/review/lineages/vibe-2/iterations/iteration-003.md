# Review Iteration 003

## Dispatcher

- Mode: review, lineage `vibe-2`, session `fanout-vibe-2-1795942815799-kltu0c`, generation 1, lineageMode `new`.
- Frontier node: `F-1-007` (depth 1 of 3), dimension `correctness`.
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus through the docs-truth half on the crate: every symbol the crate's four READMEs name was checked against the module that must declare it, every flag and exit code the README documents was checked against `lib.rs`, and the two cross-phase records the crate ships (the frame fixtures and the payload samples) were diffed against the packet copies the CI job compares. The crate's docs match its code; the one defect found is in the code, not the prose.
- Sources read: `.skilled/crates/bots-tui/{README.md,src/README.md,src/view/README.md,tests/README.md}`, `.skilled/crates/bots-tui/src/{lib,cli,keys,state,terminal,model,data,event,theme,app}.rs`, `.skilled/crates/bots-tui/src/view/*.rs`, `.skilled/crates/bots-tui/tests/**`, `.skilled/crates/bots-tui/design/*`, `.skilled/bin/bots.cjs:1975-2020`, `.skilled/skills/system-skilled-bots/runtime/lib/{runner,contract,status}.ts`, `.github/workflows/bots-runtime.yml:176-195`, `review/seeded-findings.json`.

## Files Reviewed

- `.skilled/crates/bots-tui/README.md:1-247`
- `.skilled/crates/bots-tui/src/README.md:75-85`
- `.skilled/crates/bots-tui/src/view/README.md:48-54`
- `.skilled/crates/bots-tui/tests/README.md:46-65`
- `.skilled/crates/bots-tui/src/lib.rs:60-215`
- `.skilled/crates/bots-tui/src/cli.rs:165-305,358-447,474-545,795-835`
- `.skilled/crates/bots-tui/src/keys.rs:1-130,564-590`
- `.skilled/crates/bots-tui/src/state.rs:439-448`
- `.skilled/crates/bots-tui/src/terminal.rs:120-190`
- `.skilled/crates/bots-tui/tests/panes/support.rs:27-70`
- `.skilled/bin/bots.cjs:1975-2020`
- `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:134-141`
- `.github/workflows/bots-runtime.yml:176-195`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **A read cancelled at quit is classified as a timeout** -- `.skilled/crates/bots-tui/src/cli.rs:277` -- `read_call` maps `Stop::Cancel` to `FailKind::Timeout` at `cli.rs:277-280`, and `FailKind::Timeout` is documented at `state.rs:444-445` as "The call ran past its timeout." A read stopped because the operator quit did not pass its deadline; it was cancelled. The `line` the same arm builds is correct ("bots-ui: {verb} stopped at quit"), so the operator-visible text is right and only the machine-readable kind is wrong. No production consumer branches on the kind today: `grep` over `src/` and `tests/` finds `FailKind::Timeout` only at the two construction sites (`cli.rs:271` for the real deadline, `cli.rs:278` for the cancel) and in test assertions (`cli.rs:824`, `data.rs:440`), so the mislabel is currently inert. It becomes load-bearing the moment a consumer retries on `Timeout`, which is the natural next use of the kind.
   Finding class: correctness
   Scope proof: `cli.rs:265-300` and `state.rs:439-448` are both in `review-scope-files.txt`.
   Affected surface hints: `.skilled/crates/bots-tui/src/cli.rs`, `.skilled/crates/bots-tui/src/state.rs`
   Case: an operator quits the screen while a `status` read is in flight. The read returns `ReadError { kind: FailKind::Timeout, line: "bots-ui: status stopped at quit" }`. A future retry-on-timeout rule reads the kind, not the line, and re-runs a read the operator already abandoned.

## Traceability Checks

| Protocol | Status | Evidence | Summary |
|----------|--------|----------|---------|
| `spec_code` | pass | `lib.rs:88-96` against `runtime/lib/contract.ts:15` and `bots.cjs:2001` | The crate's `CONTRACT = 1` (`lib.rs:41`) is the runtime's `PAYLOAD_CONTRACT = 1`; `version_line()` prints `bots-ui <ver> contract 1` and the `ui` verb's regex `/\scontract (\d+)\s*$/` at `bots.cjs:2001` reads it. The three surfaces agree. |
| `checklist_evidence` | partial | `review/seeded-findings.json` rows F005, F007, F008, F009, F010, F013 | Six of the 24 seeded rows reached and confirmed; 18 not yet reached. No seeded row names the crate, so this iteration confirms none and refutes none. |

## Integration Evidence

- `.skilled/bin/bots.cjs:1975-2020` `uiVerb` reviewed against `.skilled/crates/bots-tui/README.md:189-201` §10 EXIT CODES. The README claims 4 for a missing crate folder, a missing binary or a contract mismatch, 1 when the binary does not start, and otherwise the binary's own code with a signal turned into 128 plus N. The verb returns 4 at `:1985`, `:1991` and `:2000`, 1 at `:2011`, `128 + signals[run.signal]` at `:2015`, and `run.status` at `:2016`. Every claim holds.
- `.github/workflows/bots-runtime.yml:180-191` is the cross-phase record two phases both write: the crate ships `design/mockups.md` (phase 003), `design/chat-mockups.md` (phase 010) and four payload samples (phase 003), and the CI job diffs each against its packet source. All six diffs are empty, so the copies are equal today.
- `.skilled/crates/bots-tui/src/cli.rs:474-545` `chat_send` reviewed against `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts:134-141`. The send treats exit `2 | 4` as an error and `0 | 5` as a success, which is `usage`/`refused` against `completed`/`awaitingDecision`. A send that parks on a decision is a successful send, so the routing is right.

## Edge Cases

- The crate's four READMEs name 96 symbols across 18 modules. Every one resolves in the module it is listed against; the check was mechanical (extract each backticked identifier from the symbol column, grep the named file) rather than by eye, so a missing symbol would have surfaced. The one apparent miss, `Alt+4` in `README.md:118`, is a false positive of the extraction: `keys.rs:45,125` binds it as `Key::Alt('4')`.
- `answer_detached` at `cli.rs:432-447` spawns and never waits, so each detached answer leaves a zombie for the screen's lifetime. The doc comment at `:425-426` states the trade-off ("the write outlives the screen and a wait here would hold the quit path open") and `#[allow(clippy::zombie_processes)]` records it as deliberate. A deliberate, documented trade-off with a lint allow is not a defect, so it is ruled out below rather than filed; the residual risk is a long session that answers many items.
- `chat_stderr_path` at `cli.rs:449-462` builds a temp path from pid, nanos and a counter, and `chat_send` removes it on both the spawn-error path (`:494`) and the normal path (`:519`). A process killed between the two leaks one file in the temp directory. Too small to file and not reachable by a normal quit.

## Confirmed-Clean Surfaces

- `terminal.rs:120-190` `Guard::install`/`restore`/`Drop`: the panic hook takes the lock with `try_lock` so a panic inside the hook cannot deadlock, `leave_all` ignores each error so one failed restore does not skip the rest, and `install_signal_handler` sets `sa_sigaction` with `sa_flags = 0`, which is the correct one-argument handler form.
- `cli.rs:165-192` `wait_for` and `kill_tree`: the wait polls `try_wait`, kills the group on a failed wait, and `kill_tree` sends SIGKILL to `-group` after `process_group(0)`, so a child's own children die with it.
- `cli.rs:210-305` `read_call`: one reader thread per pipe, `kill_tree` on both the deadline and the cancel, `Stop::Exited(0)` parses, and a non-zero exit carries its stderr line through `exit_line`.
- `cli.rs:544-660` `parse_payload`/`parse_transcript`/`check_version`/`refusal_name`: a payload speaking a newer contract is refused rather than parsed, and the chat surface is refused as a read because it names one bot.
- `lib.rs:118-131` `parse_args`: `--version` answers before `--repo` and `--skilled-tree` are required, so a bare `bots-ui --version` exits 0; `next_value` at `:133-143` refuses a following flag as a value, so `--repo --mono` is a usage error rather than a repo named `--mono`.
- `lib.rs:178-197` `main_with`: 0 for `--version`, 2 for a usage error with the usage line on stderr, and `run`'s own code otherwise. Matches `README.md:189-201` §10 exactly.
- `keys.rs:564-579` `Context`: seven variants (`Main`, `Inbox`, `List`, `Overlay`, `Palette`, `TooSmall`, `Chat`), which is the "seven contexts" `README.md:210` claims.
- `README.md:203-219` §11 KEY FILES lists all eleven `src/*.rs` modules plus `src/view/`, and `README.md:41-71` §3 STRUCTURE's "three folders, and `tests/` holds five more" matches `design/`, `src/`, `tests/` and `answer_flow/`, `chat/`, `common/`, `fixtures/`, `panes/`.
- `README.md:222-235` §12 VALIDATION: the five targets it names as running the fake CLI (`answer_flow`, `chat`, `cli_client`, `end_to_end`, `pty_smoke`) all reach `tests/fixtures/bots`, and the two it names as starting no CLI (`panes`, `render_keys`) reach only `include_str!` payload samples, never the fake CLI.
- `tests/fixtures/payloads/{status,activity,inbox,routines}.json` and `design/{mockups,chat-mockups}.md` are byte-equal to their packet sources, so the CI diff at `.github/workflows/bots-runtime.yml:186-190` passes.
- `model.rs:22-52` and the four payload shapes match what the runtime prints: `status.ts:531-543` against `StatusPayload`, `bots.cjs:2170-2182` inbox against `InboxPayload`, `bots.cjs:1948-1954` routines against `RoutinesPayload`, and `bots.cjs:760` transcript against `Transcript`/`Message`.

## Ruled Out

- **A detached answer leaks a process that outlives the screen.** Ruled out: `cli.rs:432-447` sets `process_group(0)` and the child is a `bots answer` write that finishes on its own; the zombie is reaped by the OS when the screen exits, and the doc comment plus the lint allow record the choice.
- **`chat_send` reports a refused send as sent.** Ruled out: `cli.rs:521-524` treats exit 4 (`refused`) as an error, and only 0 (`completed`) and 5 (`awaitingDecision`) reach `ChatOk`.
- **The crate's READMEs name a symbol the code lacks.** Ruled out: all 96 identifiers in the four READMEs' symbol columns resolve in the module they are listed against.
- **The crate's README documents a flag or exit code the binary lacks.** Ruled out: `lib.rs:108-114` parses `--repo`, `--skilled-tree`, `--mono`, `--ascii` and `--version`, and all five are documented (`README.md:101,105-112,189-201`); the exit codes 0, 1, 2, 101 and 128+N all match `lib.rs:178-197` and `main.rs:9`.
- **The shipped design and payload copies have drifted from the packet.** Ruled out: all six diffs are empty.
- **A test asserts a stale payload shape.** Ruled out: `tests/panes/support.rs:36-68` parses the four samples into the current `model.rs` types, and the samples are byte-equal to the packet copies the CI job guards.

## Next Focus

- Dimension: traceability
- Frontier node: F-1-007
- Focus area: `.skilled/crates/bots-tui/README.md` §6 FLAGS and §7 KEYS against `lib.rs:105-131` and `keys.rs:1-130`; then the crate's claims about the runtime's verbs against `.skilled/bin/bots.cjs`
- Reason: correctness closed on the crate with one inert P2. Traceability is the next uncovered dimension, and the crate README's FLAGS table lists two of the five flags `lib.rs` parses, which is the docs-vs-code drift the operator focus names.
- Rotation status: `F-1-007` correctness complete; traceability next.
- Blocked/productive carry-forward: productive — the mechanical symbol check is cheap and covered 96 claims in one call; reuse it for the flag and key tables.
- Required evidence: file:line for every finding; each documented flag, key and exit code read against the parser or table that implements it.

Review verdict: CONDITIONAL
