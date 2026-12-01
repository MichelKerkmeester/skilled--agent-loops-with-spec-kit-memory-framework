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

When your session runs `cd` into a subfolder and then hands over, the receiver used to open in that subfolder, and every Skilled hook there exited 0 without running. Now the wrapper keeps a recorded folder that holds its own `.skilled/hooks`, and otherwise starts the receiver at the top level of the checkout the loop started in, or of the folder's own checkout. The hook guard looks for `.skilled/hooks` at the git top level when the project folder does not hold it, and then hands the script that top level as `CLAUDE_PROJECT_DIR`.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/bin/skilled-loop` | Modified | Keeps a cwd with its own tree unless it lies strictly below the start tree, starts a cwd below the start tree at that tree, else starts at the start checkout's top level or the cwd's git top level |
| `.skilled/skills/system-spec-kit/runtime/cli/runtime-mirrors/sync-hook-registrations.cjs` | Modified | Renders the guard with a second test at the git top level that exports `CLAUDE_PROJECT_DIR` there |
| `.claude/settings.json` | Modified | Regenerated, all 36 Skilled commands carry the new guard |
| `.skilled/hooks/session-handover/tests/skilled-loop-wrapper-repo-root.test.cjs` | Modified | Relaunch from a subfolder, a nested checkout, a subfolder handoff root, a folder with its own tree, a vendored tree below a start tree and a start folder with its own tree, and a subfolder of a start folder with its own tree |
| `.skilled/skills/system-spec-kit/runtime/cli/tests/hook-registration-sync.vitest.ts` | Modified | Guard subfolder, other-checkout and exported-variable cases, updated guard literal |
| `.skilled/skills/system-skilled-advisor/runtime/tests/hooks/settings-driven-invocation-parity.vitest.ts` | Modified | Ban on git as the anchor restated as a prefix check |
| `.skilled/bin/README.md` | Modified | Names the receiver's start folder |
| `.skilled/hooks/mcp-route-guard/claude/README.md` and `.skilled/hooks/decision-capture/claude/README.md` | Modified | Describe the new guard and the exported variable |
| `~/.claude/settings.json` (outside the repository) | Modified | Resynced by `sync-claude-user-hooks.mjs`, 36 owned hooks replaced and 16 others kept |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered
<!-- FILL: Name the commands that proved it and the order they ran. GOOD: Ran `--keep 3` and a plain run, then the suite. All three passed. WEAK: Tested and shipped. -->

The two regression files were written first and run red against the old code: the relaunch case saw `records[1].cwd` end in `checkout/nested/deeper` instead of `checkout`, and the Vitest file had 2 failed and 9 passed. Then the wrapper and renderer changed. The registry sync rewrote `.claude/settings.json` and the suites ran green. The user-level sync ran last. The code, test and prose files were written by Vibe deepseek-flash workers, one worker per file. The registry sync wrote `.claude/settings.json`, `create.sh` and `repair-derived.cjs` wrote the metadata JSON files, and the orchestrator made the bookkeeping edits by hand: the task and goal ticks, the goal progress row and frontmatter, and the spec Status.

A review then found three gaps, and each fix was again tested red first. The exported-variable Vitest case read `/var/folders/.../sub/deeper` where it expected the checkout root. The nested-checkout wrapper case landed in `repo/vendored` instead of `repo`, and the own-tree case landed in `repo` instead of `repo/vendor/skilled`. Before the fix, the registered `dispatch-preflight-lint` command returned `permissionDecision: deny` for one dsh payload at the root and nothing, with exit 0, from `.skilled/skills/.state/openbot-build`. After it, both returned deny.

A second review found that a session started at the Skilled root that ran `cd barter/ai-speckit` handed over into barter, because that folder holds a tree through its `.skilled` link. The new wrapper case first landed in `repo/vendor/project` instead of `repo`. After the fix, a replay of the decision on the real paths gave the Skilled root for that drift, kept `barter/ai-speckit/skilled` and `barter/ai-speckit` for sessions started there, and moved a session started at `barter/ai-speckit` that drifted into `skilled/` to `barter/ai-speckit`.

A third review found that a loop started in `barter/ai-speckit/skilled` that drifted into one of its subfolders relaunched at `barter/ai-speckit`. The new wrapper case first landed in the sandbox's parent folder instead of `repo`. After the fix, a cwd below the start tree starts at that tree: the replay gave `barter/ai-speckit/skilled` for a drift into `barter/ai-speckit/skilled/.skilled/repo-rules`, and every other replayed path landed where it did before.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions
<!-- FILL: Write one decision per row. Give the reason, not the label. GOOD: Option over environment variable: one run can pick a different count without editing config. WEAK: Used the best approach. -->

