---
title: "Decision Record: Phase 11: open-work-loop"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "011-open-work-loop operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research/011-open-work-loop"
    last_updated_at: "2026-12-10T21:08:09.765Z"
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
# Decision Record: Phase 11: open-work-loop

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Use DeepSeek Flash max through cli-mistral-vibe until the ChatGPT quota resets, then return to Luna | The loop keeps moving while the GPT quota is exhausted | None | specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/cycles.md |
| Q002 | Fix both cycle 09 P1s, then stop the loop | Not stated. | None | specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/cycles.md |
| Q003 | Fix all ten STOP-row follow-ups in this packet, reopened | The operator chose to reopen 011 rather than open a sibling packet | None | specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md |
| Q004 | Refuse a shell SKILLED_BOTS_IDENTITY that differs from the repository identity | One source of truth: no silent split between shell and job, and no foreign identity baked into a job | None | specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md |
| Q005 | Delete the help title nothing draws | The screen and the guide already show no title | None | specs/system-skilled-bots/005-bots-refinement-research/011-open-work-loop/tasks.md |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01AgdQyMEtTCu3ySRXHNXdsL:0 -->

Question:
```text
Luna hit the ChatGPT usage limit until 23:05. How should the loop continue?
```

Options: none

Answer:
```text
Switch to DeepSeek (Recommended)
```

### Q002
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01R1w4HsQyvHoSWUVBnmV3d1:0 -->

Question:
```text
The loop's no-progress rule fired after cycle 9. How should the loop go on?
```

Options: none

Answer:
```text
Fix both, then stop
```

### Q003
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01UkwmnDbHsSh6fVzdC37Yhg:0 -->

Question:
```text
Where should the fixes for the 10 follow-ups be documented?
```

Options: none

Answer:
```text
Reopen 011
```

### Q004
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_015BspPpBMQbuoP8g94AmBv4:0 -->

Question:
```text
Given the comparison, which identity-pin behavior should I build? With C, the CLI verbs and the install refuse when a shell exports a SKILLED_BOTS_IDENTITY that differs from the repository's identity.
```

Options: none

Answer:
```text
C) Refuse the mismatch (Recommended)
```

### Q005
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01UkwmnDbHsSh6fVzdC37Yhg:2 -->

Question:
```text
The terminal app computes a help-panel title (state/help.rs) that it never draws, and the guide now says the panel has no title. What should happen to it?
```

Options: none

Answer:
```text
Delete the dead code (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
