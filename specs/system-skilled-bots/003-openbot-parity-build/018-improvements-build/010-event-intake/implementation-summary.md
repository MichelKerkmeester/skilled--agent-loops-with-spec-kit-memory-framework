---
title: "Implementation Summary"
description: "Phase 10 is built, reviewed and closed: every task, both reviews and every acceptance row."
trigger_phrases:
  - "event intake implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/010-event-intake"
    last_updated_at: "2026-12-01T12:00:00Z"
    last_updated_by: "018-010-orchestrator"
    recent_action: "Closed the phase at Z4 after the round one fixes"
    next_safe_action: "The coordinator merges the child into system-skilled-bots"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-010-event-intake"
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
| **Spec Folder** | 010-event-intake |
| **Status** | Complete |
| **Completed** | 2026-12-01 |
| **Level** | 3 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Every task is built: T000 to T008 and Z1 to Z5. The briefs parked at open ran once 018.018 merged and once 009 handed this unit the surface set. The round one review passed with 11 P2, each fixed in its own commit, and every acceptance row reads `Met`. The 018 plan unit wrote this folder's docs on 2026-11-29.

### Phase 10: event-intake

An operator-side loopback intake will verify, dedupe and filter ClickUp, GitHub and Linear events and enqueue the matching bot. It is the front half of an event-driven run, so the operator gets a listener that verifies, dedupes, filters and enqueues.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/event-intake.ts`, `event-adapters.ts`, `tests/event-intake.vitest.ts` and fixtures | Planned | The listener, the adapter table and its tests |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts`, `request-queue.ts`, `repo-config.ts`, `plist-render.ts`, `installer.ts`, `label.ts`, `state-root.ts`, `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/runtime/lib/README.md` | Planned | The seen markers, the retention key, the `intake` job and the verb |
| `.skilled/skills/system-skilled-bots/assets/recipes/clickup-code-review/` | Planned | The worked-case recipe |
| `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts`, `repo-config.vitest.ts` | Planned | The retention and config tests |
| `specs/system-skilled-bots/003-openbot-parity-build/contracts/records.md`, `cli-json.md`, `refusals.md` | Planned | The new fields, the verb's output and the refusal |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Not delivered yet. Z4 fills this section after the build.

Base: 384f58ee72311c20d31817b734388c1efbc9a53f

T000 ran on 2026-12-01 in the worktree cut from `system-skilled-bots` at that commit. 018.017, 018.001, 018.006, 018.007 and 018.008 read `Complete` in their `spec.md` and have merged. The Measured Behavior check still shows the gap: `SKILLED_BOT_RUN_ID=x node .skilled/bin/bots.cjs intake listen clickup 2>&1 | head -1` prints `bots: unknown verb: intake`.

Parked at open, by the hold table of the parent `spec.md`:

| Parked brief | What frees it |
|--------------|---------------|
| The `state-root.ts` brief of T005 | 018.018 merged. Freed and closed, see below |
| The `installer.ts`, `plist-render.ts` and `label.ts` briefs of T006 | 018.018 merged. Freed and built, see below |
| The `bots.cjs` brief of T006 | The surface set |
| T008, Z1 and Z5 | The surface set |

### Open tasks built before the surface stop

Every brief ran on cli-pi at `llmgateway/deepseek-v4.1-flash-1017` with `--thinking max`, at most two live workers, because Vibe is out of budget and cli-devin's daily quota is spent. Each brief carried the host-safety rule. No brief failed, so no retry was spent.

| Task | Brief | Verify, run by the orchestrator |
|------|-------|---------------------------------|
| T001 | `decision-record.md`, the adapter table and the intake shapes | `rg -c '^\| (clickup\|github\|linear) \|'` on it prints `3` |
| T002 | `event-adapters.ts` | `vt event-intake.vitest.ts "WF-09 linear"` and `"WF-09 github"` each print `1` |
| T003 | `event-intake.ts` | `vt event-intake.vitest.ts "WF-09 clickup"` prints `1`. `127.0.0.1` occurs twice and `0.0.0.0` never |
| T004 | The fixtures and `event-intake.vitest.ts`, in two briefs | `"WF-09 paused"` and `"WF-09 secret"` each print `1`, and the file ran 13 tests at the first surface stop, all passing |
| T005 | The `repo-config.ts`, `request-record.ts` and `request-queue.ts` briefs, with their tests | `vt request-queue.vitest.ts WF-18` prints `1`. The task stays open for its parked `state-root.ts` brief |
| T007 | `assets/recipes/clickup-code-review/` | The recipe gate prints `PASS` for all six recipes, `vt recipe-gate.vitest.ts WF-13` prints `1` and the gallery holds 6 folders |

