---
title: "Implementation Summary"
description: "The bots skill's docs, setup sheet and pictures now describe the merged close-out head: 33 alignment findings fixed, 131 CLI pointers re-pointed, the Telegram sheet printed without backticks, and 162 pictures retaken on one contact sheet."
trigger_phrases:
  - "docs refresh implementation summary"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/009-docs-refresh"
    last_updated_at: "2026-12-07T09:00:00Z"
    last_updated_by: "docs-refresh-lane"
    recent_action: "Fixed the findings of alignment runs 10 and 11 and waived AC-001 under Q180"
    next_safe_action: "Merge into the integration branch with the close-out gate"
    blockers: []
    key_files:
      - ".skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts"
      - ".skilled/skills/system-skilled-bots/ARCHITECTURE.md"
      - ".skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/contact-sheet.html"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "docs-refresh-009"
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
| **Spec Folder** | 009-docs-refresh |
| **Completed** | 2026-12-07 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

You can now read any bots doc, open any published picture or run channel setup and see what the merged close-out head does. The docs had fallen behind six children of code, the pictures showed the screen before its redesign, and the Telegram sheet printed its link with backticks around it.

### Phase 9: docs-refresh

The doc alignment for the topic found 33 drifts, from a five-key routine block that has six keys to a command menu that lost `stop` in four places, and each was fixed after its cited code was read again. `ARCHITECTURE.md` cites the CLI 131 times by line, and every pointer now lands on the statement its sentence names. Its terminal app section gains the bots column and the environment the binary reads itself.

Setup now takes the inline code marks off each manual step before it prints, so the terminal reads `https://t.me/BotFather` bare while the sheet keeps the marks its render check needs. Scenario BOT-184 proves it on the stub and on pi.

Every published picture was retaken at `744bb64dcea`: 112 desktop frames, 16 phone frames and 34 component pictures. Of the re-rendered pictures, 14 came out byte-identical to the earlier files (12 under `components/desktop` and the two too-small frames 71 and 76), because the render is deterministic and those frames did not change. Two shots are new, the aliases in the bots column and the rename prompt. The terminal contact sheet now shows all 162 on one page. The orphan banner picture is gone, and the 25 reference patterns the second review declined are recorded with today's reasons.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-skilled-bots/runtime/lib/channel-setup.ts` | Modified | `manualLines` strips inline code marks |
| `.skilled/skills/system-skilled-bots/runtime/tests/channel-setup.vitest.ts` | Modified | The red-first test |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/channels/setup-sheet-prints-plain.md` | Created | BOT-184 |
| `.skilled/skills/system-skilled-bots/ARCHITECTURE.md`, `USER-GUIDE.md`, `SKILL.md` | Modified | Pointers, section 4.5, verb lists, the hub description |
| The skill's feature catalog, playbook, references and READMEs | Modified | The alignment fixes and counts |
| `.skilled/skills/system-skilled-bots/assets/screenshots/` | Modified | 160 pictures retaken, 2 added, `banner.png` deleted, indexes and the contact sheet rewritten |
| `.skilled/skills/system-spec-kit/runtime/ENV-REFERENCE.md`, `.skilled/bin/bots.cjs` | Modified | The `NO_COLOR` row and the comment beside it |
| `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md` | Modified | Kept byte-identical to `chat-mockups.md` |
| `scratch/capture/` | Created | The harness the set was taken with, the shot lists and `publish-sheet.py` |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The sheet fix went test first: the new case failed on the backticked line, then passed with 44 of 44 in the file. Two DeepSeek workers ran BOT-184. The first pair failed on the scenario's own anchored grep, because the pseudo-terminal writes `^D` ahead of the first step. The scenario was fixed and both reruns passed. The pictures came from one release binary through the capture harness, and every shot whose wait text had drifted was read and corrected until the final run held no failed shot.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Strip the marks at the printer, keep them in the sheets | The sheets must pass the markdown render check, and only the terminal print needs plain text |
| Re-point line pointers rather than reword them to names | The document promises `path:line` citations, and the citation gate checks them |
| Run the alignment critic on a cli-pi DeepSeek executor | The command's default critic is a Claude agent, which the brief rules out |
| Correct the command menu scenario from a probe frame | The screen builds 21 entries at 100x30 today, not 16, and the probe drew them |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| Sheet test red then green | PASS, `evidence/red/`, `evidence/green/` |
| BOT-184 stub and pi | PASS, `evidence/scenario-runs.md` |
| Contact sheet count | PASS, 162 `<img>` sources and 162 PNG files |
| Capture runs | PASS, 101 settled and 11 nosettle desktop, 16 settled phone |
| Alignment runs | Eleven runs: 33, 24, 13, 9, none read, 33, 18, 9, 9, 99 and 36 findings, all fixed. Run 5 read no doc, provider daily cap. AC-001 waived under Q180 (ADR-004) |
| Close gate | `npm test` 1885 of 1885 (baseline 1884), typecheck, `cargo test`, fmt and clippy `-D warnings` all exit 0 |
| CI doc checks | All 14 of `gates.sh` exit 0, playbook `scenarios=160 violations=0` |
| Scenario runs | BOT-184 twice, BOT-040, BOT-043 and BOT-057 once each, all PASS |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **No clean alignment run.** Eleven runs each read a fresh split of 354 docs and found new drift, and every finding was fixed. AC-001 is waived under Q180 after run 11 (ADR-004). Run 11's critic listed 77 docs no lane read closely, mostly fixture `BOT.md` files and crate subfolder READMEs, so a later run may still find drift there.
2. **Help and command menu scenario.** Its counts now follow a probe frame of the screen, and no worker has run the interactive scenario since. A run from a real terminal confirms them.
3. **A stale crate comment.** `src/ids.rs` still says the screen opens on Activity. It opens on Chat. The crate lane owns the file.
4. **Component roles.** The component index's states and counts come from the gallery at the head. Its Inputs and Roles columns were kept, not re-derived.
<!-- /ANCHOR:limitations -->

---
