---
title: "Decision Record: The open items the docs phase left"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "004-open-items-fixes operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes"
    last_updated_at: "2026-12-09T18:59:39.193Z"
    last_updated_by: "decision-record-writer"
    recent_action: "Recorded operator decisions"
    next_safe_action: "Review the recorded operator decisions"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "decision-record-writer"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Decision Record: The open items the docs phase left

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:adr-001 -->
## ADR-001: Waive AC-006 after the last scoped review round

### Metadata

| Field | Value |
|-------|-------|
| **Status** | Accepted |
| **Date** | 2026-12-09 |
| **Deciders** | Operator |

---

<!-- ANCHOR:adr-001-context -->
### Context

AC-006 asks for a review round that reports 0 active P0 and 0 active P1 with no required gate failed. Twenty-eight expansive rounds ran and none was clean. Round twenty-seven's P1 findings aimed almost all at the packet's own round records, and round twenty-eight, the last round under Q192 in the parent's decision record, found only two wording defects in the closure rule itself, both fixed. The root BOT-190 to BOT-194 playbook cells were never covered by a trusted lineage: in rounds twenty-seven and twenty-eight the lineages holding them closed as `exhausted` with the reason `stuck`.

### Constraints

- Q192 made round twenty-eight the last round, and the operator chose to merge after it (Q004).
- The parent goal's completion criteria accept no `Unmet` acceptance row.
<!-- /ANCHOR:adr-001-context -->

---

<!-- ANCHOR:adr-001-decision -->
### Decision

**We chose**: to waive AC-006 rather than run more review rounds, on the operator's answer of 2026-12-09.

**How it works**: AC-006 is marked `Waived` and names this record. The phase stays merged with round twenty-eight's two defects fixed, and the uncovered root BOT-190 to BOT-194 cells stay a recorded follow-up for a later `/deep:review --rereview`.
<!-- /ANCHOR:adr-001-decision -->

---

<!-- ANCHOR:adr-001-alternatives -->
### Alternatives Considered

| Option | Pros | Cons | Score |
|--------|------|------|-------|
| **Waive with this record** | Ends a loop that found only wording defects; the reason is recorded | No round was clean | 8/10 |
| Run `--rereview` generation 2 | Could reach a clean round | Overrides Q192; the playbook-cell lineages stuck twice, so a clean round is unlikely | 4/10 |
| Leave AC-006 `Unmet` | Honest about the bar | The parent goal cannot close | 3/10 |

**Why this one**: Twenty-eight rounds left no code or playbook defect open, and the remaining gap is coverage the lineages could not reach, which a waiver records without hiding.
<!-- /ANCHOR:adr-001-alternatives -->

---

<!-- ANCHOR:adr-001-consequences -->
### Consequences

**What improves**:
- The phase and its parent can close against their criteria.

**What it costs**:
- No review round certified the phase clean. Mitigation: round twenty-eight's findings are fixed and listed in `implementation-summary.md`.

**Risks**:

| Risk | Impact | Mitigation |
|------|--------|------------|
| A root BOT-190 to BOT-194 cell differs from its leaf | L | The playbook validator passes with `violations=0`; a later re-review can cover the cells |
<!-- /ANCHOR:adr-001-consequences -->

---

<!-- ANCHOR:adr-001-five-checks -->
### Five Checks Evaluation

| # | Check | Result | Evidence |
|---|-------|--------|----------|
| 1 | **Necessary?** | PASS | The parent goal cannot close with AC-006 `Unmet` |
| 2 | **Beyond Local Maxima?** | PASS | A further round and leaving it open were weighed |
| 3 | **Sufficient?** | PASS | One status change backed by this record |
| 4 | **Fits Goal?** | PASS | The parent goal's second criterion |
| 5 | **Open Horizons?** | PASS | The follow-up stays recorded for a later re-review |

**Checks Summary**: 5/5 PASS
<!-- /ANCHOR:adr-001-five-checks -->

---

<!-- ANCHOR:adr-001-impl -->
### Implementation

**What changes**:
- `acceptance-criteria.md`: AC-006 `Waived`, Waiver cell `ADR-001`.

