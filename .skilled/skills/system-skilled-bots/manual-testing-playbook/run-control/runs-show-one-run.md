---
title: "BOT-150 -- bots runs show prints what one run did, its answer included"
description: "This scenario validates run control and recovery for `BOT-150`. It focuses on `bots runs show <run-id> [--json] [--all]` printing a run's exit, delivery, kept worktree and redacted answer, staying within the checkout's repository, and being refused inside a bot run."
version: 1.0.3.0
---

# BOT-150 -- bots runs show prints what one run did, its answer included

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `BOT-150`.

---

## 1. OVERVIEW

`bots runs show <run-id>` finds the run's record under the checkout's identity, or under any identity of the state root with `--all`, and prints one fact per line: the run, the bot and identity, the dispatch time and source, the exit with class and detail, duration and cost, each delivery entry, a kept worktree with its branch and `git diff --shortstat`, the run folder, then the answer. The answer is read back from the run folder's stdout log, which the post-run scan already redacted, and checked again against every stored secret. `--json` prints `{version, run}`. An id no record names exits 4 with `run-unknown`. A bot run, marked by `SKILLED_BOT_RUN_ID`, is refused with exit 2 and `child-read-refused`, because the answer may be another bot's. The read writes nothing.

### Why This Matters

`bots runs` lists every run but could not say what one of them answered without opening files by hand.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `BOT-150` and confirm the expected signals without contradictory evidence.

- Objective: Prove `runs show` prints a run's exit and answer in text and JSON, and refuses an unknown id.
- Real user request: `What did my bot answer in its last run?`
- Prompt: `What did my bot answer in its last run?`
- Expected execution process: build one bot, run it, then show the run in text and JSON, and show an id that does not exist.
- Expected signals: `run <run id>`, `exit converged`, an `answer:` block, the same in JSON, and `run-unknown` with exit 4.
- Desired user-visible outcome: the operator reads one run's answer with one command.
- Pass/fail: PASS if both forms carry the exit and answer and the unknown id exits 4. FAIL otherwise.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `What did my bot answer in its last run?`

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
mkbot pb-answer 'trigger: {kind: manual}
isolation: shared' 'Tidy the notes.' 'Reply with exactly: Tidied four notes. Do not run tools or edit files.'
commit
pbots enable pb-answer >/dev/null 2>&1
pbots run pb-answer; echo "exit=$?"
RUN="$(records | cut -d' ' -f1)"
pbots runs show "$RUN"; echo "exit=$?"
pbots runs show "$RUN" --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);console.log("json: version="+j.version+" bot="+j.run.botId+" exit="+j.run.exit.reason+" answer="+JSON.stringify(j.run.answer))})'
pbots runs show 20261205T000000Z-00000000; echo "exit=$?"
pbots runs show "$RUN" --all | head -1; echo "all: exit=$?"
SKILLED_BOT_RUN_ID=r-child pbots runs show "$RUN"; echo "child: exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots records mkbot commit
```

### Expected

- The run prints `completed` and `exit=0`.
- The text form prints `run <run id>`, `bot pb-answer (local/bots-playbook)`, `exit converged`, a `run folder` line and `answer:` followed by the answer, then `exit=0`. The stub answer is `stub done`; the external answer is `Tidied four notes.` or close to it.
- The JSON line prints `json: version=1 bot=pb-answer exit=converged answer="<the same answer>"`.
- The unknown id prints `run-unknown` on stderr and `exit=4`.
- `--all` prints `run <run id>` and `all: exit=0`.
- The bot-run read prints `bots: child-read-refused: runs show prints run answers and runs no form inside a bot run` and `child: exit=2`.

### Evidence

The run line, the text form with exit, the JSON line and the unknown id with exit.

### Pass / Fail

- **Pass**: both forms carry the exit and the answer, the unknown id exits 4, `--all` finds the run and the bot-run read exits 2.
- **Fail**: the answer is missing from either form, or the unknown id exits 0.
- **Skip**: only when node, git or the runtime dependencies are missing, when the recursion guard refused a command with exit 3, or, for the external variant, when `pi` or its llmgateway login is missing, naming that blocker.

### Failure Triage

1. `answer: none` for a converged run: read `readRunAnswer` in `runtime/lib/runner.ts`.
2. Exit 2 on `runs show`: the parse branch is missing. Read `parseArgs` for `runs` in `.skilled/bin/bots.cjs`.
3. External, `No API key found for the selected model` in a run: pi had no llmgateway credential. Run `pi auth check --provider llmgateway` and log in again; the run is a SKIP.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `run-control/runs-show-one-run.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | `runShowVerb` and `keptTreeDiffStat` |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-history.ts` | `findRunRecord` scoped to one identity, `runDetail` and `formatRunDetail` |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | `readRunAnswer` reads and rescans the answer |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-logic.vitest.ts` | CLI coverage |

---

## 5. SOURCE METADATA

- Group: Run Control
- Playbook ID: BOT-150
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `run-control/runs-show-one-run.md`
