---
title: "Decision Record: Phase 3: worklist-signal-quality"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "003-worklist-signal-quality operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research/003-worklist-signal-quality"
    last_updated_at: "2026-11-30T21:58:01.954Z"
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
# Decision Record: Phase 3: worklist-signal-quality

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Recorded automatically: Fix + widen (Recommended) | The Fable review found most worklist rows were noise, not decisions nothing carries, so the operator chose to read tracked files only and accept more referent forms. | None | REQ-003 |
| Q002 | Recorded automatically: Yes, fix the writer (Recommended) | The column-width guess existed only because the writer appended decisions below an answer log, so fixing the writer lets the guess go. | None | REQ-001 |
| Q003 | Recorded automatically: C) New child 003 (Recommended) | Phase 002 is complete and its scope is frozen, so the follow-up became a third phase under the same parent. | None | spec.md |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:f876b43f-ab66-435d-baf3-12d05d389081:toolu_01HQohYUaeGkEWxSs3hHZzTL:0 -->

Question:
```text
Fable's review (REQUESTED_CHANGES) says the worklist is mostly noise: only about 8% of flagged decisions are ones nothing carries, and 27% of rows in the main checkout are duplicates from git-ignored copies. Which direction should a follow-up take?
```

Options:
```text
Fix + widen (Recommended)
Fix + cut down
Tracked files only
No follow-up
```

Answer:
```text
Fix + widen (Recommended)
```

### Q002
<!-- source: claude:f876b43f-ab66-435d-baf3-12d05d389081:toolu_01HQohYUaeGkEWxSs3hHZzTL:1 -->

Question:
```text
Should the follow-up also replace today's column-width workaround with the root-cause fix (the writer inserts new decisions under its own table, and that one record's answer log moves out of the decisions section)?
```

Options:
```text
Yes, fix the writer (Recommended)
No, keep the workaround
```

Answer:
```text
Yes, fix the writer (Recommended)
```

### Q003
<!-- source: claude:f876b43f-ab66-435d-baf3-12d05d389081:toolu_01VwAL82TMnwknYaMRxgvoDr:0 -->

Question:
```text
Where should the follow-up (worklist reads tracked files only, wider referent forms, ADR lookup in plan.md, capped warning details, writer format guidance, and the decision-writer placement fix) be documented?
```

Options:
```text
C) New child 003 (Recommended)
A) Existing 002
B) New top-level packet
D) Skip
```

Answer:
```text
C) New child 003 (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
