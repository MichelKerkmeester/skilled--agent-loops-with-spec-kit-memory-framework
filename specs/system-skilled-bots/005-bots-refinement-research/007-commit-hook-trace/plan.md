---
title: "Implementation Plan: Phase 7: commit-hook-trace"
description: "Capture the bots enqueue exit status in the post-commit hook, print one stderr line when the enqueue is refused, keep exit 0, and update the three lines that promise silence."
trigger_phrases:
  - "commit hook trace plan"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: plan-core | v2.4 -->
# Implementation Plan: Phase 7: commit-hook-trace

<!-- SPECKIT_LEVEL: 1 -->

---

<!-- ANCHOR:summary -->
## 1. SUMMARY

### Technical Context

| Aspect | Value |
|--------|-------|
| **Language/Stack** | Bash (the post-commit hook and its test harness). Node.js runs the bots CLI, which does not change. |
| **Framework** | None |
| **Storage** | None. The harness builds temporary repositories and a temporary state root, and removes them on exit. |
| **Testing** | `runtime/tests/post-commit-leg.test.sh`, a bash harness that prints PASS or FAIL per check. It has 30 checks today and 34 after this phase. |

### Overview
The post-commit hook runs `bots enqueue --git-commit` and discards its output. The change captures the exit status and the CLI's first stderr line. When the status is non-zero, the hook prints one `bots:` line on stderr that names the status, the refusal and the switch `SYSTEM_BOTS_ENQUEUE_DISABLED=1`. The hook still exits 0. The probe in `scratch/` shows the line before and after the change, and the hook test proves the four new checks.
<!-- /ANCHOR:summary -->

---

<!-- ANCHOR:quality-gates -->
## 2. QUALITY GATES

### Definition of Ready
- [x] Problem statement clear and scope documented
- [x] Success criteria measurable
- [x] Dependencies identified
- [x] Open questions in `spec.md` Section 7 answered by the operator

### Definition of Done
- [x] All acceptance criteria met (REQ-001 to REQ-007 in `spec.md`)
- [x] `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` prints `post-commit-leg: 34 passed, 0 failed` and exits 0
- [x] `bash -n .skilled/scripts/git-hooks/post-commit` exits 0
- [x] Docs updated (spec, plan and tasks), and `validate.sh --strict` prints `RESULT: PASSED` for this packet
<!-- /ANCHOR:quality-gates -->

---

<!-- ANCHOR:architecture -->
## 3. ARCHITECTURE

### Pattern
Other: capture, then report. The hook captures the CLI's result and prints one line only when the result is a refusal.

### Key Components
- **Enqueue block of `.skilled/scripts/git-hooks/post-commit` (lines 152 to 155 today)**: runs `bots.cjs enqueue --git-commit` with stdin from `/dev/null`, stdout discarded and stderr captured, then prints one `bots:` stderr line on a non-zero status. Without this block the refusal line is discarded and the commit leaves no trace.
- **Comment on line 133 of the same file**: states that the leg reports a refused enqueue and never fails a commit. It replaces the "every failure is swallowed" wording and keeps the line count, so the citation at `ARCHITECTURE.md:824` (line 136) stays correct.
- **Two doc lines outside the brief (decided in `spec.md` section 7)**: `feature-catalog/requests/commit-triggered-requests.md:26` and `.skilled/scripts/git-hooks/README.md:115` both say the leg swallows every failure. Each gets one sentence edit in this phase that states the refused-enqueue line (REQ-007).

### Data Flow
A commit fires the hook. The hook checks the trust, the opt-in and the switch as it does today. It then runs the CLI and captures the CLI's stderr into a variable, and stdout goes to `/dev/null`. Exit 0 prints nothing. A non-zero status prints one line: the exit status, the CLI's first stderr line with its leading `bots: ` removed, and the switch name. The hook then exits 0, so the commit is never blocked.

### Approach sketch
The sketch shows the intent. Final wording is set during implementation, and the test asserts the prefix and the switch name, not the wording.

```bash
__pc_bots_rc=0
__pc_bots_err="$(env -u AI_SESSION_CHILD node "$SOURCE_ROOT/bin/bots.cjs" enqueue --git-commit "$__pc_bots_sha" --repo "$REPO_ROOT" </dev/null 2>&1 >/dev/null)" || __pc_bots_rc=$?
if [ "$__pc_bots_rc" -ne 0 ]; then
  __pc_bots_first="${__pc_bots_err%%$'\n'*}"
  printf 'bots: enqueue refused for this commit (exit %s): %s. Set SYSTEM_BOTS_ENQUEUE_DISABLED=1 to switch this leg off.\n' \
    "$__pc_bots_rc" "${__pc_bots_first#bots: }" >&2
fi
```

