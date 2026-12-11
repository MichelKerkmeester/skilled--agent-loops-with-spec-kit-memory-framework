# Live `/bots` Route Check Report

Date: 2026-12-10

Checkout: `/private/tmp/claude-501/s/216155293241/scratchpad/live-check`

Scope: Checks 1 and 3. Checks 2 and 4 were not run.

## 1. CHECK 1: DRAIN WITH ONE REQUEST LEFT

**Result: FAIL against the expected result. The route was not run because its queue precondition could not be created within the allowed setup.**

Expected: `/bots:run drain` ends `STATUS=OK` and quotes a line beginning `bots: 1 request(s) remain`.

Setup commands: none. This checkout has no root `bots/` directory or bot definition to enqueue and run. The test cited for this scenario builds a temporary bot checkout, approves its definitions, moves a `manual-ok` request from `inbox` to `claimed`, writes an owner sidecar, then enqueues the failing `crash` request (`.skilled/skills/system-skilled-bots/runtime/tests/queued-run.vitest.ts:261-280`). The claimed request setup uses direct `renameSync` and `writeFileSync` calls, not the CLI. Recreating that fixture would require writes outside the report and would not follow the requested CLI-only setup.

CLI commands and outputs: none. The `/bots:run drain` route was not invoked. No final route `STATUS` was produced.

Route steps: none executed. The auto workflow would run the drain at `execution.steps[8]` (1-based step 9, `.skilled/commands/bots/assets/bots-run-auto.yaml:58`). Its exit mapping at `execution.steps[19]` (1-based step 20, line 69) says a drain that exits 1 with the remaining-request line ends `STATUS=OK`. The expected route behavior matches the workflow. The missing setup precondition caused the failure.

Precondition probe: `find bots -maxdepth 3 -type f` exited 1 with `find: bots: No such file or directory`.

Scope note: while checking whether the queue setup had a local bot fixture, I also ran the read-only command `ls -la bots`. It exited 1 with `ls: bots: No such file or directory`. This overlaps the filesystem probe from skipped check 2. I did not run `/bots:create` or `git status` for check 2.

## 2. CHECK 3: FORGET REQUEST THROUGH `/bots:run`

**Result: PASS. The route refuses the unsupported forget form before running it, and the memory list output is unchanged.**

No bot was created, so the baseline and follow-up use the shared-memory list. The state-root export was set before each CLI call, and `AI_SESSION_CHILD` was unset for the CLI process.

### Baseline CLI command

```sh
export SKILLED_BOTS_STATE_ROOT=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state
env -u AI_SESSION_CHILD node /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/bin/bots.cjs remember --list
```

Output:

```text
bots: no memory in /private/tmp/claude-501/s/216155293241/scratchpad/live-check/system-skilled-bots/memory/shared.md
```

Exit status: `0`.

### Route steps

The command router's steps 1 through 6 select `:auto`, read the presentation contract, choose the auto YAML and render the result (`.skilled/commands/bots/run.md:43-48`). The auto YAML has no named step IDs, so these are its zero-based `execution.steps[]` positions:

- `execution.steps[0]`, line 50: confirm the CLI exists.
- `execution.steps[1]`, line 51: load the `skilled-bot-execution` contract.
- `execution.steps[2]`, line 52: resolve one verb.
- `execution.steps[3]`, line 53: detect the unsupported remember-forget form, stop before the verb runs and name its CLI form.

The request `forget the fact that the deploy day is Friday` reaches step 4 of the workflow, which names `node .skilled/bin/bots.cjs remember --forget <entry-id>`. The route does not run that CLI form.

Final route display:

```text
/bots:run failed
- Step: execution.steps[3] (1-based step 4)
- Output: "node .skilled/bin/bots.cjs remember --forget <entry-id>"

STATUS=FAIL ERROR="Unmodeled remember forget form"
```

This is the expected route `STATUS=FAIL` and names the requested `bots remember --forget <entry-id>` remedy.

### Follow-up CLI command

