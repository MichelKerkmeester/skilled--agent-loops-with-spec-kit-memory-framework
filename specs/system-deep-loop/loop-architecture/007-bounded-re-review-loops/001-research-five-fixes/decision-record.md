---
title: "Decision Record: Research five proposed fixes for deep-review loops that run many rounds without converging"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "007-bounded-re-review-loops operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/007-bounded-re-review-loops/001-research-five-fixes"
    last_updated_at: "2026-12-09T07:54:19.898Z"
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
# Decision Record: Research five proposed fixes for deep-review loops that run many rounds without converging

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Recorded automatically: cli-codex (Recommended) | The operator's standing rule runs GPT models only on the GPT provider, never through DevPass, and the Codex CLI reaches Luna at max reasoning with the fast tier on that provider. | None | REQ-001 in spec.md, goal.md D2 |
| Q002 | New loop-architecture/007 (Recommended) | The fixes change how deep-loop rounds are owned, capped and reaped, which is the loop-architecture sub-track's subject, and the packet lives in this checkout because the chat-redesign worktree is removed after its merge. | None | spec.md, the packet's location |
| Q003 | Commit locally (Recommended) | The research is finished and validated, so one local commit on `system-skilled-bots` keeps it safe, with no push. | None | implementation-summary.md |
| Q004 | Plan after the merge | Building the five fixes is planned with `/speckit:plan` on this packet once the chat-redesign work is merged into `main`. | None | plan.md |
| Q005 | Phases under 007 | The build stays next to the research it implements, so 007 became a phase parent with the research as child 001 and one child per fix or gap. | Q004's timing: the operator's redirect of 2026-12-09 asked for the build now | The 007 parent spec.md and its children 002 to 009 |
| Q006 | New git worktree (Recommended) | The deep-loop changes stay apart from the unrelated system-skilled-bots branch. | None | `../spec.md` Branch row |
| Q007 | Let it finish | Round 27 of the chat UX review keeps running in worktree 661, and nothing is done with its result until that work resumes. | None | `../spec.md` Out of Scope |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:9a3f00a9-7113-4cad-83af-d8cceb0cabb7:toolu_01Layvzm7M8MnB5pCxv1usVr:1 -->

Question:
```text
Luna max fast as the research executor: which route? Your standing rule is GPT models only on the GPT provider, never DevPass, and stop and ask if the quota runs out.
```

Options:
```text
cli-codex (Recommended)
pi on the openai route
```

Answer:
```text
cli-codex (Recommended)
```

### Q002
<!-- source: claude:9a3f00a9-7113-4cad-83af-d8cceb0cabb7:toolu_01Layvzm7M8MnB5pCxv1usVr:0 -->

Question:
```text
The 5-iteration deep research on the five review-loop fixes writes its iteration files and synthesis into a spec folder. Where should it live? I recommend a new packet in the existing loop-architecture sub-track, whose latest is 006: the fixes change how deep-loop rounds are owned, capped and reaped. The checkout would be this repo, worktree 549, not the chat-redesign worktree 661, which gets removed after its merge.
```

Options:
```text
New loop-architecture/007 (Recommended)
review-lineage sub-track
Inside the chat epic
```

Answer:
```text
New loop-architecture/007 (Recommended)
```

### Q003
<!-- source: claude:dd9b80e7-0193-4eba-bf8c-c3c2a07cc195:toolu_01GRs3CVbRqPJ2JodaQAv8TF:1 -->

Question:
```text
Research packet 007 (bounded re-review loops) is finished and staged on branch system-skilled-bots, 79 files. Commit it locally?
```

Options:
```text
Commit locally (Recommended)
Leave it staged
```

Answer:
```text
Commit locally (Recommended)
```

### Q004
<!-- source: claude:dd9b80e7-0193-4eba-bf8c-c3c2a07cc195:toolu_01GRs3CVbRqPJ2JodaQAv8TF:2 -->

Question:
```text
All five 007 fixes came out 'adapt' at 0.83 to 0.86 confidence. Plan building them now?
```

Options:
```text
Not now (Recommended)
Plan after the merge
```

Answer:
```text
Plan after the merge
```

### Q005
<!-- source: claude:dd9b80e7-0193-4eba-bf8c-c3c2a07cc195:toolu_01EjD3C57K6ByVRJLmNAi4Ph:0 -->

Question:
```text
Where should the documentation for building packet 007's fixes live? The build covers the five fixes plus the four gaps the research found (finding identity, the workflow bypass, archive retention and the dispatch preamble), so it's large enough for phases.
```

Options:
```text
New 008, phased (Recommended)
Phases under 007
Skip documentation
```

Answer:
```text
Phases under 007
```

### Q006
<!-- source: claude:dd9b80e7-0193-4eba-bf8c-c3c2a07cc195:toolu_01EjD3C57K6ByVRJLmNAi4Ph:1 -->

Question:
```text
Which git workspace should the deep-loop code go into? This checkout is on branch system-skilled-bots, which is unrelated to this work.
```

Options:
```text
New git worktree (Recommended)
Current branch
```

Answer:
```text
New git worktree (Recommended)
```

### Q007
<!-- source: claude:dd9b80e7-0193-4eba-bf8c-c3c2a07cc195:toolu_01EjD3C57K6ByVRJLmNAi4Ph:2 -->

Question:
```text
Round 27 of the chat-UX review is still running in worktree 661, with one lineage reviewing and three idle. It uses the same DeepSeek capacity the build swarm will need. Stop it?
```

Options:
```text
Stop it now (Recommended)
Let it finish
```

Answer:
```text
Let it finish
```

<!-- /ANCHOR:operator-answers-verbatim -->
