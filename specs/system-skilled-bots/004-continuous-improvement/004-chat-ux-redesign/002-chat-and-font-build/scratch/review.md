# Review: the chat and font build

The code of the three phases, `git diff eedbf4973c0..d8cb8205547` over `.skilled/bin`, the runtime and the doctor command, read on 2026-12-07 by a separate review agent, given the code and the frozen decisions but not the author's own findings. Each finding was then checked against the code by the author before it was fixed or kept. Severity: P0 data loss, security or a crash on a main path; P1 a real bug a user will hit; P2 minor, docs or polish.

The reviewer found D3 held (the progress text comes only from the fixed `SEND_STEPS` table, keyed by a pattern-checked event type), D4 held (`--ascii` wins over `--nerd-font`, `look.rs:1330`), every window launch is an argv with no shell, the Terminal.app words go through `quoted form of`, and a stop signals only the CLI the screen started.

## Fixed after the review

Each was confirmed in the code first, then fixed with a failing test.

- Fixed, was P1: `bots ui` said a window opened and exited 0 without knowing. `uiOpenWindow` now waits for the child to start, and for Ghostty's `open` and Terminal.app's `osascript` for an exit of 0, else it prints `ui-window-failed` with the launcher's own error and exits 1. Tests: `tests/cli-ui.vitest.ts`, the launcher, refused-launcher and cannot-start cases.
- Fixed, was P1: an Esc while the CLI was still loading killed it by the default SIGTERM, and the screen then neither kept nor restored the typed line. `main` now catches the stop for a `chat --message` send from the start, the send yields one loop turn and ends with `chat-stopped-before-sent` and exit 4 before the line is saved, and the screen puts the line back in the input for a stopped send that ends refused or by a signal, drawn as `stopped before it was sent`, never as a failed turn. Tests: `tests/cli-chat.vitest.ts` "ends the send with nothing sent and exit 4", and the crate test `a_send_stopped_before_its_line_was_saved_puts_the_line_back`.
- Fixed, was P2: no `'error'` listener on the spawned window, so a missing terminal binary crashed the CLI after it printed "opened". The same wait above handles it.
- Fixed, was P2: a Ghostty or Terminal.app window took none of the caller's env but PATH, so a set `SKILLED_BOTS_STATE_ROOT` or `XDG_STATE_HOME` would have shown another state root, and `NO_COLOR` or `BOTS_NO_MOTION` were lost. The window now carries those, `BOTS_NO_BG_QUERY`, `EDITOR` and `VISUAL`, and never the terminal identity variables. Test: `tests/ui-window.vitest.ts` "carries the state root and the look settings".
- Fixed, was P2: the font row passed on the NL, Mono and Propo variants and the older Complete files, none of them the `JetBrainsMono NF` family the window asks for. It now matches `JetBrainsMonoNerdFont-<style>` only. Test: `tests/first-run-setup.vitest.ts` "warns for a face whose family is not".

## Open findings

- P2 `.skilled/skills/system-skilled-bots/runtime/lib/ui-window.ts` `planWindow` adds `--nerd-font` to every window, as the phase's REQ-001 asks, whether or not the font is installed. In Terminal.app, which has no built-in symbol fallback, a machine without the font draws the icons as boxes until the setup row's install runs. Ghostty, WezTerm and kitty ship a symbol fallback (inferred from their docs, not tried).
- P2 `.skilled/bin/bots.cjs` `sendMessage`: once the stop file is written the CLI exits with a run failure and prints no reply, even when the run record says it ended on its own just before the stop. A stop pressed in that last second draws the turn as stopped though the run answered; the answer is in the run record and the transcript read.
- P2 WezTerm's and kitty's argv are built from their docs and were never run, because neither is installed on this Mac (`003-own-window-and-font/scratch/terminal-flags.md`).
- P2 Docs left for the parent's docs phase: BOT-094 still names the chat pane's top rule and the composer's two rules, and the crate `README.md` and `src/components/README.md` still name the chrome fill the look phase removed.
- P2 The window's own on-screen look is not yet confirmed: Ghostty is a quarantined cask, so its first launch waits at the macOS Gatekeeper prompt for the operator.

## Pre-existing, outside this build's diff

- Pre-existing, P1 class: `.skilled/skills/system-skilled-bots/runtime/lib/activity.ts:199-205` `runGroup` files a run the operator stopped under `failed`, so after a stop the status row reads `✗ <bot> failed`. It came with `00970a71e7e` on 2026-11-27, before this build, and `bots stop` hits it the same way. The chat itself draws the stop as `⊘ stopped by you`. It is recorded in the stop-and-progress goal log as out of that phase's scope, and it needs its own change.

## Verification after the fixes

From the final state, in a detached tmux on a clean env: the runtime suite 102 files and 1932 passed of 1932 with the typecheck at exit 0, `cargo test --locked` with every result line ok (the library 623 passed), `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` both exit 0. The playbook validator prints `PASS … violations=0` and the quality gate `NO_BLOCKER_FOUND` on the changed files.
