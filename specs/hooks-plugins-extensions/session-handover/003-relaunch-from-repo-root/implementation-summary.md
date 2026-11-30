---
title: "Implementation Summary"
description: "Open with a hook: what changed and why it matters. One paragraph, impact first."
trigger_phrases:
  - "relaunch from repo root implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "hooks-plugins-extensions/session-handover/003-relaunch-from-repo-root"
    last_updated_at: "2026-11-30T05:28:51Z"
    last_updated_by: "orchestrator"
    recent_action: "Built and verified the relaunch root and guard fix"
    next_safe_action: "Fable review, then the operator decides the push"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-003-relaunch-from-repo-root"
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
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 003-relaunch-from-repo-root |
| **Completed** | 2026-11-30 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built
<!-- FILL: Open with the user-visible change in two sentences, then list each changed file. GOOD: `--keep 3` leaves three archives in `logs/archive`. A plain run leaves all ten. WEAK: Implemented the feature. -->

A hand-over now starts its receiver at the repository root even when the sending session's shell had wandered into a subfolder. A Claude session opened in a subfolder of a Skilled checkout now keeps its hooks, and other projects still get none.

### Relaunch from repo root and subfolder-safe Claude hook guard

When your session runs `cd` into a subfolder and then hands over, the receiver used to open in that subfolder, and every Skilled hook there exited 0 without running. Now the wrapper starts the receiver at the git top level of the recorded folder, and the hook guard looks for `.skilled/hooks` at the git top level when the project folder does not hold it.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/bin/skilled-loop` | Modified | Starts the relaunched runtime at the git top level of the recorded cwd |
| `.skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/sync-hook-registrations.cjs` | Modified | Renders the guard with a second test at the git top level |
| `.claude/settings.json` | Modified | Regenerated, all 36 Skilled commands carry the new guard |
| `.skilled/hooks/session-handover/tests/skilled-loop-wrapper-repo-root.test.cjs` | Modified | Relaunch-from-subfolder regression case |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/hook-registration-sync.vitest.ts` | Modified | Guard subfolder and other-checkout cases, updated guard literal |
| `.skilled/skills/system-skilled-advisor/runtime/tests/hooks/settings-driven-invocation-parity.vitest.ts` | Modified | Ban on git as the anchor restated as a prefix check |
| `.skilled/bin/README.md` | Modified | Names the receiver's start folder |
| `.skilled/hooks/mcp-route-guard/claude/README.md` and `.skilled/hooks/decision-capture/claude/README.md` | Modified | Describe the new guard |
| `~/.claude/settings.json` (outside the repository) | Modified | Resynced by `sync-claude-user-hooks.mjs`, 36 owned hooks replaced and 16 others kept |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

The two regression files were written first and run red against the old code: the relaunch case saw `records[1].cwd` end in `checkout/nested/deeper` instead of `checkout`, and the Vitest file had 2 failed and 9 passed. Then the wrapper and renderer changed. The registry sync rewrote `.claude/settings.json` and the suites ran green. The user-level sync ran last. The code, test and prose files were written by Vibe deepseek-flash workers, one worker per file. The registry sync wrote `.claude/settings.json`, `create.sh` and `repair-derived.cjs` wrote the metadata JSON files, and the orchestrator made the bookkeeping edits by hand: the task and goal ticks, the goal progress row and frontmatter, and the spec Status.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| The guard tests the project folder before the git top level | `barter/ai-speckit/skilled` holds its own `.skilled/hooks` while its git top level is `barter/ai-speckit`. Moving first would change which tree runs there, and testing first leaves every session that works today on the same path with no git call. |
| The relaunch always moves to the git top level | The operator named that rule. A folder outside git keeps the recorded cwd. |
| The advisor parity test keeps its intent | It banned `git rev-parse` and `\|\| pwd` to stop the old form that anchored on git instead of the project folder. The new check asserts the command starts with the project-folder `cd` and its tree test, which that old form fails. |
| Hook scripts keep reading `CLAUDE_PROJECT_DIR` as before | Most read the payload cwd first, so re-exporting the variable would change little and is outside this fix. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| Session-handover suite `node --test .skilled/hooks/session-handover/tests/*.test.cjs` | PASS, 1080 of 1080 (baseline 1079 of 1079) |
| Hook registration Vitest file | PASS, 11 of 11 (baseline 10 of 10, red run 2 failed) |
| Spec-kit CLI package `npm test` | PASS, Vitest 2727 passed and 20 skipped, legacy and validation legs passed, exit 0 |
| `.skilled/bin/tests/*.test.cjs` including `sync-claude-user-hooks.test.cjs` | 218 of 222, the same 4 compiled-route hub registry failures as the baseline. The sync test alone passed 8 of 8 |
| Skill advisor runtime `npm test` | 3565 passed and 1 failed, `command-bridges-drift-guard` reporting the skill name `system-skill-advisor`. A leftover untracked `.skilled/skills/system-skill-advisor/` folder from the advisor rename holds no `SKILL.md`, and that test reads skill folders, not the settings files. No baseline run of this package exists. The parity file passed 41 of 41 |
| `sync-hook-registrations.cjs --check` | PASS, 4 registration files match the 36-hook registry |
| `sync-claude-user-hooks.mjs --check` | OK |
| jq proof on both settings files | owned=36 with_new_guard=36 without_new_guard=0 for each |
| Session-handover Vitest files (`vitest run --config .skilled/hooks/vitest.config.ts .skilled/hooks/session-handover/`) | PASS, 69 of 69, including the Pi adapter file |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **A nested git checkout without its own tree goes quiet.** A subfolder that is the top of a different git repository with no `.skilled/hooks` still exits 0, because the guard moves only to the nearest top level. Open the session at the Skilled root instead.
2. **Codex and Devin commands are unchanged.** They carry no tree guard, so a session opened in a subfolder still runs their commands from that subfolder.
3. **The relaunch and the guard treat a nested checkout differently.** `barter/ai-speckit/skilled` holds a `.skilled/hooks` tree, while its git top level is `barter/ai-speckit`. The guard keeps a session there on its own folder, but a relaunch recorded there starts one level up. That folder's `.skilled` links to `skilled/.skilled`, so the same hooks run and only the start folder differs.
<!-- /ANCHOR:limitations -->

---


