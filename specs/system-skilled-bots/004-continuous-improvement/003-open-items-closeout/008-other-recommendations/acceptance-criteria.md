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
| AC-003 | REQ-002 | Given a Linux CI runner, When `bots-runtime.yml` runs, Then the `bots-systemd` job runs the systemd suite, `systemd-analyze calendar` on each golden calendar and `systemd-analyze --user verify` on each golden unit with only the program word replaced | Built and parsed; the step's shell is dry-run here with a stand-in `systemd-analyze` (`evidence/r2/ci-verify-dry-run.txt`). The `bots-systemd` job passed on draft PR #122 at `d01cffff07f` on ubuntu-latest (ruling Q168): the systemd suite ran 12 passed and 1 skipped, `systemd-analyze calendar` normalised four golden calendars and `systemd-analyze --user verify` ran on seven golden units, every step `success`: [job 146019285567](https://github.com/MichelKerkmeester/skilled_harness-for-spec-driven-loops/actions/runs/47629740487/job/146019285567) | Met | - |
| AC-004 | REQ-003 | Given a release folder with a manifest, When `bots ui --download` runs at a terminal and the operator types yes, Then a binary whose SHA-256 and contract match is installed, a tampered one is refused with `ui-checksum-mismatch` and nothing written, and a run with no terminal is refused | `T/ui-release.vitest.ts`, 8 pass, red in `evidence/red/4.3-ui-release-red.txt` and `4.3-typed-yes-eagain-red.txt`; `evidence/release-dry-run.txt` (real aarch64 build, verify, install, tamper refusal); BOT-182 PASS on the stub and on pi | Met | - |
| AC-005 | REQ-004 | Given the release workflow, When nothing has been approved, Then no release is published, nothing is pushed and nothing is installed on this Mac, and only the publish job can write | `bots-ui-release.yml` parses with `build` holding `contents: read` and `publish` (`if: inputs.publish`, default false) alone holding `contents: write`, `id-token: write` and `attestations: write`; no push from this lane | Met | - |
| AC-006 | REQ-004 | Given the operator's yes, When `Bots UI Release` runs from `main` with `publish: true`, Then the release `bots-ui-contract-1` carries both darwin binaries, their build attestations and the manifest | Ruling Q166 answered yes. **Closes when:** child 010 dispatches `Bots UI Release` from `main` with `publish: true` after the main merge and the release lists both binaries and the manifest. **Who:** child 010. Rollback: `gh release delete bots-ui-contract-1 --cleanup-tag --yes` | Unmet | - |
| AC-007 | REQ-005 | Given the frozen shapes in `T/fixtures/payload-shapes.json`, When a chat transcript, conversation list or inbox payload changes shape while `PAYLOAD_CONTRACT` stays, Then `T/payload-contract.vitest.ts` fails | 3 pass; `evidence/red/4.1-payload-contract-red.txt` and `4.1-guard-fires.txt` show the guard failing on a changed shape | Met | - |
| AC-008 | REQ-006 | Given vitest and cargo results, When the capability report runs, Then a feature reads pass only when every listed test passed, fail on any failure, not run otherwise, and the report exits 1 on a failure | `T/capability-report.vitest.ts`, 4 pass, red in `evidence/red/4.4-capability-report-red.txt`; BOT-183 PASS on the stub and on pi (`features 36: pass 2, fail 1, not run 33`) | Met | - |
| AC-009 | REQ-007 | Given `ARCHITECTURE.md`, When a reader looks for where the project sits among agent harnesses, Then one row places it on the five axes | `rg -n 'Where it sits among agent harnesses' .skilled/skills/system-skilled-bots/ARCHITECTURE.md` prints one line | Met | - |
| AC-010 | REQ-008 | Given child 003 built 4.2, When this lane checks it, Then the property test exists and passes, and the 4.7 crate test is named for the coordinator | `git log --diff-filter=A` names `ac215285a78` (Spec `003-runtime-faults`); the gate runs `queue-property.vitest.ts`; the gate ran it among 101 files, 1873 passed (`evidence/gates.txt`); the handoff names the 4.7 PTY test | Met | - |
| AC-011 | REQ-009 | Given the finished lane, When the gate runs, Then `npm test` passes above 1842, typecheck exits 0, the playbook validator prints `violations=0` and `validate.sh --strict` prints `RESULT: PASSED` | `evidence/gates.txt`: 101 files, 1873 passed, exit 0, typecheck exit 0; after review r1 `evidence/r1/gates.txt`: 101 files, 1882 passed; after review r2 `evidence/r2/gates.txt`: 101 files, 1883 passed, exit 0, typecheck exit 0; playbook validator `violations=0`; `validate.sh --strict` `RESULT: PASSED` | Met | - |
| AC-012 | REQ-009 | Given the lane's commits, When the coordinator reviews them, Then no P0 or P1 finding stays open | `review-closeout-008-r1.md`: REVISE 0/1/7, every finding fixed in `6bb4fa5d3dc` (AC-013 to AC-018). `review-closeout-008-r2.md`: PASS 0/0/3, the three P2s fixed in the r2 round (AC-019) | Met | - |
| AC-013 | REQ-002 | Given a cron line that restricts both the date and the weekday, When it renders to a systemd timer, Then it fires on either, as cron and launchd do | `evidence/r1/systemd-render-red.txt` shows `Mon *-*-01 09:00:00`; now `0 9 1 * 1` renders `Mon *-*-* 09:00:00` and `*-*-01 09:00:00`, with `0 0 13 * 5`, `30 6 1,15 * 1`, `0 9 1 6 1` and the single-field forms tested, and the `both-days.timer` golden; BOT-181 prints `both days` on stub and pi | Met | - |
| AC-014 | REQ-003 | Given a downloaded binary, When gh is missing or `gh attestation verify --repo <repo> --signer-workflow <release workflow>` fails, Then the download refuses with exit 4 before the binary is installed or made executable, with no bypass | `evidence/r1/ui-release-red.txt` red; `T/ui-release.vitest.ts` covers the gh arguments, the private 0600 copy away from dest, the failed and missing verifier and the offer with no gh; BOT-182 shows the gh call, `ui-attestation-failed` and `ui-attestation-unavailable` with absent targets on stub and pi | Met | - |
| AC-015 | REQ-003 | Given a disk error while installing, or a redirect to a non-https address, When the download runs, Then it refuses `ui-install-failed` or `ui-download-insecure` with exit 4 and leaves no staged file | Red in `evidence/r1/ui-release-red.txt` (an uncaught `EACCES`); now a read-only folder and a rename onto a busy folder both refuse with the folder left clean, and a mocked fetch landing on `http:` refuses | Met | - |
| AC-016 | REQ-002 | Given a path, argument or value holding a control character, When it would be written into a unit, Then the render refuses `systemd-job-invalid` naming the key | Red in `evidence/r1/systemd-render-red.txt`; now newline, carriage return, NUL, DEL and tab are refused for each key; BOT-181 prints `newline in a path: systemd-job-invalid WorkingDirectory` | Met | - |
| AC-017 | REQ-009 | Given an interval timer, When it renders, Then it carries no `Persistent=`, and the docs say a calendar timer catches up after power-off where launchd does not | Red in `evidence/r1/systemd-render-red.txt`; `interval.timer` golden has no `Persistent=`; ARCHITECTURE, INSTALL-GUIDE, USER-GUIDE and the catalog say so; BOT-181 prints `interval timer persistent: no` | Met | - |
| AC-018 | REQ-009 | Given the docs, When a reader asks what each download check guards against, Then they say plainly that the checksum catches corruption only and the attestation catches a replaced release, and Linux linger is an operator step | INSTALL-GUIDE section 3.7's three-row check table and section 3.9's `loginctl enable-linger "$USER"` step; ARCHITECTURE, USER-GUIDE, the catalog, `scripts/README.md` and the script header agree | Met | - |
| AC-019 | REQ-003 | Given the attestation check, When gh verifies a download, Then it also requires `--source-ref refs/heads/main`, gives up after 60 seconds with `ui-attestation-timeout` and no private copy left, and CI verifies the golden ExecStart arguments with only the program word replaced | `evidence/r2/ui-release-red.txt` red (the argv lacked `--source-ref`, and a gh sleeping 5 seconds was waited out and installed); now `T/ui-release.vitest.ts` 15 pass, including a stand-in gh that sleeps against a 300 ms timeout; `evidence/r2/ci-verify-dry-run.txt` shows `ExecStart="/bin/true"` followed by the golden's own quoted arguments; BOT-182 rerun on stub and pi | Met | - |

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

AC-006 closes when child 010 publishes from `main` after the main merge (Q166); every other row is Met. AC-003 closed on the draft PR's `bots-systemd` job (Q168).
<!-- /ANCHOR:closure -->
