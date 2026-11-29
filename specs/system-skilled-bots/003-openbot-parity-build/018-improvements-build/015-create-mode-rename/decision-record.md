---
title: "Decision Record: Phase 15: create-mode-rename"
description: "The operator decision that waives WF-06 and renames the author mode to create, mirrored from the parent's Q040."
trigger_phrases:
  - "015-create-mode-rename operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/018-improvements-build/015-create-mode-rename"
    last_updated_at: "2026-11-29T20:00:00Z"
    last_updated_by: "018-plan-writer"
    recent_action: "Recorded the WF-06 waiver and the rename"
    next_safe_action: "Build the rename from tasks.md T000"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "018-plan-dr-015"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
# Decision Record: Phase 15: create-mode-rename

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| ADR-001 | No fifth hub mode is built, so WF-06 closes `Waived`. The author mode is renamed to `create` instead, by a clean rename with no alias: `/bots:create`, `.skilled/commands/bots/create.md` with its three `bots-create-*` assets, mode id `create` and the packet folder `bots-create/`. This is Q040 of the parent `decision-record.md`. | The operator read WF-06's fifth mode as a naming problem: "Author is a bad name maybe rename it". Asked how, the operator chose "/bots:create (Recommended)" and "Clean rename (Recommended)". | WF-06's plan seed, a fifth hub mode `workflow` whose Bash allowlist holds only the check verb | AC-001 `Waived`, REQ-001, and this phase's rename rows REQ-002 to REQ-010 |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision.

### ADR-001
<!-- source: the operator's AskUserQuestion answers of 2026-11-29, passed in the orchestrator task message and recorded by the parent decision-record.md as Q040, copied here so the acceptance waiver names a decision record in this folder. The question below paraphrases the exchange, the three chosen answers are quoted as given, and the full option lists were not passed to this record -->

Question:
```text
WF-06 asks for a fifth hub mode, `workflow`, whose Bash allowlist holds only the check verb, beside the author route. Build it? Then: what should the author mode be called, and should the rename keep an alias?
```

Options:
```text
Not passed to this record
```

Answer:
```text
Author is a bad name maybe rename it
/bots:create (Recommended)
Clean rename (Recommended)
```

<!-- /ANCHOR:operator-answers-verbatim -->