Four mutations each fail the intake tests and pass again once restored: dropping the paused check, signing a re-serialised body, skipping the timestamp check and logging the secret on start.

Findings the surface turn and the review should read:

- The `state-root.ts` brief of T005 needed no change. After 018.018 merged, `REQUEST_FOLDERS` in `state-root.ts` still holds `seen`, so every seen marker already lives at `<state root>/<identity>/requests/seen/`, and 018.018 left that folder alone.
- `EVENT_SOURCES` in `definition.ts` holds only `clickup`, and this phase does not own that file. A GitHub or Linear event is therefore verified and then answered as filtered.
- The REQ-008 test covers the listener's log lines and answers today. The plist and argv leg joins it with the `installer.ts` and `plist-render.ts` briefs of T006.
- `assets/recipes/README.md` still says the gallery holds five recipes, and `SHIPPED` in `runtime/tests/recipe-gate.vitest.ts` still lists five, under the title 'ships the five recipes'. Both are handed to Z1, because 018.019 also writes the gallery and the test file is outside this unit's file list.

### Deviations

The plan unit wrote these docs from the 018 plan and recorded these deviations from it, each with its evidence.

| # | Deviation | Evidence |
|---|-----------|----------|
| 1 | Every goal criterion is written out in full from the repository root | The plan's S1 to S7 use `vt`, `ct`, `rows_tested`, `$RT` and `$F`, which only tasks.md defines, so a goal line using them would fail with `command not found` |
| 2 | Acceptance checks that need a shell pipe or an alternation sit in labelled fences under the table | A raw copy of a cell's `\|` reaches the shell as a literal backslash and pipe, which breaks both a pipe and an alternation group |
| 3 | The ADR-001 adapter table was written without reading the provider pages | The host-safety rule bars every network call. The table is marked inferred, and the coordinator checks its facts against the live docs before merge |
| 4 | A GitHub or Linear event is verified, then answered as filtered | `EVENT_SOURCES` in `definition.ts` holds only `clickup`, and this phase does not own that file |
| 5 | The listener logged the request path as the client sent it | The pre-review ruled it not exploitable on the Node in use, and the log now names only a fixed route word |
| 6 | Per-install intake port, operator decision (2026-12-01) | The plan installed every intake job on port 47800, so one machine ran one installed intake job. The operator chose a port per install: `--port` from 1024 to 65535 on `schedule install intake:<provider>`, kept across a plain reinstall, 47800 by default and refused `intake-port-taken` when another installed intake job holds it. The commits are listed under Per-install intake port |

### Briefs freed by the 018.018 merge

The coordinator merged 018.018 (`37c5629df9a`) into the worktree as `b60c56cd2d2`. The freed briefs ran on Vibe `deepseek-flash`, at most two at a time, and none failed.

| Brief | Commit | Proof |
|-------|--------|-------|
| T005, `state-root.ts` | None, the brief needed no change | `REQUEST_FOLDERS` holds `seen`, and the WF-18 tests pass |
| T006, `label.ts`, `plist-render.ts` and `installer.ts` | `de12bd25647` | The job installs as `intake:<provider>` beside 018.018's `listen:`, `daemon:` and `tunnel:` kinds, with the label kind `intake` and the listener's throttle. Reverting `installer.ts` or `label.ts` fails both new `WF-09 intake job` cases |
| The recipe's install command names `intake:clickup` | The commit after `de12bd25647` | The recipe gate passes all six recipes |

The new test installs the job through the installer seams with a fake scheduler and a temp agents folder, with a planted secret in the vault. The value appears in no plist, install record or scheduler call. Choices the next briefs must keep:

- The job runs `intake listen <provider> --repo <checkout> --skilled-tree <tree>` and passes no `--secret` or `--port`, so the parked `bots.cjs` verb must accept `--repo` and `--skilled-tree` and default the secret name to `<provider>-webhook` and the port to 47800.
- `status.ts` counted every installed id that was not `drain` or `listen:<channel>` as a bot. The 009 merge closed the gap: `isBotId` now excludes intake ids, and `status.ts` and the `enable` and `disable` job path both call it. `07605625da7` proves it below.

