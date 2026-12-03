---
title: "Feature Specification: Phase 1: key-map-delta"
description: "Writes the key-map delta for the 16 key-changing rows of the terminal UX research, names the approved rulings it reverses and stops at the operator's approval, so no key-changing child of phase 20 opens on a key the operator has not seen."
trigger_phrases:
  - "key map delta"
  - "phase 20 key map delta"
  - "terminal key map approval"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: Phase 1: key-map-delta

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P1 |
| **Status** | In Progress |
| **Created** | 2026-12-02 |
| **Branch** | `system-skilled-bots` |
| **Parent Spec** | ../spec.md |
| **Parent Packet** | `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build` |
| **Phase** | 1 of 10 |
| **Predecessor** | None in 020. The parent's predecessor is `019-performance-audit` |
| **Successor** | `002-status-signals` |
| **Handoff Criteria** | Every acceptance row reads `Met`, or `Waived` against a decision record, the last line of `design/key-map.md` reads `\| **Approved** \| Met \|` with the operator's answer recorded as a Q row, `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict` prints `RESULT: PASSED` and this child has merged into `system-skilled-bots`. |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 20.1** of the OpenBot parity build: the first of ten children of phase 20, and the only one that builds no product file.

**Scope Boundary**: It writes `design/key-map.md`, `design/approval-question.md`, `evidence/review.md`, `decision-record.md` and this folder's docs. It changes no product file, so no crate source file, no crate test, no CLI file and no skill doc moves.

**Dependencies**:
- D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged, so no file is shared with a unit in flight.
- The approved map of `016-improvement-research/004-claude-code-ui-parity/design/key-map.md`, which the delta is written against and which stays as it is and stays approved.
- No crate order applies, because this child writes no product file.

**Deliverables**:
- `design/key-map.md`, holding the key table, the reversed rulings, the clash check, the phone table, the label priority, the first-reply decision and the approval record.
- `design/approval-question.md`, holding the per-row approval question the coordinator asks, in at most four questions.
- `decision-record.md`, holding ADR-001 to ADR-006, the decisions taken when the design was written and revised.
- `evidence/review.md`, holding the Fable 5.2 medium review rows of the delta.
- The operator's answer as a new Q row in `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`.
- This folder's docs.
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement
The 016.006 research ranked 16 rows that change or add a key, and the key map the screen follows today is an approved contract of 84 rows that binds none of them. A key-changing child that opened on its own would bind a key the operator never approved, and the approved map of 016.004 would stop being the one record of what the screen binds.

### Purpose
Write the delta the operator approves, so every key-changing child of phase 20 binds only keys the operator has seen and approved.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Captured on 2026-12-02 at `31e19203852`, from the repository root, with `P=specs/system-skilled-bots/003-openbot-parity-build`, `N=$P/020-terminal-ux-build` and `CR=.skilled/crates/bots-tui`.

```text
$ ls $N/001-key-map-delta/design/key-map.md
ls: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md: No such file or directory
(exit 1)
$ rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md
1
```

No delta exists yet, so no key-changing child can open. The approved map of 016.004 reads `| **Approved** | Met |` and stays as it is.
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope
- Write `design/key-map.md` as a delta against the approved map of 016.004, with the frontmatter that map carries and a short intro saying it is a delta.
- Write the key table with one line per changed or new key, each with its context, its action and label and the row behind it.
- Name the section 6 rulings of the approved map that the delta reverses, and the cases where a key keeps one meaning per context.
- Write the clash check: each new key against the 84 rows of the approved map in the same context.
- Write the approval record, with an empty `Struck rows:` line and `| **Approved** | Pending |` as its last line until the operator approves.
- Write the phone table: each action a phone user needs in the Orca mobile app, the bytes its key rail sends and the taps it costs today and after the delta.
- Write the label priority at 46, 100 and 140 columns.
- Decide the first-reply choice with its cost and its effect on the first `Enter` and the first `↓`.
- Write `design/approval-question.md`: the rows grouped into at most four questions, each with two to four options, `Approve` and `Strike` among them.
- Stop at the operator's approval handoff, so no key-changing child opens before it.

