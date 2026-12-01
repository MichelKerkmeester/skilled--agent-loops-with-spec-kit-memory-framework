---
title: "Decision Record: Relaunch from repo root and subfolder-safe Claude hook guard"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "003-relaunch-from-repo-root operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "hooks-plugins-extensions/session-handover/003-relaunch-from-repo-root"
    last_updated_at: "2026-11-30T06:51:34.897Z"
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
# Decision Record: Relaunch from repo root and subfolder-safe Claude hook guard

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q002 | Yes, amend D1 (Recommended) | A recorded folder that holds its own `.skilled/hooks` is a project in its own right, so the relaunch keeps it, in the same order the hook guard tests | D1 as first written, always the git top level | D1, the nested-tree wrapper case |
| Q003 | Fix it | A session that drifts onto a folder with its own tree should still come back to the project it started in, so the own-tree rule is skipped below the start tree | Recording the drift as a known limit | D1, REQ-009, the drift-into-a-vendored-project wrapper case |
| Q004 | Hand over when they finish (Recommended) | The first hop after this fix lands in the repo root, and waiting keeps the running agents from losing their coordinator | None | The first hand-over after this fix |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. Q001, the scope of the skilled-bot rename, was captured here by mistake and lives in that rename's own decision record. The options are included so the record preserves the full offered choice set.

### Q002
<!-- source: claude:c75c86e4-c1f9-4a22-a408-ba40dca84175:toolu_01Li84sg89RqFq2BmCz8UZkU:0 -->

Question:
```text
One review point changes the root fix's frozen D1 rule. A session started inside the nested Barter tree (barter/ai-speckit/skilled), which has its own .skilled/hooks, would relaunch one level up at barter/ai-speckit, where specs/ is a different tree. Should the relaunch keep a recorded folder that holds its own .skilled/hooks, as the hook guard does?
```

Options:
```text
Yes, amend D1 (Recommended)
No, keep D1
```

Answer:
```text
Yes, amend D1 (Recommended)
```

### Q003
<!-- source: claude:c75c86e4-c1f9-4a22-a408-ba40dca84175:toolu_01NdYSHSSqZ45Rtt934mwCbc:1 -->

Question:
```text
One P2 is left. A session started at the Skilled root that runs `cd barter/ai-speckit` hands over into Barter, because that folder has its own .skilled/hooks (through its link). The relaunch can't tell drifting into another project from deliberately working in one. How should I handle it?
```

Options:
```text
Record it as a limit (Recommended)
Fix it
```

Answer:
```text
Fix it
```

### Q004
<!-- source: claude:c75c86e4-c1f9-4a22-a408-ba40dca84175:toolu_01NdYSHSSqZ45Rtt934mwCbc:2 -->

Question:
```text
After that, should I do the in-session hand-over into the repo root? First I record your answers with /speckit:save, then the new session starts in /Users/michelkerkmeester/MEGA/Development/Skilled carrying the parent goal. The living-memory peer review and the rename keep running in their worktrees.
```

Options:
```text
Hand over when they finish (Recommended)
Hand over now
```

Answer:
```text
Hand over when they finish (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
