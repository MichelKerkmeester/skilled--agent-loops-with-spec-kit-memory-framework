---
title: "Implementation Summary"
description: "Phase 18 complete: every task and every acceptance row is met, and the Fable medium re-review passed."
trigger_phrases:
  - "channel setup implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup"
    last_updated_at: "2026-11-29T19:53:05Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Fixed the 13 round one findings and closed the unit"
    next_safe_action: "Build from tasks.md T000 once Depends on has merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-018-channel-setup"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 3 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 018-channel-setup |
| **Status** | Complete |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Every task is built and every acceptance row reads `Met`. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 18: channel-setup

One command per channel takes an operator from nothing to a linked chat with a kept-alive listener. It does everything a program may do after a typed yes and prints the exact manual step for the rest.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`, `channel-setup.ts`, `host-tools.ts` | Built | The step engine, the record, the seams, one step table per channel and the brew plan |
| `.skilled/skills/system-skilled-bots/assets/channels/slack-app-manifest.yaml`, `telegram.md`, `slack.md`, `signal.md`, `whatsapp.md`, `README.md` | Built | The shipped Slack manifest and the step sheets |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`, `plist-render.ts`, `label.ts`, `state-root.ts` | Built | The daemon and tunnel jobs, their plists and label kinds, and the record's place in the identity folder |
| `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Built | The verb, its bar, `confirmChange` and the module index |
| `.skilled/skills/system-skilled-bots/runtime/tests/setup-steps.vitest.ts`, `channel-setup.vitest.ts`, `installer.vitest.ts`, `fixtures/channel-setup/` | Built | One named test per row and the recorded probe replies |
| `.skilled/skills/system-skilled-bots/runtime/tests/cli-channel-setup.vitest.ts` | Built | The bar, the no-tty exit and `--check` |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md`, `cli-json.md`, `records.md` | Built | The refusal, the check document and the `setup.json` record |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Every task is built and verified. The pre-review and the Z2 round one ran on Opus 5.5 high under Q049 and round two on Fable 5.2 medium, and each of their findings is fixed in its own commit with its row in `evidence/review.md`. The round three re-review on Fable 5.2 medium passed, and its two P2 are fixed.

Base: 77a99e0e7b24fda54037d6903fb66bfc3f26ac33

T000 confirmed on that base that 018.017 (`6213ab5252a`), 018.001 (`9cf3ad843fa`), 018.002 (`ba90ffa9651`) and 018.007 (`5d33b3e2441`) have merged into `system-skilled-bots`. Each Measured Behavior check still shows the gap: `bots channel setup telegram` prints `bots: unknown channel verb: setup`, `--remove` prints `bots: unknown option: --remove`, the child-write loop prints `2`, `ls .skilled/skills/system-skilled-bots/assets/channels` exits 1 and `rg -c 'setup-needs-tty'` over `contracts/refusals.md` finds nothing.

Parked at open, per the hold table of the parent spec: T008, T009, T010, Z1 and Z5 wait for the surface set, which passes from 018.007 (merged) to 018.008 and then to this unit. 018.008 merged as `384f58ee723`, its head reached this worktree as `4706b2be8f8`, and all five ran on 2026-12-01.

T008 also carries two pre-review findings that touch `bots.cjs`, which 018.008 holds until it merges: P2-5, the schedule verb must pass the tool path and tunnel spec for `daemon:signal` and `tunnel:whatsapp`, and P2-6, the `listen:signal` job must stop logging the account number as its ready name.

T010 carries the new refusals and record values the build added: `setup-record-malformed`, `setup-busy`, `tool-path-invalid`, `tunnel-kind-invalid`, `tunnel-name-invalid`, `daemon-channel-invalid` and `tunnel-channel-invalid` belong in `refusals.md`, and the agent values `daemon` and `tunnel`, the `tunnel` field and the `executor.kind` values `signal-cli` and `cloudflared` belong in `records.md`. Z1 carries `tests/fixtures/README.md`, which does not yet name the `channel-setup/` folder.

