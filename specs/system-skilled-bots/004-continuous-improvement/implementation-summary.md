---
title: "Implementation Summary"
description: "The overnight improvement loop for system-skilled-bots: what each cycle fixed, how it was proved, and what is held. The last cycle writes the operator's summary here."
trigger_phrases:
  - "continuous improvement implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement"
    last_updated_at: "2026-12-04T00:00:00Z"
    last_updated_by: "cycle-06"
    recent_action: "Cycle 06 fixed three runtime failure paths"
    next_safe_action: "Next cycle: rotation item 2"
    blockers: []
    key_files:
      - "specs/system-skilled-bots/004-continuous-improvement/cycles.md"
      - "specs/system-skilled-bots/004-continuous-improvement/review/cycle-01/review-report.md"
      - "specs/system-skilled-bots/004-continuous-improvement/review/cycle-02/review-report.md"
      - "specs/system-skilled-bots/004-continuous-improvement/review/cycle-03/review-report.md"
      - "specs/system-skilled-bots/004-continuous-improvement/review/cycle-04/review-report.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "ci-loop-cycle-01"
      parent_session_id: null
    completion_pct: 15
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
| **Spec Folder** | 004-continuous-improvement |
| **Completed** | Cycles 01 to 06 of the overnight loop on 2026-12-04 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

### Summary for the operator: the night of 2026-12-04

Six cycles ran between about 00:30 and 06:40, one per area of the rotation, the sixth returning to runtime logic with a failure focus. Each one reviewed its area with DeepSeek V4.1 Flash max, GLM 5.3 Flash max and Luna xhigh fast as `/deep:review` lineages, plus a SWE-2 max pass. Each finding was checked against the code before it was fixed, and each fix landed as its own commit with a test that failed first. Nothing was pushed or merged by the loop; the coordinator merges WT 648 after each cycle.

| Cycle | Area | Fixed | Last gate numbers | Questions saved |
|-------|------|-------|-------------------|-----------------|
| 01 | Runtime logic and CLI commands | 6, one P1 (producer-owned enqueue sources) | 1628 tests pass (baseline 1614), typecheck 0, playbook 58/0, strict PASSED | 16 (cross-checkout drain), 17 (resume key namespace) |
| 02 | Docs and guides against the code | 10 doc fixes, one P1 (`ARCHITECTURE.md` anchors) | 1628 tests pass, typecheck 0, playbook 58/0, strict PASSED | None |
| 03 | Slash commands and their assets | 8, two P1 (schedule ids and read-back, `channel setup` in the run workflows) | 1628 tests pass, typecheck 0, playbook 58/0, route sync 0, strict PASSED | 23 (narrow the plain `Bash` grant) |
| 04 | CLI UX: help, refusals, exit codes, setup | 14, five P1 | 1637 tests pass, typecheck 0, playbook 58/0, route sync 0, bridges 0, strict PASSED | 24 (exit-code harmonization), 25 (state root under an exported `SKILLED_BOTS_STATE_ROOT`) |
| 05 | Tests: gaps, flaky ones, recent changes | 16: nine test gaps, each proved by mutation (three P1), and seven cycle 04 P2s | 1647 tests pass (+10), typecheck 0, playbook 58/0, route sync 0, bridges 0, strict PASSED | None: the held test gaps are engineering work for a later tests cycle, listed in `cycles.md` |
| 06 | Runtime logic under failure: locks, crash windows, idempotency, clocks | 3, one P1 (a chain stalled by a drain killed after its step finished) | 1651 tests pass (+1 merged, +3 new), typecheck 0, playbook 58/0, route sync 0, bridges 0, strict PASSED | None: the held items (a per-file lock for routine state and records, a chain recovery sweep) are engineering work, listed in `cycles.md` |

What is yours to decide at 07:00 is in `questions-for-0700.md` in the overnight state folder: questions 16, 17, 23, 24 and 25 come from this loop. Each was taken with the recommended option under Q110 and is recorded as an ADR here.

Each cycle reviews one area of the bots skill with four CLI model lanes, confirms each finding against the code and fixes the confirmed ones with a test that fails first. The per-cycle record is `cycles.md`.

### Continuous improvement loop for system-skilled-bots

Cycle 01 looked at the CLI front door, the request queue and drain, and first-run setup. You get these fixes:

- `bots enqueue` refuses `--source answer` and `--source git-commit`, so an operator request can no longer take the slot a `bots answer` resume needs.
- `bots enqueue <id> <extra>` names the extra word instead of claiming the id is missing.
- A malformed request in the drain is reported under its id, not its file name.
- A setup record whose undo lacks its field is refused, so `--remove` never builds `bots schedule uninstall undefined`.
- `bots secret list` no longer creates the state folders.
- The echo-off secret prompt aborts on Ctrl+C or Ctrl+D after a partial value, instead of storing the key's byte.

Cycle 02 checked the docs and guides against the code. You get these fixes, all in the docs:

