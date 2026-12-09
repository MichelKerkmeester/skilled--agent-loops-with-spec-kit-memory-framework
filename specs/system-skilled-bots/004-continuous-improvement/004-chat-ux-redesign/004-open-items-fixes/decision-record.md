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

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Fix round 27's open P1 findings first, then run round 28 through /deep:review with --restart as the first generation of a bounded chain, because --rereview refuses a round run by calling the fan-out runner directly. | Not stated. | None | 19097cfafcc |
| Q002 | Keep this phase's review/ and review-archive/ state on disk and untracked rather than committing it. | It is 11,635 files and 198 MB under main's ignore rules, and the findings are already summarized in the committed packet docs. | None | implementation-summary.md |
| Q003 | Save this session's chat UX answers to the packet now rather than after round 28. | Not stated. | None | implementation-summary.md |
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

<!-- /ANCHOR:operator-answers-verbatim -->
