---
title: "Implementation Summary"
description: "Planned state of phase 18: nothing is built yet."
trigger_phrases:
  - "channel setup implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/018-channel-setup"
    last_updated_at: "2026-11-29T19:53:05Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Planned the phase"
    next_safe_action: "Build from tasks.md T000 once Depends on has merged"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-018-channel-setup"
      parent_session_id: null
    completion_pct: 0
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
| **Status** | Draft |
| **Completed** | Not yet |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built yet. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 18: channel-setup

One command per channel takes an operator from nothing to a linked chat with a kept-alive listener. It does everything a program may do after a typed yes and prints the exact manual step for the rest.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/setup-steps.ts`, `channel-setup.ts`, `host-tools.ts` | Planned | The step engine, the record, the seams, one step table per channel and the brew plan |
| `.skilled/skills/system-skilled-bots/assets/channels/slack-app-manifest.yaml`, `telegram.md`, `slack.md`, `signal.md`, `whatsapp.md`, `README.md` | Planned | The shipped Slack manifest and the step sheets |
| `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts`, `plist-render.ts`, `label.ts`, `state-root.ts`, `lib/README.md` | Planned | The verb, the jobs, the plists, the identity folder and the module index |
| `.skilled/skills/system-skilled-bots/runtime/tests/setup-steps.vitest.ts`, `channel-setup.vitest.ts`, `cli-channel-setup.vitest.ts`, `installer.vitest.ts`, `fixtures/channel-setup/` | Planned | One named test per row and the recorded probe replies |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/refusals.md`, `cli-json.md`, `records.md` | Planned | The refusal, the check document and the `setup.json` record |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | The kept-current tail task is named Z5, not ZA | The setup plan says to adopt the id 001 to 014 use, and they use Z5 |
| 2 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines |
| 3 | Acceptance checks that need a shell pipe sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe |
| 4 | Measured behavior was captured at `d90d0bcfd1f`, after 017 merged | The plan's failing output was run at `ba5e43cfd1b`. Each line reads the same at both |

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
| Goal criteria and acceptance rows | Not run. Each fails today, because nothing is built. |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. The phase diff line count at Z4 would confirm or correct the level.
2. **The W32 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---

