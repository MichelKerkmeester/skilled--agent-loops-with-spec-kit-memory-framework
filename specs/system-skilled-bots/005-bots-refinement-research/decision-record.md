---
title: "Decision Record: Bots refinement research"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "005-bots-refinement-research operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/005-bots-refinement-research"
    last_updated_at: "2026-12-10T09:39:55.829Z"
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
# Decision Record: Bots refinement research

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | The bots refinement research lives in a new top-level packet, 005-bots-refinement-research, not as a child of 004-continuous-improvement. | Not stated. | None | specs/system-skilled-bots/005-bots-refinement-research/spec.md |
| Q002 | The 5 extra Opus medium iterations run as a child packet of 005, because /deep:research refuses --extend on a fan-out run. | Not stated. | None | specs/system-skilled-bots/005-bots-refinement-research/001-opus-followup |
| Q003 | 005 gains phase children despite the phase-definitions threshold rule for Level 1 packets, as an operator override. | Not stated. | None | specs/system-skilled-bots/005-bots-refinement-research/001-opus-followup |
| Q004 | The build is split into one phase per change set, children 003 to 009, plus a terminal polish phase. | Not stated. | None | specs/system-skilled-bots/005-bots-refinement-research/spec.md |
| Q005 | The build covers the 20 combined recommendations and the terminal app observations, the latter in phase 010. | Not stated. | None | specs/system-skilled-bots/005-bots-refinement-research/010-terminal-polish |
| Q006 | Phase 004 carries a runtime fix so answering a quarantined item again queues a fresh resume, and phase 008 documents that recovery. | Not stated. | None | specs/system-skilled-bots/005-bots-refinement-research/004-notices-status-retention |
| Q007 | Every build phase takes the recommended default its spec states for its smaller open questions. | Not stated. | None | specs/system-skilled-bots/005-bots-refinement-research/spec.md |
| Q008 | Phase 010 also builds O13, O17, the parked run drawn as waiting and R24. | Not stated. | None | specs/system-skilled-bots/005-bots-refinement-research/010-terminal-polish |
| Q009 | Choosing :auto on /bots:schedule is the approval, so the mode's confirm applies to :confirm runs only. | Not stated. | None | specs/system-skilled-bots/005-bots-refinement-research/008-docs-and-router |
| Q010 | Update the sample (Recommended): add `"delivery": []` to the three needs-you rows of the design payload sample. | The new delivery field broke the sample check, and the sample is the contract copy. | None | specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/002-architecture-and-contracts/design/payloads/status.json |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_0133necLakXiRGcfdcyzEkJo:0 -->

Question:
```text
Where should the 30-iteration bots research packet go? You picked a new top-level packet. AGENTS.md §6 says to first check whether it is really a child of an existing packet. `004-continuous-improvement` is a phase parent for an overnight review/triage/fix loop: its children are 001-terminal-uiux-scenarios, 002-reference-repo-review and 003-open-items-closeout. There is also a precedent for a top-level research packet: `002-openbot-parity-research`.
```

Options:
```text
005 top-level (Recommended)
Child of 004
```

Answer:
```text
005 top-level (Recommended)
```

### Q002
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01SSBceyqJ3EnwJYTkA6Lf7x:0 -->

Question:
```text
/deep:research refuses --extend on a fan-out run (research.md:118, deep-research.yaml:365-375), and the 30-iteration run was a fan-out. How should the 5 extra Opus medium iterations run? Either way they would run through the workflow, on cli-claude-code with claude-opus-5-5 at medium effort. They would focus on the 5 open questions, on checking the lineage-only observations O1, O2, O6 and O7, and on the /bots:schedule and /bots:status result paths that were never examined.
```

Options:
```text
Child packet run (Recommended)
Restart in place
Sibling packet 006
```

Answer:
```text
Child packet run (Recommended)
```

### Q003
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01PeQfwMSX3qSvVz41mtXJVF:0 -->

Question:
```text
My recommended child packet breaks phase-definitions.md §4: a Level 1 packet like 005 "may not gain phase children" unless it meets the phase thresholds (level ≥ 3, score ≥ 25), and 005 doesn't. Where should the 5 Opus medium iterations run instead?
```

Options:
```text
Restart in 005 (Recommended)
Sibling packet 006
Child anyway (override)
```

Answer:
```text
Child anyway (override)
```

### Q004
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01LMVdpJYRgpGCTT6N3EDV6m:1 -->

Question:
```text
How should the 20 recommendations be split into phases?
```

Options:
```text
7 change sets (Recommended)
3 phases by urgency
20 phases, one per fix
```

Answer:
```text
7 change sets (Recommended)
```

### Q005
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01LMVdpJYRgpGCTT6N3EDV6m:2 -->

Question:
```text
Which items should the build cover?
```

Options:
```text
The 20 recommendations (Recommended)
20 + terminal observations
```

Answer:
```text
20 + terminal observations
```

### Q006
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01RDZ925Ne662cTPwpfsgL16:0 -->

Question:
```text
Fix 13 is wrong as researched. Clearing the seen marker doesn't let you resend a quarantined answer: `answer.ts:528-531` returns 'duplicate' as soon as the item names a resume request, and the item keeps that id. What should happen?
```

Options:
```text
Truthful doc + runtime fix later (Recommended)
Add the runtime fix to 004
Doc paragraph only
```

Answer:
```text
Add the runtime fix to 004
```

### Q007
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01RDZ925Ne662cTPwpfsgL16:1 -->

Question:
```text
The phases raised about 25 small decisions, and each spec states a recommended default. Examples: the lost-claim wording (003), a limit of 200 finished requests per bot (004), refusing `listen` and adding `intake` as CLI-only (005), showing the resend key only on the conversation the failure happened in (006), also fixing the two extra 'silent hook' docs (007), leaving the anchors below line 82 for later (008), and an answer still sending moving to Closed (009). Accept all the recommended defaults?
```

Options:
```text
Accept all defaults (Recommended)
Walk me through them
```

Answer:
```text
Accept all defaults (Recommended)
```

### Q008
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01RDZ925Ne662cTPwpfsgL16:2 -->

Question:
```text
Phase 010 (terminal polish) checked each observation against the code. It builds O3, O11, O14, O15 and O16, and drops O9, O19, O20, O21 and O22 with evidence. Which of the items left for you should it also build?
```

Options:
```text
O13 narrow status row
O17 keys while typing
Parked run as waiting
R24 header shows tab's read
```

Answer:
```text
O13 narrow status row, O17 keys while typing, Parked run as waiting, R24 header shows tab's read
```

### Q009
<!-- source: claude:4f6a06d2-2153-4731-a807-4f2a7910af92:toolu_01RDZ925Ne662cTPwpfsgL16:3 -->

Question:
```text
The open decision from the research: the automatic schedule workflow says 'approvals: none', while the scheduling mode says to confirm before installing. Which should win?
```

Options:
```text
:auto skips the confirm (Recommended)
Always confirm installs
```

Answer:
```text
:auto skips the confirm (Recommended)
```

### Q010

Question:
```text
The new delivery field broke the sample check. The design payload sample is the contract copy. Should its three needs-you rows be updated?
```

Options:
```text
Update the sample (Recommended)
Expand the phase scope
```

Answer:
```text
Update the sample (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
