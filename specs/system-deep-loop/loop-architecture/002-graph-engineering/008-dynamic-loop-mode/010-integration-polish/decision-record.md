---
title: "Decision Record: Phase 10: integration-polish"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "010-integration-polish operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/010-integration-polish"
    last_updated_at: "2026-12-11T18:02:35.156Z"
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
# Decision Record: Phase 10: integration-polish

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Phase 010 runs /speckit:complete in Autonomous mode. | Not stated. | None | 010-integration-polish |
| Q002 | Phase 010 is planned as add_feature work. | Not stated. | None | 010-integration-polish |
| Q003 | Phase 010 has no phase children and gets its own goal.md. | Not stated. | None | 010-integration-polish/goal.md |
| Q004 | /deep:loop gets no dedicated agent. The AI conducting the command runs the loop. | Not stated. | None | REQ-001 |
| Q005 | The spec kit loop-file edits T016 to T019 are allowed and parent criterion 6 is extended to cover them. | Not stated. | None | T016 |
| Q006 | Parent goal D1 is dropped to make room for the 010 binding row. | Not stated. | None | specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/goal.md |
| Q007 | The first review P1 and both P2 findings are fixed before a second review. | Not stated. | None | T021 |
| Q008 | Every second review finding is fixed and a third review runs. | Not stated. | None | AC-002 |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_01AkPHQbqMsUS1LeobhynumM:0 -->

Question:
```text
SpecKit Complete setup for 010-integration-polish (feature and folder are already answered). Q2: which execution mode?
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

### Q002
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_01AkPHQbqMsUS1LeobhynumM:1 -->

Question:
```text
Q4: research intent for this workflow?
```

Options:
```text
add_feature (Recommended)
refactor
understand
```

Answer:
```text
add_feature (Recommended)
```

### Q003
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_01AkPHQbqMsUS1LeobhynumM:2 -->

Question:
```text
Q5 and Q8: split 010 into phase children, and how should the session goal be handled?
```

Options:
```text
No phases, offer goal (Recommended)
No phases, skip goal
Phases (3)
```

Answer:
```text
No phases, offer goal (Recommended)
```

### Q004
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_016KRKuTzMq9zs2c8poEq6fC:0 -->

Question:
```text
Should /deep:loop get a dedicated agent? The planner recommends no. Research and review each dispatch one fixed per-iteration agent. A /deep:loop item instead names its own executor in loop.md, the command router forbids loop.cjs from dispatching, and the mode registry already records agent: null.
```

Options:
```text
No dedicated agent (Recommended)
Add a deep-loop agent
```

Answer:
```text
No dedicated agent (Recommended)
```

### Q005
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_016KRKuTzMq9zs2c8poEq6fC:1 -->

Question:
```text
Briefs T016 to T019 add the loop files (loop.md, loop-state.jsonl and the goal.md Loop: row) to system-spec-kit's folder-structure.md and SKILL.md, with a v2.18.0.1 changelog entry. Those paths fall outside parent criterion 6. Allow them?
```

Options:
```text
Allow + extend criterion 6 (Recommended)
Skip T016-T019
```

Answer:
```text
Allow + extend criterion 6 (Recommended)
```

### Q006
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_016KRKuTzMq9zs2c8poEq6fC:2 -->

Question:
```text
The parent goal slice is at 3,999 of 4,000 characters, so binding 010 needs a cut. The planner suggests dropping D1 ('Research came first, and the operator approved the build on 2026-12-10.'), adding the 010 binding row, and rewording the end of criterion 6. Apply that?
```

Options:
```text
Drop D1, bind 010 (Recommended)
Don't bind 010
```

Answer:
```text
Drop D1, bind 010 (Recommended)
```

### Q007
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_017ieGb66A3nJK6HdVqw2Ecc:0 -->

Question:
```text
The 010 review returned REQUESTED_CHANGES with one P1, which I reproduced. The contract says the runner reads only lines that START with | or repeat:. In fact loop.cjs:129 treats any line CONTAINING | as table text, and loop.cjs:307 treats any line starting with 'repeat' as a repeat line. So a frontmatter title like 'Loop: inspect | repair' breaks the check, and the stated rule points the repair at the wrong lines. I'll fix that wording in loop-contract.md, the v2.3.0.3 changelog and the 010 spec. Should I also fix the two optional P2s before the second and last allowed review?
```

Options:
```text
P1 + both P2s (Recommended)
P1 only
```

Answer:
```text
P1 + both P2s (Recommended)
```

### Q008
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_01QHuMF2xNn3mSAe6yN1JAKF:0 -->

Question:
```text
The second 010 review returned REQUESTED_CHANGES, and speckit-complete.yaml step 11 halts after a second failed review, so this is your call. I reproduced its P1: changelogs v2.3.0.1 and v2.3.0.2 have no '## Upgrade' section. sk-create-changelog SKILL.md:298 requires that section, and the 010 spec scoped it in. Also, v2.3.0.1 removes the --diff-read flag without telling upgraders to drop it. There are two P2s as well. First, /deep:loop:confirm with no situation still asks two prompts. Second, the AC-002 probe script lives only in a session scratchpad, and that scratchpad is now gone. All three fixes are small. How should I proceed?
```

Options:
```text
Fix all + 3rd review (Recommended)
Fix all, no 3rd review
Close with P1 open
```

Answer:
```text
Fix all + 3rd review (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
