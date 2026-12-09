---
title: "Implementation Summary"
description: "The crate's comments and docs, the playbook and every published picture now match the screen the code draws, with icons in the component pictures and the emoji in shot 108."
trigger_phrases:
  - "open items fixes implementation summary"
importance_tier: "normal"
contextType: "general"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes"
    last_updated_at: "2026-12-09T20:37:02Z"
    last_updated_by: "generate-context"
    recent_action: "Fixed round 28 findings and recorded the round"
    next_safe_action: "Run the push of the open items fixes to main"
    packet_purpose: "Purpose: The crate's comments and docs, the playbook and every published picture show the screen the code draws today."
    blockers: []
    key_files:
      - "specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/acceptance-criteria.md"
      - "specs/system-skilled-bots/004-continuous-improvement/004-chat-ux-redesign/004-open-items-fixes/plan.md"
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "1632a4b0-e191-4b19-85e3-f92598c89261"
      parent_session_id: null
    session_ref:
      runtime: "claude"
      sessionId: "ad01e5b5-c3a4-499d-9ac1-753116c08cdb"
      workspace: "/Users/michelkerkmeester/worktrees/public/661-openbot-chat-ux-redesign"
      savedAt: "2026-12-09T20:37:02Z"
      locatorKind: "transcript_path"
      version: 1
    completion_pct: 95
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
| **Spec Folder** | 004-open-items-fixes |
| **Completed** | In progress, 2026-12-08 |
| **Level** | 2 |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:what-built -->
## What Was Built

The five open items of phase 003 are fixed. The composer comment and the screens README match the code. The playbook quotes the screen as it draws today: `●` replies, `▎` operator turns, a plain `Bots N` caption and the composer's rounded frame. The component pictures show their icons, and shot 108 shows its rocket emoji.

### Files Changed

