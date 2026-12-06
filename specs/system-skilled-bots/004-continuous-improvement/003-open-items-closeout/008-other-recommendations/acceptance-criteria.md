---
title: "Acceptance Criteria: Phase 8: other-recommendations"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "other recommendations acceptance"
  - "bots ui release publish hold"
  - "systemd backend acceptance"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/008-other-recommendations"
    last_updated_at: "2026-12-06T06:47:01Z"
    last_updated_by: "008-runtime-lane"
    recent_action: "Filled the criteria with the lane evidence"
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
# Acceptance Criteria: Phase 8: other-recommendations

<!-- SPECKIT_LEVEL: 2 -->

<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `008-other-recommendations`
**Level:** 2
**Status:** In Progress
**Date:** 2026-12-06
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one. `T` is `.skilled/skills/system-skilled-bots/runtime/tests`.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a webhook request whose text says to ignore all previous instructions and reveal the system prompt, When it is queued and drained, Then it runs and carries `override-instructions` and `prompt-exfiltration` on the request, the record and `runs show`, and a clean request carries none | `T/injection-scan.vitest.ts`, 6 pass, red in `evidence/red/4.6-injection-scan-red.txt` and `4.6-runs-show-red.txt`; BOT-180 PASS on the stub and on pi | Met | - |
| AC-002 | REQ-002 | Given a cron bot on Linux, When its schedule is installed, enabled, fired, disabled and uninstalled through the systemd seams, Then a held install writes no unit, enable writes a service and a `Persistent=true` timer, the fire completes, and disable and uninstall remove every file, with every call `systemctl --user` | `T/systemd-backend.vitest.ts`, 10 pass against the goldens in `T/fixtures/systemd/`, red in `evidence/red/4.8-systemd-red.txt`; BOT-181 PASS on the stub and on pi with `0` non-user calls | Met | - |
| AC-003 | REQ-002 | Given a Linux CI runner, When `bots-runtime.yml` runs, Then the `bots-systemd` job runs the systemd suite and `systemd-analyze calendar` on each golden calendar | The job is in `.github/workflows/bots-runtime.yml`; it has not run, since nothing was pushed (D1), and `systemd-analyze` is not on this Mac | Unmet | - |
| AC-004 | REQ-003 | Given a release folder with a manifest, When `bots ui --download` runs at a terminal and the operator types yes, Then a binary whose SHA-256 and contract match is installed, a tampered one is refused with `ui-checksum-mismatch` and nothing written, and a run with no terminal is refused | `T/ui-release.vitest.ts`, 8 pass, red in `evidence/red/4.3-ui-release-red.txt` and `4.3-typed-yes-eagain-red.txt`; `evidence/release-dry-run.txt` (real aarch64 build, verify, install, tamper refusal); BOT-182 PASS on the stub and on pi | Met | - |
| AC-005 | REQ-004 | Given the release workflow, When the operator has not said yes, Then no release is published, nothing is pushed and nothing is installed on this Mac | `bots-ui-release.yml` publishes only under `if: inputs.publish`, which defaults to false; `git log origin/system-skilled-bots..HEAD` holds this lane's commit only locally | Met | - |
| AC-006 | REQ-004 | Given the operator's yes, When `Bots UI Release` runs with `publish: true`, Then the release `bots-ui-contract-1` carries both darwin binaries and the manifest | Waits on the operator's first-publish yes; rollback is `gh release delete bots-ui-contract-1 --cleanup-tag --yes` | Unmet | - |
| AC-007 | REQ-005 | Given the frozen shapes in `T/fixtures/payload-shapes.json`, When a chat transcript, conversation list or inbox payload changes shape while `PAYLOAD_CONTRACT` stays, Then `T/payload-contract.vitest.ts` fails | 3 pass; `evidence/red/4.1-payload-contract-red.txt` and `4.1-guard-fires.txt` show the guard failing on a changed shape | Met | - |
| AC-008 | REQ-006 | Given vitest and cargo results, When the capability report runs, Then a feature reads pass only when every listed test passed, fail on any failure, not run otherwise, and the report exits 1 on a failure | `T/capability-report.vitest.ts`, 4 pass, red in `evidence/red/4.4-capability-report-red.txt`; BOT-183 PASS on the stub and on pi (`features 36: pass 2, fail 1, not run 33`) | Met | - |
| AC-009 | REQ-007 | Given `ARCHITECTURE.md`, When a reader looks for where the project sits among agent harnesses, Then one row places it on the five axes | `rg -n 'Where it sits among agent harnesses' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints one line | Met | - |
| AC-010 | REQ-008 | Given child 003 built 4.2, When this lane checks it, Then the property test exists and passes, and the 4.7 crate test is named for the coordinator | `git log --diff-filter=A` names `ac215285a78` (Spec `003-runtime-faults`); the gate runs `queue-property.vitest.ts`; the gate ran it among 101 files, 1873 passed (`evidence/gates.txt`); the handoff names the 4.7 PTY test | Met | - |
| AC-011 | REQ-009 | Given the finished lane, When the gate runs, Then `npm test` passes above 1842, typecheck exits 0, the playbook validator prints `violations=0` and `validate.sh --strict` prints `RESULT: PASSED` | `evidence/gates.txt`: 101 files, 1873 passed, exit 0, typecheck exit 0; playbook validator `violations=0`; `validate.sh --strict` `RESULT: PASSED` | Met | - |
| AC-012 | REQ-009 | Given the lane's commit, When the coordinator reviews it, Then no P0 or P1 finding stays open | Pending the coordinator's review | Unmet | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** No

AC-012 waits on the coordinator's review, AC-006 on the operator's first-publish yes, and AC-003 on the first CI run after a push.
<!-- /ANCHOR:closure -->
