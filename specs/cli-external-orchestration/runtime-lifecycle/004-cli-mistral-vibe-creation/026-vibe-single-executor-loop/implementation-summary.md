---
title: "Implementation Summary"
description: "A /deep:review or /deep:research run can now use cli-mistral-vibe as its one executor. Each iteration runs through dispatch-iteration.cjs with the fan-out Vibe builder, and a live Barter re-review iteration on deepseek-flash proved it."
trigger_phrases:
  - "vibe single executor loop implementation summary"
importance_tier: "normal"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "cli-external-orchestration/runtime-lifecycle/004-cli-mistral-vibe-creation/026-vibe-single-executor-loop"
    last_updated_at: "2026-12-10T17:47:25Z"
    last_updated_by: "generate-context"
    recent_action: "Ran the full runtime suite and typecheck, marked every criterion Met and set the packet Complete"
    next_safe_action: "Confirm with the operator before committing and merging worktree 672 to main"
    packet_purpose: "Purpose: One iteration of either loop runs on Vibe through the same builder, home isolation and completion check the fan-out lineage uses."
    blockers: []
    key_files:
      - ".skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs"
      - ".skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts"
      - ".skilled/commands/deep/assets/deep-review.yaml"
      - ".skilled/commands/deep/assets/deep-research.yaml"
      - ".skilled/skills/system-deep-loop/runtime/tests/unit/dispatch-iteration.vitest.ts"
    session_dedup:
      fingerprint: "sha256:eceea45b04cf93096e0db1d74cd4feab6a5fb9e25cd3fd2aa93312b122c0a93d"
      session_id: "scaffold-026-vibe-single-executor-loop"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "2b14a06e-91e2-45dd-b384-a9361695364f"
      workspace: "/Users/michelkerkmeester/worktrees/public/672-vibe-single-executor-loop"
      savedAt: "2026-12-10T17:47:25Z"
      locatorKind: "transcript_path"
      version: 1
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: impl-summary-core | v2.4 -->
# Implementation Summary

<!-- SPECKIT_LEVEL: 2 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

---

<!-- ANCHOR:metadata -->
## Metadata
<!-- FILL: Fill the folder name, the completion date and the level. Use the real date. GOOD: `004-rotate-logs-keep`. Completed 2026-10-24. Level 1. WEAK: Folder: TBD. -->

| Field | Value |
|-------|-------|
| **Spec Folder** | 026-vibe-single-executor-loop |
| **Completed** | 2026-12-10 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

You can now run `/deep:review` or `/deep:research` with `cli-mistral-vibe` as the only executor. Before, both workflows refused it with exit 2, so Vibe could only run as a fan-out lineage beside a second executor group.

### Phase 26: vibe-single-executor-loop

`dispatch-iteration.cjs` has a `cli-mistral-vibe` case. It builds the command through the same `buildLineageCommand` the fan-out lineage uses, so the `vibe 3.2.1` pin, the two-alias roster and the rendered guard hooks stay one source of truth. The run starts in the artifact folder, because Vibe's file tools stay inside the folder they start in, and the prompt opens with a `REPOSITORY ROOT` line. The home takes its config and hooks from the checkout the runtime lives in, so this runtime can review a repository with no `.vibe` folder of its own, as it did for Barter. `export.json` decides success, and the home, the export and the prompt file are removed after the run, with every folder made writable first because Vibe unpacks its plugin packages read-only.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-deep-loop/runtime/scripts/dispatch-iteration.cjs` | Modified | Adds the kind, `runMistralVibe`, the cleanup and the `--spec-folder` rule |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` | Modified | Admits `VIBE_SPEC_FOLDER`, `SYSTEM_SPEC_GATE_DISABLED` and `AI_SESSION_CHILD` for the kind |
| `.skilled/commands/deep/assets/deep-review.yaml` | Modified | Branch calls the dispatcher |
| `.skilled/commands/deep/assets/deep-research.yaml` | Modified | Branch calls the dispatcher |
| `.skilled/commands/deep/assets/deep-review-presentation.txt`, `deep-research-presentation.txt` | Modified | Drop the fan-out-only wording |
| `.skilled/commands/deep/assets/compiled/*.contract.markdown` | Regenerated | Match the edited sources |
| `.skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs` | Modified | Removes `refuse-single-vibe` |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/dispatch-iteration.vitest.ts` | Modified | Three single-Vibe cells, the stub writes a read-only plugin folder |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/executor-branch-contract.vitest.ts` | Modified | Branch cell for both YAMLs |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/workflow-steps.vitest.ts` | Modified | Drops the refusal cell |
| Vibe `SKILL.md` and `README.md`, both loop protocols, deep-research `SKILL.md` and `README.md`, the review catalog and contract row, `script-interface-contract.md`, `scripts/README.md` | Modified | Say a single Vibe iteration runs through the dispatcher |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The handler and tests were written in worktree `672-vibe-single-executor-loop`. The live proof was Barter packet 010's re-review generation 6 iteration 4, dispatched on `deepseek-flash` from this worktree's dispatcher against Barter's tree. The leaf finished (`export.json` exit code 0, `finished`) and the iteration verified, but the cleanup crashed with `ENOTEMPTY` on Vibe's read-only plugin folders. The fix makes folders writable before removal, and the stub test now writes a read-only folder: with the fix disabled it fails with the same `ENOTEMPTY`.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Reuse `buildLineageCommand` and pass no `repoRoot` | One builder keeps the single and fan-out shapes the same, and the home's hooks come from the runtime's own checkout, so a repository without `.vibe` can still be reviewed |
| Run from the artifact folder and delete the run's files after | Vibe's file tools stay inside their start folder, and the home and export hold the session journal, which must not reach a committed folder |
| Keep Level 2 although the helper printed Level 1 | The change edits the dispatcher every deep loop shares and closes on a live run, like the harness phase 018 |
| Build only in Skilled | The operator keeps Vibe out of Barter, which removes it by overlay, and asked that Vibe runs go through Skilled |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Three changed test files | PASS, 81 passed and 2 skipped (baseline 79 and 2) |
| Full runtime suite | PASS, 240 files, 4164 passed and 11 skipped (baseline 4162 and 11), exit 0 |
| `npm run typecheck` | PASS, exit 0 |
| `npm run typecheck:tests` | 217 errors on this tree and 217 on primary main, none in a changed file's new code |
| Read-only folder regression | With the fix disabled the Vibe cells fail with `ENOTEMPTY`, with it they pass |
| Live Barter iteration 4 | Leaf finished, `verify-iteration` OK, claim adjudication passed, state line 13 holds the record and `rg -c dispatch_failure` finds 0 rows. The cleanup crashed with `ENOTEMPTY` before the containment report ran, fixed afterwards |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **No write-containment report for the live iteration.** The cleanup crash happened before the report ran. The fix moves the crash out of the path, but the live run itself has no containment row.
2. **No default model.** A single Vibe run needs `--model deepseek-flash` or `glm-flash`, as the fan-out lineage does. An unset model fails in the builder.
3. **The `:confirm` assets are unchanged.** Their executor gap is its own packet.
4. **The compaction hook writes state under a fan-out lineage folder too.** Vibe's compaction hook keeps its watermark in `.skilled/skills/.state/vibe-compaction` under the session's working folder. The single-executor cleanup removes it. The fan-out lineage path is unchanged and can leave that folder behind.
<!-- /ANCHOR:limitations -->

---
