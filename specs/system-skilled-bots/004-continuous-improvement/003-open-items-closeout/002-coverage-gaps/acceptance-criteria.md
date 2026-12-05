---
title: "Acceptance Criteria: Phase 2: coverage-gaps"
description: "The criteria this packet must satisfy before it may be closed, each one met, waived by a decision record, or superseded by one."
trigger_phrases:
  - "coverage gaps acceptance"
  - "cut 2 retake acceptance"
  - "component index closure"
  - "real-window scenario acceptance"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/003-open-items-closeout/002-coverage-gaps"
    last_updated_at: "2026-12-05T14:55:44Z"
    last_updated_by: "closeout-002-close"
    recent_action: "Authored the acceptance criteria for this packet"
    next_safe_action: "Meet, waive or supersede the open criteria"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-002-coverage-gaps"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
# Acceptance Criteria: Phase 2: coverage-gaps

<!-- SPECKIT_LEVEL: 2 -->

<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `002-coverage-gaps`
**Level:** 2
**Status:** Complete
**Date:** 2026-12-05
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given a component index with no picture for highlight, markdown, selection_mark, sidebar, theme_list or welcome, When the capture harness renders those six, Then the picture folder holds 35 files and the index carries rows 30 to 35 | `ls .skilled/skills/system-skilled-bots/assets/screenshots/components/desktop/*.png \| wc -l` printed `35`, and `rg -c '^\| 3[0-5] \|' .skilled/skills/system-skilled-bots/assets/screenshots/components/index.md` printed `6`, one row per new picture, with the six names in that same index. Row 30 sits at `.skilled/skills/system-skilled-bots/assets/screenshots/components/index.md:52`. A rerun of the harness reproduced the committed `working_line.png` byte for byte, because `cmp` printed nothing, so the six use one method. Commit `be8948ef239`. | Met | - |
| AC-002 | REQ-002 | Given a cut 2 shot list waiting on text the redesigned screen no longer draws, When the unreachable state is dropped and both cut 2 binaries are retaken with the rewritten list, Then every shot on the list settles on its own text with none at the timeout, and the equality count reruns from committed frames | The list is 86 rows: `make-cut2.py` printed `dropped, no after row: 29 chat-no-bot`, because start-up always chooses a bot (`runtime/bots-tui/src/update/chat.rs`, the start-up choice), and `evidence/cut2/README.md` records why and hands the `No bot chosen` state to child 009 or 007. Both retakes exited 0 with 76 settled, 10 nosettle and 0 at timeout over 86 rows (`evidence/cut2/new-list-end-run.tsv`, `new-list-base-run.tsv`), and each frame held its own expected text, 86 of 86 on each binary. `bash evidence/cut2/equality.sh evidence/cut2/frames/base evidence/cut2/frames/end` printed `ages=83/86 all=84/86 left: 33-chat-sending 34-chat-working`, and the two left differ by one spinner glyph (`evidence/cut2/residual-diffs.txt`, base first). The old list's 59 timeouts stay recorded in `old-list-end-run.tsv`. | Met | - |
| AC-003 | REQ-003 | Given the real-window checks that were waived as unwritten steps, When both real-window scenarios land with an EXECUTOR switch and both are indexed, Then the package validator reports no violations | `node .skilled/skills/sk-doc/sk-create-manual-testing-playbook/scripts/validate-playbook-package.cjs --package system-skilled-bots` printed `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=92 categories=17 operator=86 routing_gold_excluded=6 violations=0 warnings=0` and exited 0. Both `real-window-look.md` (BOT-094) and `real-window-captures.md` (BOT-095) exist with the EXECUTOR switch at `real-window-look.md:49` and `real-window-captures.md:51`, and `manual-testing-playbook.md` indexes them under section 17 and in the cross-reference table. BOT-095's shot 15 check greps `No routine yet`, and BOT-094's expected reply names the stub and the pi form. | Met | - |
| AC-004 | REQ-004 | Given six fixture conversations that no shot drew, When the capture harness renders them, Then shots 105 to 111 exist with index rows and contact sheet tiles | `rg -c '^\| 1(0[5-9]\|1[01]) \|' .skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md` printed `7`, and all seven rows read settled, row 105 at `.skilled/skills/system-skilled-bots/assets/screenshots/terminal-screen/index.md:138`. The contact sheet holds 126 unique image sources for the 126 PNGs under that tree. Commit `eaaa9b8c279`. The crate tests for the same fixtures are AC-008. | Met | - |
| AC-005 | REQ-005 | Given each new scenario must run twice under a clean detached tmux, When an external pi worker runs the headless part with the stub executor and with cli-pi on llmgateway glm-5.3-flash, Then four run rows carry a verdict with its evidence and no run is refused | `rg -c '^\| BOT-09[45] \|' evidence/scenario-runs.md` printed `4`, and all four read PASS on the headless part: BOT-094 stub, BOT-094 cli-pi, BOT-095 stub and BOT-095 cli-pi, rerun after the r1 changes. Every window turn reads SKIP with the blocker `operator window only`. The receipts `w-run094.outcome` and `w-run095.outcome` read `exit_code=0 outcome=finished executor=cli-pi`, and `grep -cE 'exit=3\|child-write-refused\|No API key'` printed `0` for all four logs. | Met | - |
| AC-006 | REQ-006 | Given shots 105 and 111 draw a table rule, a block quote and a link as raw text, When the finding is recorded for child 006 or 007, Then it names the markdown source and its absent table, quote and link handling with no crate edit here | The finding sits in this packet's findings log at `goal.md:91`, and `tests/conversations.rs` pins the raw text as today's behaviour, in the row `Links, block quotes, tables and rules draw as raw markdown text`, naming `src/text/markdown.rs` and child 006 or 007. `git status --porcelain -- .skilled/skills/system-skilled-bots/runtime/bots-tui/src/text/markdown.rs` printed nothing. Shots 105 and 111 show `\| Percentile \|`, `---`, `> Retro theme ...` and `[team handbook](https://example.com/docs)` as literal text. | Met | - |
| AC-007 | - | Given the closed lane, When the coordinator runs its Opus 5.5 medium review, Then no P0 or P1 stays open | Review r1 (`.skilled/skills/.state/openbot-build/review-closeout-002-r1.md` in the primary checkout) returned REVISE with P0=0 P1=1 P2=5, all fixed in `1fe76738e86`. Review r2 (`review-closeout-002-r2.md`) returned `VERDICT: PASS  P0=0 P1=0 P2=2`. Both r2 P2s are fixed in the closing commit: the vacuous row-width loop in `tests/conversations.rs` became a wrap check that two temporary truncation mutations turned red (`evidence/mutations.txt`), and the stale goal progress row and this file's `completion_pct` were corrected. | Met | - |
| AC-008 | REQ-007 | Given six fixture conversations that no crate test read, When a test target lands each on the chat tab and draws it, Then the target passes and pins today's drawing with no crate source change | `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test conversations` printed `8 passed; 0 failed`, and the full crate suite under `suite-lock.sh` printed 1101 passed, 0 failed, exit 0. `markdown_links_quotes_tables_and_rules_draw_as_raw_text_today` pins the raw link, quote, table and rule text as today's behaviour. `git diff --name-only d24dad3b5a0 -- .skilled/skills/system-skilled-bots/runtime/bots-tui/src` printed nothing. | Met | - |

### Status values

| Value | Meaning |
|-------|---------|
| `Met` | Verified. The Verification cell names evidence that was actually observed. |
| `Pending` | Not yet run. The row names a check that has not happened, so closure waits on it. |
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

**Closeable:** Yes

Every row is Met. The coordinator's review r1 returned REVISE and review r2 returned PASS with two P2 findings, both fixed in the closing commit.
<!-- /ANCHOR:closure -->