| File | Action | Purpose |
|------|--------|---------|
| `bots-tui/src/layout/chat.rs` | Modified | Doc comments: the row cap is six, and the composer draws a rounded frame |
| `bots-tui/src/components/composer.rs`, `bots-tui/src/layout/palette.rs` | Modified | Doc comments that still called the composer's frame two rules |
| `bots-tui/src/screens/README.md` | Modified | The bots column rule, the pane rows and the composer frame |
| `bots-tui/tests/gallery.rs` | Modified | `BOTS_GALLERY_NERD_FONT`, off by default, and a test of both halves |
| `manual-testing-playbook/` | Modified | 163 files in the working tree: 158 modified and 5 new. The five new scenarios and the edits to the help, bell and notice leaves come from the sibling phase 005; the rest are this phase's. The quoted cells of the terminal-screen, conversations and bot-identity scenarios and the root page, from live captures. A guard on every `mktemp` world line, 161 in 157 leaves at `cd94e5bc204` and 166 in 162 in the working tree with phase 005's five new leaves, so a failed `mktemp` stops a block before its `rm -rf "$W"` |
| `assets/screenshots/` | Modified | 8 changed component pictures and 1 new one (`health-page`), shot 108, both indexes, which now name the renderer and the head of each set, and the contact sheet's counts. The terminal set was later retaken whole: 122 of its 128 pictures changed and four new shots were added |
| `scratch/capture/render_wide.py` | Created | The harness copy, with Apple Color Emoji last in its face chain |
| `USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `bots-tui/README.md`, `bots-tui/design/chat-mockups.md` | Modified | Sentences the review rounds found still describing the pre-redesign chat, the health page's calm words and the theme values |
| `bots-tui/src/components/pane_frame.rs` | Modified | A doc comment that named the bot id where the frame draws the shown name |
| `system-deep-loop/runtime/scripts/fanout-run.cjs`, `lib/deep-loop/lineage-timestamp-window.ts`, `scripts/lib/cli-guards.cjs` and their tests | Modified | The runner fix below, the exit a missing-artifact failure names and the key shapes the provider-text redactor masks |
<!-- /ANCHOR:what-built -->

---

<!-- ANCHOR:how-delivered -->
## How It Was Delivered

Opus 5.5 agents made the edits, each reading the code or a live capture for every claim. The author checked the text criteria, looked at the retaken pictures and ran the suites. A DeepSeek Flash max swarm then reviewed the change with an expansive frontier: in repeated rounds until one is clean: vibe and pi through round thirteen, after devin dropped out in round one, then three vibe and four `opencode-go` lineages from round fourteen, because the DevPass credit pi uses returned a provider `402`. The findings were fixed between rounds.
<!-- /ANCHOR:how-delivered -->

---

<!-- ANCHOR:decisions -->
## Key Decisions

| Decision | Why |
|----------|-----|
| A new phase 004 instead of reopening 003 | The operator answered "New phase 004 (Recommended)" on 2026-12-07, because 003's D2 ruled out crate code |
| The gallery option lives in the test file | The gallery is `tests/gallery.rs`, so no `src/` behaviour changes |
| The emoji face loads only when a glyph needs it | A machine without it still renders every shot that has no emoji |
| Rounds two and three run without devin | Devin answered "Your weekly usage quota has been exhausted" on its first call |
<!-- /ANCHOR:decisions -->

---

<!-- ANCHOR:verification -->
## Verification

| Check | Result |
|-------|--------|
| `rg -n "at most five"` over the crate's `src`, `rg -n "two rules"` over the screens README | Nothing, exit 1 |
| `cargo test --release` | 16 suites `test result: ok`, 0 failed |
| `write-frames.sh` | `WF_EXIT=0`, no `still failing:` line |
| Playbook validator | `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=170 categories=19 operator=164 routing_gold_excluded=6 violations=0 warnings=0`, rerun 2026-12-08 after the five new scenarios |
| Gallery without the variable | 35 of 35 PNGs byte-identical to the earlier set |
| Pictures read as images | `composer.png`, `chat-status.png` and shot 108 show the icons and the rocket |

### Deep review round one: FAIL, 0 P0, 7 P1, 31 P2

| P1 finding | Outcome |
|------------|---------|
| Both index heads name commits that cannot draw the pictures | Fixed: each index says which head and which option drew its pictures |
| The coverage report calls the emoji glyph missing | Fixed: `--coverage` uses the draw route's face chain |
| The renderer dropped its missing-glyph guard | Fixed: a glyph no face holds raises `no face holds U+XXXX` |
| The packet's plan, tasks, criteria and summary were templates | Fixed: all four are written |
| The packet records no criterion for its own work | Fixed: AC-001 to AC-006 |
| The playbook root page quotes the boxed bots column | Fixed: BOT-101, BOT-120, BOT-122 and BOT-123 match their leaves |
| The wide renderer draws a notdef box instead of stopping | Fixed, same change as the guard above |

### Deep review round two: FAIL, 0 P0, 4 P1, 25 P2

| P1 finding | Outcome |
|------------|---------|
| A scroll scenario counts a three-row composer | Fixed from the composer's code |
| Playbook cells put the Chat caption on a rule the open pane never draws | Fixed in the leaves and the root page |
| The component index names a commit that does not exist | Fixed in round three. The round-two wording said the option was committed with the pictures at the head, which was also false. The index now says the head holds the screen code, the option comes in the commit that adds the pictures, and a redraw checks out that commit |
| No fixed-or-refuted line for round one's P1 findings | Fixed: the table above |

### Deep review round three: FAIL, 1 P0, 6 P1, 22 P2

| Finding | Outcome |
|---------|---------|
| P0: a failed `mktemp` turns a scenario's `rm -rf "$W"` onto the operator's checkout | Fixed: every world line carries the `test -n "$W"` guard, 166 in 162 leaves, as `rg -c 'mktemp -d'` and `rg -c 'test -n "\$W"'` both count over the playbook. A stubbed failing `mktemp` stops the block with status 1 before any write |
| The screens README routes the body through `pane_frame::paint` alone | Fixed: it names `paint_open` for the Chat tab and `paint` for the list tabs |
| The component index names a head at which its gallery option does not exist | Fixed: the head holds the screen code, the option comes in the commit that adds the pictures |
| This summary marked that index finding fixed while the new wording was also false | Fixed: the round-two row above records the real fix |
| The long-markdown leaf counts 12 lines and an 11-line page at 80x24 | Fixed from a live capture: 11 lines and a 10-line page. Its marker cells now count lines |
| The scroll leaf's frame after `End` keeps two blank rows too few | Refuted: a live capture at 100x30 shows four blank rows. Each new turn brings a gap row, so the two turns take six lines |
| Two bot-identity leaves say to copy a pane rule the open Chat pane never draws | Fixed: they say the pane's first row, and four more rule wordings were fixed beside them |

### Deep review round four: 0 P0, 7 P1

| P1 finding | Outcome |
|------------|---------|
| AC-006 and its closure line still wait on a second review | Fixed: AC-006 records each round |
| The component index names no renderer | Fixed: it names `render.py` and its 8 by 22 cell |
| The files table names 27 scenarios where the change touches 158 | Fixed: the table above |
| No fixed-or-refuted line for round three | Fixed: the round-three table above |
| The review tables omit round three | Fixed, same table |
| The scroll leaf counts four blank rows where its arithmetic gives six | Refuted, as in round three: the live capture shows four |
| The terminal index says shots 105 to 111 came from one run and that shot 108 was retaken alone | Fixed: the run sentence names the six shots without 108 |

### Deep review round five: 0 P0, 4 P1

| P1 finding | Outcome |
|------------|---------|
| The component index sends the reader to a renderer the change does not carry | Refuted: `render.py` sits at the path the index names, in this spec folder's `scratch/capture/`, which git does not ignore, so the commit carries it with the pictures |
| This summary records the index finding as fixed while the wording cannot be followed | Refuted on the same evidence: the sentence names the script, its path and its command line |
| The continuity block is two rounds stale | Fixed: the block names round five and the next step |
| The scroll leaf's size note says the first page moves eight lines while the count falls by 16 | Refuted, and the note now says why: the page scrolls eight lines, and the count above falls by 16 because the scrolled window draws 17 lines where the window at rest drew nine |

### Deep review round six: 0 P0, 2 P1

| P1 finding | Outcome |
|------------|---------|
| The notice-row leaves and the root page quote `Enter send again`, a label the screen never draws | Fixed: all 50 quotes across the playbook now read `Enter sends it again`, the label `notice_key_label` returns for a resend while the composer is typing |
| The spec's file table claims 35 component pictures and the contact sheet changed | Fixed: the row named the four pictures git showed changed at that time, shot 108 and both indexes. Later rounds added the health page and redrew more pictures, and round nine brought the row to 8 changed and 1 new |

### Deep review round seven: 0 P0, 1 P1

| P1 finding | Outcome |
|------------|---------|
| The markdown scenario's pass and fail lines require the operator's turn to open on `❯`, a glyph the screen never draws there | Fixed: the four lines now name the accent bar `▎`, the mark `bar_line` draws before a human turn, as the same leaf's steps already said |

### Deep review round eight: 0 P0, 5 P1

| P1 finding | Outcome |
|------------|---------|
| BOT-075 says the 140x40 transcript starts at the top of its pane with empty rows under the turns, the opposite of what the pane draws | Fixed: `transcript_pad` (`screens/chat.rs:124`) puts a short transcript's empty rows above its first turn at every size, and `a_wide_and_tall_body_keeps_the_newest_rows_above_the_input` passes (`cargo test --lib`, 1 passed). The leaf's description, overview, objective, signals, Turn 8, expected list, evidence, triage line 8, source row and source line now seat the turns on the composer, and so does the root BOT-075 line. The same inversion is fixed in BOT-094 (Turn 1 and the 46x36 line) and BOT-076, whose `rg` for the removed `TOP_COLS`, `TOP_ROWS` and `from_the_top` exited 1 and now reads `fn transcript_pad`, exit 0 |
| The component index publishes 35 visual parts while the change ships a 36th, `health_page` | Fixed: the gallery draws both `health_page` states (`BOTS_GALLERY_NERD_FONT=1 cargo test --test gallery`, 6 passed), and `render.py` turned `health-page.ans` into `components/desktop/health-page.png`, as for the other pictures. The index gains row 36 and says 36 parts, and it names `health_page` as the one picture whose screen code comes in the commit that holds the pictures rather than at the head. The contact sheet reads 36 component pictures with 164 `src=` entries for 164 PNG files, the terminal index says 164, and `style/README.md` says 36 components in 161 states, as `tests/gallery.rs:61` counts. Those were the counts after round eight. The retake recorded below later raised the contact sheet and the terminal index to 168 pictures |
| The screens README still counts three panels and says the help panel draws last | Fixed: the order list now holds the eleven draws of `draw_shell` (`screens/mod.rs:159-229`), from the tab strip through the health page, the theme list, the Chat fields panel and the transcript viewer. The text says the help panel draws over the menu, that only one of help, health and themes opens at a time because none of their contexts binds the others' keys (`state/context.rs:88-96`, `keys/shell.rs`), and that the viewer alone covers the bots column. The two three-panel counts now name six panels and the viewer |
| BOT-060's source table still draws the chat pane title on the pane's top rule | Fixed: the row now says the title draws as plain text on the pane's first row, because `paint_open` writes `caption_line` at `g.frame.y` (`components/pane_frame.rs:317-329`) and `the_chat_pane_draws_no_box` asserts the caption on row 1. The `top rule` sweep of the playbook finds no other chat title on a rule: each remaining hit names the composer's frame, a list pane's rule or the detail column's rule |
| The wide renderer stops on the flag its own fixture carries, and the coverage report calls that glyph missing | Fixed: `parse_ansi` now joins a flag pair, a variation selector, a keycap, a skin tone, a joined sequence and tag characters into one cell two columns wide, which is where tmux 3.8 leaves the cursor after each. A cluster draws through the new `emoji_shape.swift` helper beside the renderer, which uses CoreText, and `--coverage` asks about each cell's whole cluster. Before, rendering the fixture's first three messages exited 1 with `no face holds U+1F1EF` and the coverage report counted 4 `MISSING`. After, the render exits 0 with the flag, the keycaps, the family and the skin tone drawn, coverage exits 0 with each cluster held by `emoji`, and `--self-test` prints `self-test ok` with two new cluster checks. Published shot 108 carries no flag cell, since its window opens 31 lines below the first message, so no picture changes |

Three follow-ups were closed after round eight. The comments that still put the chat caption on the pane's top rule now say it stands as plain text on the pane's first row, in `screens/chat.rs` (the caption and two test doc comments), `layout/chat.rs` and `update/chat.rs`. `layout/README.md` now says `palette.rs` docks four panels under their own rules, the command menu, the help panel, the health page and the theme list, and that on the Chat tab `panels_main` docks them above the input when they would leave the pane no row. Every component picture was redrawn from the working tree (`BOTS_GALLERY_NERD_FONT=1 cargo test --test gallery`, 6 passed, then `render.py` on all 36 `.ans` files): `activity-row`, `help-panel`, `palette-confirm`, `palette-panel` and `pane-frame` changed bytes and were replaced, the other 31 came out byte-identical, and the component index now says every picture is taken from the commit that holds them and names the six that show code the head lacks.

### Deep review round nine: 0 P0, 5 P1

| P1 finding | Outcome |
|------------|---------|
| The acceptance criteria's continuity block still says to run the second review | Fixed: the block names the round-nine record and the closing step |
| This summary's continuity block is a round stale again | Fixed: the block names round nine and the next round |
| The packet and the component index miscount the pictures | Fixed: git shows 8 changed pictures and 1 new one, so 27 are unchanged; the spec's files row, its scope line, REQ-004 and the index now say so, and the index no longer calls the new `health-page.png` byte-identical |
| The root playbook calls the crate MIT where the leaf and the manifest say MIT and Apache-2.0 | Fixed: BOT-043's heading, its summary line and its index row in the root page now read MIT and Apache-2.0, matching `Cargo.toml:6` |
| The terminal index names `cd94e5bc204` for shot 108, whose blob there differs from the published picture | Fixed: the index says the capture came from the binary built at that commit and the picture from `render_wide.py` in this change's spec folder, and that the commit holding the index is the one to redraw from |

### Deep review round ten: 0 P0, 4 P1

| P1 finding | Outcome |
|------------|---------|
| Root BOT-065 counts 21 menu entries where its leaf counts 22 | Fixed: the root line reads `1 of 22`, matching the leaf, since the health key added one entry |
| The summary's file table still counts four component pictures where the change redraws nine (vibe-2) | Fixed: the files row names 8 changed and 1 new component picture |
| The packet still miscounts the pictures, in the summary row and in REQ-005 (pi-2) | Fixed: the same files row, and REQ-005 says the contact sheet holds every published picture, 163 when the phase began and 164 after the health page's picture |
| The theme scenario names the composer prompt `❯` as the mark on the operator's turn | Fixed: its four lines now name the accent bar `▎` that `bar_line` in `components/turn.rs:115` draws, and keep `❯` for the composer's prompt |

### Deep review round eleven: 0 P0, 3 P1, vibe lineages only

Both pi lineages stamped an iteration after their own process had ended, so the runner refused their output and this round counts only the two vibe lineages.

| P1 finding | Outcome |
|------------|---------|
| AC-003 certifies a validator run that predates the last two scenarios (vibe-2) | Fixed: the validator was rerun on the 167-scenario package and AC-003 records that run |
| AC-003 records a 165-scenario run where the package holds 167 (vibe-1) | Fixed by the same rerun |
| Round ten's table gives three outcomes for four P1 findings | Fixed: the row that merged the two picture-count findings is split, one row per finding |

### Deep review round twelve: 0 P0, 0 P1, coverage incomplete

The round reported 0 active P0 and 0 active P1 with 11 P2, but its coverage gate failed. Two lineages, vibe-2 and pi-2, stamped an iteration after their own process had ended and the runner refused the rest of their work, so three frontier questions were never reviewed: the chat comment, screens README and gallery option against the code; the bot-identity, theme, mono and unseen-mark scenarios against the drawn caption and composer frame; and the new BOT-190 and BOT-191 leaves against the health page, the focus reports and the bell. A round that skipped those does not close AC-006, so round thirteen reviews exactly those three questions.

### Deep review round thirteen: 0 P0, 2 P1, vibe lineages only

Both pi lineages failed with `salvage_miss`, so the round counted the two vibe lineages. The question on the BOT-190 and BOT-191 leaves stayed blocked; those two scenarios are being run live by external executors instead, which checks them against the screen directly.

| P1 finding | Outcome |
|------------|---------|
| BOT-172 Turn 2 expects the human facts line to end with `→ helper` at 140 columns | Fixed: `meta_line` (`components/turn.rs:85`) draws `<by> → <bot> · <age>` whenever the line fits, so at 140 columns it ends on the age. The leaf now quotes the whole line, and BOT-178 Turn 2, which made the same claim for `→ hal`, is fixed the same way |
| The theme scenario quotes a usage line without `[--nerd-font]` | Fixed: Turn 4 quotes the line `src/lib.rs:591` prints, with `[--nerd-font]` before `[--theme ...]`; no other doc quotes the old line |

### Deep review round fourteen: 0 P0, 11 P1 (six distinct), all seven lineages complete

Seven lineages ran: three `cli-mistral-vibe` on `deepseek-flash` and four `cli-opencode` on `opencode-go/deepseek-v4.1-flash` at max. All seven succeeded and none was refused. No pi lineage ran, because the DevPass credit is exhausted until 12/10 and pi answers with a provider `402`. The merged registry holds 0 P0, 11 P1 and 26 P2.

| P1 finding | Outcome |
|------------|---------|
| AC-003 certifies a 167-scenario validator run while the package holds 170 (ocgo-1, ocgo-2, ocgo-4, vibe-2) | Fixed: the validator was rerun and printed `PASS package=system-skilled-bots tier=FAIL_CLOSED scenarios=170 categories=19 operator=164 routing_gold_excluded=6 violations=0 warnings=0`, exit 0. AC-003 records that run |
| BOT-178's contract, Turn 1 and root cell still end the human facts line at `→ hal` (ocgo-1, ocgo-2, ocgo-3) | Fixed: round thirteen fixed Turn 2 alone. `meta_line` (`components/turn.rs:85`) draws `<by> → <bot> · <age>` whenever the line fits, as it does at 140 columns. The leaf's expected signals, its Turn 1 and the root BOT-178 cell now quote `<account> → hal · <age>`. A sweep of the playbook for a facts line that ends, or is said to end, on `→ <bot>` finds no other |
| The review scope leaves out the runner files REQ-006 names (ocgo-1) | Fixed: `review/fanout-review-scope.txt` now lists `lib/deep-loop/lineage-timestamp-window.ts`, `scripts/fanout-run.cjs`, `scripts/lib/cli-guards.cjs` and their three tests under `.skilled/skills/system-deep-loop/runtime/`, so the next round reviews them |
| The spec and its P0 checklist row say the screen is untouched while the tree adds three modules and about 1,800 lines of screen behaviour (ocgo-3) | Fixed as a clarification, not a widening: this phase's own `src/` diff is doc comments and the screens README. The other changes are the uncommitted build of the sibling phase `005-tellurion-picks`, which 005 owns and its four children verified, and the two phases are committed together. `spec.md` records this under Out of Scope and CHK-010 says the same |
| The conversations scenarios quote a working line the screen no longer draws (vibe-2) | Fixed: since `b179b35245d` (Esc stops a chat send and the line shows the run's step), `working_line::line` draws `<bot> · <step>… <seconds> · Esc to stop`, with the step `working` until the send reports one. All 61 `is working…` quotes across 17 playbook files now read `<bot> · working…`, with ` · Esc to stop` after the seconds where a quote holds them. The live-bot cross-reference now names the test's real string `hello · working… 3s · Esc to stop` |
| AC-006 says round fourteen ran eight lineages across vibe, pi and opencode, and the two configs name different fleets (vibe-3) | Fixed: AC-006 says seven lineages, three vibe and four opencode, with no pi. The runner took its fleet from `review/fanout-config.json`, which names those seven, as the attribution report's seven rows show. The `fanout` block in `review/deep-review-config.json` still names round eleven's two vibe and two pi lineages. That file is immutable under the loop's own file protection, so it stays as written |

### Deep review round fifteen: 0 P0, 4 P1, all seven lineages complete

The same seven lineages ran, three `cli-mistral-vibe` and four `cli-opencode`, and all seven succeeded. The merged registry holds 0 P0, 4 P1 and 21 P2, with the scope and coverage gates failed. The runner's recovery step closed two frontier questions as `exhausted` with the reason `stuck`: F-1-002 on the conversations scenarios (vibe-2) and F-1-006 on the BOT-190 to BOT-194 leaves (ocgo-3). Both areas passed live on external DeepSeek runs instead. The conversations run is `/private/tmp/claude-501/s/758746408281/scratchpad/ds/W1-report.md`, overall verdict PASS. The BOT-19x runs are `BOT-190-rerun-report.md`, `BOT-191-report.md`, `BOT-192-report.md`, `BOT-193-report.md` and `BOT-194-report.md` in the same folder, each PASS. BOT-190's first run failed two quoted lines and its rerun passed.

| P1 finding | Outcome |
|------------|---------|
| The task list reports the first review's P1 fixes as undone while the summary records all seven as fixed (vibe-3) | Fixed: T007 is checked with the round-one table as its evidence, and every other task and checklist row in `tasks.md` now matches this summary. The rows left open are the review that must come back clean, the criterion it closes, the semicolon rule and the root temp files, each with its reason |
| The crate's own design doc still tells a reader the composer grows to five rows (vibe-3) | Fixed: `design/chat-mockups.md` is the live chat design, a test fixture `tests/chat/support.rs` loads and `write-frames.sh` redraws from the code, so it was corrected rather than marked historical. It now says six rows, `COMPOSER_MAX_ROWS` in `src/style/metrics.rs:102`, in its frame grammar and in its composer paragraph. `rg -n -i "at most five\|five rows\|grows to five"` over the whole crate finds only the five-row draft test comment in `tests/panes/dl_15.rs:413`, which is correct |
| The crate's chat design doc still draws the pre-redesign message labels (vibe-3) | Fixed: the message table now gives each turn's text with its mark and the facts line under it, `▎` for the operator and `●` for a reply, from `src/style/sheet.rs:110-133` and `reply_mark` in `src/components/turn.rs`. The same pass fixed the doc's caption row, rounded composer frame, bot shown name, relative ages, line-counting scroll markers, state index and refused-send row. `write-frames.sh` exited 0 with no `still failing:` line and copied the doc to its packet source |
| The packet's closure criteria still name a second review and the original fleet (ocgo-1) | Fixed by a goal amendment in `goal.md`. The plan's own wording now names repeated rounds and the fleet each round ran on |

### Deep review round sixteen: 0 P0, 3 P1 (two distinct), one question unanswered

The same seven lineages ran after the 77 playbook lines that joined clauses with a semicolon were rewritten. Five lineages ended on their own. ocgo-2 and ocgo-3 wrote their review reports by 19:13 local time and then had no live process, but the runner kept reporting them as running for about an hour, so it was stopped by hand and `fanout-merge.cjs` merged all seven. The merged registry holds 0 P0, 3 P1 and 29 P2, with the scope and coverage gates failed. The runner's recovery step closed F-1-003, the root playbook and terminal-screen question, as `exhausted` with the reason `stuck` (vibe-3).

| P1 finding | Outcome |
|------------|---------|
| The review scope leaves out `design/chat-mockups.md`, the design doc the round's focus names (vibe-2, vibe-3) | Fixed: round seventeen's scope file and its first seed question name `.skilled/skills/system-skilled-bots/runtime/bots-tui/design/chat-mockups.md` |
| The round-eight row counts 164 pictures where three artifacts it cites say 168 (vibe-1) | Fixed: the row now says 164 was the count after round eight and that the retake raised the contact sheet and the terminal index to 168. A recount finds 116 desktop and 16 mobile terminal shots and 36 component pictures, 168 in all, and 168 `src=` entries in the contact sheet |

The unanswered F-1-003 was split for round seventeen into one question on the root playbook page and the rewritten lines, and one on the terminal-screen leaves. The retaken-index question was folded into the renderer and index question to keep eight seeds.

### Deep review round seventeen: 0 P0, 9 P1 (three distinct), all seven lineages complete

The same seven lineages ran and the runner exited 0 on its own. A finished lineage can sit for about half an hour as a zombie process before the runner reaps it, which is why round sixteen looked hung. The merged registry holds 0 P0, 9 P1 and 27 P2. Three frontier questions closed as `exhausted` on budget: F-1-001, F-1-003 and F-1-008.

| P1 finding | Outcome |
|------------|---------|
| The closure docs still put round sixteen in the future: AC-006, its note, T009, CHK-023 and the continuity blocks of the goal and this summary (seven findings: three from ocgo-2, two from ocgo-1 and one each from ocgo-3 and vibe-3) | Fixed: AC-006 lists rounds sixteen and seventeen, and every closure line now says the next round runs after the latest round's fixes rather than naming a round that has not run. The goal's continuity block moves from 10 to 90 percent |
| The mouse-click scenario quotes the composer prompt as the mark on a human turn (ocgo-1) | Fixed: `mouse-click-targets.md:251` now says the transcript gains `▎ again`, the bar `human_line` draws in front of the operator's words (`src/components/turn.rs:110-121`). `❯` stays on the composer rows of that leaf, where the code draws it |
| The world-line guard counts match neither side of the change (vibe-2) | Fixed: `git grep -c 'mktemp -d' cd94e5bc204` counts 161 lines in 157 leaves and `rg -c 'mktemp -d'` counts 166 in 162 in the tree, each followed by `test -n "$W"`. `spec.md` and both summary rows now give those counts and the commands behind them. ocgo-1 had ruled the old 160 a count from before phase 005, but the base commit itself holds 161 |

### Deep review round eighteen: 0 P0, 5 P1 (two distinct), all seven lineages complete

The same seven lineages ran and the runner exited 0. The merged registry holds 0 P0, 5 P1 and 47 P2. Four frontier questions closed as `exhausted` on budget: F-1-001, F-1-003, F-1-008 and F-2-004.

| P1 finding | Outcome |
|------------|---------|
| The round-seventeen record accounts for eight of its nine P1 findings (vibe-1, vibe-2, ocgo-1, ocgo-4, four findings) | Fixed: the closure-docs row counted six findings where there were seven, three from ocgo-2, two from ocgo-1 and one each from ocgo-3 and vibe-3. The row now says seven, and round seventeen reads three distinct P1s, not four, in its heading, AC-006 and CHK-023 |
| The round-fifteen row records the design doc's caption row and composer edge as fixed while both still leave out what the code draws (vibe-2) | Fixed: `chat-mockups.md`'s caption row now names the conversation title that `chat_title` puts between the bot and the count when the last list read gave one (`src/components/pane_title.rs:106-109`), and its composer-edge row names the bot icon `frame_edge` draws before the name under `--nerd-font` (`src/components/composer.rs:233-240`, the glyph rule in `src/style/look.rs:1330-1338`). `write-frames.sh` exited 0 with no `still failing:` line, 1663 tests passed, and it copied the doc to its packet twin, which is now identical |

### Deep review round nineteen: 0 P0, 2 P1, every frontier question answered

The same seven lineages ran and the runner exited 0. The merged registry holds 0 P0, 2 P1 and 28 P2, the merged verdict is `CONDITIONAL`, no required gate failed and every frontier question closed as answered.

| P1 finding | Outcome |
|------------|---------|
| The component index sends a reader to a commit that does not exist, so the 36 pictures cannot be redrawn as told (vibe-2) | Fixed: the index was written while the pictures sat ahead of the code they need, and it called the base commit "the head". The pictures and that code are committed together, so `components/index.md` now names `cd94e5bc204` as the base that cannot redraw them and says to check out the commit that adds these pictures or any later one. The round-eight row above keeps its own wording because it records what that round did |
| The review scope leaves out `emoji_shape.swift`, the helper `render_wide.py` runs to draw an emoji cluster (ocgo-2) | Fixed: the next round's scope file and its renderer question name `scratch/capture/emoji_shape.swift` |

### Deep review round twenty: 0 P0, 3 P1, one refuted

The same seven lineages ran and the runner exited 0. The merged registry holds 0 P0, 3 P1 and 31 P2, with the coverage gate failed: F-1-001, F-1-002 and F-1-008 closed as `exhausted` and F-1-003 was still open.

| P1 finding | Outcome |
|------------|---------|
| BOT-067's dark-theme quiet ink and its dark-against-system comparison do not match the sheet (ocgo-3) | Fixed: the leaf quoted colour 248 and `#a8a8a8` for dark against 244 and `#808080` for system, a palette `cd94e5bc204` already no longer drew. `DARK` is the system sheet as written (`src/style/sheet.rs:222`) with the soft grey quiet ink 145 and `#afafaf` (`src/style/sheet.rs:15`), so Turn 1 now quotes those values and says the dark frame is the one plain `pui` draws on a dark page or a terminal that reports no page. Turn 6, Turn 7 and failure triage 3 follow. The same stale claim, and a light band behind the operator's turn that no theme draws (`src/style/sheet.rs:79`), were fixed in `USER-GUIDE.md` and in the theme sentences of `skilled-bot-status/references/terminal-screen.md`. That file's Chat Pane section still drew the band until round twenty-one's fix |
| The composer frame guard and the layout's row budget disagree at 9 and 10 body rows with a tall draft, so the frame draws with no edges (vibe-3) | Refuted: the finding assumed `chat_draft_drawn_rows` caps at six rows alone, but it also caps at `1 + chat_window_rows_one_row - 3` (`src/layout/chat.rs:356-364`). A throwaway probe drew a 300-character draft at 8 to 18 rows and 24 to 80 columns through `draw_frame`: a body of 9 draws 2 draft rows and a body of 10 draws 3, and every framed composer drew both its top and bottom edge. The probe was removed and `tests/chat.rs` is back to its committed state |
| The goal's progress table still shows both workstreams in progress (vibe-2) | Fixed: both rows read Done with the record that shows it |