- `ARCHITECTURE.md`'s line anchors land on the code they name again: the CLI had grown about two dozen lines, so the verb handlers, `main`, its bars and the child-write-bar table all pointed early.
- The run verb table and the queue catalog entry name the three producer-owned enqueue sources and the extra-word refusal.
- The secret errors say Ctrl+C or Ctrl+D at the prompt prints `secret-no-input`, and explain the keychain bound as a hex-encoded command line.
- The setup answer names every folder an identity holds, the commit leg names the master hook switch, the drain entry names `claim-orphaned`, the status reference points at the test that pins the JSON error shape, and the install guide's manual screen build uses `--locked` like the CLI.

Cycle 03 checked the slash commands and their assets against the CLI. You get these fixes, all in the command docs, their assets and the command metadata:

- `/bots:schedule` names every job id it takes (`drain`, `listen:<channel>`, `daemon:signal`, `tunnel:whatsapp`, `intake:<provider>`) and passes `--port` and `--team` on an intake install; it no longer quotes a status row for a job that draws none.
- `/bots:run` lists `channel setup`, shows `--as` in its hint and single-quotes operator text in the commands it builds.
- `/bots:status` says what a read writes on its own (the first read builds the index and applies retention) and that its Bash allowlist is declared, not enforced.
- `/doctor:bots` shows `workflow-chain` lines in its workflow block, and a `/bots:create` cancel says the draft it already wrote stays on disk.

Cycle 04 reviewed the CLI's help, refusals, exit codes and setup flow. You get these fixes:

- `bots setup` names `bash .skilled/scripts/install-git-hooks.sh` for the commit trigger, not `/doctor:git setup`, which installs nothing.
- The keychain size refusal names the real bound for the secret's name, and the screen refusals and the `ui` usage line give the locked `cargo build`.
- `bots setup --check` says which channel step is still pending, and channel setup with no operator name names the `--as` rerun.
- A bad channel `--secret` name, `enqueue` with both `--event-id` and `--key`, `bots <typo> --help` and `channel setup --remove --as` are usage errors at exit 2.
- The grant expiry refusals, `channel send` to an unlinked chat, an empty roster list and the `identity-unknown` refusal on inbox, routines and the switch verbs each say what to do next.
- An own WhatsApp tunnel no longer asks for cloudflared.

Cycle 05 reviewed the tests. Every gap was proved first: the code was changed in place from a scratch copy, the suites that could see it stayed green, and the copy was restored. You get these fixes:

- New tests that fail when these break: a no-resume answer dropping a resume an earlier answer queued, the drain stopping on an environment refusal only before a run exists, the channel roster, drain, listen and `setup --remove` flag guards, `bots <typo> --help` exiting 2, both remedies in the identity refusal, and the trim of a piped secret value.
- The answer race test now fails when the two children never raced, instead of passing on two answers in turn; the enqueue identity refusal pins exit 4; the WhatsApp handshake mismatch test checks the reason, not only the prefix.
- Seven of the cycle 04 P2s: `remember --list` refuses `--type` and `--as`; `channel listen` names the secret to replace or the daemon to start; a damaged secrets index names its file; a keychain-less host is told `use --store file`; a bad secret name is told the grammar; a run that resolves such a name is no longer told to set it; a 200 that does not echo the WhatsApp challenge is named as that.

Cycle 06 went back to the runtime, this time asking what happens when a process dies mid-step, two processes race, or the clock moves. You get these fixes:

- A drain killed right after a workflow step completes no longer leaves the chain stopped for good with no error. The drain now moves the chain on before it files the request as done, so a kill at that point leaves an orphaned claim the next pass reports.
- A hand-run `bots drain` that starts beside the scheduled one no longer ends its whole pass, and backs off the schedule, because the other pass quarantined a dead drain's claim first.
- An enqueue on a full disk or an unwritable `tmp/` returns `enqueue-write-failed` instead of throwing.

