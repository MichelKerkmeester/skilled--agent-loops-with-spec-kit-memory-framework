---
title: "Implementation Summary"
description: "Implemented. The post-commit hook prints one bots stderr line when the bots enqueue is refused and still exits 0, the hook test grew from 30 checks to 34, and four doc lines now describe that line instead of the silence."
trigger_phrases:
  - "commit hook trace implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace"
    last_updated_at: "2026-12-10T13:01:28Z"
    last_updated_by: "markdown-agent"
    recent_action: "Implemented change set E: the hook reports a refused enqueue in one stderr line"
    next_safe_action: "Review the scoped diff, then commit change set E and start phase 008"
    blockers: []
    key_files:
      - "specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/spec.md"
      - "specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/plan.md"
      - "specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/tasks.md"
      - "specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-007-commit-hook-trace"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions:
      - "The hook comment on line 133 joins this phase, so the comment no longer says every failure is swallowed"
      - "The feature catalog line 26 and the git-hooks README line 115 join this phase as one sentence edit each"
      - "The same-sha retry stays a recorded limitation and is not part of this phase"
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 007-commit-hook-trace |
| **Status** | Complete |
| **Completed** | 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A refused bots enqueue now leaves one `bots:` line on stderr, and the commit still succeeds. The hook keeps the CLI's stderr, reads the exit status, and prints one line when the status is non-zero. Before this change the same commit exited 0 with no stderr, so nothing told the person who committed that no bot would see it.

### Phase 7: commit-hook-trace

The enqueue block of `.skilled/scripts/git-hooks/post-commit` now assigns `__pc_bots_rc`, captures the CLI's stderr into `__pc_bots_err` and takes the first line through parameter expansion. A non-zero status prints `bots: enqueue refused for this commit (exit <status>): <first line>. Set SYSTEM_BOTS_ENQUEUE_DISABLED=1 to switch this leg off.` When the CLI prints nothing, the same line carries the status alone rather than a bare separator. The hook still ends with `exit 0`, and the first line carries no punctuation assumption, so the CLI stays the authority on the wording of the refusal.

The comment above the block no longer claims that every failure is swallowed. It says a refused enqueue prints one line on stderr and the leg never fails the commit. The comment keeps its single line, so line 136 still holds the `SKILLED_BOT_RUN_ID` test that `ARCHITECTURE.md` cites.

The hook test grew from 30 checks to 34. One check in section 1 reads the captured stderr of a commit that queues and requires zero bytes. Section 9b commits in an opted-in repository with no identity, which the CLI refuses with exit 4, and checks the commit exits 0, that exactly one `bots:` line reached stderr and that the line names `SYSTEM_BOTS_ENQUEUE_DISABLED=1`.