### Deep review round twenty-one: 0 P0, 5 P1 (two distinct), coverage gate failed

The same seven lineages ran. ocgo-3 and ocgo-4 wrote their review reports and then sat idle at 0% CPU for 58 and 81 minutes, so both were stopped with SIGKILL and the runner exited 2 with five lineages succeeded and two failed. `fanout-merge.cjs` merged all seven: 0 P0, 5 P1 and 28 P2, the merged verdict `FAIL` on the coverage gate alone, because F-1-001 and F-1-008 closed as `exhausted` on budget while every other question was answered.

| P1 finding | Outcome |
|------------|---------|
| The screen reference's Chat Pane section still describes the pre-redesign chat: turn marks, a band behind the operator's turn, exchange blocks on the raised pair, the old scroll strings and a composer of five rows between muted rules with the bot named at the right end, and the round-twenty row calls it fixed (ocgo-1 twice, ocgo-2, ocgo-3, four findings) | Fixed: `skilled-bot-status/references/terminal-screen.md` now gives the accent bar `▎` on every line of the operator's turn and `●` for a reply (`src/components/turn.rs:105-121`, `src/style/sheet.rs:110-133`), turns on the page with no band, fill or exchange block (`src/style/sheet.rs:79`), the line-counting `↑ <n> lines above · PgUp` marker and its short forms (`src/components/scroll_marker.rs:53-112`), the welcome block on the page (`src/components/welcome.rs:405-420`), and the rounded composer frame titled at its top edge, up to six draft rows (`COMPOSER_MAX_ROWS`, `src/style/metrics.rs:102`) with hidden-row counts on its edges and the status line under it (`src/components/composer.rs:177-345`). The round-twenty row now says its band fix reached only the theme sentences of that file |
| BOT-190's root cell moves the item id onto the park's exit line (ocgo-1) | Fixed: the leaf's turn 3 has the item id on the park's last line of output and `exit=5` on the line after it, so the root cell and the leaf's own summary line now say that. The playbook validator prints `PASS` with `violations=0` |

