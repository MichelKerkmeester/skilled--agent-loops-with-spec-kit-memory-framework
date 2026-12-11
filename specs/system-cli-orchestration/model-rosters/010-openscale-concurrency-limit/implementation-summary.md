---
title: "Implementation Summary"
description: "Every OpenScale dispatch from cli-pi or cli-opencode now runs inside a shipped two-slot lock, and both skills state the hard machine-wide cap of 2 concurrent requests."
trigger_phrases:
  - "openscale concurrency limit implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-cli-orchestration/model-rosters/010-openscale-concurrency-limit"
    last_updated_at: "2026-12-10T17:40:00Z"
    last_updated_by: "claude-opus-session"
    recent_action: "Script checks passed and packet docs written"
    next_safe_action: "Operator reviews the uncommitted diff and asks for a commit"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-010-openscale-concurrency-limit"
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
| **Spec Folder** | 010-openscale-concurrency-limit |
| **Completed** | 2026-12-10 |
| **Level** | 1 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

Sessions on this machine can no longer overrun the OpenScale plan by following the skill docs. The plan allows 2 concurrent requests across every session and loop, and both runtimes now wrap their OpenScale dispatch in a lock that holds one of those two slots.

### OpenScale two-slot concurrency limit for cli-pi and cli-opencode

You run `openscale-slot.sh <command...>` around any OpenScale dispatch. It waits for a free slot, runs your command and hands back its exit code. When no slot frees within an hour it exits `75`, and you send the extra work to `opencode-go` or `cli-mistral-vibe` instead. A crashed holder does not block anyone, because a slot whose pid is dead is reclaimed on the next try.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `.skilled/skills/system-cli-orchestration/cli-pi/scripts/openscale-slot.sh` | Created | The two-slot lock |
| `.skilled/skills/system-cli-orchestration/cli-pi/SKILL.md` | Modified | Cap gotcha, provider line, resource link, 1.5.24.0 |
| `.skilled/skills/system-cli-orchestration/cli-pi/references/providers-and-models.md` | Modified | §2 cap note, wrapped §3 and §5 envelopes |
| `.skilled/skills/system-cli-orchestration/cli-opencode/SKILL.md` | Modified | Cap note in Model Selection, 2.0.4.0 |
| `.skilled/skills/system-cli-orchestration/cli-opencode/references/providers-and-models.md` | Modified | §2 cap note, wrapped §3 and §5 envelopes |
| `cli-pi/changelog/v1.5.24.0.md`, `cli-opencode/changelog/v2.0.4.0.md` | Created | Release notes |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

The script was checked first in a `mktemp -d` lock root, so the live slots other sessions hold were never touched. The docs followed, then this packet. The operator's `~/.openscale-slot/openscale-slot.sh` became a symlink to the shipped script on the same lock root, so running callers and new ones share one slot set. Nothing is committed.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| Keep the lock root at `/private/tmp/openscale-slot/locks` | The operator's copy already used it, so callers of both copies count against the same two slots. A reboot ends every holder, so losing the locks then is correct |
| Ship the script under cli-pi and link it from cli-opencode | One copy cannot drift. cli-pi owns the OpenScale default most dispatches use |
| Reclaim a pid-less slot only after a minute | A caller that just ran `mkdir` has not written its pid yet. Reclaiming at once would let a third caller in |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `bash -n` and `shellcheck` on the script | PASS, both exit 0 |
| No arguments | PASS, exit 64 with the usage line |
| `openscale-slot.sh sh -c 'exit 7'` | PASS, exit 7 |
| Third caller beside two `sleep 6` holders, `OPENSCALE_SLOT_WAIT=2` | PASS, exit 75, `openscale-slot: no slot free after 2s`, 0 locks after the holders end |
| Both slots held by dead pids 999999 and 999998 | PASS, reclaimed, command ran, exit 0 |
| TERM to a holder running `sleep 30` | PASS, exit 143, 0 locks left |
| `grep -c openscale-slot` on the four docs | PASS, 2, 4, 1 and 4, all 0 at `HEAD` |
| `grep -c "A third waits"` on the four docs | PASS, 0 each |
| Alignment with the sk-code Skilled shell standards (T011) | PASS: the same probe gives identical results before and after for every valid input. `OPENSCALE_SLOT_WAIT=abc` and `OPENSCALE_SLOTS=0`, which used to run on, now exit 64. `shellcheck` exits 0, `verify_alignment_drift.py` reports 0 findings, and `/bin/bash` 3.2.57 gives identical results |
<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **The cap is a convention.** Nothing refuses an OpenScale dispatch that skips the script. A session that ignores the docs can still start a third request.
2. **A slow network looks like a provider fault.** A stream cut with `other side closed` and exit `0` can come from the local connection, so check it before routing away from OpenScale.
<!-- /ANCHOR:limitations -->

---


