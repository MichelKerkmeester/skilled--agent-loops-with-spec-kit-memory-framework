---
title: "Implementation Summary: Phase 8: other-recommendations"
description: "A hijack attempt in a request is now on record, a Linux host runs schedules as systemd user timers, the screen installs from a verified release without cargo, a report says which features have passing tests, and three more payloads are held to their contract."
trigger_phrases:
  - "other recommendations implementation summary"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/008-other-recommendations"
    last_updated_at: "2026-12-06T07:40:00Z"
    last_updated_by: "008-runtime-lane"
    recent_action: "Built six section 4 items and ran BOT-180 to BOT-183 on stub and pi"
    next_safe_action: "Dispatch Bots UI Release from main only on a new operator yes"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-008-other-recommendations"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Phase 8: other-recommendations

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 008-other-recommendations |
| **Completed** | 2026-12-07; the first release publish is waived (ADR-001) |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A message that tells your bot to ignore its instructions now leaves a warning on the request, the run record and `bots runs show`, and the bot still answers. A Linux host now runs your bot schedules as systemd user timers. A host without cargo can install the terminal screen from a release, once its contract, its checksum and its build attestation check out.

### Phase 8: other-recommendations

You get four new behaviours and two guards. The injection scan reads request text when the request is built and refuses nothing, so you can see how often it fires before anything blocks. Schedules on Linux go through the same install transaction as on macOS: a first install is held with no unit written, `bots schedule enable` writes a service and a persistent timer, and uninstall removes them. `bots ui --download` names what it will fetch, check and install, and waits for your typed `yes`. It installs a binary only when three checks pass. The SHA-256 against the release manifest catches a corrupted or lone swapped file. `gh attestation verify` ties the binary to the release workflow run from `main`, which catches a release someone replaced or built from another branch, and gives up after 60 seconds. It runs on a private copy that is not executable, so a binary that fails is never installed. `scripts/capability-report.cjs` tells you, per catalog feature, whether its listed tests passed, failed or did not run. The payload contract test catches a change to the chat transcript, the conversation list or the inbox that would break the screen while both suites stay green. `ARCHITECTURE.md` now places the project on the five harness axes.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `runtime/lib/injection-scan.ts` | Created | Six audit-only rules over request text |
| `runtime/lib/request-record.ts`, `request-drain.ts`, `runner.ts`, `run-record.ts`, `run-history.ts` | Modified | Carry and validate `injectionWarnings`, print the `runs show` warning |
| `runtime/lib/systemd-render.ts`, `systemd-seams.ts` | Created | Render systemd units and answer the installer's seams on Linux |
| `runtime/lib/installer.ts` | Modified | `defaultSeams` picks the systemd seams on Linux |
| `.skilled/bin/bots.cjs` | Modified | `ui --download`, and the typed-yes reader waits out `EAGAIN` |
| `scripts/bots-ui-release.cjs`, `scripts/capability-report.cjs` | Created | Release manifest and verify path; capability report |
| `.github/workflows/bots-ui-release.yml` | Created | A read-only build job for both darwin binaries and the manifest; a publish job, only with `publish: true`, alone holding write, id-token and attestation permissions, that attests each binary and uploads |
| `.github/workflows/bots-runtime.yml` | Modified | `bots-systemd` job on ubuntu-latest: the suite, `systemd-analyze calendar` and `systemd-analyze --user verify` on the goldens |
| `runtime/tests/{injection-scan,systemd-backend,ui-release,capability-report,payload-contract}.vitest.ts` and fixtures | Created | Suites, golden units and frozen payload shapes |
| INSTALL-GUIDE, USER-GUIDE, ARCHITECTURE, feature catalog, three READMEs | Modified | Each behaviour named where an operator reads it |
| Playbook BOT-180 to BOT-183 and the index | Created, Modified | One scenario per behaviour |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Each item was confirmed against the code, then its test was written and run red (kept in `evidence/red/`), then built and run green. The release path was built for aarch64 locally, its manifest written and verified, and `bots ui --download` driven by `expect` installed it and refused a tampered copy (`evidence/release-dry-run.txt`). Eight scenario runs by `pi-worker.sh` DeepSeek workers in detached tmux under `env -i` followed, recorded in `evidence/scenario-runs.md`. The full gate ran under `suite-lock.sh`. Nothing was pushed, published or installed.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The injection scan is audit only | A refusal on false alarms would block real requests before anyone knows the rate |
| Systemd behind the existing seams, not a second installer | Holds, read-back and removal stay one transaction on both platforms |
| A held systemd label writes no unit | launchd loads nothing for a disabled label, and an uninstall must leave nothing behind |
| Attestation pinned to `refs/heads/main` | `--signer-workflow` alone accepts the workflow dispatched from any branch, so a write-access holder could attest a binary from a branch; the publish runs from `main` (Q166) |
| Checksum plus build attestation | The manifest shares the release's trust, so it catches corruption only; ruling Q167 added the attestation, verified before the binary is installed or made executable |
| A cron line restricting both day fields renders two `OnCalendar=` lines | cron and launchd fire on either day; one systemd line would need both |
| `Persistent=true` on calendar timers only | systemd ignores it on an interval timer, and launchd does not catch up after power-off at all, so the docs say so rather than claim parity |
| The typed-yes reader fix lands in the shared reader | The build offer had the same `EAGAIN` failure at a real terminal |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| New suites | PASS: injection-scan 6, systemd-backend 10, ui-release 8, capability-report 4, payload-contract 3 |
| Scenario runs | PASS: BOT-180 to BOT-183 on the stub and on pi; three first external runs FAILED on a body defect and passed after the fix |
| Playbook validator | PASS: `scenarios=138 ... violations=0 warnings=0` |
| Review r2 reds | `evidence/r2/ui-release-red.txt` (3 failed: no `--source-ref`, a 5-second gh waited out and installed, the offer line) |
| Review r2 rerun | PASS: BOT-182 on the stub and on pi |
| r2 runtime `npm test` and typecheck | PASS: 101 files, 1883 passed (baseline 101 files, 1882), exit 0; typecheck exit 0 (`evidence/r2/gates.txt`) |
| Review r1 reds | `evidence/r1/systemd-render-red.txt` (4 failed, the P1 renders `Mon *-*-01 09:00:00`), `evidence/r1/ui-release-red.txt` (7 failed, a raw `EACCES` escaping) |
| Review r1 reruns | PASS: BOT-181 and BOT-182 on the stub and on pi |
| r1 runtime `npm test` and typecheck | PASS: 101 files, 1882 passed (baseline 101 files, 1873), exit 0; typecheck exit 0 (`evidence/r1/gates.txt`) |
| Runtime `npm test` and typecheck (first round) | PASS: 101 files, 1873 passed (baseline 96 files, 1842), exit 0; typecheck exit 0 |
| `validate.sh --strict` | PASS: `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The systemd units have been parsed by real systemd, not started by it.** The goldens, the stand-in `systemctl` and BOT-181 prove the files and the calls, and the `bots-systemd` CI job passed on draft PR #122 with `systemd-analyze calendar` and `--user verify` (AC-003, Q168). No timer has fired on a real Linux host.
2. **No release exists.** The operator merged into `main` without the release and waived the first publish (Q178, Q183, ADR-001), so `bots ui --download` refuses with `ui-download-failed` until someone dispatches `Bots UI Release` from `main` with `publish: true`. A download also needs `gh` signed in, since the attestation is fetched from GitHub.
3. **The x86_64 binary was not built locally.** That needs a rustup target install, which this lane may not do; the workflow builds it on macos-latest.
4. **`BOTS_UI_BIN` skips `--download`.** With that test seam set, `bots ui --download` starts the named binary and downloads nothing. The review counted it as minor, and it is left as is.

### Crate-side hand-off

These need files under `runtime/bots-tui/`, which this lane does not edit. The coordinator schedules them after the crate half of child 011. All four are done, in the crate lane and at the merge of child 011's crate half:

- Item 1: `ba9cb957bc6` added `a_quiet_minute_starts_few_cli_calls` to `tests/pty_smoke.rs`. It went red at 62 calls with the poll set to 250 ms (`evidence/crate-quiet-minute-red.txt`), and after review the budget is 11 calls at the quiet pace against 8 logged.
- Item 2: the sample already held the three fields since `46ac211ceba`.
- Item 3: `fixtureLag` is now empty. The payload contract test failed first on the stale entry (`evidence/red/fixture-lag-red.txt`) and passes with it emptied.
- Item 4: `6a90958e162` added the CI column, and `inbox.grant.json` keeps its "no reader yet" note.

The items as they were handed off:

1. **4.7 quiet-minute PTY test.** Add a test in `runtime/bots-tui/tests/` that starts the screen in a PTY with the fake CLI, leaves it idle for one minute and asserts the count of child CLI starts stays within the refresh budget, so a busy-loop refresh fails a test.
2. **4.1 `chat-list.json` sample.** Add `alias` at the top level and `title` and `titleSource` on each item of `conversations` in `runtime/bots-tui/tests/fixtures/payloads/chat-list.json`, matching `bots chat --list --json`.
3. **4.1 `fixtureLag`.** Once item 2 lands, empty the `fixtureLag` entry for `chat-list.json` in `runtime/tests/fixtures/payload-shapes.json`, so the payload contract test holds the sample to the full shape.
4. **4.1 fixtures README.** In `runtime/bots-tui/tests/fixtures/payloads/README.md`, add the CI column naming which suite checks each sample, and either give `inbox.grant.json` a reader or keep its "no reader yet" note.
<!-- /ANCHOR:limitations -->

---
