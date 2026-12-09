---
title: "BOT-183 -- The capability report reads pass only when every listed test passed, fail on a failure and not run otherwise"
description: "This scenario proves that scripts/capability-report.cjs joins the shipped feature catalog to a real vitest JSON report and a cargo test log, prints pass for a feature whose listed tests all passed, fail for one with a failed test and not run for one whose tests did not run, exits 1 on a failure, and reads every feature as not run with no results."
version: 1.0.2.0
---

# BOT-183 -- The capability report reads pass only when every listed test passed, fail on a failure and not run otherwise

This document is the execution contract for `BOT-183`. It names the script, the files and the behaviour it proves, and it gives one bash block an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator runs six runtime test files with vitest's JSON reporter, writes a cargo test log in which the PTY smoke target failed, and runs the capability report over the shipped catalog. The report reads `pass` for the two features whose listed tests all ran and passed, `fail` for the terminal screen, `not run` for a feature whose tests were not in the results, and exits 1. With no results it reads every feature as not run and exits 0. A last bot run checks the CLI still runs a bot on the variant's executor.

### Why This Matters

The catalog names tests per feature and the playbook names manual scenarios, but nothing said which feature has a passing automated test today. A report that counted a missing result as a pass would claim coverage that does not exist.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the three verdicts against real results, the exit code, and not run for every feature without results.
- Real user request: `Which of my bot features actually have passing tests right now?`
- Prompt: `Which of my bot features actually have passing tests right now?`
- Expected execution process: run six vitest files to a JSON report, write a cargo log, run the report, run it again with no results, run one bot, then remove the world.
- Expected signals: `vitest: exit=0`, `foundations/capability-report ... pass automated 1/1`, `requests/request-queue ... pass automated 5/5`, `terminal-screen/terminal-screen ... fail`, `definition/bot-definition-contract ... not run`, `report: exit=1`, `no results: 36 not run of 36` with `exit=0`, and a completed bot run.
- Desired user-visible outcome: one table that tells a tested feature from an untested one, where a missing result never reads as a pass.
- Pass/fail: PASS if each verdict and both exits print as named. FAIL if a feature with an absent result reads pass, a failed target does not fail its feature, or the exits differ.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Which of my bot features actually have passing tests right now?`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH so `runtime: {kind: cli-codex}` answers `stub done` without a model, and once with `VARIANT=external`, where the bot is `runtime: {kind: cli-pi, model: glm-5.3-flash}` with `sandbox: read-only` and the last run is one short model call. The report steps are the same in both. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. Its two checks must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone, and never grade the wording of a model's reply.

### Commands

Run from the repository root in bash, once with the default `VARIANT=stub` and once with `VARIANT=external`. One block.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
REPORT="$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/capability-report.cjs"
STUB_DIR="$RT/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-cap" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
# Six runtime test files, reported as JSON: the capability report's own suite and the five the request queue lists.
(cd "$RT" && PATH="$(dirname "$NODE"):/usr/bin:/bin" "$NODE" node_modules/.bin/vitest run tests/capability-report.vitest.ts tests/request-record.vitest.ts tests/injection-scan.vitest.ts tests/request-queue.vitest.ts tests/dedupe.vitest.ts tests/identity-refusal.vitest.ts --reporter=json --outputFile="$W/vitest.json" > "$W/vitest.out" 2>&1); echo "vitest: exit=$?"
# A cargo test log in which the PTY smoke target failed and the pane target passed.
printf '%s\n' '     Running tests/panes.rs (target/debug/deps/panes-1a2b)' 'test result: ok. 12 passed; 0 failed; 0 ignored' '     Running tests/pty_smoke.rs (target/debug/deps/pty_smoke-3c4d)' 'test approve_one_item ... FAILED' 'test result: FAILED. 0 passed; 1 failed; 0 ignored' > "$W/cargo.txt"
"$NODE" "$REPORT" --vitest "$W/vitest.json" --cargo "$W/cargo.txt" > "$W/report.txt"; echo "report: exit=$?"
grep -E '^(foundations/capability-report|requests/request-queue|terminal-screen/terminal-screen|definition/bot-definition-contract|features) ' "$W/report.txt"
# With no results, nothing may read as a pass.
"$NODE" "$REPORT" --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);console.log("no results: "+j.features.filter(f=>f.status==="not run").length+" not run of "+j.features.length)})'; echo "no results: exit=${PIPESTATUS[0]}"
# The CLI still runs a bot on the variant's executor.
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
if [ "$VARIANT" = external ]; then
  command -v pi; echo "pi: exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "models: exit=$?"
  printf -- '---\nid: pb-cap\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n---\nReply with the single word ready and nothing else. Do not ask a question, run tools or edit files.\n' > "$W/checkout/bots/pb-cap/BOT.md"
  pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
else
  printf -- '---\nid: pb-cap\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer in one line.\n' > "$W/checkout/bots/pb-cap/BOT.md"
  pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
fi
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "bot world"
pbots run pb-cap; echo "run: exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots
```

### Expected

- `vitest: exit=0` and `report: exit=1`.
- `definition/bot-definition-contract` reads `not run` with `automated 0/<n>`, since none of its tests ran.
- `foundations/capability-report` reads `pass` with `automated 1/1  manual 1`.
- `requests/request-queue` reads `pass` with `automated 5/5`.
- `terminal-screen/terminal-screen` reads `fail`, because `tests/pty_smoke.rs` failed in the cargo log.
- The `features 36:` line counts `pass 2, fail 1, not run 33`.
- `no results: 36 not run of 36` and `no results: exit=0`.
- `bots: pb-cap run <run id> completed` and `run: exit=0`.
- External: the same lines, the last run one short model call.

### Evidence

The two exits, the four feature rows, the count line, the no-results line and the bot run line.

### Pass / Fail

- **Pass**: the four rows read as named, the counts match, the report exits 1 and the no-results read exits 0 with every feature not run.
- **Fail**: a feature whose tests did not run reads `pass`, the terminal screen does not read `fail`, or an exit differs.
- **Skip**: only when `node` or `git` is missing, or for `VARIANT=external` when `pi` is not on `PATH` or lists no `llmgateway` row for `glm-5.3-flash`, or when the recursion guard refuses the run, naming the blocker.

### Failure Triage

1. `vitest: exit=1`: read `$W/vitest.out` before the world is removed, since a failing suite is a runtime defect, not a report defect.
2. `requests/request-queue` reads `not run`: the vitest report's `testResults[].name` is an absolute path, and the report matches it by its suffix.
3. The count line names other totals: a catalog entry was added or removed, so recount the features in `feature-catalog/` before judging.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `status-and-inbox/capability-report-rows.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/scripts/capability-report.cjs` | The report |
| `.skilled/skills/system-skilled-bots/feature-catalog/` | The tables the report reads |
| `.skilled/skills/system-skilled-bots/runtime/tests/capability-report.vitest.ts` | The automated twin of this scenario |

---

## 5. SOURCE METADATA

- Group: Status And Inbox
- Playbook ID: BOT-183
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `status-and-inbox/capability-report-rows.md`
