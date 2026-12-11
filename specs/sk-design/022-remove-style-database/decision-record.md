---
title: "Decision Record: Remove the SQLite style database and the FTS accelerator from sk-design-md-generator"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "022-remove-style-database operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "sk-design/022-remove-style-database"
    last_updated_at: "2026-12-11T15:19:49.387Z"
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
# Decision Record: Remove the SQLite style database and the FTS accelerator from sk-design-md-generator

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Remove every SQLite feature, the persistent style database and the in-memory FTS ranker alike: "design md generator doesnt need any database or sqlite feature" | The operator judged that the generator needs no database, so the FTS ranker went too and the bounded source scan became the only ranker | None | REQ-001, tasks T003 to T007 |
| Q002 | Run `/speckit:complete` in autonomous mode | The scope was settled before the run, so per-step checkpoints added little | None | tasks.md |
| Q003 | Keep the work in one packet with no phase children | A single removal inside one skill folder fits one packet's three phases | None | plan.md |
| Q004 | Record the removal in a skill changelog entry through `/create:changelog` | Removing a whole feature and changing default ranking is worth a release note | None | `.skilled/skills/sk-design/sk-design-md-generator/changelog/v1.2.0.0.md` |
| Q005 | Bump sk-design-md-generator from 1.1.12.0 to 1.2.0.0 | A feature was removed and ranking changed, yet old calls still work because the dropped options are ignored | None | `.skilled/skills/sk-design/sk-design-md-generator/changelog/v1.2.0.0.md`, `.skilled/skills/sk-design/sk-design-md-generator/SKILL.md` |
| Q006 | Run `/create:changelog` in autonomous mode | Source, bump and release choice were already settled, so step prompts added nothing | None | `.skilled/skills/sk-design/sk-design-md-generator/changelog/v1.2.0.0.md` |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:df128bdb-3cfe-4343-bbff-c9e13917a8b3:toolu_01KPi5LYppo1UccogjiHEcjP:0 -->

Question:
```text
Which SQLite parts count as 'the database feature' in sk-design-md-generator? Option 1 is the persistent style database: lib/database (8 modules, about 3,000 lines), the persistent-adapter.mjs mode switch with its --backend flag, the differential oracle, tests/database and the styles/database folder. Its default mode is already 'legacy', so the flat-file engine keeps working without it. Option 2 also covers rank-fts.mjs, a throwaway in-memory node:sqlite FTS index that speeds up flat-file queries.
```

Options:
```text
Persistent DB only (Recommended)
DB plus FTS accelerator
```

Answer:
```text
design md generator doesnt need any database or sqlite feature
```

### Q002
<!-- source: claude:df128bdb-3cfe-4343-bbff-c9e13917a8b3:toolu_01KPi5LYppo1UccogjiHEcjP:1 -->

Question:
```text
Which execution mode should /speckit:complete use for this removal?
```

Options:
```text
Autonomous (Recommended)
Interactive
```

Answer:
```text
Autonomous (Recommended)
```

### Q003
<!-- source: claude:df128bdb-3cfe-4343-bbff-c9e13917a8b3:toolu_01KPi5LYppo1UccogjiHEcjP:2 -->

Question:
```text
Should the packet be split into phase children?
```

Options:
```text
No, one packet (Recommended)
Yes, phases
```

Answer:
```text
No, one packet (Recommended)
```

### Q004
<!-- source: claude:df128bdb-3cfe-4343-bbff-c9e13917a8b3:toolu_01AEeHy78VhNRY9AUBkiuu9b:1 -->

Question:
```text
Should the removal be recorded in a changelog? sk-design-md-generator is at 1.1.12.0 and has no entry for this change yet.
```

Options:
```text
Run /create:changelog (Recommended)
Skip changelog
```

Answer:
```text
Run /create:changelog (Recommended)
```

### Q005
<!-- source: claude:df128bdb-3cfe-4343-bbff-c9e13917a8b3:toolu_01Hv8koBpUphHVS4ewq9k4ma:0 -->

Question:
```text
Which version bump should the sk-design-md-generator changelog entry use for removing the style database? It is at 1.1.12.0 now.
```

Options:
```text
Minor (Recommended)
Patch
Major
Auto-detect
```

Answer:
```text
Minor (Recommended)
```

### Q006
<!-- source: claude:df128bdb-3cfe-4343-bbff-c9e13917a8b3:toolu_01Hv8koBpUphHVS4ewq9k4ma:1 -->

Question:
```text
Which execution mode should /create:changelog use?
```

Options:
```text
Autonomous (Recommended)
Interactive
```

Answer:
```text
Autonomous (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
