---
title: "Decision Record: Phase 9: review-remediation"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "009-review-remediation operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/009-review-remediation"
    last_updated_at: "2026-12-11T11:02:36.898Z"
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
# Decision Record: Phase 9: review-remediation

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | After the second failed step 7 review, fix the space-joined past-range cap form and allow a third review. | Not stated. | None | T065, loop-patterns.cjs, scratch/orchestrator/build-log.md |
| Q002 | After the third failed review, replace form-by-form guards with one structural number-word rule and allow a fourth review. | Not stated. | None | T066, loop-patterns.cjs, loop-patterns.test.cjs |
| Q003 | After the fourth failed review, read the cap from the first count phrase and refuse it when unreadable, then allow a fifth review. | Not stated. | None | T067, loop-patterns.cjs, AC-003 |
| Q004 | After the fifth failed review, fix the regex backtracking and the per-round cap role, then allow one sixth review. | Not stated. | None | T068 (planned), loop-patterns.cjs, handoff note |
| Q005 | After the sixth failed step 7 review, make a round-type count win over a pass-type count and allow a seventh review. | Not stated. | None | T069, tasks.md |
| Q006 | After the seventh failed review, patch both P1s in free text (keyed cap first, refuse an unread round count, update both docs) rather than narrowing to a keyed-only contract, and allow an eighth review. | Not stated. | None | T070, T071, T072, tasks.md |
| Q007 | After the eighth failed review, apply the prototype that anchors the keyed read at the first key and refuses on the round unit, and allow a ninth review. | Not stated. | None | T073, T074, tasks.md |
| Q008 | After the ninth failed review, apply the prototype that refuses a row whose first counted round unit precedes the chosen phrase, and allow a tenth review. | Not stated. | None | T075, T076, tasks.md |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:494c588c-ecbc-4b72-9d78-05f1fb4bc1dd:toolu_01MCkU6gaKg4qVJnPEN3hPAv:0 -->

Question:
```text
The second /speckit:implement review of /deep:loop phase 009 found one P1, and I reproduced it. A Loop row cap written with a space, such as "sixty one rounds", is read as cap 1 instead of being refused. The hyphen form is already fixed. The workflow halts on a second failed review, and allows no third review without your say. How should I proceed?
```

Options:
```text
Fix, then 3rd review (Recommended)
Fix, skip the review
Stop here
```

Answer:
```text
Fix, then 3rd review (Recommended)
```

### Q002
<!-- source: claude:494c588c-ecbc-4b72-9d78-05f1fb4bc1dd:toolu_014TSm58SxjtDm1NcaoSE66j:0 -->

Question:
```text
The third review of /deep:loop phase 009 failed on the same cap-parsing bug. I confirmed it: "a hundred and one rounds", double spaces and em dashes still read as cap 1. Each fix has blocked only the forms the last review named. The structural fix is to reject any number word that follows another number word, across any run of spaces, dashes or "and", with a test table of 30+ adversarial strings. How should I proceed?
```

Options:
```text
Structural fix + 4th review (Recommended)
Structural fix, no review
Stop here
```

Answer:
```text
Structural fix + 4th review (Recommended)
```

### Q003
<!-- source: claude:494c588c-ecbc-4b72-9d78-05f1fb4bc1dd:toolu_01GDmGuf5goGCcRbK7KKDqdH:0 -->

Question:
```text
The fourth review of /deep:loop phase 009 confirmed the word-separator rule holds across 240k generated forms. It found two new P1s, both reproduced: "Cap: 1,000 rounds" reads as cap 0, and "at most seventy rounds, two review passes per round" reads as cap 2. Both come from one design flaw: the parser takes the first phrase it can read, not the first count phrase the author wrote. How should I proceed?
```

Options:
```text
First-phrase rule + 5th review (Recommended)
Same fix, no review
Narrow the contract instead
Stop here
```

Answer:
```text
First-phrase rule + 5th review (Recommended)
```

### Q004
<!-- source: claude:494c588c-ecbc-4b72-9d78-05f1fb4bc1dd:toolu_01EAKkbHWA5QsayUzfymr8Hx:0 -->