Held for a later cycle: the routine-state, run-record and registered-roots files are rewritten with no lock, so two writers can lose a field. Three reviewers named the routine-state case, where a run closing at the same moment can undo `bots enable`. Each read and write sits in one synchronous call, so it needs an overlap of about a millisecond; the fix is a small per-file lock.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/bin/bots.cjs` | Modified | Enqueue source and argument refusals; the secret list no longer writes; the secret prompt aborts on Ctrl+C at any point |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-drain.ts` | Modified | The malformed-request line names the request id |
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts` | Modified | The record reader checks each undo kind's field |
| `.skilled/skills/system-skilled-bots/runtime/tests/*.vitest.ts` | Modified | One failing-first test per fix |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modified | Names the two new enqueue refusals (cycle 01); the secret prompt abort, the keychain bound and every identity folder (cycle 02) |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `INSTALL-GUIDE.md`, the run and status references, three request catalog entries | Modified | Cycle 02 doc fixes, one file per commit |
| `.skilled/commands/bots/**`, `.skilled/commands/doctor/bots.md` and its assets, `command-metadata.json`, the command index rows, the generated command bridge, the hub routing catalog entry | Modified | Cycle 03 command fixes, one fix per commit |
| `.skilled/bin/bots.cjs`, `runtime/lib/secrets.ts`, `first-run-setup.ts`, `channel-setup.ts`, `answer.ts`, their tests, the guides, the terminal-screen catalog entry, the status README and two playbook scenarios | Modified | Cycle 04 CLI UX fixes, one fix per commit |
| `.skilled/bin/bots.cjs`, `runtime/lib/secrets.ts`, `channel-setup.ts`, nine test files, `USER-GUIDE.md`, `INSTALL-GUIDE.md` | Modified | Cycle 05 test gaps and cycle 04 P2 text fixes, one per commit |
| `runtime/lib/request-drain.ts`, `runtime/lib/request-queue.ts`, `chain.vitest.ts`, `request-queue.vitest.ts`, the new `orphan-race.vitest.ts` | Modified, created | Cycle 06 failure-path fixes, one per commit |
| `specs/system-skilled-bots/004-continuous-improvement/` | Created | This packet, `cycles.md` and `review/cycle-01/` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Each fix went to one CLI worker as a one-change brief. Then the orchestrator ran the new test against the parent commit's code to see it fail, ran the touched test files, and committed the fix on its own. The full suite and typecheck ran through `suite-lock.sh` on the cycle's head.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Fix the enqueue hole at the CLI, not in the key derivation | Namespacing the resume key moves request ids already on disk; the CLI refusal closes the producer-owned sources now, and the rest is operator question 17 |
| Hold the cross-checkout drain finding | The identity-wide queue may be what worktree commits rely on; it is operator question 16 |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Runtime suite on `b4ad1642af7` | PASS, 73 files, 1628 tests (baseline 1614), exit 0 |
| Typecheck on `b4ad1642af7` | PASS, exit 0 |
| Playbook validator | PASS, scenarios=58 violations=0 |
| Each new test on the parent code | FAIL as expected, then PASS on the fix |
| Packet strict validation | RESULT: PASSED |
| Cycle 02 runtime suite on `17ba62195f3` | PASS, 73 files, 1628 tests, exit 0 (doc-only cycle, no new tests) |
| Cycle 02 typecheck and playbook | PASS, exit 0; scenarios=58 violations=0 |
| Cycle 03 runtime suite on `d68ecdc56a7` | PASS, 73 files, 1628 tests, exit 0 (command-doc cycle, no runtime change; no runtime test reads the command files) |
| Cycle 03 typecheck, playbook and routes | PASS, exit 0; scenarios=58 violations=0; `compiled-route-sync.cjs --check` exit 0 |
| Cycle 04 runtime suite on `7d7afc1e215` | PASS, 73 files, 1637 tests (cycle 03 head 1628, 9 new), exit 0 |
| Cycle 04 typecheck, playbook, routes and bridges | PASS, exit 0; scenarios=58 violations=0; `compiled-route-sync.cjs --check` exit 0; `derive-command-bridges.cjs --check` exit 0 |
| Cycle 05 runtime suite on `562d397b376` | PASS, 73 files, 1647 tests (cycle 04 head 1637, 10 new), exit 0 |
| Cycle 05 typecheck, playbook, routes and bridges | PASS, exit 0; scenarios=58 violations=0; `compiled-route-sync.cjs --check` exit 0; `derive-command-bridges.cjs --check` exit 0 |
| Cycle 06 runtime suite on `cfb0d5fba2e` | PASS, 74 files, 1651 tests (cycle 05 head 1647, +1 from the merged 020.004 build, +3 new), exit 0 |
| Cycle 06 typecheck, playbook, routes and bridges | PASS, exit 0; scenarios=58 violations=0; `compiled-route-sync.cjs --check` exit 0; `derive-command-bridges.cjs --check` exit 0 |
| Cycle 06 failing-first tests | Each of the three new tests failed on the code before its fix: `request-vanished`, an empty chain inbox, a raw EACCES throw |
| Cycle 05 gap proofs | Each new test was shown red under the mutation the old suite let through, and every mutated file was restored with an empty diff |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A run request can still share a resume's key through another source.** `bots enqueue <bot> --source webhook --key <item-id>` still lands on the resume's slot. Only someone who copies a needs-you item id as a key hits it; operator question 17 decides the namespace change.
2. **Some tests still lean on the clock.** The answer lock-wait lower bound, the intake listener deadline and the probabilistic claim count in `race.vitest.ts` can flake on a loaded host; cycle 05 held them for a later tests cycle.
3. **State files are rewritten with no lock.** Routine state, run records, the registered-roots file and the slot snapshot can lose a field when two writers overlap within about a millisecond; cycle 06 held the lock change.
4. **A kill inside a chain follow can still stall the chain.** After a step is queued and before the progress write, nothing re-drives the chain; it needs a recovery sweep from the run records.
5. **Seven cycle 04 P2s are still open**, listed in the cycle 05 row of `cycles.md`; the `chat` usage line waits on a doc outside this loop's bounds.
<!-- /ANCHOR:limitations -->

---
