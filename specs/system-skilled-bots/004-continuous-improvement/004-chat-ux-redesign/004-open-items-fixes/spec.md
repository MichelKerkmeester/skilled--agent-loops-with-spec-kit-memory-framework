---
title: "Feature Specification: The open items the docs phase left"
description: "The docs phase closed with five open items: a stale code comment, three stale README lines, scenarios that quote old screen text, component pictures drawn without icons and one shot with an empty emoji box. This phase fixes all five."
trigger_phrases:
  - "open items fixes"
  - "phase 4 open items fixes"
importance_tier: "normal"
contextType: "general"
---
<!-- SPECKIT_TEMPLATE_SOURCE: spec-core | v2.4 -->
# Feature Specification: The open items the docs phase left

<!-- SPECKIT_LEVEL: 2 -->
---

<!-- ANCHOR:metadata -->
## 1. METADATA

| Field | Value |
|-------|-------|
| **Level** | 2 |
| **Priority** | P2 |
| **Status** | In Progress |
| **Created** | 2026-12-07 |
| **Branch** | `worktrees/661-openbot-chat-ux-redesign` |
| **Parent Spec** | ../spec.md |
| **Phase** | 4 of 4 |
| **Predecessor** | 003-docs-pictures-and-merge |
| **Successor** | None |
| **Handoff Criteria** | The five items are fixed, the crate suites and `write-frames.sh` pass, strict validation passes and the operator says yes to the push |
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:phase-context -->
## Phase Context

This is **Phase 4** of the chat UX redesign.

**Scope Boundary**: The five open items phase 003 recorded. The operator answered "New phase 004 (Recommended)" on 2026-12-07 when asked where the fixes should go, because phase 003's decision D2 ruled out crate code. The operator chose all four item groups. On 2026-12-08 the operator chose to file one more fix here: the deep-loop fan-out runner kept failing this phase's review lineages, and REQ-006 fixes that at its source.

**Dependencies**:
- Phase 003, pushed to `main` at `cd94e5bc204`

**Deliverables**:
- The code comment and the screens README matching the code
- Playbook scenarios whose quoted cells match a live render
- Component pictures drawn with the icons on
- Shot 108 drawn with its emoji
<!-- /ANCHOR:phase-context -->

---

<!-- ANCHOR:problem -->
## 2. PROBLEM & PURPOSE

### Problem Statement

The comment on `chat_draft_drawn_rows` says the composer draws at most five rows, while the code allows six. `src/screens/README.md` still names the two rules around the composer. Some scenarios quote cells of the old boxed bot list and the old turn marks. The component gallery always draws with the icons off, and shot 108 shows an empty box where its fixture holds a rocket emoji.

### Purpose

The crate's comments and docs, the playbook and every published picture show the screen the code draws today.
<!-- /ANCHOR:problem -->

<!-- ANCHOR:measured-behavior -->
### Measured Behavior

Read at `cd94e5bc204`, from the worktree root, with the crate at `.skilled/skills/system-skilled-bots/runtime/bots-tui`:

```text
$ git show HEAD:<crate>/src/layout/chat.rs | grep -n "at most five"
352:/// The draft rows the composer draws: at most five, and only while the transcript keeps three rows.
$ git show HEAD:<crate>/src/screens/README.md | grep -n "two rules"
34:The body is `h - 2` rows tall and a pane's two rules take two of them, so the floor of 24 columns by 8 rows still leaves four text rows.
90:A pane screen builds a `Body` and never draws it. [...] and `pane_frame::Composer` carries the draft rows, the caret and the two rules around them.
$ git show HEAD:<crate>/src/style/mod.rs | grep -n "nerd_font: false"
248:            nerd_font: false,
292:            nerd_font: false,
```
<!-- /ANCHOR:measured-behavior -->

---

<!-- ANCHOR:scope -->
## 3. SCOPE

### In Scope

- Correct the comment at `src/layout/chat.rs:352` and the stale lines of `src/screens/README.md`
- Rewrite the quoted cells of the `terminal-screen/` scenarios that show the old bot list or turn marks, from a live render
- Let the component gallery draw with the icons on, and retake every component picture (35 when this phase began, 36 once the health page was added)
- Give the picture renderer an emoji fallback font, and retake shot 108
- Added on the operator's 2026-12-08 choice: find and fix why review lineages that finished their loop were failed as stamped after completion, and why a provider credit refusal was read as a salvage miss and retried five times

