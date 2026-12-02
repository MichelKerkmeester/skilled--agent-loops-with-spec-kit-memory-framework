---
title: "Acceptance Criteria: Phase 8: screen-captures"
description: "The eleven criteria this packet must satisfy before it may close, one per requirement of the screen-capture build, each with a runnable check and every row Unmet because nothing is captured yet."
trigger_phrases:
  - "screen captures acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures"
    last_updated_at: "2026-12-02T09:10:53Z"
    last_updated_by: "scaffold"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-008-screen-captures"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 8: screen-captures

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures`
**Level:** 2
**Status:** Draft
**Date:** 2026-12-02
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

Every command runs from the repository root and needs no tty. Paste the helper block once, then run any Verification cell as written:

```bash
P=specs/system-skilled-bots/003-openbot-parity-build; N=$P/020-terminal-ux-build; F=$N/008-screen-captures
CR=.skilled/crates/bots-tui; H=$F/scratch/capture; CB=$F/captures/before; CA=$F/captures/after
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the crate source at the `Base:` sha, When the before set is derived from it, Then `$F/inventory.md` holds the `## Before set` table covering every state the list names, each row with its scenario and keys, its size, its source line and `yes` or an unreachable reason | `for s in Activity Inbox Routines Chat Loading Error Stale Empty Rows header tabs banner footer overlay answer first-run composer narrow wide floor NO_COLOR; do rg -qi -- "$s" $F/inventory.md \|\| echo "missing $s"; done` prints nothing, `rg '^\| B[0-9]{2} \|' $F/inventory.md \| rg -v -c 'src/[a-z_/]+\.rs:[0-9]+'` prints nothing and `rg '^\| B[0-9]{2} \|' $F/inventory.md \| rg -v -c '\| (yes\|unreachable: [^\|]+) \|$'` prints nothing. It prints `missing Activity` and the rest of the list today, because `inventory.md` does not exist yet | Unmet | - |
| AC-002 | REQ-002 | Given the capture harness, When `bash $H/capture.sh --set before` runs twice in a row, Then it exits 0 both times and every host-safety rule of D10 still holds | `bash $H/capture.sh --set before` exits 0 twice in a row, `rg -n 'launchctl\|brew \|security \|curl \|wget \|pkill\|killall\|LaunchAgents\|\.local/state/system-skilled-bots' $H` prints nothing, `rg -c 'tmux -L' $H/capture.sh` prints at least `1` and `git status --short -- .skilled` prints nothing after the run. It exits 127 today, because `scratch/capture/capture.sh` does not exist yet | Unmet | - |
| AC-003 | REQ-003 | Given an `.ans` frame, When `render.py` draws it, Then bold, reverse, 16-colour, 256-colour and truecolor foreground and background and the box-drawing glyphs `─ │ ┌ ┐ └ ┘ ├ ┤ ┬ ┴ ┼` draw in Menlo, and `--self-test` checks one pixel of each colour kind | `python3 -I $H/render.py --self-test` prints `self-test ok` and exits 0. It exits 2 today, because `scratch/capture/render.py` does not exist yet | Unmet | - |
| AC-004 | REQ-004 | Given the before set, When the emulated shots are taken at a `Base:` sha where no 020 row is built, Then it holds one PNG per `yes` row of the before table, each with its `.ans` and `.txt` | `ls $CB/emulated/*.png \| rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, `for p in $CB/emulated/*.png; do b=${p%.png}; test -s $b.ans && test -s $b.txt \|\| echo "missing $b"; done` prints nothing and `git grep -c 'fn tx_' $(sed -n 's/^Base: //p' $F/implementation-summary.md) -- $CR/tests` prints nothing. It prints nothing today, because `captures/before/emulated/` holds no PNG and `inventory.md` does not exist yet | Unmet | - |
| AC-005 | REQ-005 | Given the seven main screens of D9, When the real-window before set is shot, Then `$CB/window/` holds those seven PNGs, or the permission failure is recorded and the row stays `Unmet` | `ls $CB/window/*.png \| rg -c .` prints `7`. It prints nothing today, because `captures/before/window/` holds no PNG yet. Under D9 a missing Screen Recording permission keeps the row `Unmet` until the operator grants it or waives the row by a decision row | Unmet | - |
| AC-006 | REQ-006 | Given the before set, When `sheet.py --set before` runs, Then `$CB/index.md` holds one row per shot and `$CB/contact-sheet.html` shows every PNG of the set by relative path, with no script and no external URL | `rg -c '^\| [0-9]{2} \|' $CB/index.md` equals the emulated PNG count, `rg -o '<img src="(emulated\|window)/[^"]+\.png"' $CB/contact-sheet.html \| rg -c .` equals `ls $CB/emulated/*.png $CB/window/*.png \| rg -c .`, and `rg -c 'src="(/\|https?:)\|<script' $CB/contact-sheet.html` prints nothing. It prints nothing today, because `captures/before/index.md` and `captures/before/contact-sheet.html` do not exist yet | Unmet | - |
| AC-007 | REQ-007 | Given every commit of this child, When its changed paths are read, Then no commit writes a file under `.skilled/` (D2) | `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' \| while read c; do git show --name-only --format= $c; done \| rg -c '^\.skilled/'` prints nothing. It prints nothing today only because no commit carries that `Spec:` trailer yet, so the check has nothing to read | Unmet | - |
| AC-008 | REQ-008 | Given 020.007 merged, When the after set is derived from that head, Then `$F/inventory.md` holds the `## After set` table of `A` rows including every state the 020 build adds, and the emulated after set holds one PNG per `yes` row with its `.ans` and `.txt` | `After base:` under `### Gates` in `implementation-summary.md` names the head, `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0, `ls $CA/emulated/*.png \| rg -c .` equals `rg -c '^\| A[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, and the `.ans` and `.txt` loop of REQ-004 on `$CA` prints nothing. It prints nothing today, because `implementation-summary.md` carries no `After base:` line and `captures/after/` does not exist yet. The row waits for 020.007 merged, so it stays `Unmet` at the before-set handoff | Unmet | - |
| AC-009 | REQ-009 | Given the after set, When its window shots and its sheets are taken, Then it holds its seven real-window shots, its `index.md` and its `contact-sheet.html`, held to the REQ-005 and REQ-006 checks | The REQ-005 and REQ-006 checks with `$CA` in place of `$CB`. It prints nothing today, because `captures/after/window/`, `captures/after/index.md` and `captures/after/contact-sheet.html` do not exist yet. Under D9 a missing Screen Recording permission keeps the row `Unmet` until the operator grants it or waives the row by a decision row. The row waits for 020.007 merged, so it stays `Unmet` at the before-set handoff | Unmet | - |
| AC-010 | REQ-010 | Given the before set and the after set, When one Fable 5.2 medium review and one narrow Fable 5.2 medium re-review read them, Then both record a pass and no open fail (D11) | `rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Both exit 2 today, because `evidence/review.md` does not exist yet. The row waits for the after set, so it stays `Unmet` at the before-set handoff | Unmet | - |
| AC-011 | REQ-011 | Given this folder, When strict validation runs, Then it prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. The second command prints `11` today, because every row of this file is `Unmet`. The row waits for the after set, so it stays `Unmet` at the before-set handoff | Unmet | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

### Waiver cell

Write `-` when the row is `Met` or `Unmet`. Write `ADR-NNN` when the row is
`Waived` or `Superseded`, naming a decision record that exists in
`decision-record.md`. A waiver naming an ADR that is not there fails validation:
the point of a waiver is that someone recorded the reasoning, so an unbacked
waiver is treated as an unmet criterion rather than as a pass.
<!-- /ANCHOR:criteria -->

---

<!-- ANCHOR:closure -->
## 3. CLOSURE STATEMENT

**Closeable:** No

Every row is Unmet. Nothing is captured yet.
<!-- /ANCHOR:closure -->