### Surface tasks built after the 009 merge

The coordinator merged 009 (`7df3d5a1474`) into the worktree as `1d91fd48f0e`, with `isBotId` taking 009's exported form plus the intake exclusion. The surface briefs ran on Vibe `deepseek-flash`, four at once on disjoint files, then Z1 alone, and none failed.

| Task | Commit | Proof |
|------|--------|-------|
| T006, the `bots.cjs` verb | `7adbea768ee` | V-005 prints `3` and S4 prints `5`. Turning the intake bar off fails the `WF-09 bots intake listen` child-bar case. The live case binds port 0 on loopback, answers `/healthz` and stops on abort |
| An installed `intake:clickup` is never a bot | `07605625da7` | Dropping the intake clause from `isBotId` fails both new cases: status draws an `intake:clickup` bot row, and `bots enable intake:clickup` takes the bot path |
| T008, contracts and `lib/README.md` | `4f3f72b0127` | `rg -c 'eventKey'` on records prints `3`, and the cli-json, refusals and README checks print counts |
| Citation re-anchor in the contracts | `841a0029db7` | 92 citations into files this unit changed now match the code line they cited at `7df3d5a1474`, line for line |
| The recipe gate counts six recipes | `354c88bf0c4` | `recipe-gate.vitest.ts` passes 24 tests |
| Z5 | `0f83af80a9f` | `rg -c -F '[planned: event-intake]'` on both pages prints nothing. 138 citations in `ARCHITECTURE.md` re-anchored |
| Z1 | `781cb440079` | The playbook validator prints `PASS`, `scenarios=58` and `violations=0` |

### Pre-review fixes

An Opus high pre-review, standing in for Fable under Q049, returned revise with 4 P1 and 7 P2. Each finding landed in its own commit, every brief on cli-pi. Each code fix was proven by reverting its library hunk and watching the named test fail. Each test-only fix was proven by the reviewer's mutant, which the new test now kills.

| Finding | Commit | Proof |
|---------|--------|-------|
| P1-1 the host reports the bound address | `ae51fd068f8` | Binding with no host fails `WF-09 secret` |
| P1-2 a missing or empty signature | `24a904bdc2f` | Mutant M17, a missing header taken as valid, fails `WF-09 clickup` |
| P1-3 the exact prompt | `bcb0575de91` | Mutant M16, every body field rendered, fails `WF-09 clickup` |
| P1-4 part 2, the Linear event name from the signed body | `fb6b8846946` | Reverting the adapter fails `WF-09 linear` |
| P2-5 the header and request timeouts and the live 413 | `bf0df05f0d9` | Dropping the timeouts fails `WF-09 secret`, and so does mutant M7, the listener's 413 branch dropped |
| P2-6 the prune at start, with an ADR-002 note | `3f4bf21048e` | Mutant M10, the prune skipped, fails the new `WF-18` case |
| P2-7 a fixed route word in the log | `b9ba222a85e` | Reverting fails `WF-09 secret` |
| P2-8 an empty secret refused as `secret-empty` | `ad7538ca19c` | Reverting fails `WF-09 secret` |
| P2-9 the event name before the event id | `912b6393583` | Reverting fails the new `taskDeleted` case |
| P2-10 the foreground listen dropped from the recipe | `ad4dadc37dd` | The recipe gate passes all six recipes |
| P2-11 this summary | The commit that carries this table | `validate.sh --strict` |

P1-4 parts 1 and 3 followed the operator's ruling Q050, "Amend D4, gate GitHub": D4 now names the replay defence per provider, and `github` may not join `EVENT_SOURCES` until its key includes a digest of the signed body. The coordinator checked the provider facts G1 to L4 against the live docs, and ADR-001 marks each row confirmed or unconfirmed. The ClickUp key already holds `webhook_id`: dropping it from the key fails `WF-09 clickup`.

### Round one fixes

The Fable medium review at `62a776aac54` returned pass with 11 P2 and no P0 or P1, and the coordinator asked for all eleven fixed before the merge. Each fix is its own commit, recorded with its proof in `evidence/review.md`.