### Notes from 020.009

Named for this delta by `../009-visual-redesign/design/visual-spec.md` section 11.3, so a phone in the Orca mobile app reaches each action in fewer taps. Each is a key change this delta decides, not a 020.009 row:

- A tab switch on `Tab` and `Shift+Tab` (or `→` and `←`) in the list contexts, so it is `More` and one key on the phone's key rail. `Tab` is free in the key map today.
- Label priority at 46 columns: `Enter open` and `Enter type` are dropped before `[ ] cycle`, and `n deny` and `y approve once` are dropped while `t type` stays.
- A guard so that a drag on the screen in the composer, which sends arrows, does not walk the message history.
- Whether a prompt opens on its first reply, as Claude Code's list does, which changes what a first `Enter` and the first `↓` do.
- OX-13 of `../009-visual-redesign/research/research.md`: fewer footer labels at once.

Already made, a note and not a delta row: the approve guard the operator folded into 020.009's VR-10 (Q082). `y` approves only when the approval panel shows the ask, and the key stays `y`.

The delta writes the five items as PH-01 to PH-05. PH-04 is decided with no key change, in section 6 of `design/key-map.md`. The operator's requirement of 2026-12-02 binds them, verbatim: "Our app should also work seamlessly when opened as terminal in orca mobile app".

### Key rows

The 16 key-changing rows of research.md section 7 and the five phone items, one line per changed or new key. The delta lists these keys and no others. Section 1 of `design/key-map.md` adds the key each one replaces and the full labels.