Question:
```text
The fifth review of /deep:loop phase 009 found two P1s, both reproduced. (1) My T067 cap regex backtracks exponentially, so a goal line listing about 26 numbers hangs `check` and the goal lint for seconds; the reviewer tested a one-line fix that keeps all 240k probe cases correct. (2) "four review passes per round, at most 2 rounds" reads cap 4, because position, not role, picks the cap. Free-text cap parsing keeps yielding new P1s. How should I proceed?
```

Options:
```text
Fix both + 6th review (Recommended)
Fix backtracking, narrow contract
Stop here
```

Answer:
```text
Fix both + 6th review (Recommended)
```

### Q005
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_01RAhWu4wRX3bZr8JUU7HhW8:0 -->

Question:
```text
The sixth step 7 review of the /deep:loop cap parser came back REQUESTED_CHANGES, and I reproduced its P1. A count that sizes one round is still read as the loop cap for most wordings. For example, 'Four review passes every round, at most 2 rounds' reads cap 4, so `loop.cjs check` would let that loop run 4 rounds. The T068 fixes held: no more hang, 'per round', trailing 'each' and 1'000. Each review has found a new phrasing, so the next fix should close the whole class. Your last answer covered only one sixth review. How do you want to proceed?
```

Options:
```text
Unit priority + 7th review (Recommended)
Fixed key + 7th review
Close with P1 named open
```

Answer:
```text
Unit priority + 7th review (Recommended)
```

### Q006
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_014n6HTjRzyDzgPqDRRSMHZ8:0 -->

Question:
```text
The seventh review of the /deep:loop cap parser returned REQUESTED_CHANGES, and I reproduced both of its P1s. (1) When the grammar can't read a round count, it falls back to the pass count instead of refusing the row. 'at most 2 full rounds; each round runs 4 review passes' reads cap 4. (2) The unit-priority rule now contradicts loop-contract.md:26. 'Cap: 3 passes, stop after one rotation with no fix' reads cap 1. Seven reviews have each found a new free-text wording. All 5 live Loop rows in the repo already use the keyed form 'Round cap: at most N <unit>'. How should I proceed?
```

Options:
```text
Keyed cap + 8th review (Recommended)
Patch both P1s + 8th review
Close with P1s named open
```

Answer:
```text
Patch both P1s + 8th review
```

### Q007
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_016oDLiMTm7HRaSrcfJADMHC:0 -->

Question:
```text
The eighth review of the /deep:loop cap parser returned REQUESTED_CHANGES, and I reproduced both of its P1s. (1) A second key overrides an unreadable first one. 'Round cap: 1’000 rounds. Pass cap: 3 passes' reads cap 3. (2) Round counts in forms like 'two (2) rounds' or 'II rounds' still let a pass count win, giving 4. I already have a scratchpad prototype of the reviewer's fix. It reads the key only at the first key. Without a readable round cap, it refuses any row that mentions a round unit (ignoring the 'Loop: rotation' shape word), instead of guessing the count's shape. It passes 20 of 20 case rows, the sweep is byte-identical, the workspace lint stays at 1 and all 5 trial caps are unchanged. Your last answer covered only one eighth review. How should I proceed?
```

Options:
```text
Apply prototype + 9th review (Recommended)
Apply prototype, skip review 9
Close with P1s named open
```

Answer:
```text
Apply prototype + 9th review (Recommended)
```

### Q008
<!-- source: claude:3193be95-21c1-4c46-bffd-e4bd081828a9:toolu_01P927eXE5ewsU8g7XBwrf8k:0 -->

Question:
```text
The ninth review of the /deep:loop cap parser returned REQUESTED_CHANGES, and I reproduced its P1. Without a Cap: key, a round count the parser can't read is skipped, and a later readable round count wins. For example, 'At most two (2) rotations; each rotation runs 4 cycles' reads cap 4, and 'II rounds; stop at 9 rounds' reads 9. The review 8 fixes held. I have a scratchpad prototype of the reviewer's suggested fix. The chosen round phrase must hold the first round unit that counts repeats. Uses that size one round are skipped: after per, each, every, a, the, last, first and similar words, or after a slash. It passes 38 of 38 case rows. The 240k sweep is byte-identical, the workspace lint stays at 1 and all 5 trial caps are unchanged. Your last answer covered only one ninth review. How should I proceed?
```

Options:
```text
Apply prototype + 10th review (Recommended)
Apply prototype, skip review 10
Close with P1 named open
```

Answer:
```text
Apply prototype + 10th review (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