| Finding | Commit | Proof |
|---------|--------|-------|
| r1-1 five queue sources | `2680f476352` | Docs |
| r1-2 six job kinds and the intake job-only id | `cc3127f4dc5` | Docs |
| r1-3 22 verbs and the two pre-parse bars | `c8074710270` | Docs. Lines 104 and 710 said 21 verbs too and are fixed in the same commit |
| r1-4 six recipes | `8b9035deaa4` | Docs |
| r1-5 the six install record agents | `8d100fcc4ed` | Docs |
| r1-6 the three `lib/README.md` citations | `17458c1f3f4` | Docs |
| r1-7 the inherited blank-line and brace citations | `69454133f9e` | Docs. Seven re-pointed, and `refusals.md:295` already names its block |
| r1-8 a Linear body stamped ten minutes ahead | `f8cd382359f` | Mutant M06 fails the new case |
| r1-9 the whole job argument vector and its parse | `a951160350e` | Mutant M18 fails the job case, and a parser refusing `--skilled-tree` fails the parse case |
| r1-10 the CLI's port and providers pinned to the runtime | `ef7d39eb8bc` | Mutant M27 fails the new case, and so does dropping the exports |
| r1-11 one installed intake job per machine | `1a249dded93` | Docs. A port stored per install is the operator's decision |

### Per-install intake port

The operator answered "Port per install now" on 2026-12-01. Each behaviour is one commit with a test that fails when the change is reverted, and each proof below was run on the working tree, then restored.

| Behaviour | Commit | Proof |
|---|---|---|
| The installed argv parses under `parseArgs` and reaches the intake verb with its port | `efcab270c51` | Dropping `port` from the intake verb's options fails `parses the argument vector the installed job runs, port included, as the intake verb` |
| The install record and the job argv carry the port | `18f7311b529` | Reversing the installer and renderer hunks fails the whole-vector pin and `records the port an install names and passes it to the listener` |
| A reinstall with no `--port` keeps the recorded port | `1b66ecc2ee0` | Dropping the recorded port from the fallback fails `keeps the recorded port when a reinstall names none` |
| The default is 47800 | `3547e442e37` | A fallback of 47801 fails `binds the default port on a first install and over a record that holds none` and the whole-vector pin |
| A port another installed intake job holds is refused `intake-port-taken`, exit 4 | `c84aa251232` | Turning the refusal off fails `refuses a port another installed intake job holds and writes nothing`, and dropping the self-skip fails three cases |
| An out-of-range port and `--port` on any other id are refused `intake-port-invalid`, exit 2 at the parser | `0cc2fc3ddcc` | Dropping either parser check fails `refuses a schedule port out of range or on an id that is not an intake`, and dropping either installer check fails `refuses an out-of-range port and a port on a job that is not an intake, writing nothing` |
| Citations the new lines moved | `ad6157d557c` | 196 citations re-pointed, one of them by hand. The checker reports nothing moved and nothing broken against `16cbf7ac8f0` |
| The per-install port rule in the docs | `c6b15144a8d` and `b1aa236ddec` | Docs. The schedule lifecycle reference, the scheduling README, `ARCHITECTURE.md`, the launchd installer catalog page, `records.md` and `refusals.md` |

### Round two fixes

The narrow r2 review passed with 7 P2 and no P0 or P1. Each fix is one commit, and each code or test fix carries a revert proof run on the working tree, then restored.

| Finding | Commit | Proof |
|---|---|---|
| r2-1 a record that reads as null is skipped by the port scan | `77401321c88` | Dropping the null and object checks throws `TypeError` in the clash case, which now plants a null record |
| r2-2 the wrong-id `--port` refusal names `intake-port-invalid` | `f462438a0eb` | Restoring the old line fails the CLI schedule port case |
| r2-3 four intake port pins | `59e949e3478` | A range check on a typed port only fails the tampered record case. Dropping the whole-number check fails the 47900.5 range case. A port-less record read as -1 fails the clash case. Dropping the port handoff in `bots.cjs` fails the CLI exit 4 case, refused on 47800 by a second planted holder, so it never reaches a scheduler |
| r2-4 the CLI constants comment | `314cfa77dd0` | Comment only |
| r2-5 ports 8080 and 8787 refused `intake-port-taken`, naming the Signal daemon or the WhatsApp listener | `4816bbce270` | Turning the reserved check off fails the reserved port case |
| r2-6 two playbook citations into `records.md` | `623c7437828` | Docs. The `records.md:600` citation in the 018 channel setup unit's acceptance rows also moved one line, onto a table separator. That unit is outside this one's scope, so it is left for its owner |
| r2-7 the review rows and AC-013's count | The commit that carries this table | `rg -c` on the review evidence prints `20` |

