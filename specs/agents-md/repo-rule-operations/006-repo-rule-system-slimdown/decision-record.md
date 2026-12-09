---
title: "Decision Record: Slim the repo rule system"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "006-repo-rule-system-slimdown operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "agents-md/repo-rule-operations/006-repo-rule-system-slimdown"
    last_updated_at: "2026-12-09T11:36:17.022Z"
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
# Decision Record: Slim the repo rule system

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Execution mode for the per-skill changelogs: Autonomous | The chosen option's stated reason: write all entries without stopping at each step, then link and commit. | None | commit f58bfa5c470 |
| Q002 | Publish a release: No | The chosen option's stated reason: only write the changelog files and commit them. | None | .skilled/changelog/skilled/v4.3.0.0.md |
| Q003 | Barter: repin, then changelogs | The operator wants the slimdown in Barter, not entries describing work Barter lacks. | None | 004-reference-routing-wiring/implementation-summary.md |
| Q004 | Keep every auto-detected bump | The chosen option's stated reason: the doctor and repo-rule packets removed behavior, and the sk-doc hub major follows the sk-design v3 precedent. | None | commit f58bfa5c470 |
| Q005 | Add an sk-create-skill patch entry | The moved hub routing reference had no entry in the packet it moved into. | None | .skilled/skills/sk-doc/sk-create-skill/changelog/v1.16.3.0.md |
| Q006 | Defer the Barter repin until the slimdown merges | The chosen option's stated reason: never pin Barter to a commit main lacks, and wait for the live Barter session. | None | commit 2b63f54124a |
| Q007 | Re-pin the live Barter tree to d399ba4c025 now | The staged re-pin printed RESULT: STAGED with 380/380 checks, and the run backs up every touched path for the doctor's rollback. | None | 005-authoring-alignment/implementation-summary.md |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:2649b305-5b8c-4e1b-98c5-3014016c28c4:toolu_0196Pb8bshhmp7y9QKzQG8Ei:1 -->

Question:
```text
Execution mode for /create:changelog?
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

### Q002
<!-- source: claude:2649b305-5b8c-4e1b-98c5-3014016c28c4:toolu_0196Pb8bshhmp7y9QKzQG8Ei:2 -->

Question:
```text
Publish a release (tag + GitHub release)? This applies only to the skilled release line. v4.3.0.0 is still untagged.
```

Options:
```text
No (Recommended)
Yes
```

Answer:
```text
No (Recommended)
```

### Q003
<!-- source: claude:2649b305-5b8c-4e1b-98c5-3014016c28c4:toolu_0196Pb8bshhmp7y9QKzQG8Ei:3 -->

Question:
```text
For 'also do this for nested barter speckit': barter/ai-speckit is its own git repo in the primary checkout, and it has its own v4.3.0.0 notes. What should happen there?
```

Options:
```text
Changelog entries only
Repin, then changelogs
Skip barter for now
```

Answer:
```text
Repin, then changelogs
```

### Q004
<!-- source: claude:2649b305-5b8c-4e1b-98c5-3014016c28c4:toolu_01D4EnEHHmK5XYn8h3ovsgZw:0 -->

Question:
```text
With auto-detect, the doctor (v2.0.0.0), sk-doc hub (v3.0.0.0) and sk-create-repo-rule (v2.0.0.0) got major bumps from the breaking `refactor(repo-rules)!` commit. sk-code (v3.12.9.0), cli-external-orchestration (v2.1.2.0) and sk-git (v1.11.16.0) got patch bumps, and system-spec-kit got minor (v2.18.0.0). Keep these bumps?
```

Options:
```text
Keep all (Recommended)
sk-doc hub to patch
Only doctor major
```

Answer:
```text
Keep all (Recommended)
```

### Q005
<!-- source: claude:2649b305-5b8c-4e1b-98c5-3014016c28c4:toolu_01D4EnEHHmK5XYn8h3ovsgZw:1 -->

Question:
```text
skill-hub-routing.md moved from the repo rules into sk-doc's sk-create-skill packet, which has no entry yet. The system-skilled-advisor change is housekeeping (a regenerated bridge, a one-line regex and a timestamp), so I am skipping it. Add an sk-create-skill entry?
```

Options:
```text
Add patch entry (Recommended)
Skip it
```

Answer:
```text
Add patch entry (Recommended)
```

### Q006
<!-- source: claude:2649b305-5b8c-4e1b-98c5-3014016c28c4:toolu_01D4EnEHHmK5XYn8h3ovsgZw:2 -->

Question:
```text
Barter repin: barter/ai-speckit is being edited by another live session right now (remove-project.sh and repin packet 024 changed minutes ago). It is pinned to Skilled 9390cbe742d, and the slimdown exists only on the unmerged worktree branch. A repin now would pin barter to a commit main does not have. How should we proceed?
```

Options:
```text
Defer until merged (Recommended)
Merge to main first
Repin to branch now
```

Answer:
```text
Defer until merged (Recommended)
```

### Q007
<!-- source: claude:8a0b16a2-2034-49e4-bbf7-7a9cef72dc8e:toolu_01VZgKA5hTkHDqN9UJSSKVJK:0 -->

Question:
```text
The staged re-pin of barter/ai-speckit onto Skilled d399ba4c025 passed (RESULT: STAGED, 380/380 checks). Re-pin the live tree to d399ba4c025 now? It backs up every touched path to overlays/repin-runs/<run-id>/, which the doctor's rollback can restore. Afterwards I delete the leftover REPO RULES.md, .skilled/repo-rules/barter-*.md and the 8 dangling root repo-rules/ links, then run record-base.
```

Options:
```text
Yes, re-pin now
No, stop here
```

Answer:
```text
Yes, re-pin now
```

<!-- /ANCHOR:operator-answers-verbatim -->
