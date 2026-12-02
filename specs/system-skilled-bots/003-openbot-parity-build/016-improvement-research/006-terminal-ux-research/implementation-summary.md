---
title: "Implementation Summary: Phase 16.6: terminal-ux-research"
description: "Child 006 ran 15 research iterations and ranks 28 terminal UX rows in research/research.md, reviewed by Fable 5.2 medium to Final verdict: PASS."
trigger_phrases:
  - "terminal ux research summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/016-improvement-research/006-terminal-ux-research"
    last_updated_at: "2026-12-02T03:00:00Z"
    last_updated_by: "016-am3"
    recent_action: "Closed the child after the Fable review passed"
    next_safe_action: "Await the coordinator's merge of the unit branch"
    packet_purpose: "Purpose: The operator gets one evidence-ranked list of terminal UI and UX rows, each naming the source pattern, our current behaviour, the target, the key map flag, the licence and the files it touches, checked by a Fable 5.2 medium peer review."
    blockers: []
    key_files:
      - "research/research.md"
      - "research/findings-registry.json"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-006-terminal-ux-research"
      parent_session_id: null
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

| Field | Value |
|-------|-------|
| **Spec Folder** | 006-terminal-ux-research |
| **Status** | Complete |
| **Date** | 2026-12-02 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Nothing is built in this child. It produced `research/research.md`: a TUI Survey of the nine context repos and 15 online terminal UIs, 28 ranked TX rows and a Top 15, with 30 patterns in the Rejected table. Six rows are High value, 16 change the approved key map and 3 lift Apache-2.0 code from Codex CLI with its notice. The top three rows are TX-01, an OSC 9 desktop notification when the open item count rises, TX-02, readline editing keys in the draft, and TX-03, a detail zoom on `d`. `research/review.md` records the Fable 5.2 medium review and its two re-checks and ends `Final verdict: PASS`.

### Phase 6: terminal-ux-research

The run writes `research/research.md` with the TUI Survey table, the ranked TX table, the Top 15 and the Rejected list, then `research/review.md` records the Fable 5.2 medium review and ends `Final verdict: PASS`.

### Files Changed

| File | Change | Purpose |
|------|--------|---------|
| `spec.md` | Created | The problem, the scope, REQ-001 to REQ-013 and the success criteria |
| `plan.md` | Created | The one research command with its flag table, the dry-run preview, the review brief and the rollback |
| `tasks.md` | Created | The setup, run, research check, review and close tasks with their check commands |
| `acceptance-criteria.md` | Created | AC-001 to AC-013, each paired with its check |
| `goal.md` | Created | The durable directive and the completion criteria for this child |
| `implementation-summary.md` | Created | This record |
| `../goal.md` | Modified | The 006 row for this child |
| `../spec.md` | Modified | The 006 rows for this child |
| `research/` | Created | The run state, both lineages, `research.md` and `review.md` |
| `../graph-metadata.json` | Modified | Derived metadata refreshed for the new child |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The setup ran first: both probes replied and the dry run halted at its first state boundary with the working tree unchanged. The run was the plan's one `/deep:research:auto` command, run step by step from its workflow: the six-node frontier seed, the root config, the fan-out spawn, the merge, the resource map, the compile, the closeout and the spec write-back. A Vibe worker compiled `research/research.md` from the two lineage reports by a merge plan the orchestrator wrote: eight pairs of rows that named the same change became one row each, four rows the lineages disagreed on moved to Rejected, and the two-press confirm row moved to Rejected because the crate has no single-press destructive action.

### Probes

| Probe | Command | Result |
|-------|---------|--------|
| Opus dispatch (T001) | `claude -p --model claude-opus-5-5 --effort medium "Reply with OK" </dev/null 2>&1` | Replied `OK`, exit 0, 2026-12-01T22:57:28Z |
| Vibe preflight (T002) | `vibe --version </dev/null` and the roster row in `.vibe/config.toml` | `vibe 3.1.2`, exit 0, `thinking = "max"` under `alias = "deepseek-flash"`. No keychain call is made by hand, because the fan-out runner swaps the Vibe sign-in key in itself |
| Dry run (T005) | the run command in `plan.md` section 3 with `--dry-run` | Preview listed vibe at 10 and opus at 5 iterations, then halted at `step_frontier_seed`, `git status --porcelain` unchanged, `topic_digest` `4700b0b513ce11ba5372b13c84f2913663d5f29fef84d774decca6948168988e`, 2026-12-01T23:09:28Z |

### Dispatches

