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
    next_safe_action: "Coordinator review; operator decides the first release publish"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-008-other-recommendations"
      parent_session_id: null
    completion_pct: 85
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
| **Completed** | In progress, 2026-12-06: built and verified, review and the first publish open |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A message that tells your bot to ignore its instructions now leaves a warning on the request, the run record and `bots runs show`, and the bot still answers. A Linux host now runs your bot schedules as systemd user timers. A host without cargo can install the terminal screen from a release whose checksum it checks first.

### Phase 8: other-recommendations

You get four new behaviours and two guards. The injection scan reads request text when the request is built and refuses nothing, so you can see how often it fires before anything blocks. Schedules on Linux go through the same install transaction as on macOS: a first install is held with no unit written, `bots schedule enable` writes a service and a persistent timer, and uninstall removes them. `bots ui --download` names what it will fetch, check and install, waits for your typed `yes`, and installs a binary only when its SHA-256 matches the release manifest. `scripts/capability-report.cjs` tells you, per catalog feature, whether its listed tests passed, failed or did not run. The payload contract test catches a change to the chat transcript, the conversation list or the inbox that would break the screen while both suites stay green. `ARCHITECTURE.md` now places the project on the five harness axes.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `runtime/lib/injection-scan.ts` | Created | Six audit-only rules over request text |
| `runtime/lib/request-record.ts`, `request-drain.ts`, `runner.ts`, `run-record.ts`, `run-history.ts` | Modified | Carry and validate `injectionWarnings`, print the `runs show` warning |
| `runtime/lib/systemd-render.ts`, `systemd-seams.ts` | Created | Render systemd units and answer the installer's seams on Linux |
| `runtime/lib/installer.ts` | Modified | `defaultSeams` picks the systemd seams on Linux |
| `.skilled/bin/bots.cjs` | Modified | `ui --download`, and the typed-yes reader waits out `EAGAIN` |
| `scripts/bots-ui-release.cjs`, `scripts/capability-report.cjs` | Created | Release manifest and verify path; capability report |
| `.github/workflows/bots-ui-release.yml` | Created | Builds both darwin binaries and the manifest; publishes only with `publish: true` |
| `.github/workflows/bots-runtime.yml` | Modified | `bots-systemd` job on ubuntu-latest |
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
| Checksum manifest, no attestation | It is the pattern the review named; attestation is offered to the operator as a question |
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
| Runtime `npm test` and typecheck | PASS: 101 files, 1873 passed (baseline 96 files, 1842), exit 0; typecheck exit 0 |
| `validate.sh --strict` | PASS: `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The systemd units have not run on a real systemd host.** The goldens, the stand-in `systemctl` and the scenario prove the files and the calls; the `bots-systemd` CI job proves the calendars once the branch is pushed.
2. **No release exists yet.** `bots ui --download` refuses with `ui-download-failed` until the operator publishes the first release.
3. **The x86_64 binary was not built locally.** That needs a rustup target install, which this lane may not do; the workflow builds it on macos-latest.
4. **The crate halves are open.** The crate's `chat-list.json` sample lacks three fields, and the 4.7 PTY test is for the crate lane.
<!-- /ANCHOR:limitations -->

---
