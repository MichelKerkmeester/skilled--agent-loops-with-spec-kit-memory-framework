# Stage 3 CLI Scenario Report

## 1. RUN CONTEXT

I ran five focused Vitest scenarios. They cover six requested behaviors because BOT-198 checks both command asset parity and drift detection. All five final runs passed their playbook pass rules.

Four CLI or terminal scenarios did not run. Their setup requires Git writes that the task forbids. BOT-103 also builds a binary under `.skilled`, which the task forbids. These four rows are marked FAIL to satisfy the requested binary verdict format. They mean not run, not an observed runtime failure.

For every executed scenario, I created a new `SKILLED_BOTS_STATE_ROOT` under this checkout and ran the test process with `AI_SESSION_CHILD` unset. I added `--configLoader runner --no-cache` after Vitest's default config loader tried to write into the linked `node_modules/.vite-temp` path. The default attempt failed before reaching the test. The changed flags affect config loading and caching only.

No scenario text mismatch was observed in the executed set. The four blocked scenarios have no runtime evidence, so their wording remains unassessed.

---

## 2. BOT-153: CHAT EXIT LEAVES THE RUN WAITING

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/chat-to-busy-bot-waits.md`

Pass rule: the busy notice prints with exit 6, and a later drain answers the queued message.

Command: not run. The scenario setup calls `git init`, then its `commit` helper calls `git add -A` and `git commit`. Those writes are prohibited by the task. Its external variant also invokes `pi`, an AI CLI that the task forbids.

Output: not run. No CLI behavior was observed.

Exit status: N/A.

Verdict: FAIL. The pass rule was not demonstrated. This is a blocked run, not an observed failure of the shipped chat behavior.

---

## 3. BOT-103: FAILURE NOTICES

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/notices-by-item.md`

Pass rule: captured terminal bytes count `asks=1 failed=1 count=0`, and the block exits 0.

Command: not run. The scenario requires `cargo build --release` to write the binary under `.skilled/skills/system-skilled-bots/runtime/bots-tui/target`. It also initializes, stages and commits files in throwaway Git repositories. The task forbids both the `.skilled` write and Git writes.

Output: not run. No terminal session or notice bytes were captured.

Exit status: N/A.

Verdict: FAIL. The pass rule was not demonstrated. This is a blocked run, not an observed failure of the shipped notice behavior.

---

## 4. BOT-200: STOP NOTICE AT THE FATIGUE THRESHOLD

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/worktree-and-delivery/fatigue-stop-notice.md`

Pass rule: the named test passes, sees two failure notices, sends the second to `desktop:oncall`, confirms the bot is disabled and leaves one fatigue item open.

The named test asserts those outcomes in `tests/delivery.vitest.ts:232`. It checks two notices, the second target, the disabled switch and one open fatigue item.

Attempt 1 command:

```bash
set -e
REPO_ROOT="$(git rev-parse --show-toplevel)"
STATE_ROOT="$(mktemp -d "$REPO_ROOT/.stage3-bot-200.XXXXXX")"
printf 'state-root: %s\n' "$STATE_ROOT"
cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
set +e
env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT="$STATE_ROOT" pnpm exec vitest run tests/delivery.vitest.ts -t "switches a bot off at the repository threshold"
TEST_EXIT=$?
set -e
printf 'exit=%s\n' "$TEST_EXIT"
exit "$TEST_EXIT"
```

Attempt 1 output:

```text
state-root: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-bot-200.qqTUP6
failed to load config from /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime/vitest.config.ts

⎯⎯⎯⎯⎯⎯⎯⎯
⎯⎯⎯⎯⎯⎯⎯⎯ Startup Error ⎯⎯⎯⎯⎯⎯⎯⎯
[Error: EPERM: operation not permitted, open '/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime/node_modules/.vite-temp/vitest.config.ts.timestamp-1796935232358-c123c7e76d99a8.mjs'] {
  errno: -1,
  code: 'EPERM',
  syscall: 'open',
  path: '/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime/node_modules/.vite-temp/vitest.config.ts.timestamp-1796935232358-c123c7e76d99a8.mjs'
}



