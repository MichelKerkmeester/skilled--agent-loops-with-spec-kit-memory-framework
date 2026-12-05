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
CR=.skilled/skills/system-skilled-bots/runtime/bots-tui; H=$F/scratch/capture; CB=$F/captures/before; CA=$F/captures/after
PY=/usr/bin/python3
```

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the crate source at the `Base:` sha, When the before set is derived from it, Then `$F/inventory.md` holds the `## Before set` table with one row for each of the 87 required slugs and any more the source draws, each row naming its scenario map and steps, its size, the `src/<file>.rs:<line>` that draws it and `yes` or an unreachable reason | `for s in activity-loading activity-error activity-stale activity-empty activity-rows inbox-loading inbox-error inbox-stale inbox-empty inbox-rows routines-loading routines-error routines-stale routines-empty routines-rows chat-loading chat-error chat-stale chat-empty chat-rows chat-no-bots chat-no-bot chat-picker-bots chat-picker-conversations chat-typing chat-sending chat-working chat-unanswered chat-parked chat-failed chat-redacted chat-earlier-newer first-run header header-status-failed header-stale header-listener-down tabs-bar banner status-working status-failure-line status-rerun status-notice status-exit-hint footer-main footer-inbox footer-list footer-overlay footer-palette footer-too-small footer-chat footer-help overlay-approval overlay-question overlay-typing overlay-sending overlay-refused overlay-gone overlay-grant-row overlay-grant-confirm inbox-approved inbox-denied inbox-answered inbox-expired-note palette palette-filter palette-confirm-panel palette-confirm-compact help-panel row-filter row-filter-miss detail-wide no-row-selected narrow wide floor-too-small tight-activity tight-inbox tight-routines tight-chat no-color term-dumb ascii-activity ascii-inbox ascii-routines ascii-chat ascii-overlay; do rg -q "^\| B[0-9]{2} \| $s \|" $F/inventory.md \|\| echo "missing $s"; done` prints nothing, `rg '^\| B[0-9]{2} \|' $F/inventory.md \| rg -v -c 'src/[a-z_/]+\.rs:[0-9]+'` prints nothing and `rg '^\| B[0-9]{2} \|' $F/inventory.md \| rg -v -c '\| (yes\|unreachable: [^\|]+) \|$'` prints nothing. Observed 2026-12-02: the loop prints nothing, both counts print nothing, and the table holds 87 `B` rows, all `yes`, none unreachable | Met | - |
| AC-002 | REQ-002 | Given the capture harness, When `bash $H/capture.sh --set before` runs twice in a row, Then it exits 0 on both runs, leaves the same `ls $CB/emulated` name list each time and keeps every host-safety rule of D6 and D10 | `bash $H/capture.sh --set before` exits 0 on two runs in a row and both runs leave the same `ls $CB/emulated` name list. `rg -n 'launchctl\|brew \|curl \|wget \|pkill\|killall\|LaunchAgents\|\.local/state/system-skilled-bots\|world\.sh' $H` prints nothing, `rg -n '^\s*export (HOME\|XDG_STATE_HOME\|SKILLED_BOTS_STATE_ROOT\|TMPDIR)\b' $H` prints nothing, `rg -c 'tmux -L' $H/capture.sh` and `rg -c '^trap ' $H/capture.sh` each print at least `1`, and `git status --short -- .skilled` prints nothing after the run. Observed 2026-12-02: two runs in a row of `bash $H/capture.sh --set before` from the final harness both exited 0 and left the same 261-name `ls $CB/emulated` list, the host-safety and export greps print nothing, `tmux -L` counts 14, `^trap ` counts 1 and `git status --short -- .skilled` printed nothing after the runs | Met | - |
| AC-003 | REQ-003 | Given an `.ans` frame and its `cursor` line, When `/usr/bin/python3 $PWD/$H/render.py` draws it, Then it meets D5: it handles SGR 0, 1, 2, 7, 22, 27, 30 to 37, 39, 40 to 47, 49, 90 to 97, 100 to 107, `38;5;n`, `48;5;n`, `38;2;r;g;b` and `48;2;r;g;b`, advances each cell by its display width, draws in Menlo with the Apple Symbols fallback, draws the caret cell reversed when the `cursor` line has flag `1` and checks one pixel per colour kind and the caret cell in `--self-test` | `/usr/bin/python3 $PWD/$H/render.py --self-test` prints `self-test ok` and exits 0. Observed 2026-12-02: it prints `self-test ok` and exits 0 | Met | - |
| AC-004 | REQ-004 | Given the before set, When the emulated shots are taken at the `Base:` sha, Then it holds one PNG per `yes` row of the before table, each with its `.ans` and its `.txt` ending in a `cursor` line and with every shot settled or nosettle | `ls $CB/emulated/*.png \| rg -c .` equals `rg -c '^\| B[0-9]{2} \|.*\| yes \|$' $F/inventory.md`, `for p in $CB/emulated/*.png; do b=${p%.png}; test -s $b.ans && tail -1 $b.txt \| rg -q '^cursor [0-9]+ [0-9]+ [01]$' \|\| echo "missing $b"; done` prints nothing, `rg -c '\| failed \|' $CB/index.md` prints nothing and `git grep -c 'fn tx_' $(sed -n 's/^Base: //p' $F/implementation-summary.md) -- $CR/tests` prints nothing. Observed 2026-12-02: 87 PNGs against 87 `yes` rows, every PNG has its `.ans` and a `.txt` ending in a `cursor` line, no index row reads `failed` (77 settled, 10 nosettle) and `git grep -c 'fn tx_'` at the `Base:` sha prints nothing | Met | - |
| AC-005 | REQ-005 | Given the seven main screens of D9, When the real-window before set is shot, Then `$CB/window/` holds those seven PNGs, each with the client size it was taken at, or the row reads `Waived` against a decision row after a recorded permission failure | `ls $CB/window/*.png \| rg -c .` prints `7` and `rg '^\| [0-9]{2} \|' $CB/index.md \| rg 'window/' \| rg -v -c '\([0-9]+x[0-9]+\)'` prints nothing, or AC-005 reads `Waived` with a decision row in its Waiver cell and `rg -c '^window: no (Screen Recording\|Automation) permission' $CB/index.md` prints `1`. Observed 2026-12-02: `ls $CB/window/*.png \| rg -c .` prints `7`, every window row records `(140x40)` and the `window:` line reads `ok`, so Screen Recording and Automation were both granted. The seven window shots were retaken on 2026-12-02 with the launcher started as `unset HISTFILE; exec <launcher>`: `rg -c .` still prints `7`, every row records `(140x40)`, and `grep -c 'bots-cap' ~/.zsh_history` read `0` before and `0` after the retake. Under D9 a missing Screen Recording or Automation permission keeps the row `Unmet` until the operator grants it, and the row may read `Waived` against a decision row after a recorded failure | Met | - |
| AC-006 | REQ-006 | Given the before set, When `sheet.py --set before` runs, Then `$CB/index.md` starts with the `Head:`, `bots-ui:` and `window:` lines and holds one row per shot, and `$CB/contact-sheet.html` shows every PNG of the set by relative path, with no script and no external URL | `rg -c '^Head: [0-9a-f]{40}$' $CB/index.md` and `rg -c '^bots-ui: ' $CB/index.md` each print `1`, `rg -c '^\| [0-9]{2} \|' $CB/index.md` equals the emulated PNG count, `rg -o '<img src="(emulated\|window)/[^"]+\.png"' $CB/contact-sheet.html \| rg -c .` equals `ls $CB/emulated/*.png $CB/window/*.png 2>/dev/null \| rg -c .`, and `rg -c 'src="(/\|https?:)\|<script' $CB/contact-sheet.html` prints nothing. Observed 2026-12-02: `Head:` and `bots-ui:` each count 1, 87 index rows match 87 emulated PNGs, the sheet holds 94 `<img>` tags for 94 PNG files, and the script and absolute-URL check prints nothing | Met | - |
| AC-007 | REQ-007 | Given every commit of this child, When its changed paths are read, Then no commit writes a file under `.skilled/` outside the skill folder's capture set, which the closing change replaces with the after set (D2, operator amendment of 2026-12-03) | `git log --no-merges --format=%H --grep='^Spec: system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures$' \| while read c; do git show --name-only --format= $c; done \| rg -v '^\.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/' \| rg -c '^\.skilled/'` prints nothing. Observed 2026-12-03: it prints nothing over the eleven commits that carry the trailer, the two of the desktop and mobile split (Q090) included, whose `.skilled/` paths all sit under `terminal-screen/`. The copy itself is checked by T014 and goal criterion 6 once the after set exists | Met | - |
| AC-008 | REQ-008 | Given 020.007 merged, When the after set is derived from that head in the fresh worktree of D12, Then `$F/inventory.md` holds the `## After set` table of `A` rows with every required slug that still draws and every state the 020 build adds, and the emulated after set meets the REQ-004 checks | `After base:` under `### Gates` names that head, `git merge-base --is-ancestor <020.007 merge sha> <After base>` exits 0, and the REQ-004 checks with `$CA` for `$CB`, `A` for `B` and `After base:` for `Base:`, where a row number runs to three digits (`[0-9]{2,3}`) because the after set holds shots 100 to 104. The `fn tx_` check proves the opposite at the after head: it counts the 020 rows that head holds. Observed 2026-12-05: `After base:` reads `2a9388c5ad0`, `git merge-base --is-ancestor 2c389fca444 2a9388c5ad0` exits 0, 103 PNGs match 103 `yes` rows and no row is unreachable, every PNG has its `.ans` and a `.txt` ending in a `cursor` line, `rg -c '\| failed \|' $CA/index.md` prints nothing (92 settled, 11 nosettle) and `git grep -c 'fn tx_'` at `2a9388c5ad0` counts 178 rows over six test files. The set was taken in the detached worktree `git worktree add --detach <scratch> system-skilled-bots`, removed afterwards, from a release binary built there with its own `CARGO_TARGET_DIR`. A full `capture.sh --set after --no-window` run exited 0 | Met | - |
| AC-009 | REQ-009 | Given the after set, When its window shots and its sheets are taken, Then it meets the REQ-005 and REQ-006 checks | The REQ-005 and REQ-006 checks with `$CA` for `$CB` (and AC-009 for AC-005), with three-digit rows counted as `[0-9]{2,3}`. Observed 2026-12-05: the REQ-006 half passes: `Head:` and `bots-ui:` each count 1, 103 index rows match 103 emulated PNGs, the sheet holds 103 `<img>` tags for 103 PNG files and the script and absolute-URL check prints nothing. The REQ-005 half does not: the after set took no window shot, its `window:` line reads `skipped`, because an unattended run never drives the operator's Terminal windows. ADR-002 proposes the waiver, and the row reads `Waived` against it only once the operator accepts that record | Unmet | - |
| AC-010 | REQ-010 | Given the before set and the after set, When one review of each set reads them, the before set's on Fable 5.2 medium and the after set's on Opus 5.5 medium since the operator's Q127 ended Fable reviews, Then both record a pass and no open fail (D11) | `rg -c '\| (fable\|opus) \| medium \| pass \|$' $F/evidence/review.md` prints at least `2` and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing. Amended 2026-12-05 under Q127 to accept an `opus \| medium` row. Observed 2026-12-05: the first prints `1`, the before-set pass of round 2, and the second prints nothing. The after-set review runs after the after-set handoff, so the row stays `Unmet` until its pass row lands | Unmet | - |
| AC-011 | REQ-011 | Given this folder, When strict validation runs, Then it prints `RESULT: PASSED` and no acceptance row reads `Unmet` | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and `rg -c '\| Unmet \|' $F/acceptance-criteria.md` prints nothing. Observed 2026-12-05: strict validation prints `RESULT: PASSED`, and the second command prints `3`, for AC-009, AC-010 and this row, so the row stays `Unmet` until the after-set review passes and the operator settles ADR-002 | Unmet | - |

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

AC-001 to AC-008 are Met. AC-009 waits for the operator to accept or reject ADR-002, the skipped after-set window shots. AC-010 waits for the after-set review, which the coordinator runs on Opus 5.5 medium under Q127. AC-011 closes once both are settled.
<!-- /ANCHOR:closure -->