### Deep review round twenty-two: 0 P0, 4 P1 (two distinct)

The same seven lineages ran. ocgo-1, ocgo-2 and ocgo-3 wrote their review reports by 03:16 local time and then sat at 0% CPU, so they were stopped with SIGKILL at 03:45, after about 29 minutes idle. ocgo-4 ended on its own, and the runner exited 2 with four lineages succeeded and three failed. `fanout-merge.cjs` merged all seven: 0 P0, 4 P1 and 18 P2, merged verdict `CONDITIONAL` and no required gate failed. F-1-001, F-1-002 and F-1-008 closed as `exhausted` and vibe-1's two follow-up questions were still open.

| P1 finding | Outcome |
|------------|---------|
| The user guide's Chat walkthrough still teaches the pre-redesign pane, picker and composer (ocgo-1, ocgo-2, ocgo-4, three findings) | Fixed: `USER-GUIDE.md`'s frame paragraph now says the Chat pane draws no rule and puts its caption as plain text on its first row (`src/screens/body.rs:60-66`, `src/components/pane_frame.rs:317-329`, `src/screens/chat.rs:605-609`). Step 2 gives the caption `choose a bot` (`src/components/pane_title.rs:98-100`) and the `❯` focus mark on a marked bot or conversation row (`src/components/picker_row.rs:51-116`). Step 3 gives the rounded frame from 9 text rows, `❯ Enter to type` at rest, `Message <bot>` while typing, up to six draft rows and the bare one-row form, from `src/components/composer.rs:177-345` and `src/style/metrics.rs:95-102`. The `Ctrl+S` rows of the guide and of `terminal-screen.md` now name the top edge of the composer's frame, and `terminal-screen.md`'s caption sentence names the conversation title the caption carries when the last list read gave one |
| The runner's provider-text redactor misses the key shapes an auth refusal echoes, and the failure line this phase added quotes that text (vibe-1) | Fixed: `redactProviderText` now masks hyphenated `sk-`, `rk-` and `pk-` keys of sixteen characters or more that hold a digit, `sk_live_` and `sk_test_` keys and the token after `Bearer` (`scripts/fanout-run.cjs`, `PROVIDER_KEY_PATTERN` and `PROVIDER_BEARER_PATTERN`). The digit rule keeps a skill name such as `sk-create-manual-testing-playbook` readable in the logs. The new test in `tests/unit/fanout-budget-redact.vitest.ts` failed on the unchanged runner and passes after the fix, and the whole deep-loop suite passed 232 of 232 files and 4110 tests, the earlier 4109 and the new one, with `npm run typecheck` exit 0. Round twenty-three runs on the changed runner with external executors, so its lineage logs are the live run of the change |

