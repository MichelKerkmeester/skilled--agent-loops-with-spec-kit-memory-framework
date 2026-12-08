---
title: "Decision Record: Phase 4: open-items"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "004-open-items operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-doctor/009-flat-consumer-layout/005-review-remediation/004-open-items"
    last_updated_at: "2026-12-08T20:31:28.712Z"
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
# Decision Record: Phase 4: open-items

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Plan the P1 and P2 review findings together | The operator wanted every finding closed in one program, not the P1s alone | None | `../spec.md` |
| Q002 | Run `/speckit:plan` autonomously | The setup answers were already bound, so the confirm checkpoints added no decision | None | `plan.md` |
| Q003 | Split the remediation into phase children | The operator chose phases over one plan, so each fix area commits and validates on its own | None | `../spec.md` |
| Q004 | Approve every `/doctor:skill-advisor tune` boundary up front | A build agent cannot ask at each boundary, and the pass bar (7 re-pin probes, 5 sk-git controls) bounded the change | None | T011, T013 |
| Q005 | Keep the tune and add re-pin and a move-to-commit rule to the read-only explainer | The tune reached 5 of 7 probes, and the two misses were floored by the explainer, which the tune may not change | None | T013, T014 |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:ecf7509f-a874-40bf-b8b2-a6918d99eb45:toolu_01SydvpyTeexVnWxwu9rk7Az:0 -->

Question:
```text
The overlay-engine deep review returned CONDITIONAL with 4 P1 findings, which reduce to 2 fixes. First, capture rewrites the state file at overlay-engine.cjs:6179 and drops the `keys` and `regeneratePending` fields. Second, the capture guard at :4373 refuses any path with 'token' in a folder name. How should the fixes proceed?
```

Options:
```text
Plan in new child (Recommended)
Plan P1 and P2 together
Not now
```

Answer:
```text
Plan P1 and P2 together
```

### Q002
<!-- source: claude:ecf7509f-a874-40bf-b8b2-a6918d99eb45:toolu_01QPp1fTN79exabcTnheJzFX:1 -->

Question:
```text
/speckit:plan setup, Q2 Execution Mode: how should the planning workflow run?
```

Options:
```text
A) Autonomous (Recommended)
B) Interactive
C) Autopilot
```

Answer:
```text
A) Autonomous (Recommended)
```

### Q003
<!-- source: claude:ecf7509f-a874-40bf-b8b2-a6918d99eb45:toolu_01QPp1fTN79exabcTnheJzFX:2 -->

Question:
```text
/speckit:plan setup, Q5 Phase Decomposition: should the fix plan be split into phase children?
```

Options:
```text
A) No (Recommended)
B) Yes
```

Answer:
```text
B) Yes
```

### Q004
<!-- source: claude:ecf7509f-a874-40bf-b8b2-a6918d99eb45:toolu_01AjfbCW7ZiD1H16PR85xLFq:1 -->

Question:
```text
To fix D-2, phase 004 runs `/doctor:skill-advisor tune` and adds re-pin trigger phrases to `_routes.yaml`. The tune stops for approval at each of its phase boundaries. How should those approvals work?
```

Options:
```text
Approve all up front (Recommended)
Ask at each boundary
```

Answer:
```text
Approve all up front (Recommended)
```

### Q005
<!-- source: claude:ecf7509f-a874-40bf-b8b2-a6918d99eb45:toolu_017wBHDeBogF3dzzjXYNvFPh:0 -->

Question:
```text
D-2 re-pin routing is partly fixed by the approved tune: 5 of 7 re-pin probes now reach system-skilled-doctor, up from 2, and all 5 sk-git controls still reach sk-git. Probes P02 and P07 fail because they say "show" with "re-pin" or "move", and the advisor's isReadOnlyExplainer check (scorer/text.ts) counts neither as a write. Every candidate's confidence is then floored, so the helper fallback wins even though the doctor scores highest. Fixing that means a change to the shared scorer, which the tune is not allowed to make. How should D-2 finish?
```

Options:
```text
Keep tune + scorer verbs (Recommended)
Keep tune, close at 5/7
Roll back the tune
```

Answer:
```text
Keep tune + scorer verbs (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
