---
title: "Implementation Plan: Phase 10: terminal-polish"
description: "Plans eight small terminal app changes, each with its own test, after a verification pass over the 14 observations, plus one test seam for a drawn pty failure and the golden and frame regeneration."
trigger_phrases:
  - "terminal polish plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 10: terminal-polish

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Rust, the `bots-ui` binary in `.skilled/skills/system-skilled-bots/runtime/bots-tui` |
| **Framework** | ratatui 0.30 with crossterm 0.29 |
| **Storage** | None. The screen reads the CLI's JSON and writes through the CLI |
| **Testing** | `cargo test --locked` with unit tests, `tests/golden.rs` frame files, the frame targets that write `design/mockups.md`, and `tests/pty_smoke.rs` pseudo-terminal runs |

### Overview
Eight small changes and one test seam, each in the file that already owns the behaviour. The CLI and the command files stay unchanged, so shell users read the same sentences as before. Each change edits one function and adds one test that fails before the change. No new module, option or dependency is added. The operator decisions for O13, O17, R24 and the parked-run follow-up of O3 are part of this phase.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [ ] Problem statement clear and scope documented
- [ ] Success criteria measurable
- [ ] Dependencies identified

### Definition of Done
- [ ] All acceptance criteria met (spec.md section 4)
- [ ] `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` prints `test result: ok` for every target, and no `test result: FAILED` line appears
- [ ] Docs updated (spec, plan and tasks), and implementation-summary.md lists the verdicts and the files that changed
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Reducer with pure draw functions

### Key Components
- **`cli/write.rs`**: turns each chat exit code into the notice the status row draws. Exit 5 now returns the screen's waiting sentence, and exits 0 and 6 keep the CLI line (O3).
- **`update/chat.rs`**: files exit 5 as `Source::ChatWaiting`, the same source exit 6 uses (O3).
- **`layout/chat.rs`**: owns the notice key rule for the framed composer. The rule moves into a helper that the status row can call too (O14).
- **`components/status_line.rs`**: builds the status row text. It gains one suffix for a short body (O14), and a helper that drops the `bots-ui:` speaker from a line that does not fit (O13).
- **`components/footer_keys.rs`**: draws the status row. It calls the speaker helper before it measures and clips the line (O13).
- **`keys/chat.rs`**: the Chat context rows. It gains three help rows for Alt+T, Alt+S and Ctrl+P (O17).
- **`components/header.rs`**: the read label above the tabs. It reads the shown tab's own last good read (R24).
- **`components/too_small.rs`**: draws the one line below the floor, now with the size (O16).
- **`tests/pty_smoke.rs`**: the pseudo-terminal harness. Its three shims gain one scenario file read (O11).

No component is added. The shim read is the only test-infrastructure change, and it is the seam the operator allowed.

### Data Flow
The screen calls the CLI through `cli/write.rs`. The exit code and the CLI's stderr become a `ChatOk` warning or a `ChatError` line. The reducer stores that line as `state.last_error`, and the draw code places it on the Chat notice row or on the status row. This phase changes the source of exit 5 and adds one suffix to one row. It also adds three help rows, changes which read the header label reads and drops one speaker from a clipped status line. The data path itself stays as it is.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

- **Setup**: re-checks each of the 14 observations by symbol name and records its verdict (tasks T001 to T015).
- **Implementation**: makes the eight builds, each with its test first, and regenerates the goldens and the frame documents once every visual change is in (tasks T016 to T035).
- **Verification**: runs the full suite, the scope check and the strict validator (tasks T036 to T039).

Follow the ordered tasks in `tasks.md`. It owns the phase checkboxes and the task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Each build has one test, and each test runs one command:

- **O3**, the unit test `chat_send_routes_each_code` in `cli/mod.rs`. Exit 5 now expects the screen sentence. The `chat-park` fixture exits 5 without the CLI hint, so the assertion checks the screen text. The flow test `exit_5_reads_the_parked_reply` in `tests/chat/flow.rs` now expects the waiting notice, where it expected no line before.
- **O11**, one pty case in `tests/pty_smoke.rs`, named `a_refused_chat_send_draws_the_cli_line`. It writes the `scenario` file with `chat-refuse-quota-spent`, sends one line from the composer and asserts that the drawn notice row holds `bots: quota-spent`. It reuses `start_screen_env`.
- **O13**, one unit case in `components/footer_keys.rs`. A status row too narrow for the line draws the cause without the `bots-ui:` speaker, and a wide row keeps the speaker.
- **O14**, two unit cases in `components/status_line.rs`. A short body with a failed chat send names the resend label on the status row, and a framed body does not repeat it there.
- **O15**, no unit test. A doc change is checked by the phrase count in T035.
- **O16**, one unit case in `components/too_small.rs`. A 48 by 6 terminal draws `48x6` and `24x8`. The golden rewrite covers the other too-small frames, and T033 checks that nothing else changed.
- **O17**, one unit case in `keys/tests.rs`. Alt+T, Alt+S and Ctrl+P resolve in the Chat context while the composer types, and the typing footer rows stay as they are.
- **R24**, one unit case in `components/header.rs`. With the Activity tab shown, the label reads the Activity read even when the status read is newer.

The phase ends with the full `cargo test` run (T036), which covers every target, including the golden and pty files.

### Golden and frame regeneration

Two regeneration commands produce the documents the R24 and O16 changes move. Both run only after every visual build is in (T033 and T034).

- **Golden files** (`tests/golden/*.txt`): `BOTS_GOLDEN_WRITE=1 cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test golden`. The variable is read at `tests/golden.rs:63`, and `tests/golden.rs` holds the write branch.
- **Design mockups** (`design/mockups.md`, and `design/chat-mockups.md` when a chat label moves): `BOTS_FRAMES_WRITE=1 cargo test --locked --no-fail-fast --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test panes --test chat --test answer_flow --test end_to_end`. The bots-tui README (line 369) names this variable and these targets.

`design/write-frames.sh` is the repo's wrapper for the second command, and it also copies the design documents into the packet 003 design folders. This phase does not run the wrapper, because those copies are outside its folder. The operator decides that copy.
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

- `006-answer-send-safety` and `009-screen-cues` land first (spec.md section 6).
- `cargo` on the PATH (the toolchain here is `~/.cargo/bin/cargo`) and the existing `Cargo.lock`, built with `--locked`. No crate is added.
- `node` on the PATH, because the pty shim runs under node.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: any `cargo test` target fails after the builds, or the golden or frame diff changes a line outside the allowed kinds in REQ-008 and T034. Revert the phase commit with `git revert <sha>`. Before a commit exists, restore the golden and design files with `git checkout -- .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/golden .skilled/skills/system-skilled-bots/runtime/bots-tui/design`, and revert the other changed files the same way. The planning pass makes no commit.
<!-- /ANCHOR:rollback -->

---
