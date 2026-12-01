---
title: "Acceptance Criteria: Operator decision waits"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "operator decision waits acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "sk-git/live-sync-and-publishing/007-operator-decision-waits"
    last_updated_at: "2026-12-01T07:30:00Z"
    last_updated_by: "claude-opus-5-5"
    recent_action: "Marked every criterion against observed command output"
    next_safe_action: "Ask the operator for the finish choice"
    blockers: []
    key_files:
      - "AGENTS.md"
      - ".skilled/skills/sk-git/scripts/lib/git-rule-checks.mjs"
      - ".skilled/hooks/session-handover/lib/nudge.cjs"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "3adee744-5c6c-44d9-9e51-d5894b40f128"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Operator decision waits

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `007-operator-decision-waits`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-01
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the edited AGENTS.md, When the manifest check runs, Then the mandatory-wait bullet names declared skill and repo-rule waits and the check passes | `AGENTS.md:189` holds "any choice a loaded skill or repo rule says to present and wait on". `agents-md-manifest.cjs --check` printed `PASS: 44 sections, 31 pins, derived matches AGENTS.md`. `check-rule-copies.js` exited 0 | Met | - |
| AC-002 | REQ-002 | Given the nudge text, When a handoff is written or claimed, Then the writer is told to quote operator answers with their change and the receiver is told an answer covers only that change | `.skilled/hooks/session-handover/tests/nudge.test.cjs:78` and `.skilled/commands/speckit/handoff.md:157`. `node --test nudge.test.cjs` printed 93 pass, 0 fail. The new test asserts the writer line and `SEED_REMAINING_WORK_STEP` asserts the claim line word for word. `handoff.md` lines 157 and 229 carry both rules | Met | - |
| AC-003 | REQ-003 | Given a `command-pattern` rule, When a matching, a non-matching and an invalid-pattern command run, Then only the matching one fires | `.skilled/skills/sk-git/scripts/lib/git-rule-checks.test.mjs:431`. `git-rule-checks.test.mjs` test "a command-pattern rule fires on its own pattern and stays silent when the pattern is unusable" passed within 32 pass, 0 fail | Met | - |
| AC-004 | REQ-004 | Given the hook, When `gh pr view 12` runs, Then it prints nothing, and the shape admits `gh` | `.skilled/skills/sk-git/scripts/hooks/git-preflight-advisory.test.mjs:195`. `git-preflight-advisory.test.mjs` printed 9 pass, 0 fail, including the `gh pr view` silence assertion. A manual probe of `gh pr view 12` printed nothing | Met | - |
| AC-005 | REQ-005 | Given sk-git's rules file, When `gh pr create` or `gh pr merge` runs, Then the advisory names `finish-needs-operator-choice` | `.skilled/skills/sk-git/hard-rules.json:105`. The measured command from `spec.md` printed `finish-needs-operator-choice`. A probe of `cd x && gh pr merge 3 --squash` printed the same rule | Met | - |
| AC-006 | REQ-006 | Given a pattern rule in another skill's mode packet, When its command runs, Then it fires, and other skills' non-pattern rules are ignored | `.skilled/skills/sk-git/scripts/hooks/git-preflight-advisory.test.mjs:207` and `.skilled/skills/sk-git/scripts/lib/git-rule-checks.test.mjs:443`. Hook test "a pattern rule another skill declares reaches the reader without naming sk-git" passed. Unit test for `readAdvisoryRules` returned only `mode-pattern`, `other-pattern` and `own-state` | Met | - |
| AC-007 | REQ-007 | Given the four entry points, When rules load, Then each calls `readAdvisoryRules` | `.skilled/skills/sk-git/scripts/hooks/git-preflight-advisory.mjs:104`. `rg -n readAdvisoryRules` shows the call in `git-preflight-advisory.mjs`, `pi/git-preflight-advisory.ts`, `dsh/git-preflight-advisory.mjs` and `.opencode/plugins/sk-git-preflight-advisory.js`. `source-root-consumers.test.cjs` printed 9 pass and the dsh adapter test printed 2 pass | Met | - |
| AC-008 | REQ-008 | Given the skill template and sk-git's SKILL.md, When the package check runs, Then both carry `OPERATOR DECISIONS`, NEVER #3 points at it and the check passes | `.skilled/skills/sk-git/SKILL.md:359`. `rg -n 'OPERATOR DECISIONS'` hits the template at line 324 and sk-git's SKILL.md. `package_skill.py .skilled/skills/sk-git --check` printed `Result: PASS` with the same word-count warning as the baseline | Met | - |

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

**Closeable:** Yes

Every criterion is met against command output observed in the worktree on 2026-12-01.
<!-- /ANCHOR:closure -->