<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| The listener binds 127.0.0.1 only | A public bind is out |
| The intake is never a bot | `intake` joins `CHILD_REFUSED_VERBS`, and the bar is checked before the verb's own argument checks |
| One adapter row per provider | The row holds the event name, event id, signature header, signed timestamp with tolerance and body limit, and the signature is checked over raw bytes |
| Linear's tolerance is 60 seconds, and the replay defence is named per provider (Q050) | ClickUp's name and id come from the signed body, so its marker is the defence. GitHub's and Linear's id and name are unsigned headers, so GitHub's marker stops an honest redelivery only and Linear's signed timestamp bounds its window |
| ClickUp's key is `<webhook_id>:<history_item_id>` | T001 reads GitHub's redelivery doc before the GitHub key is fixed |
| The intake answers 2xx for a duplicate, a filtered event and a paused or disabled bot | None of the three is an error |
| Prompt text goes through `renderEventFields` and the untrusted label | The label marks the event fields as untrusted |
| `GET /healthz` answers 200 and `bots schedule install intake:<provider>` reuses 007's kept-alive job | The `intake:<provider>` job id is new, and 007's kept-alive job renderer renders it |
| A prune removes only markers of sources that sign a timestamp, older than `retention.seenMarkerDays` | ClickUp and GitHub sign no timestamp, so their markers stay. `github` may not join `EVENT_SOURCES` until its key includes a digest of the signed body (Q050) |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Goal criteria and acceptance rows | All 15 rows read `Met` with the evidence observed at the close, and every goal criterion is ticked |
| `suite-lock.sh <runtime> npm test`, at the surface stop | Exit 0, 62 files and 1107 tests passed after the pre-review fixes, against the base's 61 files and 1080 tests |
| `npm run typecheck`, at the surface stop | Exit 0 |
| `suite-lock.sh <runtime> npm test`, at the review stop | Exit 0, 66 files and 1203 tests passed |
| `npm run typecheck`, at the review stop | Exit 0 |
| Cargo | Not run. This unit changes no file in the crate |
| `suite-lock.sh <runtime> npm test`, at the close on `a951160350e` | Exit 0, 66 files and 1206 tests passed |
| `suite-lock.sh <runtime> npm run typecheck`, at the close | Exit 0 |
| Playbook validator, at the close | Exit 0, `PASS`, `scenarios=58`, `violations=0` |
| `suite-lock.sh <runtime> npm test`, after the per-install port on `c6b15144a8d` | Exit 0, 66 files and 1212 tests passed, six more than the close |
| `suite-lock.sh <runtime> npm run typecheck`, after the per-install port | Exit 0 |
| Playbook validator, after the per-install port | Exit 0, `PASS`, `scenarios=58`, `violations=0` |
| `suite-lock.sh <runtime> npm test`, after the round two fixes on `4816bbce270` | Exit 0, 66 files and 1215 tests passed, three more than after the per-install port |
| `suite-lock.sh <runtime> npm run typecheck`, after the round two fixes | Exit 0 |
| Playbook validator, after the round two fixes | Exit 0, `PASS`, `scenarios=58`, `violations=0` |
| Citation checker over every doc this unit touched and every contract page | Nothing moved and nothing broken against `62a776aac54` and against `7df3d5a1474`, after the per-install port against `16cbf7ac8f0` and after the round two fixes against `98d82a046d9`, and no single-line citation into a changed file lands on a blank line or a brace |
| `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` | `PASS`, `scenarios=58`, `violations=0` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The Level 3 sizing rests on inferred line estimates.** The 018 plan gives an S row as about 90 lines with tests, an M row about 300 and an L row about 800, and says the estimates are inferred, not measured. This phase's L row and S row come to about 890 lines. The phase diff line count at Z4 would confirm or correct the level.
2. **The W27 bound of 4 Vibe workers at once is the plan's allocation.** The 018 plan does not measure how long the wave takes. The wave's elapsed time at Z4 would confirm the bound holds.
<!-- /ANCHOR:limitations -->

---
