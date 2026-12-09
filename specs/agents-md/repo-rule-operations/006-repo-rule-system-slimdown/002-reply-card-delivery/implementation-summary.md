---
title: "Implementation Summary: Phase 2: reply-card-delivery"
description: "Every session-prime brief now ends with the three reply-rule cards, so the reply rules reach a session on six runtimes without a voluntary read, and Gate 6 names the brief as their source."
trigger_phrases:
  - "reply card delivery implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "agents-md/repo-rule-operations/006-repo-rule-system-slimdown/002-reply-card-delivery"
    last_updated_at: "2026-12-09T12:00:00Z"
    last_updated_by: "claude-opus"
    recent_action: "Cards generated, session-prime appends them, Gate 6 rewritten"
    next_safe_action: "Implement 003-router-retirement"
    blockers: []
    key_files:
      - ".skilled/skills/system-spec-kit/runtime/hooks/claude/session-prime.ts"
      - "AGENTS.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "repo-rule-slimdown-2026-12-09"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary: Phase 2: reply-card-delivery

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata

| Field | Value |
|-------|-------|
| **Spec Folder** | 002-reply-card-delivery |
| **Completed** | 2026-12-09 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

A session now starts with the reply rules already in context. The brief that `session-prime` writes at startup, resume, clear and compaction ends with a `## Reply Rules` section holding one card per reply rule.

### Phase 2: reply-card-delivery

Each card carries the rule's firing conditions, the rule itself and its self-check, and links to the full file. The section is appended after the token-budget cut, so a long recovered brief never truncates it. Gate 6 now tells a session to apply the delivered cards, and to read the three files itself only when no such section arrived, which is the case on OpenCode.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/repo-rules/cards/{communication,communication-handoff,uncertainty-and-honesty}.md` | Created | Generated cards, 5,840 bytes together |
| `.skilled/skills/system-spec-kit/runtime/hooks/claude/session-prime.ts` | Modified | `buildReplyRulesSection` and the append after truncation |
| `.skilled/skills/system-spec-kit/runtime/tests/hook-session-start.vitest.ts` | Modified | Present, absent and truncated cases |
| `AGENTS.md`, `agents-md-manifest.json` | Modified | Gate 6 rewritten, manifest regenerated |
| `.skilled/hooks/injection-contract.md` | Modified | The section and the OpenCode gap documented |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The session-start suite ran first as a baseline at 21 passing. After the change it ran at 24, the built hook ran from the worktree root with a startup payload, and the Pi, Vibe and compact-cycle suites ran unchanged. Adapter working directories were traced per runtime to confirm each one runs the hook from the project root.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Append the cards outside the token budget | Inside it, a long compact brief would cut the cards first, and the cards would crowd out recovery text |
| Read every card in the folder, no hardcoded list | Phase 1 left only the reply rules there, and the generator keeps one card per rule |
| Leave OpenCode on the file fallback | Its v2 config could not be confirmed to accept instruction files, and an unconfirmed key fails silently |
| Keep the `#### GATE 6:` heading | `check-rule-copies.js` anchors on it, and Gate 6 still governs every reply |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `npx vitest run tests/hook-session-start.vitest.ts` | PASS, 24 of 24 |
| Built hook from the root, startup payload | PASS, `## Reply Rules` with three card headings, 6,309 bytes |
| Pi, compact-cycle and boundary suites, Vibe `session-start.test.mjs` | PASS, 32 passed and 2 skipped, Vibe 5 of 5 |
| `eslint` on the hook and its test | PASS |
| `agents-md-manifest.cjs --check`, `check-rule-copies.js`, `agents-md-check.cjs --source` | PASS, prefix 16,381 of 16,384 bytes |
| `build-rule-cards.cjs --check`, `check-repo-rules.cjs` | PASS |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **OpenCode gets no card.** A session there depends on Gate 6's fallback read, as every session did before.
2. **The effect on reply compliance is not yet measured.** `measure-rule-compliance.py` counts file reads as delivery, so a rerun after merge needs it to count the injected section too, which phase 3 adds.
3. **The prefix has 3 bytes left.** Phase 3 frees room when Gate 5 goes.
<!-- /ANCHOR:limitations -->

---