### Out of Scope

- Removing worktree 661: the parent's decision D6 keeps it for its own yes
- Any change to what the screen draws in the app. This phase changed no screen behaviour: its `src/` diff is doc comments in `src/layout/chat.rs`, `src/components/composer.rs`, `src/components/pane_frame.rs` and `src/layout/palette.rs` and the stale lines of `src/screens/README.md`, and its test change is the gallery's `BOTS_GALLERY_NERD_FONT` option in `tests/gallery.rs`
- Changing what the review prompt asks the model to stamp: the model's stamp stays on the row as a claim

**Clarification, 2026-12-08, not a widening:** the worktree also holds the uncommitted build of the sibling phase `005-tellurion-picks`: three new crate modules (`src/components/health_page.rs`, `src/keys/health.rs`, `src/state/health.rs`, 766 lines) and changes across the 42 tracked `src/` files the tree shows as modified (`git diff --shortstat`: 1779 insertions, 224 deletions, this phase's few doc-comment lines among them), which carry the screen behaviour that phase adds. Phase 005 owns that code and its four children verified it. It is not this phase's change and does not widen this phase's scope. The two phases' changes are committed together, so a diff of the tree shows both.

### Files to Change

| File Path | Change Type | Description |
|-----------|-------------|-------------|
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/layout/chat.rs` | Modify | One doc comment |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/screens/README.md` | Modify | The stale lines |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/tests/gallery.rs` | Modify | The `BOTS_GALLERY_NERD_FONT` option and its test |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/`, `conversations/` and the root page | Modify | Quoted cells and turn marks from a live render, the root page matching its leaves |
| `.skilled/skills/system-skilled-bots/assets/screenshots/` | Modify | 8 changed component pictures (`activity-row`, `chat-status`, `composer`, `help-panel`, `palette-confirm`, `palette-panel`, `pane-frame`, `welcome`), 1 new one (`health-page`), shot 108, both indexes and the contact sheet's counts. The other 27 component pictures came out byte-identical. Later every terminal shot was retaken from the working tree: 122 of the 128 changed and four new ones, 114 to 117, were added |
| `.skilled/skills/system-skilled-bots/runtime/bots-tui/src/components/composer.rs`, `src/layout/palette.rs` | Modify | Doc comments that still called the composer's frame two rules |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/bot-identity/` and every other leaf that makes a world with `mktemp` | Modify | Wording of the Chat caption and composer frame in the bot-identity leaves. A guard on every `mktemp` world line, so a failed `mktemp` stops the block before its `rm -rf "$W"` can reach the operator's checkout. `git grep -c 'mktemp -d' cd94e5bc204` counts 161 lines in 157 leaves before this change, and `rg -c 'mktemp -d'` counts 166 in 162 in the working tree once phase 005's five new leaves are in, each followed by `test -n "$W"`. Added in the third review round, which found that danger at P0 |
| `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/lineage-timestamp-window.ts` | Modify | The completion check judges a gateway-timed row on its commit time, not the model's claim |
| `.skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs` | Modify | A lineage with no artifact whose stderr holds a provider refusal fails as quota, the missing-artifact failure names the exit the lineage really had, and the provider-text redactor masks API keys and bearer tokens |
| `.skilled/skills/system-deep-loop/runtime/scripts/lib/cli-guards.cjs` | Modify | The quota patterns know a credit limit |
| `.skilled/skills/system-deep-loop/runtime/tests/unit/lineage-timestamp-window.vitest.ts`, `fanout-run.vitest.ts`, `cli-guards-needs-input.vitest.ts`, `fanout-budget-redact.vitest.ts` | Modify | Replays of the failed lineages' real records, the exit a pi lineage had and the key shapes a refusal echoes |
| `.skilled/skills/system-skilled-bots/USER-GUIDE.md`, `skilled-bot-status/references/terminal-screen.md`, `runtime/bots-tui/README.md`, `runtime/bots-tui/design/chat-mockups.md`, `runtime/bots-tui/src/components/pane_frame.rs` | Modify | Doc sentences and one doc comment that review rounds found still describing the pre-redesign chat, the health page's calm words and the theme values |
| `scratch/capture/` | Create | The harness copy, with the emoji fallback in `render_wide.py`, the renderer the terminal shots use |
<!-- /ANCHOR:scope -->

---

<!-- ANCHOR:requirements -->
## 4. REQUIREMENTS

REQ ids run in one sequence across the P0 and P1 tables. A new requirement takes the highest REQ id plus one.

### P0 - Blockers (MUST complete)

| ID | Requirement |
|----|-------------|
| REQ-001 | No comment under the crate says the composer draws at most five rows, and `src/screens/README.md` names no pair of composer rules. |
| REQ-002 | The crate suites pass and `design/write-frames.sh` exits 0 with no `still failing:` line. |

### P1 - Required (complete OR user-approved deferral)

| ID | Requirement |
|----|-------------|
| REQ-003 | Every quoted cell changed in a `terminal-screen/` scenario matches a live capture, and the playbook validator prints `PASS` with `violations=0`. |
| REQ-004 | Every component picture (35 when this phase began, 36 once the health page was added) draws with the icons on, and the gallery draws as before when the option is off. |
| REQ-005 | Shot 108 draws its rocket emoji and its CJK text with no empty box, and the contact sheet holds every published picture: 163 when this phase began, 164 once the health page's picture was added, and 168 once the terminal set was retaken with four new shots. |
| REQ-006 | A fan-out review lineage whose rows the gateway committed inside its attempt completes whatever time its model claims, a row committed more than the two-minute tolerance past the window end the completion check is given still fails it (the runner gives the instant of the check, so a live run fails only a row stamped that far past the check), and a lineage the provider refused for credit fails once as `quota` instead of being retried as `salvage_miss`. The deep-loop runtime suite and its typecheck pass. |

> Acceptance criteria for these requirements live in `acceptance-criteria.md`,
> which is the document that decides whether this packet may close.
<!-- /ANCHOR:requirements -->

---

<!-- ANCHOR:success-criteria -->
## 5. SUCCESS CRITERIA

- **SC-001**: `rg -n "at most five" <crate>/src` prints nothing.
- **SC-002**: `bash <crate>/design/write-frames.sh` exits 0 with no `still failing:` line.
- **SC-003**: A component picture and shot 108, read as images, show their icons and the emoji drawn.
<!-- /ANCHOR:success-criteria -->

---

<!-- ANCHOR:risks -->
## 6. RISKS & DEPENDENCIES

| Type | Item | Impact | Mitigation |
|------|------|--------|------------|
| Dependency | Apple Color Emoji on this Mac | Shot 108 cannot draw its emoji | The font ships with macOS at `/System/Library/Fonts/Apple Color Emoji.ttc` |
| Risk | The gallery option changes the pictures drawn with the icons off | Med | The option is off by default and the frame tests run unchanged |
<!-- /ANCHOR:risks -->

---

<!-- ANCHOR:nfr -->
## L2: NON-FUNCTIONAL REQUIREMENTS

N/A: this phase runs no service.
<!-- /ANCHOR:nfr -->

### Performance

- **NFR-P01**: N/A, the gallery and the renderer are offline tools.

### Security

- **NFR-S01**: The docs and pictures name no credential or token.

### Reliability

- **NFR-R01**: The crate's suites pass, with one new test for the gallery option.

---

<!-- ANCHOR:edge-cases -->
## L2: EDGE CASES

- Empty input: a scenario whose cells already match the screen is left as it is.
- Maximum input: a glyph no font in the chain holds still stops the render and names its code point.
- Failure path: a red frame test is named by `write-frames.sh`, and the phase stays open until it is explained.
<!-- /ANCHOR:edge-cases -->

---

<!-- ANCHOR:complexity -->
## L2: COMPLEXITY ASSESSMENT

| Dimension | Score | Notes |
|-----------|-------|-------|
| Scope | 12/25 | One comment, one README, a few scenarios, one gallery option, 36 pictures |
| Risk | 6/25 | One small code change behind an option that is off by default |
| Research | 8/20 | Each cell is read from a live render |
| **Total** | **26/70** | **Level 2** |
<!-- /ANCHOR:complexity -->

---

<!-- ANCHOR:questions -->
## 10. OPEN QUESTIONS

- None. The worktree removal waits for its own yes.
<!-- /ANCHOR:questions -->

---