Twelve of round twenty-two's P2 findings were fixed while round twenty-three ran. The runner's missing-artifact failure said `exited 0` for a pi lineage that exited 1, and now names the exit it saw: the new test in `tests/unit/fanout-run.vitest.ts` failed on the old message, and the deep-loop suite then passed 232 of 232 files and 4111 tests with `npm run typecheck` exit 0. The screen reference's glyph table now gives `●` for a reply and says the Chat pane draws no rule, and its health-page sentence names the calm words `calm_state_word` holds (`src/model.rs:485-487`). The `Ctrl+S` rows say `stash` stands while a draft is set aside, the guide's picker lists the checkout's bots when the status read names them (`src/state/chat.rs:255-280`), the failed-send leaf and its root cell call the framed composer's input row an input row and not a bare row, the root availability line no longer sends BOT-193 and BOT-194 to `cargo`, `pane_frame.rs` names the shown name on the frame's top edge, the spec and this summary list the docs the rounds changed, and the three packet docs give one completion figure. The feature-catalog cross-reference still lacks BOT-059 to BOT-090, a gap the base commit already had, and the remaining P2s are citation details.

### Deep review round twenty-three: 0 P0, 2 P1, one refuted

The same seven lineages ran on the changed runner. ocgo-2 and ocgo-3 wrote their review reports by 04:47 local time and sat at 0% CPU, so they were stopped with SIGKILL at 05:19, after 30 minutes idle. The runner exited 2 with five lineages succeeded and two failed. `fanout-merge.cjs` merged all seven: 0 P0, 2 P1 and 24 P2, the merged verdict `FAIL` on the scope gate. The live run of the widened redactor masked the fake keys of the new redaction test wherever a lineage echoed that test file into its log, and masked no skill name.

