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
    last_updated_by: "cycle-04"
    recent_action: "Cycle 04 reviewed the CLI UX and landed fourteen fixes to help, refusals and setup"
    next_safe_action: "Cycle 05 reviews the tests: gaps, flaky ones and coverage of recent changes"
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
| **Completed** | In progress, cycle 04 of the overnight loop on 2026-12-04 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The loop is running. Each cycle reviews one area of the bots skill with four CLI model lanes, confirms each finding against the code and fixes the confirmed ones with a test that fails first. The per-cycle record is `cycles.md`. The last cycle replaces this section with the summary for the operator.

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
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A run request can still share a resume's key through another source.** `bots enqueue <bot> --source webhook --key <item-id>` still lands on the resume's slot. Only someone who copies a needs-you item id as a key hits it; operator question 17 decides the namespace change.
<!-- /ANCHOR:limitations -->

---