| Step | Executor | Model | Effort | Returned |
|------|----------|-------|--------|----------|
| research | cli-mistral-vibe | deepseek-flash | max | 10 iterations, maxIterationsReached |
| research | cli-claude-code | claude-opus-5-5 | medium | 5 iterations, maxIterationsReached |
| compile | cli-mistral-vibe | deepseek-flash | max | `research/research.md`, 29 TX rows, 9 repo rows and 15 online rows |
| review | agent | fable | medium | Verdict: REVISE, 0 P0, 4 P1 and 10 P2 |
| fix 1 | cli-mistral-vibe | deepseek-flash | max | All 14 findings fixed, one brief each: 28 TX rows, 9 repo and 15 online survey rows, 29 Rejected rows |
| re-check 1 | agent | fable | medium | Re-check 1 verdict: REVISE, 0 P0, 2 P1 and 3 P2, all 14 first-round findings held |
| fix 2 | cli-mistral-vibe | deepseek-flash | max | All 5 re-check findings fixed, one brief each: 28 TX rows, 9 repo and 15 online survey rows, 30 Rejected rows |
| re-check 2 | agent | fable | medium | Re-check 2 verdict: PASS, 0 P0, 0 P1 and 3 P2, then Final verdict: PASS |
| fix 3 | cli-mistral-vibe | deepseek-flash | max | The 3 P2 notes fixed, one brief each: TX-21 Files, the TX-02 Ctrl+Y and Alt+D check and the ranking sentences |

Each research row reads its executor, model and effort from that lineage's `invocation-metadata.json`, its iterations from that lineage's `findings-registry.json` and its stop reason from the lineage state log. The Vibe effort reads `max` because its roster row fixes it. Both lineages succeeded on their first attempt, started at 23:11Z, and Opus finished at 23:32Z and Vibe at 23:39Z, with a provider cost of 10.22 USD for Opus. No fallback ran and no recursion-guard refusal appeared, so `SPECKIT_ALLOW_HOST_SESSION_EXECUTOR` was not set.

The Fable 5.2 medium peer review returned REVISE with four P1 and ten P2 findings. The coordinator ruled on each one while the operator was asleep, recorded as AD-7 to AD-20 in `plan.md`, and fourteen Vibe briefs fixed `research/research.md` one finding at a time. The former TX-19, the folded tool-call rows, moved to Rejected, TX-04 became an in-crate subset renderer with no lift, and the rows were re-ranked so that a row changing a key ranks below an equal row that does not. The command palette entered the Top 15 at rank 14 and transcript search left it. Three rows still lift Apache-2.0 code from Codex CLI and sixteen change the approved key map.

Re-check 1 returned REVISE with two P1 and three P2 findings. The coordinator ruled on them as AD-21 to AD-25 and five Vibe briefs fixed them: the palette lists only the rows of its context, TX-19 became an in-crate tokenizer at cost M, TX-21 compares against the `ready` metric of the 019 harness and TX-02 gained Ctrl+Y and Alt+D. Re-check 2 passed with three P2 notes and three more Vibe briefs fixed them: TX-21's Files name the 019 harness case table, TX-02 has a check for Ctrl+Y and Alt+D and the empty Medium L band left the ranking sentences.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| AD-1: A new child 006 of 016, research only, like 004 and 005 | Nothing is built here, so the operator's pick of a TX row stays the only way a change starts |
| AD-2: Ten iterations on Vibe `deepseek-flash` and five on Opus 5.5 at `medium` | The operator asked for a deepseek flash and an opus medium run, and the larger share goes to the repo reading |
| AD-3: One Fable 5.2 medium peer review of the ranked list, a fix pass on REVISE and a re-check | The operator's standing order is "Only review with fable from here on out", and the record ends only at `Final verdict: PASS` |
| AD-4: The review writes `research/review.md` | The coordinator's task names that file, and a `--restart` would move `research/` to the archive, so no restart runs after the review starts |
| AD-5: Six frontier seed nodes, the web work to `opus` and the repo reading to `vibe` | Each context repo folder sits in exactly one node, so no repo depends on a leaf choosing to read it |
| AD-6: The 016 goal's criterion 5 also reads 006 | The goal checker allows seven criteria and the parent already has seven |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Opus dispatch probe (T001) | Replied `OK`, exit 0, 2026-12-01T22:57:28Z |
| Vibe preflight probe (T002) | `vibe 3.1.2`, exit 0, `thinking = "max"` on the `deepseek-flash` row |
| Dry run (T005) | Passed, halted at `step_frontier_seed` with the working tree unchanged. |
| Research run (T007) | 15 iterations, vibe 10 and opus 5, both stopped on `maxIterationsReached` |
| Review (T016) | `Final verdict: PASS` after two re-checks, counted once |
| K13, strict validation | `RESULT: PASSED` on this folder and on 016 recursively |
| AC-001 to AC-013 | All Met with evidence observed on 2026-12-02 |
| Goal check on 016 and on this folder | `RESULT: PASSED` |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. Research only. Nothing is built, so each TX row becomes a build child only when the operator approves it.
2. Web claims can go stale, so each one carries its URL and the review opens at least five of them.
3. The unit orchestrator cannot dispatch the Fable reviewer, so the child stops at `HANDOFF RESEARCH` and the coordinator runs the review.
<!-- /ANCHOR:limitations -->

---