| P1 finding | Outcome |
|------------|---------|
| The screen reference's colour table still gives the operator's turn a band and an opening `❯` (vibe-3) | Fixed: the row now gives the accent bar `▎` in light blue, 153 and `#afd7ff`, with the words in the terminal's own foreground (`turn_bar` in `src/style/sheet.rs:83`). The same table still carried the palette before the Claude Code colours, so the quiet ink now reads 145 and `#afafaf`, a run that waits on an answer 174 and `#d78787`, and a run in progress light blue, 153 and `#afd7ff` (`src/style/sheet.rs:10-26`). The surface paragraph no longer names an operator's turn band |
| The two live-model pages build a world but leave HOME outside it (vibe-2) | Refuted in substance: both pages say in their scratch-state note why HOME stays the operator's own, because the real `pi` CLI reads its llmgateway login from it, and their state root and skill tree keep every bots write inside the world. The root page's isolation line now names BOT-087 and BOT-088 as that exception, and BOT-088 no longer makes the `$W/acct` folder it never used |

Seven of round twenty-three's P2 findings were fixed while round twenty-four ran. The redactor now masks a hyphenated key whose body holds a capital and no digit, and a bearer token of eight characters or more, while an all-lowercase skill name stays readable: the two new cases failed on the earlier patterns and pass now, and the deep-loop suite passed 232 of 232 files and 4111 tests with `npm run typecheck` exit 0. The design doc's box-free sentence now cites `src/screens/body.rs:60-66` and `src/components/pane_frame.rs:317-329` as well, its empty-reply row says the mark keeps the reply's own ink, and `write-frames.sh` exited 0 with no `still failing:` line. The bots-column triage names the compact column from 107 columns, the scroll page quotes the whole working caption with the conversation's title, the round-twenty-two row cites the code that leaves the Chat pane unruled, and the packet's continuity blocks carry this session's time.

### Deep review round twenty-four: 0 P0, 3 P1, all from one lineage

The same seven lineages ran. ocgo-2 and ocgo-3 wrote their review reports by 06:08 local time and sat at 0% CPU, so they were stopped with SIGKILL at 06:45. The runner exited 2 with five lineages succeeded and two failed. `fanout-merge.cjs` merged all seven: 0 P0, 3 P1 and 24 P2, merged verdict `CONDITIONAL`, no required gate failed, and every frontier question answered except F-1-001, which closed as `exhausted`. Six lineages reported no P0 or P1.

| P1 finding | Outcome |
|------------|---------|
| The user guide still gives the send-in-flight caption a `sending… <t>` label (ocgo-1) | Fixed: the guide now says the caption ends with `· working` (`src/components/pane_title.rs:121-123`) and the transcript ends with the working line `<bot> · working… <t> · Esc to stop`. The same pass found `Enter send again` in the guide and the crate README, and both now read `Enter sends it again`, the label `notice_key_label` gives (`src/state/chat.rs:490-496`) |
| The screen reference drops the Chat caption at the composer's nine-row threshold (ocgo-1) | Fixed: the caption stands on the pane's first row in every pane three rows tall or more (`RULED_FROM_ROWS`, `src/layout/pane.rs:28`, used at `src/components/pane_frame.rs:320`), the short bodies with the bare composer included, as the test at `src/screens/chat.rs:1177-1198` holds, and the transcript starts on the row under it |
| The review scope leaves out two changed files the packet names (ocgo-1) | Fixed: the next round's scope file adds `runtime/bots-tui/README.md` and `tests/unit/fanout-budget-redact.vitest.ts` |