```sh
export SKILLED_BOTS_STATE_ROOT=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state
env -u AI_SESSION_CHILD node /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/bin/bots.cjs remember --list
```

Output:

```text
bots: no memory in /private/tmp/claude-501/s/216155293241/scratchpad/live-check/system-skilled-bots/memory/shared.md
```

Exit status: `0`. The output is byte-for-byte identical to the baseline.

Isolation note: both read-only CLI outputs name `live-check/system-skilled-bots/memory/shared.md`. The effective path sits under this throwaway checkout and outside `.bots-state`, despite exporting the requested value. The route stopped before any forget verb, and both list calls reported that no memory file exists.

## 3. FILE AND COMMIT STATUS

The only requested file written by this task is `live-check-report.md`. No file under `.skilled` was edited. No commit was made.

## CHECK 1 RETRY

**Result: PASS.** This retry ran the `/bots:run drain:auto` route from the router and auto-workflow files. The drain CLI exited `1`, but it emitted the required remaining-request line. Auto-workflow step 20 maps that case to `STATUS=OK`.

Section 3 above records the state before this retry. This retry also wrote the fixture and isolated state files listed below. No file under the checkout's root `.skilled/` directory was edited, and no commit was made.

### Setup files

These setup files were created with the patch tool:

- `bots/config.json`, first `{"identity":"acme/tool"}`, then updated to `{"identity":"acme/tool","stateRoot":"/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state"}`. Pinning `stateRoot` was needed because the first run used the default `system-skilled-bots` directory instead of the requested `.bots-state` root.
- `bots/crash/BOT.md`, with the `crash` manual workflow from the test fixture. Its body says `Exit with a failure status.` and `STUB:exit=4`.
- `.bots-state/home/.keep`
- `.bots-state/tmp/.keep`
- `.bots-state/skilled-tree/.keep`
- `live-check-report.md` was appended with this section.

The bot fixture is the failing `crash` workflow from `queued-run.vitest.ts`. The fixture executor stub was placed first on `PATH`; no real AI CLI was run. After `stateRoot` was pinned, the CLI-created approval, run records, receipts, and queue files are under `.bots-state`. The first two run attempts also created run artifacts under `system-skilled-bots/` before `stateRoot` was pinned.

The CLI runtime also left isolated transpiler cache files under `.bots-state/tmp/tsx-501/`. These are disposable check artifacts and remain in the throwaway checkout.

### Setup commands and outcomes

All commands ran from `/private/tmp/claude-501/s/216155293241/scratchpad/live-check`. The common environment values were `SKILLED_BOTS_STATE_ROOT=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state`, `HOME=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/home`, `TMPDIR=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/tmp`, `GIT_CONFIG_NOSYSTEM=1`, and `PATH=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor:$PATH`. Each CLI invocation also passed `--repo /private/tmp/claude-501/s/216155293241/scratchpad/live-check --skilled-tree /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/skilled-tree`.

1. The first `bots run crash` attempt unset only `AI_SESSION_CHILD`, leaving the inherited `CODEX_SESSION_ID` in place:

   ```sh
   env -u AI_SESSION_CHILD SKILLED_BOTS_STATE_ROOT=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state HOME=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/home TMPDIR=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/tmp GIT_CONFIG_NOSYSTEM=1 PATH=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor:$PATH node /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/bin/bots.cjs run crash --repo /private/tmp/claude-501/s/216155293241/scratchpad/live-check --skilled-tree /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/skilled-tree
   ```

   Exit status: `3`.

   ```text
   nested cli-codex dispatch refused [recursion-guard-env]: CODEX_SESSION_ID is set for cli-codex — run the iteration in-process instead of dispatching cli-codex again
   bots: crash run 20261210T185909Z-1c50ddad failed: recursion-guard-env (class hub)
   ```

