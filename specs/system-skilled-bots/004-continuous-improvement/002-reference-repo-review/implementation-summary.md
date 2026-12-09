---
title: "Implementation Summary"
description: "The 23 references from the pasted write-up are now checked: 21 repos confirmed, cloned and indexed with license and commit, two resources not found, and the code scored and ranked into five logic and five UI/UX patterns skilled bots can adopt."
trigger_phrases:
  - "reference repo review implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/002-reference-repo-review"
    last_updated_at: "2026-12-05T13:00:00Z"
    last_updated_by: "reference-repo-review-lane"
    recent_action: "Clones indexed and research written"
    next_safe_action: "Coordinator commits the packet and picks a ranked pattern for a build packet"
    blockers: []
    key_files:
      - "specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/research.md"
      - "specs/system-skilled-bots/context/REFERENCE-REPOS.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "reference-repo-review-lane"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 1 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-reference-repo-review |
| **Completed** | 2026-12-05 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

You can now trust or discard each reference the pasted write-up named. Twenty-one repos are real, cloned and indexed with license and commit, two resources were not found, and the review ranks five logic and five UI/UX patterns by what a local, file-based terminal tool can take.

### Reference repo review: agent loop and terminal UI/UX references scored against skilled bots

The write-up's names held up, though six repos moved to a new owner. Of its specific claims, the OpenMA fencing, UseAgent idempotency and advisory locks, Pi's truncated tool-call guard, the cmux notification store, Herdr's explained detection and Codex goal continuation are confirmed in code. The OpenMA outbox and the Agent Deck capability checklist hold only in part, and Pydantic AI ships Temporal but not Restate in its own tree.

Most durability the agent loop references sell is already in skilled bots, so the ranking names the delta. The top logic pick is a bounded recovery for an orphaned claim, which the drain today always quarantines. The top UI pick is an explained status on each Activity row, after Herdr. AGPL, GPL and unlicensed repos are patterns only.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/research/research.md` | Created | Confirmation, claim checks, score tables and ranked adoption lists |
| `specs/system-skilled-bots/004-continuous-improvement/002-reference-repo-review/spec.md`, `plan.md`, `tasks.md`, `implementation-summary.md` | Created | The Level 1 packet |
| `specs/system-skilled-bots/context/REFERENCE-REPOS.md` | Created | Index of the 21 clones |
| `specs/system-skilled-bots/context/<repo>-main/` (21 folders) | Created | Shallow clones, read only |
| `research/tellurion-review.md` and `research/tellurion/` | Created | The Tellurion lane: three model reports and the merged, checked ranking |
| `specs/system-skilled-bots/context/Tellurion-main/` | Created | Shallow clone of Tellurion, read only, indexed as the 22nd row |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Each name went through web search, then `gh api repos/<owner>/<name>` for the canonical repo, license and tree size. All 21 were cloned with `git clone --depth 1 --single-branch` and none was over the 1 GB bar. The code was read by `rg` for each criterion's mechanism, and each cited line was spot-checked with `grep -n`. The packet was then validated recursively from the 004 parent.

The Tellurion lane on 2026-12-08 cloned one more repo the same way. It sent one read-only brief to SWE 2 Max on cli-devin, GPT-6 Luna max on cli-codex and DeepSeek V4.1 Flash max on cli-pi through llmgateway. The load-bearing citations of the merged picks were then read on both sides. One claim, that listeners are never drawn, was wrong and is marked so.

At the operator's request, a fresh Claude Opus high subagent then wrote its own review before it opened the other three. It then rewrote `research/tellurion-review.md` as the final synthesis of all four. It corrected four more earlier claims: a listener row has no port; a routine's last-run id names only a finished run, so a live join has to use the bot id; a budget stop is a real failure class in our runtime; and Tellurion's command menu puts update options before waiting items. Its new top picks are a reason on a working run that went quiet or died, focus-aware seen marks, a health page and a chat draft from a failed run. The orchestrator spot-checked those claims against the code.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Score only what was read and mark the rest "n/s" | A blank read as zero would misreport a repo the review did not search for that criterion |
| Rank against what skilled bots already has | The runtime already holds leases, idempotent enqueue, bounded retry and a fatigue stop, so ranking those again would recommend work that is done |
| Treat the wiki as an inferred match for the anatomy matrix | Its two pages carry the anatomy map and a comparison table, but nothing ties them to the write-up's name |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `rg -c '^\| .* \| https://github.com/' specs/system-skilled-bots/context/REFERENCE-REPOS.md` | 22 after the Tellurion lane |
| `validate.sh specs/system-skilled-bots/004-continuous-improvement --recursive --strict` | PASS: `RESULT: PASSED` for the parent and both children |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **One reader, targeted search.** A mechanism outside the searched terms can be missing from a score. A second reader on the top five of each list would settle the ranking before a build.
2. **Code as written, not behavior.** No clone was built or run, so each claim is about source, not runtime.
3. **Tellurion picks rest on model reads.** Most picks in `research/tellurion-review.md` are marked Checked. Pick 13 rests on our README rather than its code, and the width-preset and self-report picks were not checked.
<!-- /ANCHOR:limitations -->

---