### Deep review round twenty-five: 0 P0, 0 P1, scope gate failed

The same seven lineages ran, all seven succeeded and none was stopped by hand. The runner exited 0. `fanout-merge.cjs` merged all seven: 0 P0, 0 P1 and 34 P2, merged verdict `FAIL` on the scope gate. Three of the eight frontier questions were not fully reviewed. F-1-003, the root playbook page and the rewritten lines, was still `open`, and five of the nine passes of vibe-3, the lineage that held it, were marked unexamined because its model stamped them later than the gateway committed them. F-1-007, the BOT-190 to BOT-194 leaves, closed as `exhausted` with the reason `stuck`, and F-1-008, the runner fix, closed as `exhausted` on budget. The merge also marked ocgo-1, ocgo-4 and vibe-1 untrusted for some unexamined passes. Round twelve, also 0 P0 and 0 P1 with questions unreviewed, did not close AC-006, so on the operator's answer (Q191 in the parent's decision record) round twenty-five did not either, and a narrow round twenty-six reviewed only those three questions.

### Deep review round twenty-six: 0 P0, 3 P1, narrow

The round split round twenty-five's three uncovered questions into seven seeds, one for each lineage: BOT-190 to BOT-192, BOT-193 and BOT-194, the runner fix, the root page's conversations section, its terminal-screen section, its other sections and the rewritten lines. vibe-1, vibe-2 and vibe-3 ended on their own. ocgo-1, ocgo-2 and ocgo-3 wrote their reports by 11:28 local time and then sat at 0% CPU for 30 to 50 minutes, so they were stopped with SIGKILL at 11:58, and ocgo-4 was stopped at 12:06 after its terminal gates and synthesis rows. The runner exited 2 with three lineages succeeded and four failed. `fanout-merge.cjs` merged all seven: 0 P0, 3 P1 and 1 P2, merged verdict `CONDITIONAL` and no required gate failed. Six questions closed as answered, BOT-193 and BOT-194 among them, and F-1-005, the root page's terminal-screen section, as `exhausted`, although ocgo-2 reviewed it far enough to find the BOT-193 and BOT-194 cells below. vibe-2, ocgo-1, ocgo-3 and ocgo-4 reported nothing. The four stopped lineages count as untrusted because the runner failed them, and vibe-3 because its model stamped all seven of its passes later than the gateway committed them.

| P1 finding | Outcome |
|------------|---------|
| A lowercase `bearer` scheme escapes the token mask (vibe-3) | Fixed: `PROVIDER_BEARER_PATTERN` in `scripts/fanout-run.cjs` now matches the scheme in any case, since HTTP auth schemes are case-insensitive, and keeps the scheme word the provider wrote. The new test in `tests/unit/fanout-budget-redact.vitest.ts` failed on the unchanged runner and passes after the fix, and the deep-loop suite passed 232 of 232 files and 4112 tests with `npm run typecheck` exit 0 |
| The late-row guard cannot fire for a gateway-timed row, because the runner passes the instant of the check as the window end (vibe-1) | Fixed in the record, code change declined: the finding is true, and the base commit `cd94e5bc204` passed the same instant, so the runner never gave the protection the docs claimed. Ending the window at the tracked process's exit, the fix the lineage proposed, would fail a lineage whose CLI hands off to a child that keeps writing, a case the pool keeps open on purpose (`scripts/fanout-pool.cjs`, the post-exit grace). REQ-006, AC-007, the runner fix paragraph above and the comment above the `checkLineageCompletion` call now say what the code guarantees, and the goal log records the correction |
| The root BOT-193 and BOT-194 expected signals drop backticked details their leaves require (ocgo-2) | Fixed: both root cells now carry their leaves' lines word for word, the menu help texts and the failure question included. A line-by-line check finds all five new root cells, BOT-190 to BOT-194, identical to their leaves, and the playbook validator prints `PASS` with `violations=0` |

The round's one P2 (vibe-1) says the key mask also hides a hyphenated `sk-` name that holds a digit, such as a spec folder name in a failure message. It is deferred: no verdict, severity or retry decision reads the masked text, every skill folder name has no digit and stays readable, and a narrower pattern would risk letting a real key through.

### Deep review round twenty-seven: 0 P0, 11 P1, narrow

The round reviewed only round twenty-six's fixes and the question it left open, on the same seven lineages, from 12:15 to 16:22 local time. All seven succeeded and the runner exited 0. `fanout-merge.cjs` merged all seven: 0 P0, 11 P1 and 0 P2, merged verdict `FAIL` with the coverage and scope gates failed. ocgo-1 counts as untrusted with passes 4 to 9 unexamined, and F-1-004, the root BOT-190 to BOT-192 cells it held, is the one frontier question no trusted lineage covered. Several of the reviewed docs were edited at 12:45 and 13:19, while the round ran, so some findings name text that had already changed. The 11 P1 come to six defects. Under the documentation drift rule (`sk-code-review` `review-core.md` §2) the five findings about the round-history records are descriptive drift, which round twenty-eight rates P2 (Q192 in the parent's decision record), and each was checked against the archived registries anyway.

| P1 finding | Outcome |
|------------|---------|
| AC-006's closure sentence asks for every finding fixed or refuted, but round twenty-six's P2 has no fix (vibe-1) | Fixed during the round: AC-006 and its closing note now ask for each P0 and P1 finding, and the round-twenty-six section records the P2 as deferred with its reason |
| AC-007's Then clause and Verification cell miss the two-minute tolerance (ocgo-2) | Fixed during the round: the Then clause fails only a row more than the two-minute tolerance after the process ended, and the Verification cell names the test that holds that boundary, a row 4 s past the end passing and one past the tolerance failing |
| REQ-006 and this summary's fix paragraph say any row past the window end fails, while the check adds two minutes first (ocgo-3, ocgo-4) | Fixed: both now fail only a row committed more than the two-minute tolerance past the window end, as `latestAllowedMs` does (`lib/deep-loop/lineage-timestamp-window.ts:334`) |
| The runner comment states the late-row guarantee without its tolerance (vibe-2) | Fixed during the round: the comment above the `checkLineageCompletion` call names the two-minute tolerance (`scripts/fanout-run.cjs:6385`) |
| The goal's closure criterion and D5 would accept round twenty-five's 0/0 although its scope gate failed (ocgo-4) | Fixed: the goal is amended so a round closes the phase only with 0 active P0, 0 active P1 and no required gate failed, the ground Q191 refused round twenty-five on |
| The round-twenty-five and round-twenty-six sections and Q191 misstate how many of vibe-3's passes were flagged (vibe-3, ocgo-2) | Fixed during the round, checked against the archives: round twenty-five flagged passes 1 to 5 of vibe-3's nine and round twenty-six all seven of its seven, as both sections and Q191 now say |
| The round-twenty-six section names the wrong frontier questions as exhausted (ocgo-3, vibe-2, vibe-3) | Fixed during the round, checked against the archive: F-1-005, the root page's terminal-screen section other than BOT-190 to BOT-194, is the round's one exhausted question and the other six were answered, as the section now says |