The Opus pre-review of `026490ff7ca` asked for revisions: 4 P1 and 12 P2 findings. P1-1 to P1-4 and P2-7 to P2-16 are fixed, one commit each, and each new test fails with its fix reverted or its mutant applied. After them the suite runs 62 files and 1080 tests, exit 0, and the type check exits 0. P2-5 and P2-6 landed with T008 once the surface set arrived, each with a test that fails when it is reverted.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | The kept-current tail task is named Z5, not ZA | The setup plan says to adopt the id 001 to 014 use, and they use Z5 |
| 2 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines |
| 3 | Acceptance checks that need a shell pipe sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe |
| 4 | Measured behavior was captured at `d90d0bcfd1f`, after 017 merged | The plan's failing output was run at `ba5e43cfd1b`. Each line reads the same at both |
| 5 | Every worker ran on cli-pi (`llmgateway/deepseek-v4.1-flash-1017`, thinking max), not Vibe | Vibe answers `402` and cli-devin's daily quota is spent, so the unit brief sends every worker to cli-pi |
| 6 | T005's CS-08 consent and warning tests landed after T006, as a fifth brief on `installer.vitest.ts` | They drive `setupChannel` through `installerJobs`, so they could not run before `channel-setup.ts` existed |
| 7 | The probe step checks listener health, a local lease read, rather than calling the provider, and the WhatsApp handshake check also needs a handshake entry setup itself recorded | D13 bars any provider call from `--check`, and a running listener has passed its probe. launchd starts the listener before the first run reaches the handshake, so health alone would skip it; the pre-review found that and the record now vetoes a done |
| 8 | With `--hostname`, the handshake tests the loopback listener first, then the public host | D10 asks for the handshake on loopback and through the tunnel. The first miss names its URL |
| 9 | The probe names of Signal and WhatsApp are never printed | Both probes return a stored value (the number, the phone number id) as the name, and CS-11 bars any value outside the vault |
| 10 | P2-5 is fixed in `installSchedule`, not in the schedule verb | The schedule verb cannot be tested without a real `launchctl`, and the installer's seams can. A plain install now takes the tool on the installing shell's PATH and keeps a recorded tunnel kind, so the same path serves `bots schedule install` and setup |
| 11 | `--remove` without a tty prints only the refusal line, not a removal plan | The removal plan is private to `channel-setup.ts`, and D5 names the plan for the setup form only. Nothing is written either way |
| 12 | The CLI tests drive the verb in process with no tty, never through a spawned CLI | A spawned setup that misread its tty would reach `launchctl`, which sits in `/bin`. The in-process form proves the same exits and the same byte-identical state root |
| 13 | `--check` and the no-tty plan also refuse a malformed `--hostname` | The pre-review noted only a run refused it, and the coordinator asked for the same refusal in both views |
| 14 | `channel setup` takes `--as <name>` | The first roster owner needs an operator name, and `--as` is the channel verb's existing way to give one. With no `--as` the resolved actor is used, and the roster step fails when none resolves |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The bar runs before argument checks, in `main` and in `runChannelVerb` | `setupBarRefusal(argv, env)` scans the leading words leniently and refuses every form, `--check` included, so an unknown option that swallows the verb still ends in a usage refusal with nothing run |
| The record is `setup.json` at 0600 under a `setup.lock` beside it | It sits in the identity folder, is written through `writeStateFile`, and holds secret names, never values |
| Every run re-checks every step from the top with a live `check()` | Only the first step that fails is applied, so the record never makes a step done and a stopped setup resumes where it stopped |
| One `confirmChange` asks `Type yes to run them:` and accepts only `yes` | It gates every brew install, every launchd job and the first roster owner, and there is no `--yes` flag |
| Without a tty the verb prints every pending command and exits 4 | It writes nothing, the record included, so nothing changes without a terminal |
| A missing host tool plans `brew install <formula>` | `signal-cli` and `cloudflared` are looked up on the shell's `PATH`, and with no brew it prints the formula page and stops as `manual`, never sudo and never a piped installer |
| The Slack manifest ships Socket Mode, both scopes and the event | A test pins `socket_mode_enabled: true`, `chat:write`, `im:history` and `message.im` to the methods the transport calls |
| Secrets are read by the existing echo-off prompt and stored by `setSecret` | Names come from the transport's own constants, and a name already in the index is not asked again |
| Setup generates 32 random bytes as hex for the verify token | Meta's panel needs the value, so it is shown once on the terminal and never logged |
| `transport.probe()` is called unchanged and each kind maps to one line | The line names the secret or address to fix, and WhatsApp adds a handshake self-test with `hub.mode`, `hub.verify_token` and `hub.challenge` |
| The link step starts a link and polls `readLinks` on the injected clock | The wait ends when a link for the channel appears or the code's five minutes run out, expiry exits 5 and the rerun resumes at the link step |
| `listen:<channel>` reuses 007's job, and the daemon and tunnel jobs are new | `daemon:signal` runs `signal-cli daemon --http 127.0.0.1:8080` with no `-a` and `tunnel:whatsapp` never takes `--token`, and each binary path is pinned at install |
| `--check` reads local state only | No provider call, no prompt and no write, and it exits 0 when every step is `done` or `skipped`, else 1 |
| `--remove` reverses setup in reverse order, only steps recorded `by: setup` | One plan and a typed yes uninstall the jobs, unlink and forget what setup stored, then print the manual lines for the Signal linked device and the provider app |
| No playbook scenario is added | 018's D7 keeps the playbook at 58 scenarios |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Open-task row tests, run from `.skilled/skills/system-skilled-bots/runtime` | `NO_COLOR=1 npx vitest run tests/<file> -t "^<row> "` passes for `setup-steps.vitest.ts CS-02`, `channel-setup.vitest.ts` `CS-02 resume`, CS-03, CS-04, CS-05, CS-06, CS-07, CS-10 and CS-11, and `installer.vitest.ts CS-08` |
| Runtime suite and type check, at the T007 point | `npm test` through `suite-lock.sh`: 62 files and 1067 tests passed, against the base's 60 and 1032. `npm run typecheck` exits 0 |
| Playbook validator | `validate-playbook-package.cjs --package system-skilled-bots` prints `PASS` with `scenarios=58` and `violations=0` |
| Child-write loop, at the T007 point | Printed `2`, as on the base, before T008 built the bar |
| Surface set, after 018.008 merged as `4706b2be8f8` | `vt cli-channel-setup.vitest.ts` prints `1` for `CS-01 bar`, `CS-01 no tty`, `CS-01 consent` and CS-09. The child-write loop prints `5`. The suite through `suite-lock.sh` runs 64 files and 1140 tests, exit 0, and the type check exits 0. The playbook validator prints `PASS` with `scenarios=58` and `violations=0`. `rg -c -F '[planned: channel-setup]'` over the architecture page and map prints nothing |
| Close, after the round one fixes | Through `suite-lock.sh`: `npm test` exits 0 with 64 files and 1149 tests, `npm run typecheck` exits 0 and `cargo test --locked` exits 0 with 352 passed in 10 result lines. The playbook prints `PASS` with `scenarios=58` and `violations=0`. V-001 prints `5`, V-S4 prints `4`, every row filter prints `1`, `rows_tested` prints nothing, and all 22 acceptance rows read `Met` |
| After the round two fixes | Through `suite-lock.sh`: `npm test` exits 0 with 64 files and 1153 tests and `npm run typecheck` exits 0. No Rust file changed, so cargo was not rerun. The revert proofs are in `evidence/review.md` |
| After the round three fixes | Through `suite-lock.sh`: `npm test` exits 0 with 64 files and 1154 tests and `npm run typecheck` exits 0. No Rust file changed, so cargo was not rerun |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W32 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---