exit=1
```

Attempt 1 exit status: 1. The test did not start.

Attempt 2 command:

```bash
set -e
REPO_ROOT="$(git rev-parse --show-toplevel)"
STATE_ROOT="$(mktemp -d "$REPO_ROOT/.stage3-bot-200.XXXXXX")"
printf 'state-root: %s\n' "$STATE_ROOT"
cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
set +e
env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT="$STATE_ROOT" pnpm exec vitest run tests/delivery.vitest.ts -t "switches a bot off at the repository threshold" --configLoader runner --no-cache
TEST_EXIT=$?
set -e
printf 'exit=%s\n' "$TEST_EXIT"
exit "$TEST_EXIT"
```

Attempt 2 output:

```text
state-root: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-bot-200.zLWSlo

 RUN  v4.1.12 /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime

[executor-audit] child stdout 10 bytes, not echoed
[executor-audit] child stdout 10 bytes, not echoed

 Test Files  1 passed (1)
      Tests  1 passed | 24 skipped (25)
   Start at  21:41:14
   Duration  6.16s (transform 455ms, setup 0ms, import 599ms, tests 5.47s, environment 0ms)

exit=0
```

Attempt 2 exit status: 0.

Verdict: PASS. The focused assertion and command passed.

---

## 5. BOT-195: FAILED INTAKE NOTE

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/intake-failure-note.md`

Pass rule: the named test confirms the exact note `note: intake:clickup is loaded and its last run exited with code 4`, then exits 0. The assertion is in `tests/status.vitest.ts:1014`.

Command:

```bash
set -e
REPO_ROOT="$(git rev-parse --show-toplevel)"
STATE_ROOT="$(mktemp -d "$REPO_ROOT/.stage3-bot-195.XXXXXX")"
printf 'state-root: %s\n' "$STATE_ROOT"
cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
set +e
env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT="$STATE_ROOT" pnpm exec vitest run tests/status.vitest.ts -t "prints one note that names the job and the code launchd last exited with" --configLoader runner --no-cache
TEST_EXIT=$?
set -e
printf 'exit=%s\n' "$TEST_EXIT"
exit "$TEST_EXIT"
```

Output:

```text
state-root: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-bot-195.vgLAr7

 RUN  v4.1.12 /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime


 Test Files  1 passed (1)
      Tests  1 passed | 48 skipped (49)
   Start at  21:41:31
   Duration  971ms (transform 500ms, setup 0ms, import 660ms, tests 227ms, environment 0ms)

exit=0
```

Exit status: 0.

Verdict: PASS. The test's exact-note assertion passed.

---

## 6. BOT-023: NEEDS-YOU STATUS ROWS INCLUDE DELIVERY

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/status-json-open-item.md`

Pass rule: text status, JSON status and the inbox show the same open item id, and JSON parses. The text row must end with `delivery slack:queued`.

Command: not run. The scenario creates throwaway Git repositories, then stages and commits the bot world. The task forbids those Git writes.

Output: not run. No status, JSON or inbox output was produced.

Exit status: N/A.

Verdict: FAIL. The pass rule was not demonstrated. This is a blocked run, not an observed failure of the shipped status output.

---

## 7. BOT-196: DONE-FOLDER RETENTION BOUND

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/done-request-retention.md`

Pass rule: the named test keeps `rq-b.json` and `rq-c.json`, deletes `rq-a.json`, preserves the claimed, seen and quarantine fixtures, and exits 0. The assertions are in `tests/status-index.vitest.ts:317`.

Command:

```bash
set -e
REPO_ROOT="$(git rev-parse --show-toplevel)"
STATE_ROOT="$(mktemp -d "$REPO_ROOT/.stage3-bot-196.XXXXXX")"
printf 'state-root: %s\n' "$STATE_ROOT"
cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
set +e
env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT="$STATE_ROOT" pnpm exec vitest run tests/status-index.vitest.ts -t "keeps the newest done requests and removes the rest, leaving the claimed, seen and quarantine folders alone" --configLoader runner --no-cache
TEST_EXIT=$?
set -e
printf 'exit=%s\n' "$TEST_EXIT"
exit "$TEST_EXIT"
```

Output:

```text
state-root: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-bot-196.9fIW62

 RUN  v4.1.12 /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime


 Test Files  1 passed (1)
      Tests  1 passed | 22 skipped (23)
   Start at  21:41:37
   Duration  626ms (transform 232ms, setup 0ms, import 334ms, tests 214ms, environment 0ms)

exit=0
```

