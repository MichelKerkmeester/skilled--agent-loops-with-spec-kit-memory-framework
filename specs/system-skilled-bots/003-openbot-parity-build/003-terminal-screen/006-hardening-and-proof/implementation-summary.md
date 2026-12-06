---
title: "Implementation Summary"
description: "The terminal screen crate is gated, documented and proven end to end: a release binary answers one item in a pseudo-terminal, and the screen now drops another checkout's rows and never waits for an answer at quit."
trigger_phrases:
  - "hardening and proof implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/003-terminal-screen/006-hardening-and-proof"
    last_updated_at: "2026-11-25T20:22:36Z"
    last_updated_by: "template-author"
    recent_action: "Marked the phase Complete once every acceptance row read Met or Waived"
    next_safe_action: "None, packet complete; open follow-ups are listed under Known Limitations"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-hardening-and-proof"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 006-hardening-and-proof |
| **Completed** | 2026-11-28 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The `bots-ui` crate now passes its formatter, its linter at the deny level and every test target at once, and a scripted run of the release binary in a pseudo-terminal approves one inbox item. You can build and drive the screen from one README, and the screen now shows only this checkout's rows and quits without waiting for an answer.

### Phase 6: hardening-and-proof

The gates found nothing to repair, so the phase adds proof and documents. `tests/pty_smoke.rs` starts the real binary on a pseudo-terminal it opens itself, with a temp skilled tree whose `bots.cjs` is a Node shim over the fake CLI. It presses `]`, Enter and `y`, reads the drawn screen until the row says `approved`, checks the one `answer` line in the fixture log and quits with Ctrl+D.

The build orchestrator added two tasks the frozen contract required and no earlier crate child built. T034 is the identity row filter. A status read names the checkout's own identity through the bot row whose `path` is the `--repo` checkout. Every status and activity row under another identity is then dropped, and so is every inbox item a status needs-you row lists under another identity. A selection or an open overlay on a dropped row moves at once, so a foreign item can never be answered. T035 is the quit path test: the answer child now runs with stdout null, a quit returns while the child still sleeps, and an answer queued at quit starts with stdout and stderr null.

### Follow-up: the Skilled Rust style

sk-code-skilled's drift checker found no Skilled Rust file header in the crate's 18 `src` files. Every one of the crate's 50 `.rs` files now opens with the `MODULE:` header box and a `//!` module doc, and its top-level imports fall into the standard library, third-party and local groups. The 16 `src` files over 150 lines carry numbered IMPORTS, CONSTANTS, TYPES, CORE LOGIC and TESTS sections. The ten public operations that return a `Result` carry an `# Errors` section. The nine comments that used the word for the overlay's state now name the `Phase` type, and six lint suppressions gained a `//` line that gives their reason. The comment pass deleted no comment, because no worker found one that only restated its line. No code token changed (T036, REQ-023, AC-016).

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/crates/bots-tui/README.md` | Created | Build, run, flags, every bound key, the eight glyphs with their fallback, exit codes, tests, design links and the design reference with the no-code statement |
| `.skilled/crates/bots-tui/tests/pty_smoke.rs` | Created | The release binary in a pseudo-terminal against the fake CLI, approving one item |
| `.skilled/crates/bots-tui/src/model.rs` | Modified | `StatusRow` reads `path` and `itemId` |
| `.skilled/crates/bots-tui/src/state.rs` | Modified | `checkout`, `own_identity` and `foreign_items` on `State`, the `own_identity`, `learn_identity` and `keep_own_rows` functions, the reconcile after a status read and three tests |
| `.skilled/crates/bots-tui/src/app.rs` | Modified | `App::new` stores the `--repo` checkout on the state |
| `.skilled/crates/bots-tui/src/cli.rs` | Modified | The answer child's stdout is null and its unused reader thread is gone |
| `.skilled/crates/bots-tui/tests/fixtures/bots` | Modified | The `hold-answer` and `slow-hold-answer` scenarios, which log how the answer child's streams are open and sleep past the quit |
| `.skilled/crates/bots-tui/tests/answer_flow.rs` | Modified | Declares the new `quit` group |
| `.skilled/crates/bots-tui/tests/answer_flow/quit.rs` | Created | `quit_does_not_wait_for_answer` and `quit_starts_a_queued_answer_detached` |
| `.skilled/skills/system-skilled-bots/SKILL.md` | Modified | One line naming `bots ui` as a status surface |
| All 50 `.rs` files under `.skilled/crates/bots-tui/src` and `.skilled/crates/bots-tui/tests` | Modified | The Skilled Rust header box and module doc, the import groups, numbered sections in the 16 `src` files over 150 lines, `# Errors` sections and lint reasons. Comments and item order only |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The orchestrator ran the setup probes and the starting gates itself, because they write nothing and no gate named a line. Five `cli-mistral-vibe` workers at `deepseek-flash` then ran at once on file-disjoint lanes: the identity filter, the quit path, the pseudo-terminal test, the README and the hub line. Each ended `0`/`finished`. One more one-change README brief corrected two lines the orchestrator's read found inaccurate. The orchestrator then reran every gate from the final state, stubbed each fix out to prove its test fails without it, did the clean-room read by eye and validated this folder. No fallback rung was used.

