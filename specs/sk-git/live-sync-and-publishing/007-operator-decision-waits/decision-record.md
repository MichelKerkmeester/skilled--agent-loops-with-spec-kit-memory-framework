---
title: "Decision Record: Operator decision waits"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "007-operator-decision-waits operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "sk-git/live-sync-and-publishing/007-operator-decision-waits"
    last_updated_at: "2026-12-01T07:35:19.502Z"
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
# Decision Record: Operator decision waits

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Recorded automatically: 1 AGENTS.md wait line (Recommended), 2 Handoff note rule (Recommended), 3 Generic advisory hook (Recommended), 4 Skill template section | Not stated. | None | Not linked to a requirement yet. |
| Q002 | Recorded automatically: Overlays plus re-pin | Not stated. | None | Not linked to a requirement yet. |
| Q003 | Recorded automatically: yes | Not stated. | None | Not linked to a requirement yet. |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:3adee744-5c6c-44d9-9e51-d5894b40f128:toolu_01S77r73NcFKPx9zcUiJ9mDT:0 -->

Question:
```text
Which generic fixes should I build so agents keep to a repo's git decision points? (1) AGENTS.md line: a choice a skill or repo rule says to wait on binds per change and never carries over. (2) Handoff note rule: record operator answers only as quotes tied to their change. (3) Advisory hook accepts pattern-only rules, reacts to gh, and reads any skill's hard-rules.json. (4) 'Operator decisions' section in the skill template.
```

Options:
```text
1 AGENTS.md wait line (Recommended)
2 Handoff note rule (Recommended)
3 Generic advisory hook (Recommended)
4 Skill template section
```

Answer:
```text
1 AGENTS.md wait line (Recommended), 2 Handoff note rule (Recommended), 3 Generic advisory hook (Recommended), 4 Skill template section
```

### Q002
<!-- source: claude:3adee744-5c6c-44d9-9e51-d5894b40f128:toolu_01HLnbhQ6zX3gSeJ4yiN4zCj:1 -->

Question:
```text
How far should the Barter fix go? The advisory code, handoff text and sk-git's new rule only reach Barter when its vendored Skilled tree is re-pinned. Your five Skilled commits are on local main, not pushed.
```

Options:
```text
Overlays only (Recommended)
Overlays plus re-pin
```

Answer:
```text
Overlays plus re-pin
```

### Q003
<!-- source: claude:3adee744-5c6c-44d9-9e51-d5894b40f128:toolu_01NXJ5EeS2vN9RS4w6CGbPq1:0 -->

Question:
```text
OVERLAY REPIN PLAN
Root: barter/ai-speckit/skilled
Upstream: /Users/michelkerkmeester/MEGA/Development/Skilled
To: d87484358d7 (your local Skilled main, 74 commits past the current pin 4e9db2e; not pushed, so Barter's pin will name a commit only this machine has until Skilled main is pushed)
Copy: copy 1065 paths, delete 0 paths
Now equal to upstream: none
Not copied: AGENTS.md (Barter's overlay already carries the change), README.md (Barter keeps its own)
Root files: AGENTS.md changed upstream; its overlay is rebased and re-hashed
Upstream lost: sk-git's advisory playbook scenario, which Barter's own playbook never carried
Skipped on the copy: 17 regenerate and 21 verify steps; the live run runs them
Stage result: RESULT: STAGED, 175 of 175 checks ok
Then: the live run backs up every path it touches into overlays/repin-runs/<run-id>/, copies, sets the pin, applies the overlays and runs the full check. Rollback: /doctor:overlay repin --rollback <run-id>.

Re-pin this tree to d87484358d7 now?
```

Options:
```text
yes
no
```

Answer:
```text
yes
```

<!-- /ANCHOR:operator-answers-verbatim -->