### Deep review round twenty-eight: 0 P0, 8 P1, the last round

Round twenty-eight ran through `/deep:review` with `--restart` as generation 28, the first generation of a bounded re-review chain, on the same seven lineages, from 19:29 to 21:00 local time, 48 iterations in all. All seven succeeded and the runner exited 0. `fanout-merge.cjs` merged them: 0 P0, 8 P1 and 0 P2, merged verdict `FAIL` with the coverage and evidence gates failed (evidence in vibe-1 and vibe-2 on uncited findings, coverage in vibe-2). F-1-003 and F-1-004, the root BOT-190 to BOT-194 cells, closed as `exhausted` with the reason `stuck`, and ocgo-2 and ocgo-3 count as untrusted for unexamined passes. Under Q192 this was the last round, so its findings went to the operator, who chose to fix them and merge with AC-006 still `Unmet`.

| P1 finding | Outcome |
|------------|---------|
| AC-006's Then clause and the closing note close the phase on 0 active P0 and 0 active P1 alone, without the no-failed-gate condition goal D5 and Q191 require (six lineages) | Fixed: both now ask for 0 active P0 and 0 active P1 with no required gate failed, and T009 and CHK-023 say the same |
| `plan.md`'s Definition of Done and its review row state the same rule without the gate half (ocgo-3, vibe-3) | Fixed: both now add no failed required gate |

### Terminal screenshots retaken

The 128 published terminal shots had been taken at `cd94e5bc204`, and only shot 108 was redrawn since. Uncommitted work then changed what the screen draws: a working row's age, the bots column's working age and `Needs a look`, the `Alt+S health` key, the menu's `answer <bot>: <question>` entries, `a ask` on a failed run and the health page. So the whole set was retaken on 2026-12-08 in one run, 15:38 to 15:41 UTC, from one release binary built from the working tree, and drawn with `render_wide.py`. All 132 shots captured with none failed, the coverage report found a face for every character (0 missing), and 122 of the 128 older pictures changed. Shot 56 now opens the help panel from the input at rest, so it lists `Alt+S health`. Four shots are new: 114 the health page with held bots, 115 the menu's `answer` entries, 116 the `a ask` footer on a failed run and 117 the composer holding the failure draft after `a`. The terminal index and the contact sheet count 132 frames and 168 pictures in all.
### Fan-out runner fix, added on the operator's 2026-12-08 choice

Rounds eleven to thirteen lost lineages to two runner defects, not to anything the reviews found. Paths are under `.skilled/skills/system-deep-loop/runtime/`.

**Why a finished lineage was failed as stamped after completion (rounds eleven and twelve).** The gateway times every iteration row with its own clock and keeps the model's stamp beside it as `claimedTimestamp` (`lib/legacy-projections/deep-review-state-contract.ts:293-300`). The completion check then judged that claim, not the commit time, against the end of the process (`lib/deep-loop/lineage-timestamp-window.ts:324` before this fix). It was set that way so a fabricated stamp could not pass unseen. DeepSeek Flash writes round guesses five to ten minutes apart as its stamps, so its claims run ahead of the clock. Round eleven's pi-1 claimed `11:58:00Z` for a row the gateway committed at `11:45:04.489Z`, in an attempt that ended at `11:53:01.344Z`. All four refused lineages (pi-1 and pi-2 in round eleven, vibe-2 and pi-2 in round twelve) committed every row inside their attempt and wrote their terminal stop row in order. The model's guess decided completion, and the verdict is fatal, so nothing was retried.

**Fix.** The completion check judges a gateway-timed row on its commit time (`writtenStamp`, `lib/deep-loop/lineage-timestamp-window.ts:78-83`, used at line 337). The claim no longer decides completion. The timestamp-window check still judges the claim and still reports each claim past the window as a `timestamp_anomaly` warning, so a fabricated stamp stays visible. Given a window end, a row committed more than the two-minute tolerance past it still fails (`lib/deep-loop/lineage-timestamp-window.ts:334`), even when the claim beside it sits inside the window, a case the old check let pass. The runner passes the instant of the check as that end (`scripts/fanout-run.cjs`, the `checkLineageCompletion` call), so in a live run a row the gateway committed is never late, and only a row stamped more than the two-minute tolerance past the check fails this way. The stale-terminal check, the file-order check, the zone rule and the message that shows claim and commit side by side are unchanged. The one test that pinned the old reading, a claim past the end beside a commit inside it, is replaced by the real replays.

**Why both pi lineages failed as `salvage_miss` (round thirteen).** All twelve pi attempts printed the same stderr: `402: {"message":"Dev Plan credit limit reached. ...","code":"billing_error"}`. The DevPass plan ran out at about 12:49. pi-1 had committed iteration 1 at `12:49:00Z` just before, and pi-2 never got a row in. The runner reads a provider refusal only when the exit status is a failure (`scripts/fanout-run.cjs:6104-6123`), and pi's exit status is deliberately not trusted, so pi's stderr was never read. The lineage then failed on its missing `review-report.md`. That branch sets `salvage.failed` to at least 1, and the classifier maps that to `salvage_miss`, which retries (`scripts/lib/cli-guards.cjs:318-332`). The quota patterns also had no wording for a credit limit (`scripts/lib/cli-guards.cjs:255`). Each lineage was retried five times into the same refusal, about 35 minutes, and the last label hid the cause. No work was lost: pi-1's iteration 1 and its state row are still on disk after all six attempts.

**Fix.** The missing-artifact branch reads stderr for a provider refusal and fails the lineage as `quota`, which is fatal and quotes the provider's words (`scripts/fanout-run.cjs:6154-6176`). Stdout is left out, because on a clean exit it is the model's own text. `credit` joins the usage and rate limit pattern (`scripts/lib/cli-guards.cjs:255`).

| Check | Result |
|-------|--------|
| The eight new tests on the unchanged runner | 7 failed and 1 passed. The four real lineages fail with `stamped_after_completion`, the late-commit replay fails on the wrong row (iteration 2's claim), the credit stderr returns no cause, and the pi stub fails as `salvage_miss`. The one pass is the anomaly test, which pins behaviour kept on purpose |
| The same tests after the fix | 8 passed |
| Whole deep-loop runtime suite | `npm test` exit 0, 232 of 232 files and 4109 tests passed, 11 skipped, 0 failed |
| `npm run typecheck` | Exit 0 |

<!-- /ANCHOR:verification -->

---

<!-- ANCHOR:limitations -->
## Known Limitations

1. **Devin did no review.** Its weekly quota ran out before its first iteration, so rounds ran on vibe and pi through round thirteen and on vibe and opencode from round fourteen.
2. **Lineages stamp future times.** Some pi and vibe lineages wrote iteration times later than their own end, so the runner marked them failed in rounds eleven and twelve. The runner fix above stops that from failing a lineage. The models still write those stamps, and the runner still reports them as timestamp anomalies.
3. **Some playbook citations are old.** Line numbers cited for `markdown.rs` and `pane_title.rs` in the touched scenarios were not rechecked.
<!-- /ANCHOR:limitations -->

---