The Skilled Rust style follow-up ran its writes as `cli-mistral-vibe` workers at `deepseek-flash`, one file per worker. The first internal wave ran 50 workers at once: 16 gave the large `src` files their header, imports and sections, and 34 gave every other file its header, imports and comment pass. The second ran 16 comment briefs over the large `src` files, then one short brief wrapped six new `# Errors` lines in `cli.rs` to 100 columns. Every Vibe run ended `0`/`finished` except the `footer.rs` comment brief, which stalled on one model request for 30 minutes. The orchestrator stopped it, and its one retry on `cli-pi` at `llmgateway/deepseek-v4.1-flash-1017` found nothing in that file to change, which the orchestrator confirmed. After each wave the orchestrator reran the token check, the doc pairing check, the formatter, the linter and the suite itself.

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The own identity is the status bot row whose `path` equals the `--repo` checkout | The contract says the identity the status read reports, but that read lists every identity in the state root and has no top-level one. The bot row's path is the only link to this checkout in the payload, and a string compare needs no file call |
| An unknown own identity drops nothing | The fixture's paths are another machine's, so every earlier test runs with the identity unknown. A filter that dropped everything there would blank the frames that 003 to 005 approved |
| A status read refilters the rows already stored | The refresh order is inbox, activity, status, so activity and inbox land before the read that names the identity |
| An inbox item is dropped through the status needs-you rows | Inbox items carry no identity. The runtime already scopes the inbox to the checkout, so this only bites when the two reads disagree, and it gives the answer target the same rule as every other row |
| The running answer keeps stderr piped | A refused answer's line is the child's first stderr line, which `005-answer-flow` built and the merge accepted. Stdout was never read, so it is now null |
| The pseudo-terminal test uses `libc` only | A new dev-dependency would change `Cargo.lock` and break `--locked`. `posix_openpt` with `grantpt`, `unlockpt` and `ptsname` works on macOS and Linux without libutil |
| The test reads the screen through a small grid model | ratatui draws only the cells that change, so a word on the raw byte stream can be split by a cursor move. The grid replays the moves and finds whole words |
| The sections run IMPORTS, CONSTANTS, TYPES, CORE LOGIC and TESTS | The style guide's section table puts constants before types, and that is the order the follow-up named. The quick reference lists types before constants and module declarations before imports. The guide won, and the conflict is recorded here for 015 |
| Only `src` files over 150 lines carry section dividers | The guide says a small module needs none, and 150 lines is where the checker asks a JavaScript or TypeScript file for sections. `main.rs` and `view/tabs.rs` fall under it |
| Test files carry the header box and no dividers | The house rule the checker encodes exempts test files from sections. Every test file still gets the header, because the guide asks it of every Rust source file |
| Every function stays in CORE LOGIC, with no HELPERS section | The guide's CORE LOGIC holds public and private implementation alike. Keeping every function in its current order there moved the fewest items |
| Module declarations stay above the first divider | The crate roots use their `mod` lines as their index, which the guide allows |
| Only top-level imports were regrouped | A `use` inside a `mod tests` block belongs to that one item, so moving it would leave the item check unable to prove that nothing else changed |
| The comment id check reads comment text only | The follow-up's `rg` also matches code: the overlay's `phase` field at `src/state.rs:149`, the `phase` test helpers and locals, and the string `"phase 010"` at `tests/panes/chat.rs:32`. Renaming them is a code change, so the check reads comments, and the nine comments that used the word now name the `Phase` type |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `cargo fmt --manifest-path .skilled/crates/bots-tui/Cargo.toml --check` | PASS, exit 0 |
| `cargo clippy --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --all-targets -- -D warnings` | PASS, exit 0 |
| `cargo test --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml` | PASS. lib 120 (floor 117), answer_flow 24 (floor 22), cli_client 8, end_to_end 2, panes 53 with 1 ignored, pty_smoke 1 (new), render_keys 16, doc 0 |
| `cargo test --locked ... --release --test pty_smoke` | PASS, `1 passed` naming `answers_one_item_in_a_pseudo_terminal`, three runs in a row |
| T034 tests with `keep_own_rows` stubbed | FAIL as intended: both foreign tests failed, then passed once restored |
| T035 test with the answer stdout piped again | FAIL as intended: `quit_does_not_wait_for_answer` failed on `stdout=null`, then passed once restored |
| Runtime `npm test` and `npm run typecheck` | PASS, 43 files and 548 passed, typecheck exit 0, equal to the floor |
| Licence boundary | PASS. `MIT`, no GPL header in `src`, `Cargo.toml` or `Cargo.lock`, no `openhuman` line in `src` and the clean-room read recorded |
| Design pointers | PASS. Six documents, no `DANGLING` line over 31 pointers, one `GPL-3.0` line |
| Defect audit | PASS. All eight rows, D4 on its amended check |
| `validate.sh --strict` on this folder | PASS, `RESULT: PASSED` |
| Follow-up: `verify_alignment_drift.py --root .skilled/crates/bots-tui --check-exact-headers --check-sections` | PASS: exit 0, `Errors: 0` and `Warnings: 34`, against exit 1 with 18 errors and 34 warnings at the base commit `8a2f4ab9e85` |
| Follow-up: the AC-016 comment grep | PASS: no output, exit 1, against 9 lines at the base commit. The follow-up's broader `rg` still prints 80 lines, every one of them code, as Key Decisions records |
| Follow-up: token check over 50 files, comments and whitespace stripped | PASS: every file keeps the same multiset of top-level items as the base commit. 30 files are identical once stripped, and 20 differ only in item order, from the import groups and the section moves. Every top-level `///` block still sits on the item it documented |
| Follow-up: `cargo fmt --check` and `cargo clippy --locked --all-targets` | PASS: fmt exit 0 before and after, clippy exit 0 with no warning before and after, and exit 0 with `-D warnings` |
| Follow-up: `cargo test --locked` for the bots-tui crate | PASS: exit 0, with 148, 24, 41, 8, 2, 51 (1 ignored), 1 and 17 passed and doc 0, over the same 293 test names in the same targets |
| Follow-up: release build, `bots-ui --help` and `pty_smoke` | PASS: the build exited 0, `--help` printed the same two lines with exit 2 before and after, and `cargo test --locked --release --test pty_smoke` printed `1 passed`. The binary's hash changed, because a panic location carries its line number |
| Follow-up: runtime `npm test` and `npm run typecheck` | PASS: `Test Files  57 passed (57)` and `Tests  800 passed (800)`, exit 0, and the type-check exit 0, equal to the floor |
| Follow-up: `validate.sh --strict` on this folder | PASS, `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The running answer's stderr is still a pipe.** `architecture.md` section 2.5 says it is null. The refusal line needs it, so the two design rules contradict each other, and the doc alignment unit should change one of them. Nothing blocks on it, because the reader is a detached thread and the quit never waits on it.
2. **The identity filter rests on the bot row's path.** A checkout whose bots are not installed has no bot row, so its identity stays unknown and nothing is dropped. A top-level `identity` on the status payload would close that gap and is a runtime change outside this crate.
3. **The hand answer is still the operator's.** The scripted pseudo-terminal run proves the path without a person. The operator's own answer from the overlay is the acceptance step after the merge.
4. **CI runs the pseudo-terminal test in a debug build.** Plain `cargo test` includes `pty_smoke`, so the CI runner needs `node` on its path, which the hosted Ubuntu image carries.
5. **Some Skilled Rust rules wait for 015.** Each rule this follow-up could not apply without a code change is listed under Rules deferred to 015 below, with its file and line.
6. **57 comment lines run past 100 columns.** 56 of them predate this follow-up, and the comment pass reflowed none. They stay for 015. The count takes every line of the crate's `.rs` files whose first non-blank characters are `//` and that runs past 100 characters with its indentation, counted in characters so the box lines stay under the limit: `git ls-files '.skilled/crates/bots-tui/*.rs' | while read f; do git show d1eca0b1df5:$f; done | python3 -c 'import sys; print(sum(1 for l in sys.stdin.read().split("\n") if l.lstrip().startswith("//") and len(l) > 100))'` prints 57, and 56 with `8a2f4ab9e85` in place of `d1eca0b1df5`.

