---
title: "Decision Record: OpenScale two-slot concurrency limit for cli-pi and cli-opencode"
description: "Operator decisions and their verbatim answers for this packet."
trigger_phrases:
  - "010-openscale-concurrency-limit operator decisions"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-cli-orchestration/model-rosters/010-openscale-concurrency-limit"
    last_updated_at: "2026-12-11T10:28:15.432Z"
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
# Decision Record: OpenScale two-slot concurrency limit for cli-pi and cli-opencode

<!-- SPECKIT_TEMPLATE_SOURCE: decision-record | v2.2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:operator-decisions -->
## Operator Decisions

| ID | Decided | Why | Supersedes | Carried by |
|----|---------|-----|------------|------------|
| Q001 | Recorded automatically: Accept, push, close (Recommended) | Not stated. | None | Not linked to a requirement yet. |
| Q002 | Recorded automatically: Yes, via Homebrew (Recommended) | Not stated. | None | Not linked to a requirement yet. |
| Q003 | Recorded automatically: Proposal only for now (Recommended) | Not stated. | None | Not linked to a requirement yet. |
| Q004 | Recorded automatically: Their installer | Not stated. | None | Not linked to a requirement yet. |
| Q005 | Recorded automatically: Keep it logged in | Not stated. | None | Not linked to a requirement yet. |
<!-- /ANCHOR:operator-decisions -->

---

<!-- ANCHOR:operator-answers-verbatim -->
## Appendix: Verbatim Operator Answers

Each appendix item uses the same id as its operator decision. The options are included so the record preserves the full offered choice set.

### Q001
<!-- source: claude:220035b4-e4d3-425b-991f-b7066ef9330f:toolu_014hiKQ1yNStRrTD6G7C4AeY:0 -->

Question:
```text
Opus says to stop review generations: treat the gate as a guardrail against agent mistakes, not a security boundary, and push the 3 tighter commits now. That waives Q011 (push only a reviewed state). How do you want to proceed?
```

Options:
```text
Accept, push, close (Recommended)
Accept, no push yet
Run generation 11
```

Answer:
```text
Accept, push, close (Recommended)
```

### Q002
<!-- source: claude:220035b4-e4d3-425b-991f-b7066ef9330f:toolu_013YdCVA6rTp9tA4jVJVPYh3:0 -->

Question:
```text
Install Pi-Bolt 1.4.1 on this Mac? Homebrew adds a separate `pi-bolt` command and leaves `pi` alone. Rollback: `brew uninstall pi-bolt && brew untap opensec-git/tap`.
```

Options:
```text
Yes, via Homebrew (Recommended)
Yes, via their installer
Not now
```

Answer:
```text
Yes, via Homebrew (Recommended)
```

### Q003
<!-- source: claude:220035b4-e4d3-425b-991f-b7066ef9330f:toolu_013YdCVA6rTp9tA4jVJVPYh3:1 -->

Question:
```text
What should happen with the cli-pi change that prefers pi-bolt when it is installed?
```

Options:
```text
Proposal only for now (Recommended)
Build it now
```

Answer:
```text
Proposal only for now (Recommended)
```

### Q004
<!-- source: claude:220035b4-e4d3-425b-991f-b7066ef9330f:toolu_01W8yhCSEBkDfkUuKXDW4CmU:0 -->

Question:
```text
Homebrew won't install Pi-Bolt because your Xcode (26.6) is too old for macOS 27. Nothing is installed yet. How should I install it instead?
```

Options:
```text
Manual, same tarball (Recommended)
Their installer
Update Xcode first
```

Answer:
```text
Their installer
```

### Q005
<!-- source: claude:220035b4-e4d3-425b-991f-b7066ef9330f:toolu_01GzFN3zADt85zpaKvVdm5ia:0 -->

Question:
```text
Keep the Barter GitHub account (michelkerkmeester-barter) logged out of gh by default? Agents then can't use its token to change the ai-speckit ruleset. Before each push you'd log it back in, or ask me to.
```

Options:
```text
Log it out now (Recommended)
Keep it logged in
Look at separate macOS user
```

Answer:
```text
Keep it logged in
```

<!-- /ANCHOR:operator-answers-verbatim -->
