---
title: "BOT-199 -- The chat notice prefers the quarantine cause"
description: "This scenario runs the focused TUI test and verifies the quarantine cause line wins over an earlier generic chat warning."
version: 1.0.0.0
---

# BOT-199 -- The chat notice prefers the quarantine cause

This document records the command, expected test output and pass rule for `BOT-199`.

---

## 1. OVERVIEW

When a chat send reports both a generic saved-chat warning and a request quarantine, the notice row shows the quarantine cause line. The selected line is `bots: abc123 quarantined: target-mismatch`.

### Why This Matters

The quarantine reason explains why the request will not run. Showing only the earlier generic warning hides the cause the operator needs to resolve.

---

## 2. SCENARIO CONTRACT

- Objective: Verify the TUI chooses the request quarantine line over a generic warning in the same stderr stream.
- Real user request: `Show the reason my chat request was quarantined.`
- Prompt: `Show the reason my chat request was quarantined.`
- Expected execution process: run the focused Rust test from a throwaway checkout with the state root pinned to the scenario's temporary folder.
- Expected signals: the test supplies a generic warning followed by a quarantine line and asserts that the selected output is `bots: abc123 quarantined: target-mismatch`.
- Desired user-visible outcome: the chat notice names the actionable quarantine reason.
- Pass/fail: PASS if the focused test passes and exits 0. FAIL if the generic warning wins or the quarantine reason differs.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Show the reason my chat request was quarantined.`

### Commands

Run in a throwaway checkout with the Rust toolchain available.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)"
mkdir -p "$W/state"
set +e
SKILLED_BOTS_STATE_ROOT="$W/state" cargo test --locked --manifest-path "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml" quarantine_line_is_preferred_over_last_chat_warning
TEST_EXIT=$?
set -e
echo "exit=$TEST_EXIT"
rm -rf "$W"
```

### Expected

- Cargo reports `test cli::tests::quarantine_line_is_preferred_over_last_chat_warning ... ok`.
- The result reports one passed test and the block prints `exit=0`.
- The asserted line is `bots: abc123 quarantined: target-mismatch`.

### Evidence

Keep the named test result and the block's exit line.

### Pass / Fail

- **Pass**: the focused test passes with the quarantine line selected and exits 0.
- **Fail**: the generic warning is selected, the test fails or the command exits non-zero.
- **Skip**: only when Cargo, the Rust toolchain or crate dependencies are unavailable.

### Failure Triage

1. `No tests found`: check the crate path and filter name.
2. The generic line is selected: inspect `cli_line` in `runtime/bots-tui/src/cli/write.rs` and the test in `runtime/bots-tui/src/cli/mod.rs`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Scenario index |
| `terminal-screen/quarantine-cause-line.md` | Focused execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/write.rs` | Selects the quarantine line for the chat notice |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/cli/mod.rs` | Focused test for the quarantine line preference |
| [terminal-screen.md](../../feature-catalog/terminal-screen/terminal-screen.md) | Terminal screen catalog entry |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-199
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/quarantine-cause-line.md`