### Drift checker warnings

All 34 `[WARN]` rows are `RUST-PANIC-BOUNDARY`, which guards a panic crossing a JavaScript or WASM boundary. This crate is a standalone binary with no such boundary. Every row sits in test code, where a panic is how a test fails. No `src` line outside a `#[cfg(test)]` block calls `unwrap`, `expect` or `panic!`. The checker names the first hit in each file.

| Row | Case |
|-----|------|
| `src/app.rs:226` | A unit test module under `#[cfg(test)]`, which starts at line 215 |
| `src/cli.rs:778` | A unit test module under `#[cfg(test)]`, which starts at line 664 |
| `src/data.rs:334` | A unit test module under `#[cfg(test)]`, which starts at line 314 |
| `src/keys.rs:1338` | A unit test module under `#[cfg(test)]`, which starts at line 893 |
| `src/lib.rs:215` | A unit test module under `#[cfg(test)]`, which starts at line 204 |
| `src/model.rs:535` | A unit test module under `#[cfg(test)]`, which starts at line 525 |
| `src/state.rs:2845` | A unit test module under `#[cfg(test)]`, which starts at line 2061 |
| `src/terminal.rs:308` | A unit test module under `#[cfg(test)]`, which starts at line 238 |
| `src/theme.rs:454` | A unit test module under `#[cfg(test)]`, which starts at line 273 |
| `src/view/banner.rs:121` | A unit test module under `#[cfg(test)]`, which starts at line 88 |
| `src/view/header.rs:178` | A unit test module under `#[cfg(test)]`, which starts at line 126 |
| `src/view/mod.rs:212` | A unit test module under `#[cfg(test)]`, which starts at line 203 |
| `src/view/overlay.rs:296` | A unit test module under `#[cfg(test)]`, which starts at line 232 |
| `src/view/tabs.rs:97` | A unit test module under `#[cfg(test)]`, which starts at line 66 |
| `tests/answer_flow/lock.rs:20` | Integration test code under `tests/` |
| `tests/answer_flow/no_write.rs:32` | Integration test code under `tests/` |
| `tests/answer_flow/refusal.rs:27` | Integration test code under `tests/` |
| `tests/answer_flow/support.rs:48` | Integration test code under `tests/` |
| `tests/answer_flow/writes.rs:62` | Integration test code under `tests/` |
| `tests/chat/flow.rs:260` | Integration test code under `tests/` |
| `tests/chat/support.rs:26` | Integration test code under `tests/` |
| `tests/cli_client.rs:27` | Integration test code under `tests/` |
| `tests/common/frames.rs:29` | Integration test code under `tests/` |
| `tests/end_to_end.rs:34` | Integration test code under `tests/` |
| `tests/panes/activity.rs:51` | Integration test code under `tests/` |
| `tests/panes/budget.rs:76` | Integration test code under `tests/` |
| `tests/panes/clip.rs:59` | Integration test code under `tests/` |
| `tests/panes/inbox.rs:29` | Integration test code under `tests/` |
| `tests/panes/reorder.rs:50` | Integration test code under `tests/` |
| `tests/panes/snapshot.rs:72` | Integration test code under `tests/` |
| `tests/panes/support.rs:32` | Integration test code under `tests/` |
| `tests/panes/wide.rs:99` | Integration test code under `tests/` |
| `tests/pty_smoke.rs:92` | Integration test code under `tests/` |
| `tests/render_keys.rs:22` | Integration test code under `tests/` |