| Key | Context | Action and label | Row |
|-----|---------|------------------|-----|
| `Ctrl+A`, `Ctrl+E` | `chat` typing, `overlay` typing | Move to the line start and the line end | TX-02 |
| `Ctrl+W` | `chat` typing, `overlay` typing | Delete the word before the caret | TX-02 |
| `Ctrl+K` | `chat` typing, `overlay` typing | Delete to the line end | TX-02 |
| `Ctrl+Y` | `chat` typing, `overlay` typing | Put back the text the last `Ctrl+K` or `Ctrl+W` removed | TX-02 |
| `Alt+B`, `Alt+F` | `chat` typing, `overlay` typing | Move by word, where the terminal sends Option as Meta | TX-02 |
| `Alt+D` | `chat` typing, `overlay` typing | Delete the word after the caret, under the same setting | TX-02 |
| `d` | `list`, below 120 columns | Open the selected row's detail over the body. From 120 columns the side column already draws it | TX-03 |
| `d` | `main` on the Chat tab | Open the chat fields as a docked panel at every width (PD-6) | TX-03 |
| `d`, `Esc` | `detail`, a new context | Close the detail view | TX-03 |
| `Ctrl+R` | `chat` typing | Open a reverse search over the seeded in-memory history | TX-05 |
| Typed text, `Backspace`, `Ctrl+R`, `Enter`, `Esc` | the history search line | Narrow to the newest line holding the text, remove the last typed character, step to older matches, put the match in the draft, restore the draft | TX-05 |
| `Enter` | `chat` typing while a send is out | Hold the draft as one queued line to the same bot and conversation | TX-06 |
| `Shift+Enter`, `Alt+Enter` | `chat` typing | Add a line feed where the terminal reports the modifier. Elsewhere both still send the draft | TX-11 |
| A backslash then `Enter` | `chat` typing | Add a line feed in every terminal | TX-11 |
| `Home`, `End` | `main` on the Chat tab | Jump to the first message and to the newest | TX-12 |
| `Ctrl+S` | `chat` typing | Move the draft to the stash, restore it or swap the two | TX-13 |
| `Ctrl+G` | `chat` typing | Edit the draft in `VISUAL` or else `EDITOR` | TX-15 |
| `Ctrl+F` | `main` on the Chat tab | Open a transcript search line | TX-16 |
| Typed text, `Backspace`, `Enter`, `Esc` | the transcript search line, typing | Narrow and highlight the matches, remove the last typed character, jump to the nearest match and leave typing, close and restore the scroll | TX-16 |
| `n`, `N`, `Esc` | the transcript search results, after Enter | Next match, previous match, close and restore the scroll | TX-16 |
| `Alt+T` | `main` | Open a theme list that previews each theme as the cursor moves | TX-17 |
| `Up`, `Down`, `Enter`, `Esc` | the theme list | Move the cursor and preview that theme, keep the previewed theme, or restore the theme the screen opened with | TX-17 |
| `Ctrl+O` | `main` on the Chat tab | Open a full-screen read-only view of the whole transcript | TX-18 |
| `Up`, `Down`, `PgUp`, `PgDn`, `Home`, `End`, `Esc`, `Ctrl+O` | the transcript viewer | Scroll, and close and restore the Chat scroll | TX-18 |
| `Alt+H` | `main` on the Chat tab | Toggle code highlighting off and on | TX-19 |
| `Esc` | `main`, `inbox` after a drill | Return to the tab and row the drill left | TX-24 |
| Wheel, click | under `--mouse` | Scroll lists, the transcript and panels one step, and select a tab or a row | TX-26 |
| `Backspace` | `chat` typing, caret just after a paste chip | Remove the whole chip | TX-27 |
| `@` | `chat` typing, at a word start | Open a file list that narrows as the operator types | TX-28 |
| `Up`, `Down`, `Enter`, `Esc` | the file list | Move the highlight, insert the highlighted relative path as draft text, or close the list | TX-28 |
| `Tab`, `Shift+Tab` | `main`, `inbox` | Select the next tab and the previous tab, wrapping | PH-01 |
| `Enter`, `y`, `n` and the movement labels | every context | Same actions, with their labels in the new tiers 2 and 5 | PH-02 |
| `Up`, `Down`, a typed draft | `chat` typing | The draft guard: walk the history only in an empty composer or an unedited recalled line, and with a typed draft move the caret between draft rows only | PH-03 |
| `[`, `]`, `PgUp`, `PgDn`, `Ctrl+C` | `main`, `inbox`, `list` | Same actions, with `[ ] cycle`, `PgUp/PgDn page` and `Ctrl+C exit` listed in help only (OX-13) | PH-05 |

### Decisions

| D | Decision |
|---|---|
| D1 | It writes the delta for the 16 key-changing rows of research.md section 7 and the five phone items 020.009 named for it (PH-01 to PH-05), and nothing else, and opens only on the waits of section 5 of the design sheet, which is D2 of the phase |
| D2 | It adds no key to the product. A key-changing child binds only the keys `001-key-map-delta/design/key-map.md` lists for its rows, and only after its last line reads `\| **Approved** \| Met \|` |
| D3 | Crate order: one crate unit at a time: 019.003, then 020.010 cut 1, then the 020.009 build, then 020.002 to 020.007, then 020.010 cut 2 (Q084, Q085). This child writes no crate file, so the order binds it only as a wait |
| D4 | Vibe `deepseek-flash` workers, at most 4 at once, one change per brief, never two on one file. Fallback cli-pi `llmgateway/deepseek-v4.1-flash-1017 --thinking max`, then cli-devin |
| D5 | One Fable 5.2 medium review of the delta before the approval handoff and a narrow Fable re-review per fix commit. No Opus stand-in: a Fable usage limit stops the review and is reported |
| D6 | Each changed behaviour has a pty or snapshot test in `$CR/tests/` named `tx_NN_`, the crate gate stays green through `suite-lock.sh`, no new dependency enters `Cargo.toml`, and the playbook stays at 58 scenarios. This child changes no behaviour, so it adds no test and leaves the gate it found |
| D7 | No change lets a bot start, queue, schedule or answer another bot, and none reopens the build goal's D1 to D6. No Anthropic branding, logo or wording |

