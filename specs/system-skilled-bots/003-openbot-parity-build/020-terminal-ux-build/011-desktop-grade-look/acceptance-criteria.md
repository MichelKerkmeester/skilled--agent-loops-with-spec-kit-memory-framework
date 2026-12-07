---
title: "Acceptance Criteria: Phase 11: desktop-grade-look"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "desktop grade look acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look"
    last_updated_at: "2026-12-05T13:30:00Z"
    last_updated_by: "020-011-close"
    recent_action: "Marked AC-012 Met after the z2 r2 re-check passed and closed the packet"
    next_safe_action: "None. The packet is closed and AC-011 stays a step the operator runs"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-011-stage-1"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 11: desktop-grade-look

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look`
**Level:** 3
**Status:** Complete (2026-12-05)
**Date:** 2026-12-03
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

`$F` is `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look`. A row not yet met reads `Pending`.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the six-node frontier seed, When the one `pi` lineage runs on `deepseek-v4.1-flash-1017` at thinking `max` through `cli-pi`, Then it completes 12 iterations and writes only `research/` | `ls $F/research/lineages/pi/iterations/iteration-*.md \| wc -l` prints `12`, and `git status --short` lists no path outside `$F/research/` from the run. Observed: 12 iteration files, the lineage exited 0 with status succeeded, and the runner's contested paths were only the docs the orchestrator wrote beside it | Met | - |
| AC-002 | REQ-002 | Given the run's registry, When Fable 5.2 medium writes the synthesis and Opus medium reviews it, Then `research/research.md` holds one ranked `DG-` table and the review leaves no open P0 or P1 | `rg -c '^\| DG-[0-9]{2} \|' $F/research/research.md` prints at least `1`, and `rg -c '\| (P0\|P1) \|.*\| open \|' $F/research/review.md` prints nothing. Observed 2026-12-04: the count prints `15`, the review returned REVISE 0/2/7, all nine findings read `fixed` and the open count prints nothing | Met | - |
| AC-003 | REQ-003 | Given the synthesis, When the design is written and the operator approves it through AskUserQuestion, Then the approval line reads Met with its Q row | `tail -n 1 $F/design/visual-spec.md` prints `\| **Approved** \| Met \|`. Observed 2026-12-05: it prints `\| **Approved** \| Met \|`, after the operator approved the design as it stands (Q116) | Met | - |
| AC-004 | REQ-004 | Given the approval and 020.010 cut 2 merged, When each approved row is built in its own commit, Then each row's test passes and the crate gate is green | `cargo test --locked` through `suite-lock.sh`, `cargo fmt --check` and `cargo clippy -D warnings` each exit 0. Observed 2026-12-05 on the final code head: `cargo fmt --check` exit 0, `cargo clippy --locked --all-targets -- -D warnings` exit 0 and the suite through `suite-lock.sh` exit 0 with `1085` passed and `0` failed over 14 test binaries, while DL-11, DL-13, DL-14, DL-16 and DL-17 each landed in their own commit | Met | - |
| AC-005 | REQ-005 | Given stages 1 to 3, When their commits land, Then none changes a crate file, a runtime file or another unit's folder | `git log --format= --name-only --no-walk dcb270ff343 c7f509e1ce3 cf0c61c26f5 f97f73a6caa aac6aadf42c a52ea9234b4 8429fc567c9 f5362a6f6f4 ab1faeed848 -- .skilled/` prints nothing, since a range diff from `115075a478c` also carries other units merged into it. Observed 2026-12-05: the command prints nothing and exits 0, so no stage 1 to 3 commit touches a crate or runtime file. Three of the nine edit folders outside this unit, each under a recorded decision: `8429fc567c9` amends the playbook count in `006-history-and-search/` and `007-composer-extras/`, the coordinator's count amendment under epic Q130. `f5362a6f6f4` edits the epic `spec.md`, the 020 `goal.md` and both parents' `graph-metadata.json`, the coordinator's wave 0 commit under the unit task file's Build stage section (Q116). `dcb270ff343` adds this child to the epic and 020 `spec.md` and both parents' `graph-metadata.json`, the phase-map row every new child takes under Q108 | Met | - |
| AC-006 | REQ-006 | Given the approved rows, When each is drawn on a phone grid and under `NO_COLOR`, Then each stays readable and draws no colour in mono | The Phone and mono column of `spec.md` section 3 filled for every row (`rg '^\| DL-' $F/spec.md \| awk -F' \| ' 'NF==6 && length($6)>3' \| wc -l` prints `17`, one per row), and a test in which `NO_COLOR=1` draws no colour cell. Observed 2026-12-05: the awk count above prints `17`, one per DL row, and `tx_17_no_color_beats_theme` in `tests/panes.rs` asserts every colour is `Color::Reset` under `NO_COLOR=1` at truecolor on the Activity and Chat tabs, inside the suite that passed with `0` failed | Met | - |
| AC-008 | REQ-008 | Given the design, When its mockups are checked, Then 18 frames exist as `.ans`, `.txt` and `.png` and none is stale | `ls $F/design/mockups/D*.png \| wc -l` prints `18`, and `/usr/bin/python3 $F/design/mockups/build.py --check` prints `checked=18 stale=0`. Observed 2026-12-04 after the design review's fixes: `18` and `checked=18 stale=0` | Met | - |
| AC-009 | REQ-009 | Given the approval and the build, When each code row is checked, Then DL-01 to DL-12 and DL-15 to DL-17 each have their passing `dl_NN_` test, the surface sweep included | `for n in 01 02 03 04 05 06 07 08 09 10 11 12 15 16 17; do ct dl_${n}_ >/dev/null \|\| echo "no test dl_$n"; done` prints nothing, and `ct dl_01_no_role_on_a_surface_resolves_to_reset` prints `1`. Observed 2026-12-05: the loop prints nothing, since every `ct dl_NN_` count is at least `1` (dl_01 `1`, dl_02 `2`, dl_03 `2`, dl_04 to dl_12 `1` each, dl_15 `1`, dl_16 `1`, dl_17 `1`), `dl_01_no_role_on_a_surface_resolves_to_reset` passes in the `dl_01` count and `dl_sweep_every_recorded_state_keeps_its_cells` passes | Met | - |
| AC-010 | REQ-010 | Given the build, When the 16-colour, mono and `--ascii` frames are drawn and the app runs under a pipe and `NO_COLOR`, Then those frames are today's and no query or sync bracket is written | `ct dl_01_surfaces_draw_nothing_at_16_colours_mono_or_ascii`, `ct dl_02_query_is_sent_once_before_the_first_frame` and `ct dl_03_the_bracket_goes_through_modes_and_leave_all_ends_it` each print `1`, and the mono golden in `tests/golden/` is unchanged by the build. Observed 2026-12-05: each test passes, and `git diff 8fdc8cea78c..HEAD -- .skilled/crates/bots-tui/tests/golden/` changes only `tiers.txt`, which holds the 256-colour and truecolor frames, while `lists.txt`, `panels.txt` and `chat.txt`, which hold the mono blocks, are unchanged | Met | - |
| AC-011 | REQ-011 | Given the build, When the operator runs the real-window check ADR-007 saved, Then the 1.10 step and the derived fills read on the operator's display and macOS Terminal's handling of truecolor and mode 2026 is recorded | A line in `implementation-summary.md` naming the display, the terminal, what was seen and the date, and, if macOS Terminal mishandles mode 2026, the `TERM_PROGRAM` exclusion added to DL-03. Skipped on 2026-12-05: running it would drive the operator's own terminal windows, which the build may not do (ADR-007), and it stays for the operator. The operator confirmed the waiver under Q136 on 2026-12-05, and ADR-007 reads Accepted | Waived | ADR-007 |
| AC-007 | REQ-007 | Given the build, When it merges, Then `Cargo.toml` gains no dependency without an operator decision and no row lets a bot start, queue, schedule or answer another bot | `git diff <base> -- .skilled/crates/bots-tui/Cargo.toml` prints nothing, or names the Q row that allowed it. Observed 2026-12-05: `git diff 7df6b83805f -- .skilled/crates/bots-tui/Cargo.toml` prints nothing | Met | - |
| AC-012 | REQ-012 | Given the build's diff, When one Opus 5.5 medium review reads it (Fable 5.2 medium before Q127), Then it records a pass and no open fail | `rg -c '\| (fable\|opus) \| medium \| pass \|$' $F/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $F/evidence/review.md` prints nothing (Q127). Observed 2026-12-05: the r1 review returned REVISE 0/1/5, each finding was fixed in its own commit and the narrow z2 r2 re-check on Opus 5.5 medium returned PASS 0/0/1. The pass count prints `10` and the fail count prints nothing. The one new P2 reads `deferred` | Met | - |
| AC-013 | REQ-013 | Given the build, When the Chat tab draws its welcome at 256 colours and truecolor and then at 16 colours, in mono and under `--ascii`, Then the welcome stands on the raised pair in the first two and draws today's frame in the rest | `ct dl_17_` prints `1`, and `git diff <base> -- .skilled/crates/bots-tui/tests/golden/chat.txt` prints nothing. Observed 2026-12-05: `ct dl_17_` prints `1` and `git diff 8fdc8cea78c..HEAD -- .skilled/crates/bots-tui/tests/golden/chat.txt` prints nothing | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Unmet` | Not yet satisfied. Blocks closure. |
| `Waived` | Deliberately not pursued. Requires an ADR in the Waiver cell. |
| `Superseded` | Replaced by a different criterion or decision. Requires an ADR in the Waiver cell. |

`Pending` is used in this packet for a row whose stage has not run yet. The closure rule reads it as open, the same as `Unmet`.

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

**Closeable:** Yes

Every row reads `Met` except AC-011, which reads `Waived` under ADR-007 and the operator's Q136. The research, synthesis, design and build stages each met their rows on or before 2026-12-05.
<!-- /ANCHOR:closure -->
