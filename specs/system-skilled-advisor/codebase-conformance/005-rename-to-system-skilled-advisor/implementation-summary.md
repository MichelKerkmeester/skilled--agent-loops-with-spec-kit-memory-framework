---
title: "Implementation Summary"
description: "A 10-iteration deep-research run inventoried every surface a full rename of system-skill-advisor to system-skilled-advisor touches, and a planning pass turned it into five phase children, and a Vibe swarm built phases 001 to 005 on the worktree branch. Live per-runtime checks, CI and the Barter repin wait on the operator."
trigger_phrases:
  - "rename to system skilled advisor implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-advisor/codebase-conformance/005-rename-to-system-skilled-advisor"
    last_updated_at: "2026-11-29T10:15:39Z"
    last_updated_by: "generate-context"
    recent_action: "Planned the rename as five phase children"
    next_safe_action: "Get operator answers to D-001 and D-002, then build phase 001"
    packet_purpose: "Purpose: Produce a file-by-file inventory of what a full rename must update, classified by how each hit fails when missed, with a safe cutover order, the rebuilds it needs and a rollback."
    blockers: []
    key_files:
      - "research/research.md"
      - "research/resource-map.md"
      - "spec.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-005-rename-to-system-skilled-advisor"
      parent_session_id: null
    completion_pct: 0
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
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 005-rename-to-system-skilled-advisor |
| **Completed** | Built on branch `worktrees/592-rename-system-skilled-advisor` 2026-11-29; not merged. Phase 004 stays In Progress (AC-003, AC-005) and phase 005 waits for the merge |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->
The skill advisor is now `system-skilled-advisor` on the worktree branch: the folder, skill id, package `@spec-kit/system-skilled-advisor`, launcher `.skilled/bin/system-skilled-advisor-launcher.cjs`, OpenCode plugin `.opencode/plugins/system-skilled-advisor.js` and every live root path. The old protocol names stay accepted for good (decision D-004): `SYSTEM_SKILL_ADVISOR_*` variables, the `/tmp/system-skill-advisor` socket dir, the `system-skill-advisor` service id and the old plugin config file. The short `skill-advisor` token and the `SYSTEM_SKILL_ADVISOR_DISABLED` kill switch keep their names.

### Commits on the branch

| Commit | What it holds |
|--------|---------------|
| `1e0401c2cc3` | Plan amendment for the permanent protocol-name aliases |
| `fb6136c9311` | Phase 001: folder move, identity sources, 11 symlinks |
| `2c530cce040` | Phase 002: outside path consumers, alias fallbacks and their tests |
| `bc74be503ae` | Phase 003: prose path citations |
| `30b063e7c34` | Phase 004: rebuilds and verification (phase stays In Progress) |
| `86cf297bbae` | Phase 005: cite-drift redirect row |
| `82e75bdf5bb` | Fixes from `/local-doc-alignment` and `/local-skilled-alignment` |

The v4.3.0.0 root changelog (with a placeholder lead for the bots session), the skill's v2.1.0.0 entry and the `SKILL.md` version bump land in the next commit.
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->
Research ran as a 10-iteration `/deep:research:auto` loop on cli-codex (`gpt-6-luna`, xhigh, fast). Planning ran on Fable 5.2. Each phase was built by up to four cli-mistral-vibe workers on `deepseek-flash` at max, with each diff reviewed by the orchestrator before its commit. `/local-doc-alignment` (306 docs, new topic `skilled-advisor-rename`) and `/local-skilled-alignment` (1,743 files, 502 battery rows) then ran with Vibe lanes and Vibe critics, and the same swarm fixed the findings that survived verification.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->
| Decision | Why |
|----------|-----|
| Rename the protocol identifiers too, with permanent aliases (D-001, D-004) | Operator choice; aliases keep a pre-rename daemon, shell or plugin config working with no removal date |
| Keep the short `skill-advisor` token | It names the CLI, the doctor command and the hook concern; renaming it would change commands people type |
| Build in a worktree (D-002) | The primary checkout and its running daemon stay untouched until the merge |
| Skill version v2.1.0.0, not v3.0.0.0 (D-010) | Operator choice: the aliases keep old names working and path consumers are internal |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->
| Check | Result |
|-------|--------|
| Advisor runtime suite | 3558 passed at baseline, 3566 after the fixes |
| Spec-kit runtime suite | 1378 and 1378 |
| `.skilled/bin` vitest | 95 and 106 |
| OpenCode plugin tests | 595 and 597 |
| Doctor script tests | 1717 passed with 6 failing at baseline, 1724 passed with 0 failing after |
| Alignment battery | 492 pass and 5 fail before the fixes, 493 pass and 4 fail after; the 4 left predate the branch or are the release notes, now written |
| Headless advisor brief per runtime | Claude, Codex, Cursor, Devin, Pi, Vibe and DSH hooks returned a brief naming `system-skilled-advisor`, also with an old variable set; OpenCode through its plugin tests |
| `validate.sh --strict` on the parent and five children | `RESULT: PASSED` on all six |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->
1. **Live sessions per runtime have not been run (phase 004 AC-003).** The brief was proven headless only.
2. **CI has not run (phase 004 AC-005).** It needs the branch pushed, which waits for the operator.
3. **The primary checkout's old daemon is still running.** Stop it and back up its graph database before the merge; the steps are in `004-rebuilds-and-runtime-verification/scratch/primary-daemon.txt`.
4. **The Barter overlay rebase and repin wait for the merge** (phase 005 T003 to T006).
5. **Two operator-private files still name the old folder.** `surface-map.yaml` and the two older advisor topics in `topics.json` under `.skilled/commands/assets/` are gitignored; update them after the merge.
6. **Two generic advisor probes route to no skill.** "Tell me which skill should handle this request." and "Show the advisor status for this workspace." route to nothing on `main` too, so they predate the rename.
<!-- /ANCHOR:limitations -->

---