### Out of Scope
- Every product file, because this child changes none: `.skilled/crates/bots-tui/src/app.rs`, `src/lib.rs`, `src/event.rs`, `src/theme.rs`, `src/state.rs`, `src/keys.rs`, `src/data.rs`, `src/terminal.rs`, `src/view/panes.rs`, `src/view/footer.rs`, `src/view/mod.rs`, `src/view/tabs.rs`, `src/view/overlay.rs` and `Cargo.toml`.
- The five crate modules the later children create: `.skilled/crates/bots-tui/src/notify_osc.rs`, `src/paste_burst.rs`, `src/external_editor.rs`, `src/view/markdown.rs` and `src/view/highlight.rs`.
- The crate tests: `.skilled/crates/bots-tui/tests/end_to_end.rs`, `tests/panes.rs`, `tests/chat.rs`, `tests/answer_flow.rs`, `tests/pty_smoke.rs` and `tests/render_keys.rs`.
- The crate docs and frames: `.skilled/crates/bots-tui/README.md`, `design/mockups.md` and `design/chat-mockups.md`, and the two packet copies `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md` and `specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md`.
- The CLI and the skill docs: `.skilled/bin/bots.cjs`, `.skilled/skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md`, `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `.skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md`, `.skilled/skills/system-skilled-bots/ARCHITECTURE.md` and `.skilled/skills/system-skilled-bots/assets/architecture-map.html`.
- The manual testing playbook under `.skilled/skills/system-skilled-bots/manual-testing-playbook/`, whose scenario count stays 58.
- The 019 harness case table `specs/system-skilled-bots/003-openbot-parity-build/019-performance-audit/001-measure-and-audit/scratch/harness/cases.json`.
- Any key the 16 rows do not name, because the delta lists only the keys those rows change or add.
- Any row of research.md's Rejected table, because AUTO-DECISION 2 builds only the 28 rows the review passed.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/key-map.md` | Create | The delta: the key table, the reversed rulings, the clash check and the approval record |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/design/approval-question.md` | Create | The per-row approval question the coordinator asks |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/decision-record.md` | Create | ADR-001 to ADR-006, the design-stage decisions |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/evidence/review.md` | Create | The Fable 5.2 medium review rows of the delta |
| `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/001-key-map-delta/spec.md`, `plan.md`, `tasks.md`, `acceptance-criteria.md`, `goal.md` and `implementation-summary.md` | Modify | This folder's own docs, filled as the child runs |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one. validate.sh does not link ids between files.

### P0 - Blockers (MUST complete)

| ID | Requirement | Acceptance check |
|----|-------------|------------------|
| REQ-001 | The delta names exactly the 16 key-changing rows: TX-02, TX-03, TX-05, TX-06, TX-11, TX-12, TX-13, TX-15, TX-16, TX-17, TX-18, TX-19, TX-24, TX-26, TX-27 and TX-28. | The sorted unique row ids of the delta print those 16 ids in order (C1) |
| REQ-002 | Every key a key-changing row's Target names has a line in the key table, and that line names the key's context, its action and label and the row behind it. | Checked by hand at the review, and by the Fable review of REQ-005 |
| REQ-003 | The eight rulings and rows of the approved map that the delta reverses are listed: `Esc` in `main` and `inbox` (TX-03, TX-24), `Tab` and `Shift+Tab` (PH-01), `Shift+Enter` (TX-11), `Ctrl+R` (TX-05), the mouse (TX-26), the printable-key rule of line 171 of the approved map, that every printable key is text in a typed line, which the delta reverses for `@` at a word start (TX-28) and a backslash before `Enter` (TX-11), the footer lines and priority rule (PH-02, PH-05) and `Up` and `Down` on the first and last draft row with a typed draft (PH-03). The five one-meaning cases are listed too: TX-06 `Enter` during a send, TX-27 `Backspace` after a chip, PH-03 `Up` and `Down` by the draft state, PD-6 for `Esc` and TX-16 `n` and `N`. | Checked by hand at the review, and by the Fable review of REQ-005 |
| REQ-004 | The clash check is written: each new key against the 84 rows of the approved map in the same context, and a clash is listed for the operator and never resolved by the writer. | Checked by hand at the review, and by the Fable review of REQ-005 |
| REQ-005 | A Fable 5.2 medium review of the delta records a pass and no open fail. | The review rows of `evidence/review.md` hold a `fable` and `medium` row reading `pass` and no row reading `fail` (C5) |
| REQ-006 | The operator approves through AskUserQuestion, asked by the coordinator, and the answer is recorded as a new Q row in `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md` and in the approval record, and only then does the last line read `\| **Approved** \| Met \|`. Until then the last line reads `\| **Approved** \| Pending \|` and the `Struck rows:` line is empty. The operator approves the delta row by row. A row the operator strikes is removed from the delta and listed on the approval record's `Struck rows:` line, and it does not build: its child skips it, closes its REQ and AC rows `Waived` against the same Q row, records the skip, and the goals that name the row are amended to drop it (PD-17). | The last line of the delta reads `\| **Approved** \| Met \|` (C6) |
| REQ-007 | The approved map of 016.004 is unchanged and still reads `\| **Approved** \| Met \|`. | The approval line of that map prints `1` (C7) |
| REQ-008 | `validate.sh --strict` prints `RESULT: PASSED` and no acceptance row reads `Unmet`. | C8 prints `RESULT: PASSED` and no `Unmet` row |
| REQ-009 | The delta writes the five phone items as PH-01 to PH-05, the phone table, the label priority at 46, 100 and 140 columns and the first-reply decision, and `design/approval-question.md` groups every row into at most four questions with two to four options each, `Approve` and `Strike` among them. | C9 prints nothing and the approval question exists (C9) |

### P1 - Required (complete OR user-approved deferral)

None. Every requirement above is P0.

### Checks

Run from the repository root with `P=specs/system-skilled-bots/003-openbot-parity-build` and `F=$P/020-terminal-ux-build/001-key-map-delta`. C2, C3 and C4 are hand checks at the review, so they have no command.

C1, REQ-001. The sorted unique row ids of the delta.

```bash
rg -o 'TX-[0-9]{2}' $F/design/key-map.md | sort -u | tr '\n' ' '
```

Prints `TX-02 TX-03 TX-05 TX-06 TX-11 TX-12 TX-13 TX-15 TX-16 TX-17 TX-18 TX-19 TX-24 TX-26 TX-27 TX-28 `.

C5, REQ-005. The review rows of the delta.

```bash
rg -c '\| fable \| medium \| pass \|$' $F/evidence/review.md
rg -c '\| fail \|$' $F/evidence/review.md
```

The first prints at least `1` and the second prints nothing.

C6, REQ-006. The approval record of the delta.

```bash
tail -n 1 $F/design/key-map.md
```

Prints `| **Approved** | Met |`.

C7, REQ-007. The approval line of the approved map of 016.004.

```bash
rg -c '^\| \*\*Approved\*\* \| Met \|' $P/016-improvement-research/004-claude-code-ui-parity/design/key-map.md
```

Prints `1`.

C8, REQ-008. Strict validation and the acceptance rows.

```bash
bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $F --strict
rg -c '\| Unmet \|' $F/acceptance-criteria.md
```

The first prints `RESULT: PASSED` and the second prints nothing.

C9, REQ-009. The phone items and the approval question.

```bash
for t in PH-01 PH-02 PH-03 PH-04 PH-05 '46 columns' '100 and 140 columns' 'FIRST REPLY' 'PHONE TABLE'; do rg -q -F "$t" $F/design/key-map.md || echo "missing $t"; done
ls $F/design/approval-question.md
```

The first prints nothing and the second exits 0.

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: The delta names exactly the 16 key-changing rows, and every key a row's Target names has a line in the key table.
- **SC-002**: The reversed rulings and the one-meaning cases are listed, and the clash check is written with every clash left for the operator.
- **SC-003**: One Fable 5.2 medium review of the delta records a pass and no open fail.
- **SC-004**: The operator approves through AskUserQuestion and the answer is a new Q row in the decision record, so the last line of the delta reads `| **Approved** | Met |`.
- **SC-005**: The approved map of 016.004 is unchanged and still reads `| **Approved** | Met |`.
- **SC-006**: Strict validation prints `RESULT: PASSED` and no acceptance row reads `Unmet`.
- **SC-007**: The phone items, the phone table, the label priority and the first-reply decision are written, and the approval question groups every row into at most four questions.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | D2 of the phase: 016 with its child 006 merged, and 018.013, 018.014, 018.019, 018.016 and their follow-ups merged | The child cannot start, because a shared file could still be in flight | T000 runs the D2 gate checks of section 5 of the design sheet before the first write |
| Dependency | The operator's approval | No key-changing child of phase 20 can open | T004 asks through AskUserQuestion with the delta as the question body, and a change request revises the delta, re-reviews it and asks again |
| Risk | A Vibe worker invents a key, a label or a context | High | REQ-002's hand check and the Fable review of REQ-005. Briefs name the exact row text |
| Risk | The delta drifts from the approved map of 016.004 | Med | REQ-007's check, and the clash check of REQ-004 reads the 84 rows of that map |
| Risk | A clash is found and the writer resolves it | High | Section 6 of the design sheet says a clash is listed for the operator and never resolved by the writer |
| Risk | Fable usage runs out | Med | D5 stops the review and reports it. No Opus stand-in |
<!-- /ANCHOR:risks -->

---


---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS
<!-- /ANCHOR:nfr -->

### Performance
- **NFR-P01**: N/A: this child writes documents and runs no product code, so it has no response time or throughput target.

### Security
- **NFR-S01**: N/A: no network call, no credential and no product file.

### Reliability
- **NFR-R01**: The approved map of 016.004 stays unchanged, so the one key contract the screen has today keeps its approval.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: the delta holds no key line until T001 writes section 1, and the approval record's last line reads `| **Approved** | Pending |` from the first write.
- Maximum input: the clash check compares each new key against the 84 rows of the approved map in the same context, so the widest check is 84 comparisons per key.
- Failure path: a clash is listed for the operator and never resolved by the writer, and a review that records a fail blocks the approval handoff.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 6/25 | Four files this child creates, `design/key-map.md`, `design/approval-question.md`, `decision-record.md` and `evidence/review.md`, plus this folder's docs. No product file |
| Risk | 8/25 | The delta reverses eight rulings and rows of an approved map, the line 171 printable-key rule among them, so the operator's approval is the gate every key-changing child waits on |
| Research | 4/20 | The 16 rows, their Targets and the 84 rows of the approved map are already written |
| **Total** | **18/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None block the plan.
- The 16 key-changing rows are the coordinator's reading of research.md section 7 (AUTO-DECISION 3), revisable in the morning.
- That this child runs first, and that the key-changing children wait on its approval, is AUTO-DECISION 3 and PD-1, revisable.
- REQ-006 records the operator's answer as a new Q row in `specs/system-skilled-bots/003-openbot-parity-build/decision-record.md`, and the design sheet's file list for this child does not name that file. The row is written where REQ-006 says.
- REQ-006's Q row takes the next free Q id of the parity build's decision record at the time of the answer, because `Q059`, which tasks.md once named, is taken.
<!-- /ANCHOR:questions -->

---
