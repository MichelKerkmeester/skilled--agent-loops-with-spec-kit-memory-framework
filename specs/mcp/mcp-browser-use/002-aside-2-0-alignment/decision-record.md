---
title: "Decision Record: Bring the mcp-aside-devtools mode and the mcp-browser-use hub routing up to Aside 2.0"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "002-aside-2-0-alignment operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "mcp/mcp-browser-use/002-aside-2-0-alignment"
    last_updated_at: "2026-12-06T09:47:04.740Z"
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
# Decision Record: Bring the mcp-aside-devtools mode and the mcp-browser-use hub routing up to Aside 2.0

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | The browser hub ranks Aside first, with Bladebro and then Chrome DevTools as the fallback when Aside is not installed on the device. | Not stated. | None | REQ-001 and REQ-002 of 003-hub-routing-aside-first/spec.md, goal.md D2 |
| Q002 | The Aside 2.0 pass covers the full plan: corrections, the new capability lanes and the routing change. | Not stated. | None | spec.md Phase Documentation Map |
| Q003 | The speckit complete workflow for this packet runs in autonomous mode. | Not stated. | None | goal.md |
| Q004 | The packet is split into three phase children. | Not stated. | None | spec.md Phase Documentation Map |
| Q005 | The packet carries a goal.md with a durable directive. | Not stated. | None | goal.md |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:e5460cc2-7093-4d0f-a73d-1b041f26e8de:toolu_01Gnwvtfto9xL62VqVygi4xN:1 -->

Question:
```text
Aside's own installed skill (~/.claude/skills/aside-browser) tells agents to prioritize Aside over ALL other browser tools, which conflicts with the hub's Chrome DevTools > Aside > Bladebro tie-break. How should the mode treat it?
```

Options:
```text
Hub routing wins (Recommended)
Promote Aside
Leave unaddressed
```

Answer:
```text
Promote but if not installed on device fallback to bladebro and finally chrome
```

### Q002
<!-- source: claude:e5460cc2-7093-4d0f-a73d-1b041f26e8de:toolu_01Gnwvtfto9xL62VqVygi4xN:2 -->

Question:
```text
How much of Aside 2.0 should this pass cover?
```

Options:
```text
Full A+B+C (Recommended)
Corrections only
Corrections + core lanes
```

Answer:
```text
Full A+B+C (Recommended)
```

### Q003
<!-- source: claude:e5460cc2-7093-4d0f-a73d-1b041f26e8de:toolu_01XWnMLPHcWnxGbqDeTtnDNi:0 -->

Question:
```text
SpecKit Complete setup for specs/mcp/mcp-browser-use/002-aside-2-0-alignment (Aside 2.0 alignment, research intent taken as add_feature). Which execution mode should the workflow run in?
```

Options:
```text
Autonomous (Recommended)
Interactive
Autopilot
```

Answer:
```text
Autonomous (Recommended)
```

### Q004
<!-- source: claude:e5460cc2-7093-4d0f-a73d-1b041f26e8de:toolu_01XWnMLPHcWnxGbqDeTtnDNi:2 -->

Question:
```text
Should the Aside 2.0 packet be split into phase children?
```

Options:
```text
Yes, 3 phases (Recommended)
No, one packet
```

Answer:
```text
Yes, 3 phases (Recommended)
```

### Q005
<!-- source: claude:e5460cc2-7093-4d0f-a73d-1b041f26e8de:toolu_01XWnMLPHcWnxGbqDeTtnDNi:3 -->

Question:
```text
Should a session goal (goal.md) be set for this Aside 2.0 packet?
```

Options:
```text
Set a goal (Recommended)
Skip
```

Answer:
```text
Set a goal (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
