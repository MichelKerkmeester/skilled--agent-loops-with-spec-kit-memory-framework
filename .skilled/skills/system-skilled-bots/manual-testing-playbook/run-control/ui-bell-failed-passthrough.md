---
title: "BOT-152 -- bots ui --bell-failed and --no-motion pass their switches to the screen binary"
description: "This scenario validates run control and recovery for `BOT-152`. It focuses on the `--bell-failed` and `--no-motion` switches travelling from `bots ui` to the `bots-ui` binary, and only when asked."
version: 1.0.4.0
---

# BOT-152 -- bots ui --bell-failed and --no-motion pass their switches to the screen binary

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-152`.

---

## 1. OVERVIEW

`bots ui --bell-failed` asks the screen to ring the terminal bell once for each failed run. The verb passes `--bell-failed` to the binary only when the operator typed it, and `--no-motion`, which draws the screen without animation as `BOTS_NO_MOTION=1` does, the same way. The stub variant points `BOTS_UI_BIN`, the verb's test seam, at a small script that speaks the payload contract and records the arguments it was given, so no terminal is needed. The external variant opens the real built screen, which is the screen lane's to teach the switch.

### Why This Matters

A failed run in the night is easy to miss on a screen nobody is watching; a bell is the cheapest alert.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-152` and confirm the expected signals without contradictory evidence.

- Objective: Prove `--bell-failed` and `--no-motion` reach the binary when typed and not otherwise.
- Real user request: `Ring the bell when one of my bots fails.`
- Prompt: `Ring the bell when one of my bots fails.`
- Expected execution process: write a stand-in binary, open the screen with and without the switch, and read the recorded arguments.
- Expected signals: `argv:` with `--bell-failed` for the first open, without it for the second, and with `--no-motion` for the third.
- Desired user-visible outcome: the operator's switch reaches the screen.
- Pass/fail: PASS if the switch appears once and only when typed. FAIL otherwise.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Ring the bell when one of my bots fails.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH and the `STUB:` lines in a bot body steer it without a model, and once with `VARIANT=external`, where `mkbot` gives the bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only`, the cli-pi builder composes `llmgateway/glm-5.3-flash`, and each run is one short model call. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. The two checks after the world is built must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone.

### Commands

Run from the repository root in bash, once with the default `VARIANT=stub` and once with `VARIANT=external`. One block.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
# mkbot <id> <extra frontmatter, one key per line> <stub body> <external body>
mkbot() {
  mkdir -p "$W/checkout/bots/$1"
  if [ "$VARIANT" = external ]; then
    SB='sandbox: read-only'; case "$2" in *sandbox:*) SB='';; esac
    { printf -- '---\nid: %s\nruntime: {kind: cli-pi, model: glm-5.3-flash}\n%s\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n%s\n---\n%s\n' "$1" "$SB" "$2" "$4"; } > "$W/checkout/bots/$1/BOT.md"
  else
    { printf -- '---\nid: %s\nruntime: {kind: cli-codex}\ndelivery: local-only\n%s\n---\n%s\n' "$1" "$2" "$3"; } > "$W/checkout/bots/$1/BOT.md"
  fi
}
commit() { git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "${1:-bot world}"; }
if [ "$VARIANT" = external ]; then
  command -v pi; echo "pi: exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "models: exit=$?"
  pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
else
  pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
fi
records() { "$NODE" -e 'const fs=require("fs"),p=require("path");for(const d of process.argv.slice(1))for(const f of fs.readdirSync(d).sort()){const r=JSON.parse(fs.readFileSync(p.join(d,f),"utf8"));console.log([r.identity.runId,r.identity.botId,r.dispatch.dispatchedAt,r.exit.reason,String(r.exit.class),String(r.exit.detail??null),"noUpdate="+(r.noUpdate===true),"session="+JSON.stringify(r.harnessSession??null)].join(" | "))}' "$W"/state/*/records; }
CONTRACT="$(cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime" && "$NODE" --import tsx -e 'import("./lib/contract.ts").then(m=>console.log(m.PAYLOAD_CONTRACT))')"; echo "contract: $CONTRACT"
printf '#!/bin/sh\nif [ "$1" = --version ]; then echo "bots-ui 0.0.0 contract %s"; exit 0; fi\necho "argv: $*" >> "%s/ui-argv.log"\nexit 0\n' "$CONTRACT" "$W" > "$W/bots-ui-standin"; chmod +x "$W/bots-ui-standin"
if [ "$VARIANT" = external ]; then
  BIN="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
  test -x "$BIN" && "$BIN" --help 2>&1 | grep -c -- '--bell-failed'
else
  BOTS_UI_BIN="$W/bots-ui-standin" "$NODE" "$BOTS_CLI" ui --bell --bell-failed --repo "$W/checkout" --skilled-tree "$W/skilled"; echo "exit=$?"
  BOTS_UI_BIN="$W/bots-ui-standin" "$NODE" "$BOTS_CLI" ui --bell --repo "$W/checkout" --skilled-tree "$W/skilled"; echo "exit=$?"
  BOTS_UI_BIN="$W/bots-ui-standin" "$NODE" "$BOTS_CLI" ui --no-motion --repo "$W/checkout" --skilled-tree "$W/skilled"; echo "exit=$?"
  cat "$W/ui-argv.log"
fi
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- Stub: all three opens print `exit=0`.
- Stub: the log holds three `argv:` lines; the first contains `--bell --bell-failed`, the second contains `--bell` and neither `--bell-failed` nor `--no-motion`, and the third contains `--no-motion`.
- External: the built binary's help names `--bell-failed` once, which needs the screen lane's build. Without that build, or when the help does not name it, the external run is a SKIP naming that blocker.

### Evidence

The contract line, all three opens with exits and the three `argv:` lines, or the external help count.

### Pass / Fail

- **Pass**: the switch reaches the binary when typed and is absent when not.
- **Fail**: the switch is missing from the first open or present in the second.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker. The external variant needs the screen lane's built binary with the switch, and is a SKIP naming that blocker until it lands. The `--no-motion` binary also lands with the screen lane, so its external check is left to that lane's rerun.

### Failure Triage

1. `ui-contract-mismatch`: the stand-in prints another contract number. Check the `contract:` line.
2. No `--bell-failed` in the first line: read `uiVerb` in `.skilled/bin/bots.cjs`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/ui-bell-failed-passthrough.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | `uiVerb` passes `--bell-failed` and `--no-motion` |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-ui.vitest.ts` | CLI coverage, `--bell-failed` and `--no-motion` |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-152
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/ui-bell-failed-passthrough.md`