**How to roll back**: set AC-006 back to `Unmet` with `-` in the Waiver cell and run `/deep:review --rereview`.
<!-- /ANCHOR:adr-001-impl -->
<!-- /ANCHOR:adr-001 -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Fix round 27's open P1 findings first, then run round 28 through /deep:review with --restart as the first generation of a bounded chain, because --rereview refuses a round run by calling the fan-out runner directly. | Not stated. | None | 19097cfafcc |
| Q002 | Keep this phase's review/ and review-archive/ state on disk and untracked rather than committing it. | It is 11,635 files and 198 MB under main's ignore rules, and the findings are already summarized in the committed packet docs. | None | implementation-summary.md |
| Q003 | Save this session's chat UX answers to the packet now rather than after round 28. | Not stated. | None | implementation-summary.md |
| Q004 | Fix round twenty-eight's two wording defects and merge the phase without another round, leaving AC-006 Unmet and the root BOT-190 to BOT-194 cells as open follow-ups. | Not stated. | None | AC-006, plan.md |
| Q005 | Waive AC-006 with an ADR instead of running more review rounds or leaving it Unmet. | Not stated. | None | ADR-001, AC-006 |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:ad01e5b5-c3a4-499d-9ac1-753116c08cdb:toolu_01A22eLBAFuwTXAknvs9cJBn:0 -->

Question:
```text
The chat UX review can't restart with --rereview. Round 27 was run by calling the fan-out runner directly, so its review/ has no rereview-state.json, and loop-protocol.md says --rereview refuses in that case and moves the archive back. How should the review restart?
```

Options:
```text
--restart as generation 1 (Recommended)
Fix the P1s first
Hold the review
```

Answer:
```text
Fix the P1s first
```

### Q002
<!-- source: claude:ad01e5b5-c3a4-499d-9ac1-753116c08cdb:toolu_01A22eLBAFuwTXAknvs9cJBn:1 -->

Question:
```text
The review state in phase 004 (review/ and 15 review-archive/ rounds) is untracked: 11,635 files, 198 MB even under main's ignore rules. What should happen to it?
```

Options:
```text
Leave it untracked (Recommended)
Commit only the reports
Commit all of it
```

Answer:
```text
Leave it untracked (Recommended)
```

### Q003
<!-- source: claude:ad01e5b5-c3a4-499d-9ac1-753116c08cdb:toolu_0119xJfsZXm7uEWW8nUdbHyk:1 -->

Question:
```text
This session has operator answers about the chat UX packet that aren't in its decision record yet: fix the P1s first, leave review state untracked, and push 668 and 661 to main. Should I save them to the chat UX packet now?
```

Options:
```text
Save now (Recommended)
Save after round 28
Don't save
```

Answer:
```text
Save now (Recommended)
```

### Q004
<!-- source: claude:ad01e5b5-c3a4-499d-9ac1-753116c08cdb:toolu_015iSgYYWucYSPXazp69T8iL:0 -->

Question:
```text
Round 28 (last round under Q192) failed: 0 P0, 8 P1, coverage and evidence gates failed. The 8 P1 are 2 wording defects my round 27 fix missed: AC-006 and plan.md still close the phase without the 'no failed required gate' condition the goal now has. The root BOT-190 to BOT-194 playbook cells went unreviewed again (both lineages stuck). How should the chat UX phase close?
```

Options:
```text
Fix, then merge (Recommended)
Fix, then --rereview
Merge as is
Hold
```

Answer:
```text
Fix, then merge (Recommended)
```

### Q005
<!-- source: claude:ad01e5b5-c3a4-499d-9ac1-753116c08cdb:toolu_01KSTsXgteAGJsXWbYdAM5Jc:0 -->

Question:
```text
Criterion 2 fails only on AC-006 (Unmet: no review round was clean, and the root BOT-190 to BOT-194 playbook cells were never covered by a trusted lineage). How should AC-006 be resolved?
```

Options:
```text
Waive with an ADR (Recommended)
Run --rereview gen 2
Leave it Unmet
```

Answer:
```text
Waive with an ADR (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
