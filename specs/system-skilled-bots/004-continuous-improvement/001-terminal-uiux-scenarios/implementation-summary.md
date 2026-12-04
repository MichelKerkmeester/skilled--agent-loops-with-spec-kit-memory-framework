---
title: "Implementation Summary"
description: "The bots-ui terminal app now has 30 more playbook scenarios an operator runs in the screen itself, six seeded fixture transcripts, and two live bot conversations, with the open units' playbook count amended to 88."
trigger_phrases:
  - "terminal uiux scenarios implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/001-terminal-uiux-scenarios"
    last_updated_at: "2026-12-04T17:30:00Z"
    last_updated_by: "uiux-scenarios-lane"
    recent_action: "Scenarios, fixtures and amendments committed"
    next_safe_action: "Coordinator amends the epic goal and merge-gate count to 88"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md"
      - ".skilled/crates/bots-tui/tests/fixtures/conversations/README.md"
      - "specs/system-skilled-bots/004-continuous-improvement/001-terminal-uiux-scenarios/scratch/uiux-inventory.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "uiux-scenarios-lane"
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
| **Spec Folder** | 001-terminal-uiux-scenarios |
| **Completed** | 2026-12-04 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

You can now walk the whole `bots-ui` screen from the playbook. Each new scenario builds a throwaway world, opens the real binary on it and names the keys to press and the exact text each frame should draw.

### Terminal app UI/UX testing scenarios and conversations for bots-ui

BOT-059 to BOT-076 under `terminal-screen/` cover start-up, the welcome forms and the last bot, the composer and its stash, the working and held states, the notice row, tabs and the drill back, help and the command menu, the `d` detail, themes, every mono source and `--ascii`, markdown and code, status signals and `--bell`, mouse capture, every click target, selection and each copy path, links, small terminals and the phone sizes. BOT-077 to BOT-086 under `conversations/` are chat conversations: the first send, the working state, a long markdown reply, a refused and a failed send, several turns, switching bots, copying a reply, scrolling a long thread and the seeded fixture transcripts. BOT-087 and BOT-088 talk to a real bot on llmgateway GLM 5.3 Flash, on a scratch state root.

A scripted reply comes from a stand-in `codex` the scenario writes first on PATH, so markdown, slow and failing replies need no model. A seeded conversation is a fixture transcript written as JSON lines into the world's `conversations/pb-chat.jsonl`, which the real CLI and the screen read back.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/` (18 files) | Created | BOT-059 to BOT-076 |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/conversations/` (12 files) | Created | BOT-077 to BOT-088 |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/manual-testing-playbook.md` | Modified | Registers the 30 scenarios, the count of 88, the preconditions and two waves |
| `.skilled/crates/bots-tui/tests/fixtures/conversations/` (6 JSON files and a README) | Created | Seeded chat transcripts |
| 020.006 and 020.007 spec, plan, tasks, goal, acceptance and summary; 020.011 `tasks.md` | Modified | Forward-looking count checks from 58 to 88, citing Q130 |
| `scratch/uiux-inventory.md` | Created | The inventory of the built screen, with the 006, 007 and 011 rows marked pending |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

A DeepSeek V4.1 Flash worker drafted the inventory. Each scenario was drafted by one llmgateway worker, DeepSeek V4.1 Flash or GLM 5.3 Flash through the state folder's `pi-worker.sh` and `pi-glm-worker.sh`, from a short brief and the shared `scratch/worker-guide.md`, with at most six live and the dispatch held while the load average was 9 or more. Every file was read before commit. Strings were checked against the source, and a sample was driven in a real pty under tmux against the release binary built from this worktree: BOT-059, 060, 061, 062, 063, 065, 067, 068, 075 and 083 in the screen, and the runtime claims of BOT-072 and BOT-080 through the CLI in a tmux pane. That pass found four wrong claims, all corrected before commit:

- BOT-062 tested the held composer by reopening a checkout with no bot, which draws the no-bot welcome instead. It now drops the bot while the screen is open, which draws `✗ pb-chat is not a bot in this repository.`, keeps the draft and holds the composer as `❯ bot-unknown: pb-chat`.
- BOT-072 claimed a send to an answered bot is refused before dispatch with the draft put back. The runtime instead appends `failed: awaiting-resume-hold`, so turn 18 now tests the notice click with a typed draft.
- BOT-075 named the bare tab bar at 24x8 on the Chat tab, where the compact form with `1 bot` still fits.
- BOT-068 piped the screen without saying the operator must press `Ctrl+D` twice blind to end it.

The six fixtures were checked with a script for the nine transcript keys, unique ids, increasing times and alternating roles; `failed-turn.json` needed two human turns inserted to alternate.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Scenarios launch the binary directly with `--skilled-tree "$REPO_ROOT"` and a world config naming `skilledTree` | `bots-ui` runs `bots.cjs` from the tree it is given, and the runtime refused a run folder inside the repository's own tree with `run-folder-refused`; the config's `skilledTree` keeps the run folder in the world |
| Every world pins `SKILLED_BOTS_STATE_ROOT` as well as the config `stateRoot` | Two guards against touching the operator's real state root, the env one outranking the config |
| Live scenarios keep the operator's real `HOME` | `pi` reads its llmgateway login under `~/.pi`; the state root and the skilled tree stay in the world |
| The live smoke ran once, through the CLI in a tmux pane, then the screen was opened on that world without a second send | The contract allows one live smoke; the screen draws the same conversation the send wrote |
| New scenarios join the existing `terminal-screen` and `conversations` folders | The playbook keeps its seventeen categories and the live and chat flows sit beside the CLI chat scenarios |
| Scenarios name the `[executor-audit]` notice and the empty-draft `Enter send again` as observed behaviour to check | Both read as defects to an operator, and a scenario that hid them would pass a screen that confuses people |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `validate-playbook-package.cjs --package system-skilled-bots` | PASS, `scenarios=88`, `violations=0`, `warnings=0` |
| Fixture shape script over the six transcripts | OK for all six |
| Live smoke, `bots chat pb-live` on llmgateway GLM 5.3 Flash in a scratch state root | Exit 0, one-sentence reply, the record names `llmgateway/glm-5.3-flash`, every file under the scratch root |
| `validate.sh --strict` on this folder and its parent | `RESULT: PASSED` on both, Errors 0; the parent keeps its two existing warnings |
| Crate source or existing test changed | None; only `tests/fixtures/conversations/` was added |
| `validate.sh --strict` on 020.006, 020.007 and 020.011 after the count amendment | `RESULT: PASSED` on each. 020.011 first failed on a stale source fingerprint after its `tasks.md` line changed, and `repair-derived.cjs --apply` re-derived its `graph-metadata.json`; the validator refreshed the 006 and 007 fingerprints itself |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Mouse turns were not driven in a pty.** tmux sends keys reliably but not the screen's mouse reports, so the click, drag, wheel and link turns rest on the source and the worker's reading of it.
2. **Findings for the crate owner, not fixed here.** A successful send leaves `✗ [executor-audit] child stdout N bytes, not echoed` on the notice row in the failure ink. After a failed send that appended a turn the notice offers `Enter send again` with an empty draft, and `Enter` then sends nothing. An empty reply draws a bare `•`, and a blank reply draws empty rows. Links, block quotes and tables draw as plain text.
3. **No test reads the fixtures yet.** The folder README names the frame tests and screenshot shots that should; the 020.006 build owns the crate and wires them.
4. **Scenarios for 020.006, 020.007 and 020.011 wait for those units to merge.** The inventory lists their rows as pending.
<!-- /ANCHOR:limitations -->

---