### Rules deferred to 015

| Where | Rule | Why it waits |
|-------|------|--------------|
| `src/lib.rs:1` | The crate root carries no safety attribute. The guide asks `#![forbid(unsafe_code)]` of a pure core and `#![deny(unsafe_op_in_unsafe_fn)]` of a boundary crate. The crate holds `unsafe` blocks at `src/cli.rs:198` and `src/terminal.rs:207`, `211` and `217`, each beside its `// SAFETY:` line, so the boundary form fits | An attribute is a code token |
| `src/cli.rs:357`, `431`, `666` and `679`, `src/terminal.rs:20` | A lint suppression uses `#[expect(lint, reason = "...")]` rather than `#[allow]` | An attribute change. The reason now sits in a `//` line or in the doc block above each |
| `tests/common/mod.rs:9`, `tests/answer_flow/support.rs:8`, `tests/chat/support.rs:8` and `tests/panes/support.rs:8` | The same rule for `#![allow(dead_code)]` | An attribute change |
| `src/cli.rs:665` and `678` | The reason line `// Not every test module calls this helper.` above the `#[allow(dead_code)]` on the `#[cfg(test)]` helpers `test_dir` and `test_program` does not hold. Tests in `src/app.rs`, `src/cli.rs`, `src/data.rs` and `src/terminal.rs` call both, and `dead_code` is judged for the whole crate. Once these become `#[expect]`, an unfulfilled expectation shows whether either suppression is needed at all | An attribute change, made together with the `#[expect]` rule |
| `src/lib.rs:103`, `src/cli.rs:306`, `332`, `358`, `432`, `474`, `544` and `584`, `src/terminal.rs:126` and `203` | A public operation carries an `# Examples` doc test | A doc example adds a doc test, so the doc target's count of 0 would change |
| `src/main.rs:7` | `main` returns `ExitCode` and wraps a fallible `run`. Today it calls `std::process::exit(bots_tui::main_with(&argv))` | A signature change |
| `src/lib.rs:184` | Every stdout print goes through one macro that drops the write error, because `println!` panics when the reader closes the pipe | A logic change |
| `src/lib.rs:103`, `src/cli.rs:544` and `584` | These return `Result<_, String>`. The guide lets an app-style crate skip typed errors, so this is a note and not a defect | A signature change |
| `src/cli.rs:195` and `src/terminal.rs:208` | An `as` cast, which the guide's `as_conversions` deny would flag | A code change |
| `Cargo.toml:4` | New crates default to edition 2024. The crate is on 2021 | A `Cargo.*` file is outside this follow-up |
| `Cargo.toml` and the crate root | A committed `rustfmt.toml` and a `[lints]` deny list for `unwrap_used`, `expect_used`, `panic`, `float_cmp`, `as_conversions` and `indexing_slicing` | A `Cargo.*` file and a new file are outside this follow-up |

<!-- /ANCHOR:limitations -->

---
