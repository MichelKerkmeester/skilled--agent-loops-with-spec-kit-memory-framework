# Worker guide: one bots-ui playbook scenario

You write ONE new scenario file in `.skilled/skills/system-skilled-bots/manual-testing-playbook/<group>/<slug>.md`. Do not edit any other file. Do not run git. No em dashes anywhere.

## Format

Copy the exact structure of `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/banner-and-overlay.md`:
frontmatter (`title: "BOT-NNN -- <name>"`, `description:` one sentence starting "This scenario proves", `version: 1.0.0.0`), the H1, the one-line intro, then `## 1. OVERVIEW` (with `### Why This Matters`), `## 2. SCENARIO CONTRACT` (Objective, Real user request, Prompt, Expected execution process, Expected signals, Desired user-visible outcome, Pass/fail), `## 3. TEST EXECUTION` (`### Prompt`, `### Commands`, one `### Turn N -- ...` per step, `### Expected`, `### Evidence`, `### Pass / Fail` with **Pass**, **Fail**, **Skip**, `### Failure Triage`), `## 4. SOURCE FILES` (Playbook Sources table with `[manual-testing-playbook.md](../manual-testing-playbook.md)`, Implementation And Test Anchors table), `## 5. SOURCE METADATA` (Group, Playbook ID, Canonical root source, Feature file path).
The Prompt line must be identical in section 2 and section 3.

## The world block

Every scenario's `### Commands` holds ONE bash block that starts with these lines verbatim (add bots or a stand-in reply only where your brief says):

```bash
# 1. Build the binary once, then a throwaway world with one chat bot.
REPO_ROOT="$(git rev-parse --show-toplevel)"
cargo build --release --locked --manifest-path "$REPO_ROOT/.skilled/crates/bots-tui/Cargo.toml"; echo "exit=$?"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.skilled/crates/bots-tui/target/release/bots-ui"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
mkdir -p "$W/checkout/bots/pb-chat" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state" "$W/bin"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-chat\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer the chat.\n' > "$W/checkout/bots/pb-chat/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "chat bot"
penv() { env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$W/bin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$@"; }
pbots() { penv "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout"; }
pui() { penv TERM="${TERM:-xterm-256color}" "$UI" --repo "$W/checkout" --skilled-tree "$REPO_ROOT" "$@"; }
pbots enable pb-chat >/dev/null 2>&1; echo "exit=$?"
# 2. Open the screen. Do the turns below in it, then press Ctrl+D twice to leave.
pui
```

The block ends with a read of what the scenario changed (for example `pbots chat pb-chat --transcript --json`) and then:

```bash
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f penv pbots pui
```

The stub executor answers every chat send with the one-line reply `stub done`. For a scripted reply, the brief gives a stand-in: a file `$W/reply.md` and an executable `$W/bin/codex` written with
`printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "codex-cli 0.0.0-standin"; exit 0; fi\ncat >/dev/null\ncat "%s/reply.md"\n' "$W" > "$W/bin/codex" && chmod +x "$W/bin/codex"`
placed before step 2. `$W/bin` comes first on PATH, so it wins over the stub.

## Turns

Each `### Turn N -- <what the operator sees>` names the exact keys or mouse action, then `- Expected:` lines that quote the screen text exactly as the source draws it. Find every quoted string with `rg -n '<text>' .skilled/crates/bots-tui/src` before you write it; if you cannot find it, do not quote it. Keys come from `.skilled/crates/bots-tui/src/keys.rs` and the README KEYS table.

## Rules the validator checks

- Verdict words are only PASS, FAIL and SKIP. Every **Skip** line names its blocker: no interactive terminal, `cargo` missing, or the release binary failing to build.
- No absolute developer path (nothing starting with /Users or /private). No dates of a past run. No `{placeholder}` left.
- Use the next sentence in the scenario: "Run this from a real interactive terminal, never from inside an AI runtime session, because the recursion guard refuses a chat send whose ancestry names an executor."
- Source anchors cite real files with real line numbers you checked.
- `## 5. SOURCE METADATA` Group is the folder's display name given in the brief.
