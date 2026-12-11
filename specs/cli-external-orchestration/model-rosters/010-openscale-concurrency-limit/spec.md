---
title: "Feature Specification: OpenScale two-slot concurrency limit for cli-pi and cli-opencode"
description: "The OpenScale plan allows 2 concurrent requests across the whole machine, but cli-pi and cli-opencode described a soft queue and gave no way to stay under the cap. This packet states the hard cap and ships the lock script every OpenScale dispatch runs through."
trigger_phrases:
  - "openscale concurrency limit"
  - "openscale two slot concurrency limit for cli pi"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: OpenScale two-slot concurrency limit for cli-pi and cli-opencode

<!-- SPECKIT_LEVEL: 1 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 1 |
| **Priority** | P1 |
| **Status** | Complete |
| **Created** | 2026-12-10 |
| **Branch** | `main` (uncommitted) |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The OpenScale plan allows 2 concurrent requests, counted across every session and loop on the machine. The cli-pi and cli-opencode docs said a third request waits for a slot and runs slower, so sessions started more than two OpenScale workers and overran the cap. The only lock script lived in one operator's home folder, and no skill named it.

### Purpose
Every OpenScale dispatch that follows cli-pi or cli-opencode runs inside a shipped two-slot lock, and the docs state the hard cap and where extra width goes.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior
Run on `main` at `5249bb6b5f8`, before any change, counting `openscale-slot` mentions per file:

```text
$ git show HEAD:<file> | grep -c openscale-slot
cli-pi/SKILL.md                                  0
cli-pi/references/providers-and-models.md        0
cli-opencode/SKILL.md                            0
cli-opencode/references/providers-and-models.md  0
$ git show HEAD:.skilled/skills/cli-external-orchestration/cli-pi/references/providers-and-models.md | grep -n "A third waits"
92: ... The plan runs two requests at full speed. A third waits for a free slot rather than failing, and extra slots run slower. ...
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Ship `cli-pi/scripts/openscale-slot.sh`, a `mkdir` lock that holds one of two machine-wide slots for the life of a command.
- State the 2-request machine-wide cap in cli-pi and cli-opencode `SKILL.md` and in both `providers-and-models.md` files, replacing the soft-queue wording.
- Wrap the default and child dispatch envelopes of both runtimes in the script, and name `opencode-go` and `cli-mistral-vibe` as the home for extra width.
- Record the change in cli-pi 1.5.24.0 and cli-opencode 2.0.4.0 changelogs.

### Out of Scope
- The deep-loop fan-out runner - its unpinned default stays on DevPass, so it sends no OpenScale traffic unless a lineage names the literal.
- A code-enforced guard that refuses an unwrapped OpenScale dispatch - the request was the docs and the script, and the cap is enforced by convention.
- Lock state that survives a reboot - a reboot ends every holder, so locks under `/private/tmp` are correct to lose.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `cli-pi/scripts/openscale-slot.sh` | Create | The two-slot lock |
| `cli-pi/SKILL.md` | Modify | Dispatch-critical gotcha, provider line, resource link, version 1.5.24.0 |
| `cli-pi/references/providers-and-models.md` | Modify | §2 cap note, §3 and §5 wrapped envelopes |
| `cli-opencode/SKILL.md` | Modify | Model Selection cap note, version 2.0.4.0 |
| `cli-opencode/references/providers-and-models.md` | Modify | §2 cap note, §3 and §5 wrapped envelopes |
| `cli-pi/changelog/v1.5.24.0.md`, `cli-opencode/changelog/v2.0.4.0.md` | Create | Release notes |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS
REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-001 | With two holders running, a third `openscale-slot.sh` call exits `75` once `OPENSCALE_SLOT_WAIT` passes | `OPENSCALE_SLOT_WAIT=2 openscale-slot.sh true` beside two `sleep 6` holders prints `openscale-slot: no slot free after 2s` and exits 75 |
| REQ-002 | The script returns the wrapped command's exit code and frees its slot on exit, TERM and a dead owner | `openscale-slot.sh sh -c 'exit 7'` exits 7. A TERM exits 143 and leaves 0 locks. Two locks with dead pids are reclaimed |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement | Acceptance Criteria |
|----|-------------|---------------------|
| REQ-003 | All four skill docs name the cap and the script, and none keeps the soft-queue wording | `grep -c openscale-slot` prints at least 1 per file and `grep -c "A third waits"` prints 0 |
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The five script checks in `implementation-summary.md` print the expected exit codes, and `shellcheck` exits 0.
- **SC-002**: `validate.sh --strict` on this packet prints `RESULT: PASSED`.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Callers that use the operator's `~/.openscale-slot/openscale-slot.sh` path | A removed symlink sends them to a missing file | That path is now a symlink to the shipped script, with the old copy kept at `.bak`. Both use the same lock folder, so old and new callers share one slot set |
| Risk | A session ignores the docs and calls OpenScale unwrapped | Med | The cap and the wrapped envelope sit in `SKILL.md` and in both references, beside every dispatch example a session copies |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:questions -->
## 7. OPEN QUESTIONS

- None.
<!-- /ANCHOR:questions -->

---