| Decision | Why |
|----------|-----|
| The guard tests the project folder before the git top level | `barter/ai-speckit/skilled` holds its own `.skilled/hooks` while its git top level is `barter/ai-speckit`. Testing first keeps that folder on its own tree and costs no git call for a session at the root. |
| The guard exports `CLAUDE_PROJECT_DIR` in its fallback only | `session-stop.ts`, `dispatch-preflight-lint.mjs` and `decision-capture-posttooluse.mjs` read the variable before the payload cwd. From a subfolder they resolved their files there: the dispatch guard allowed a payload it denies at the root, and the Stop hook built its `capture-core.mjs` import from a folder where that file does not exist. A folder with its own tree keeps the value it was given. |
| The relaunch keeps a folder with its own tree unless it lies below a start tree | The operator approved the D1 amendment through AskUserQuestion on 2026-11-30 with "Yes, amend D1 (Recommended)", and answered "Fix it" to the second review, both relayed by the coordinator. A tree vendored strictly below the folder the loop started in is where the session wandered, not a project it started in. |
| The relaunch prefers the start checkout's top level over `SESSION_HANDOVER_REPO_ROOT` | The coordinator asked for the handoff root. For a barter launch that root resolves to `barter/ai-speckit/skilled` through the `.skilled` link, so a session started at `barter/ai-speckit` that drifted under `skilled/` would have changed project. The start checkout's top level gives the reviewer's case the Skilled root and leaves the barter cases where they were. |
| The advisor parity test keeps its intent | It banned `git rev-parse` and `\|\| pwd` to stop the old form that anchored on git instead of the project folder. The new check asserts the command starts with the project-folder `cd` and its tree test, which that old form fails. |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification
<!-- FILL: Write one check per row with the exact output. GOOD: `ls logs/archive | wc -l` after `--keep 3`: 3. After a plain run: 10. Suite: PASSED. WEAK: All tests pass. -->

| Check | Result |
|-------|--------|
| Session-handover suite `node --test .skilled/hooks/session-handover/tests/*.test.cjs` | PASS, 1083 of 1083 (baseline 1079 of 1079) |
| Hook registration Vitest file | PASS, 12 of 12 (baseline 10 of 10, red runs captured before each fix) |
| Spec-kit CLI package `npm test` | PASS, Vitest 2728 passed and 20 skipped, legacy and validation legs passed, exit 0 |
| `.skilled/bin/tests/*.test.cjs` including `sync-claude-user-hooks.test.cjs` | 218 of 222, the same 4 compiled-route hub registry failures as the baseline. The sync test alone passed 8 of 8 |
| Skill advisor runtime `npm test` | 3565 passed and 1 failed, `command-bridges-drift-guard` reporting the skill name `system-skill-advisor`. A leftover untracked `.skilled/skills/system-skill-advisor/` folder from the advisor rename holds no `SKILL.md`, and that test reads skill folders, not the settings files. No baseline run of this package exists. The parity file passed 41 of 41 |
| `sync-hook-registrations.cjs --check` | PASS, 4 registration files match the 36-hook registry |
| `sync-claude-user-hooks.mjs --check` | OK |
| jq proof on both settings files, three guard forms | owned=36 export_form=36 without_export_form=0 fallback_no_export_form=0 original_form=0 for each |
| Session-handover Vitest files (`vitest run --config .skilled/hooks/vitest.config.ts .skilled/hooks/session-handover/`) | PASS, 69 of 69, including the Pi adapter file |
| Wrapper repo-root file `skilled-loop-wrapper-repo-root.test.cjs` | PASS, 11 of 11 |
| `dispatch-preflight-lint` probe with one dsh payload | deny at the root and deny from `.skilled/skills/.state/openbot-build`, where it returned nothing before the fix |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations
<!-- FILL: Name one real limit and the workaround. GOOD: `--keep` deletes the older archives for good. Copy `logs/archive/` aside first when a run may cut too deep. WEAK: No limitations. -->

1. **A nested git checkout without its own tree goes quiet.** A subfolder that is the top of a different git repository with no `.skilled/hooks` still exits 0, because the guard moves only to the nearest top level. Open the session at the Skilled root instead.
2. **Codex and Devin commands are unchanged.** They carry no tree guard, so a session opened in a subfolder still runs their commands from that subfolder.
3. **Scripts that read the payload cwd first are unverified from a subfolder.** `task-dispatch-guard`, `mcp-route-guard`, `spec-gate-enforce`, `spec-gate-classify`, `overlay-guard` and `dispatch-audit` read the cwd Claude sends, which the guard cannot change. A follow-up owns them.
4. **The Stop hook fix is derived, not run.** Running `session-stop.js` writes session state, so its import path was checked instead: `capture-core.mjs` exists under the root and not under the subfolder.
<!-- /ANCHOR:limitations -->

---