Four doc lines changed with the hook. The user guide names the refusal line and the off switch. The architecture row states the refusal line and cites the enqueue call at its new line number. The feature catalog request doc and the git-hooks README say a refused enqueue prints one `bots:` line on stderr.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/scripts/git-hooks/post-commit` | Modified | Capture the enqueue status and stderr, print one `bots:` line on a refusal and keep exit 0. The comment on line 133 now states the refusal line |
| `.skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` | Modified | Added four checks: one in section 1 for a queued commit and section 9b for a refused enqueue |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md` | Modified | Replaced "The hook prints nothing" at line 2179 with the refusal line and the off switch |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` | Modified | Replaced "Every failure is swallowed" in the row at line 777 and moved its evidence to `post-commit:157` |
| `.skilled/skills/system-skilled-bots/feature-catalog/requests/commit-triggered-requests.md` | Modified | Replaced "Every failure in the leg is swallowed" at line 26 with the refusal line |
| `.skilled/scripts/git-hooks/README.md` | Modified | Replaced "Every failure in the leg is swallowed" in the `post-commit` row at line 115 with the refusal line |
| `specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh` | Modified | The probe now clears `AI_SESSION_CHILD` so a dispatched session sees the identity refusal it measures rather than the child write bar |
| `specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/graph-metadata.json` | Regenerated | The derived-metadata re-mint after the doc edits, which the strict validator requires. `description.json` needed no change |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Before any edit, the hook test printed `post-commit-leg: 30 passed, 0 failed` with exit 0, and the probe printed `cli exit=4`, `hook commit exit=0` and `hook stderr lines=0`.

The build ran the tasks in order. Setup recorded the baseline and re-opened the cited hook lines and doc lines. Implementation rewrote the enqueue block, rewrote comment line 133, added the four checks and edited the four doc lines. Verification ran the full hook test to 34 passed, reran the probe, checked that the seen marker and the CLI are untouched, checked the scoped diff, filled this summary and ran `validate.sh --strict`.

The block's three details are load bearing. The `|| __pc_bots_rc=$?` guard is what records a refusal: without it the failed assignment leaves the status at 0 and the line is never printed. The parameter expansion takes the first line without a pipe, so `set -o pipefail` cannot turn a closed pipe into a failed assignment. The empty-message branch means a CLI that prints nothing yields the status alone.

The plan's sketch said the guard also keeps `set -e` from ending the leg early. A minimal shell probe showed the enclosing `{ ... } || true` group already suspends `set -e`, so the guard is read for the status it records, and the comment in the hook says that rather than the sketched reason.

The probe was run from a dispatched session, whose `AI_SESSION_CHILD=1` made the CLI refuse the write with exit 2 before it read the identity. Clearing that marker in the probe keeps the measurement on the refusal it names. The hook itself already calls the CLI with `env -u AI_SESSION_CHILD`, so the hook half is unchanged by it.

The worktree was shared while this phase ran. A worker in other phases edited `runtime/lib/delivery.ts`, `runtime/lib/runner.ts`, `runtime/lib/status.ts`, several runtime tests and `.skilled/bin/bots.cjs`. This change set left every one of them alone, and the scoped diff in the verification table is the evidence.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Print the line from the hook, not from the CLI | The CLI already prints its refusal line. The hook is the caller that discards it, so only the hook changes. |
| Keep exit 0 and the seen-marker rule | The leg must never block a commit, and the request keeps the at-most-once marker as it is. |
| Test the refusal with a repository that has no identity | The CLI really refuses it with exit 4, and the test needs no file permission tricks. |
| Assert the `bots:` prefix and the switch name, not the reason wording | The CLI stays the authority on the refusal text, so a reworded refusal does not break the test. |
| Build the printed line once through `__pc_bots_detail` | An empty first line would otherwise end the line in a stray separator, and one format string keeps the wording in one place. |
| Take the synthesis history correction | Run 1 cited `cycles.md:23`, which is cycle 04's row. The held item is on line 24 of cycle 05's row, and the setup check it names reads only the config key. |
| Put the hook's line 133 comment in scope | It made the same "every failure is swallowed" claim in code, and it contradicted the new behavior once the hook changed. The operator accepted this in Section 7. |
| Measure the current silence before the change | The probe gives one command with the before output, so the change has a verifiable after output. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` before any edit | PASS as a baseline: `post-commit-leg: 30 passed, 0 failed`, exit 0 |
| The same hook test after the change | PASS: `post-commit-leg: 34 passed, 0 failed`, exit 0, with the four new checks printing PASS |
| `bash -n .skilled/scripts/git-hooks/post-commit` | PASS: exit 0 |
| `rg -c 'enqueue refused for this commit' .skilled/scripts/git-hooks/post-commit` | PASS: `1` |
| `rg -c 'Every failure is swallowed' .skilled/scripts/git-hooks/post-commit` | PASS: no match, so the comment no longer makes the claim |
| `sed -n '136p' .skilled/scripts/git-hooks/post-commit` | PASS: still the `SKILLED_BOT_RUN_ID` test, so the citation at `ARCHITECTURE.md:824` holds |
| Probe after the change | PASS: `cli exit=4`, `hook commit exit=0`, `hook stderr lines=1`, and the line names exit 4, `identity-unknown` and `SYSTEM_BOTS_ENQUEUE_DISABLED=1` |
| `rg -c 'The hook prints nothing'` on `USER-GUIDE.md` | PASS: no match, and `SYSTEM_BOTS_ENQUEUE_DISABLED` appears once |
| `rg -c 'Every failure is swallowed'` on `ARCHITECTURE.md` | PASS: no match, and its `post-commit` citations are 120, 136 and 157 |
| `rg -n 'enqueue --git-commit' .skilled/scripts/git-hooks/post-commit` | PASS: line 157, the number the architecture row now cites |
| `rg -c 'Every failure in the leg is swallowed'` on the feature catalog doc and the git-hooks README | PASS: no match in either file, and `refused enqueue prints one` appears once in each |
| `git diff HEAD --stat` on `request-queue.ts` and `bots.cjs` | PASS when this phase ran it: no output, so the seen marker and the CLI are untouched by this change set. A later rerun showed a concurrent worker's edits to `bots.cjs`, which belong to another phase |
| `validate.sh <packet> --strict` | PASS: `RESULT: PASSED`, 0 errors and 0 warnings |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **A same-sha retry reports `duplicate` with exit 0.** After a failed rename the seen marker stays, so a manual `bots enqueue --git-commit <sha>` finds the marker and reports a duplicate. The hook line appears only on the commit itself. Read from `runtime/lib/request-queue.ts`, not run. The request keeps the marker rule, so there is no workaround in this phase.
2. **The line repeats on every commit.** An opted-in clone that cannot enqueue prints the line on every commit until someone fixes it or sets `SYSTEM_BOTS_ENQUEUE_DISABLED=1`. This is the accepted trade-off in Section 6 of the spec.
3. **Only the first refusal line is shown.** When the CLI prints more than one line, the hook prints its first line and the exit status. The remedy the CLI names in that line is shown with it.
<!-- /ANCHOR:limitations -->

---