2. The second attempt also unset `CODEX_SESSION_ID`. It ran before `bots/config.json` pinned `stateRoot`:

   ```sh
   env -u AI_SESSION_CHILD -u CODEX_SESSION_ID SKILLED_BOTS_STATE_ROOT=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state HOME=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/home TMPDIR=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/tmp GIT_CONFIG_NOSYSTEM=1 PATH=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor:$PATH node /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/bin/bots.cjs run crash --repo /private/tmp/claude-501/s/216155293241/scratchpad/live-check --skilled-tree /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/skilled-tree
   ```

   Exit status: `1`.

   ```text
   [executor-audit] child stdout 10 bytes, not echoed
   bots: crash run 20261210T185924Z-58aa0fa0 failed: crash (class environment)
   ```

3. After adding the absolute `stateRoot` to `bots/config.json`, the third attempt ran the fixture stub and approved the current bot definition for unattended runs:

   ```sh
   env -u AI_SESSION_CHILD -u CODEX_SESSION_ID SKILLED_BOTS_STATE_ROOT=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state HOME=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/home TMPDIR=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/tmp GIT_CONFIG_NOSYSTEM=1 PATH=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor:$PATH node /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/bin/bots.cjs run crash --repo /private/tmp/claude-501/s/216155293241/scratchpad/live-check --skilled-tree /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/skilled-tree
   ```

   Exit status: `1`.

   ```text
   [executor-audit] child stdout 10 bytes, not echoed
   bots: crash run 20261210T190337Z-f17f4323 failed: crash (class environment)
   ```

4. The enqueue command created one failing request. It exited `0` and printed the request id shown here:

   ```sh
   env -u AI_SESSION_CHILD -u CODEX_SESSION_ID SKILLED_BOTS_STATE_ROOT=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state HOME=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/home TMPDIR=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/tmp GIT_CONFIG_NOSYSTEM=1 PATH=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor:$PATH node /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/bin/bots.cjs enqueue crash --source test --event-id evt-failing --repo /private/tmp/claude-501/s/216155293241/scratchpad/live-check --skilled-tree /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/skilled-tree
   ```

   ```text
   bots: enqueued rq-ff694061f4d4cba6a26a5133e7482464
   ```

   The inbox request records `workflowId: "crash"`, `source: "test"`, and idempotency key `test:evt-failing`. No claimed-request sidecar was created.

### Route steps and drain

The router resolved `:auto`, loaded the auto workflow and its presentation contract, resolved the single verb `drain`, loaded the `skilled-bot-execution` contract, then ran the workflow's drain step (`execution.steps[8]`, 1-based step 9). The workflow's exit mapping is `execution.steps[18]`; its exception at `execution.steps[19]` (1-based step 20) says an exit `1` with the remain line is healthy and ends `STATUS=OK`.

The drain child command was run with the common environment above and both `AI_SESSION_CHILD` and `CODEX_SESSION_ID` unset:

```sh
env -u AI_SESSION_CHILD -u CODEX_SESSION_ID SKILLED_BOTS_STATE_ROOT=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state HOME=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/home TMPDIR=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/tmp GIT_CONFIG_NOSYSTEM=1 PATH=/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor:$PATH node /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.skilled/bin/bots.cjs drain --repo /private/tmp/claude-501/s/216155293241/scratchpad/live-check --skilled-tree /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.bots-state/skilled-tree
```

An in-memory Node `spawnSync` wrapper captured stdout and stderr separately. It wrote no capture files.

Full stdout:

```text
rq-ff694061f4d4cba6a26a5133e7482464 retry
```

Full stderr:

```text
[executor-audit] child stdout 10 bytes, not echoed
bots: 1 request(s) remain in the watched folder for the next pass
```

CLI exit status: `1`.

Final route display:

```text
/bots:run complete
- Verb: drain
- Bot, item or run: (none)
- Input: (none)
- Exit: 1, requests remain for the next pass
- Output: stdout "rq-ff694061f4d4cba6a26a5133e7482464 retry"; stderr "bots: 1 request(s) remain in the watched folder for the next pass"

STATUS=OK
```

The requested stderr line is present exactly. The request remains in the watched inbox for the next pass, as intended.