Three details the sketch relies on:
- `|| __pc_bots_rc=$?` keeps `set -e` from ending the `{ ... } || true` block early.
- The parameter expansion takes the first line without a pipe, so `set -o pipefail` cannot turn a closed pipe into a failed assignment.
- When the CLI prints nothing, the first line is empty. The implementation then names the exit status alone, so the line never ends in a stray `: .`.

### What does not change
- The seen marker is written before the rename and stays after a failed rename (`runtime/lib/request-queue.ts:211-227`). The request keeps this rule, so the hook does not retry or clear the marker.
- The CLI's exit codes and refusal text. The hook reads them and does not set them.
<!-- /ANCHOR:architecture -->

---

<!-- ANCHOR:phases -->
## 4. IMPLEMENTATION PHASES

Setup reads the enqueue block, the test harness and the four doc lines, then records the baseline hook test and the probe output before any edit. Implementation rewrites the enqueue block and line 133 of the hook, adds the four checks and section 9b to the test, edits the two doc lines that promise silence, the architecture evidence citation and the two doc lines that say the leg swallows failures. Verification runs the hook test to `34 passed, 0 failed`, reruns the probe, checks the REQ-004 to REQ-007 greps, and runs `validate.sh --strict`.

Follow the ordered tasks in `tasks.md`. It owns the Setup, Implementation and Verification checkboxes and task state.
<!-- /ANCHOR:phases -->

---

<!-- ANCHOR:testing -->
## 5. TESTING STRATEGY

Baseline, recorded before any edit: `bash .skilled/skills/system-skilled-bots/runtime/tests/post-commit-leg.test.sh` printed `post-commit-leg: 30 passed, 0 failed` and exited 0.

The four new checks:
1. Section 1, after the first queued commit: `wc -c` of the captured stderr is 0. This guards REQ-003.
2. Section 9b, a repository with no identity: the commit exits 0. This guards REQ-002.
3. Section 9b: `grep -c '^bots:'` on the captured stderr prints 1. This guards REQ-001.
4. Section 9b: the one line contains `SYSTEM_BOTS_ENQUEUE_DISABLED=1`. This guards REQ-001.

Row 9, the existing no-identity case, now also prints the line. Its assertions do not read stderr, so it still passes. The no-config row 132 must still print nothing, and it guards REQ-003.

Also run:
- `bash -n .skilled/scripts/git-hooks/post-commit` for syntax, exit 0.
- `bash specs/system-skilled-bots/005-bots-refinement-research/007-commit-hook-trace/scratch/probe-enqueue-refusal.sh`. Before the change it printed `hook stderr lines=0`. After the change it must print `hook stderr lines=1` with `hook commit exit=0`.
- The REQ-004 to REQ-006 `rg` and `git diff HEAD --stat` checks listed in `spec.md`.
- `validate.sh <packet> --strict` until it prints `RESULT: PASSED`.

Not planned: a live test of a real commit with the SYSTEM_BOTS_ENQUEUE_DISABLED switch on another host. The harness already covers the switch (row 4).
<!-- /ANCHOR:testing -->

---

<!-- ANCHOR:dependencies -->
## 6. DEPENDENCIES

- `bash`, `git` and `node` on PATH. The harness needs them, and the hook calls them. No new package.
- The CLI's refusal output and exit status 4 (see the Dependency row in `spec.md` Section 6). The change reads them and does not depend on their wording.
- The parent spec's transition table says this phase has no ordering dependency on Phase 6 or Phase 8.
<!-- /ANCHOR:dependencies -->

---

<!-- ANCHOR:rollback -->
## 7. ROLLBACK PLAN

Trigger: the hook test does not print `34 passed, 0 failed`, a commit in any test row exits non-zero, a repository that is not opted in prints anything, or the probe shows `hook stderr lines=1` for a repository that is not refused.

Before the change is committed, return the four edited files to HEAD with `git restore --source=HEAD --worktree -- <path>` for each path in `spec.md` Section 3. This discards only the uncommitted edits to those paths, and the probe stays as evidence. After the change is committed, revert it with `git revert <change-set-E-commit>` and do not rewrite history.
<!-- /ANCHOR:rollback -->

---