Exit status: 0.

Verdict: PASS. The focused retention assertions passed.

---

## 8. BOT-197: QUARANTINED ANSWER REQUEUED

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-run/quarantined-resume-requeued.md`

Pass rule: the second answer requeues the original request id once, one inbox copy exists and the quarantine copy remains. The assertions are in `tests/answer.vitest.ts:233`.

Command:

```bash
set -e
REPO_ROOT="$(git rev-parse --show-toplevel)"
STATE_ROOT="$(mktemp -d "$REPO_ROOT/.stage3-bot-197.XXXXXX")"
printf 'state-root: %s\n' "$STATE_ROOT"
cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
set +e
env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT="$STATE_ROOT" pnpm exec vitest run tests/answer.vitest.ts -t "answers again once the resume is quarantined and queues a fresh resume" --configLoader runner --no-cache
TEST_EXIT=$?
set -e
printf 'exit=%s\n' "$TEST_EXIT"
exit "$TEST_EXIT"
```

Output:

```text
state-root: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-bot-197.FrpvSW

 RUN  v4.1.12 /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime


 Test Files  1 passed (1)
      Tests  1 passed | 58 skipped (59)
   Start at  21:41:42
   Duration  1.05s (transform 458ms, setup 0ms, import 606ms, tests 369ms, environment 0ms)

exit=0
```

Exit status: 0.

Verdict: PASS. The test confirmed the same id, one inbox copy and retained quarantine entry.

---

## 9. BOT-198: COMMAND ASSETS MATCH THE CLI AND CATCH DRIFT

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/hub-routing/command-assets-match-cli.md`

Pass rule: all seven tests pass. They check that route commands parse through the CLI, owned options are covered, and mutations that remove `--scope` or a verb owner fail.

Command:

```bash
set -e
REPO_ROOT="$(git rev-parse --show-toplevel)"
STATE_ROOT="$(mktemp -d "$REPO_ROOT/.stage3-bot-198.XXXXXX")"
printf 'state-root: %s\n' "$STATE_ROOT"
cd "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
set +e
env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT="$STATE_ROOT" pnpm exec vitest run tests/command-assets.vitest.ts --configLoader runner --no-cache
TEST_EXIT=$?
set -e
printf 'exit=%s\n' "$TEST_EXIT"
exit "$TEST_EXIT"
```

Output:

```text
state-root: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-bot-198.NvDK0H

 RUN  v4.1.12 /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime


 Test Files  1 passed (1)
      Tests  7 passed (7)
   Start at  21:41:51
   Duration  235ms (transform 10ms, setup 0ms, import 29ms, tests 128ms, environment 0ms)

exit=0
```

Exit status: 0. The drift assertions are named in `tests/command-assets.vitest.ts:305`, `:312` and `:318`.

Verdict: PASS for both requested behaviors. The asset parity checks and deliberate drift checks passed.

---

## 10. BOT-025: COMMIT HOOK REFUSAL LINE

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/commit-enqueues-request.md`

Pass rule: every commit exits 0, the first commit queues one request keyed to its SHA, later commits queue none, no run record appears, and the no-identity commit prints one refusal line ending with the switch-off remedy.

Command: not run. The scenario requires multiple `git init`, `git add` and `git commit` operations to exercise the real post-commit hook. The task forbids Git writes.

Output: not run. No hook refusal line was captured.

Exit status: N/A.

Verdict: FAIL. The pass rule was not demonstrated. This is a blocked run, not an observed failure of the shipped hook.

---

## 11. FINAL VERDICT TABLE

| Scenario ID | Behavior | Verdict |
|---|---|---|
| BOT-153 | Chat exit leaves the run waiting | FAIL |
| BOT-103 | Failure notices | FAIL |
| BOT-200 | Stop notice at the fatigue threshold | PASS |
| BOT-195 | Failed intake note | PASS |
| BOT-023 | Needs-you status rows include delivery | FAIL |
| BOT-196 | Done-folder retention bound | PASS |
| BOT-197 | Quarantined answer requeued | PASS |
| BOT-198 | Command assets match shipped behavior | PASS |
| BOT-198 | Command asset drift test | PASS |
| BOT-025 | Commit hook refusal line | FAIL |
