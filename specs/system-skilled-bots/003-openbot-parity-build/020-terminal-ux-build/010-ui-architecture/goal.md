---
title: "Goal: Phase 10: ui-architecture"
description: "What the ui-architecture child must deliver: research, a design and a build that make the terminal app easy to style, with a component library and a clear module layout."
trigger_phrases:
  - "ui architecture goal"
importance_tier: "important"
contextType: "planning"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture"
    last_updated_at: "2026-12-05T12:00:00Z"
    last_updated_by: "unit-close"
    recent_action: "Closed the unit and ticked every completion criterion"
    next_safe_action: "None, the unit is closed"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "020-010-goal"
      parent_session_id: null
    completion_pct: 100
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: goal | v2.2 -->
# Goal: Phase 10: ui-architecture

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->
<!-- GOAL_AUTHORING: .skilled/skills/sk-doc/sk-create-goal/SKILL.md -->

---

<!-- ANCHOR:directive -->
## 1. DURABLE DIRECTIVE

**Objective:** Make the bots-ui terminal app easy to style from one place, give it a library of named components with a gallery, and give its files and modules a clear layout, with no drawn byte and no key changed.

### Decisions

Frozen choices. Changing one is an amendment.

| ID | Decision |
|----|----------|
| D1 | Three stages: research, then design, then a build the coordinator dispatches after the design review and the operator's word. Stages 1 and 2 write no product code. |
| D2 | No new dependency in `Cargo.toml` (PD-3). |
| D3 | The restructure changes no drawn byte and no key. The new look stays 020.009's and the keys stay 020.001's. |
| D4 | 020.005's TX-17 owns the four palettes and `--theme`. This child owns the shape they fill. `NO_COLOR`, `--ascii`, `TERM=dumb` and the 16, 256 and truecolor tiers keep working. |
| D5 | A style file under the state root, if the design has one, stays owner only and is never executed. |
| D6 | No option, trait or layer without a present user. |
| D7 | Build order: cut 1 after 019.003 and before 020.009's build (AD-2), cut 2 after 020.007 (AD-4), each reversible until it starts. |
| D8 | Nothing lets a bot start, queue, schedule or answer another bot. |
| D9 | The look lives in one readable Rust sheet, `src/style/sheet.rs`, unless the operator picks the JSON file at approval (design section 5). |
| D10 | A whole-cell golden is taken before each cut's first move and the key table dump before cut 2's, and no other step of this unit rewrites them. |
| D11 | The gallery is a test target. It adds no screen, flag or key. |
| D12 | Cut 1 is the golden, the sheet, the components, the screens, the gallery, the frame writer and their import check. Cut 2 is the split of `state.rs`, `keys.rs` and `cli.rs` and the component PNGs. |

<!-- /ANCHOR:directive -->

---


<!-- ANCHOR:completion -->
## 3. COMPLETION CRITERIA

- [x] `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture --strict` prints `RESULT: PASSED`.
- [x] `test -s specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/research/research.md && echo yes` prints `yes`.
- [x] `tail -n 1 specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/design/ui-architecture.md` prints `| **Approved** | Met |`.
- [x] `cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test golden --test architecture --test gallery` exits 0, and `test ! -e .skilled/skills/system-skilled-bots/runtime/bots-tui/src/state.rs -a ! -e .skilled/skills/system-skilled-bots/runtime/bots-tui/src/theme.rs -a ! -d .skilled/skills/system-skilled-bots/runtime/bots-tui/src/view && echo yes` prints `yes`, and `find .skilled/skills/system-skilled-bots/assets/screenshots/components/desktop .skilled/skills/system-skilled-bots/assets/screenshots/components/mobile -name '*.png' 2>/dev/null | wc -l` prints `29`.
- [x] `cargo fmt --check --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml && cargo clippy --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --all-targets -- -D warnings && bash /Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/suite-lock.sh "$PWD" cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml` exits 0.
- [x] `rg -c '\| fable \| medium \| pass \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/evidence/review.md` or, under Q127, `rg -c '\| opus \| medium \| pass \|$'` on the same file prints at least `1`, and `rg -c '\| fail \|$' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/evidence/review.md` prints nothing.
- [x] `rg -c '\| Unmet \|' specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/acceptance-criteria.md` prints nothing.
<!-- /ANCHOR:completion -->

---

<!-- ANCHOR:log -->
## 4. LOG

Everything below is VOLATILE. It is not part of the directive, it is not copied
into the objective, and it is expected to grow. Progress, evidence, deviations
and findings belong here.

### Progress

| Item | State | Evidence |
|------|-------|----------|
| Goal authored | Done | `check-goal.cjs` prints `RESULT: PASSED` |
| Stage 1 research | Done | `research/research.md`, ten iterations, two lineages. The build waits for the design and the operator |
| Stage 2 design | Third version approved by the operator on 2026-12-03 with the Rust sheet, cut 1 before the 020.009 build and cut 2 after 020.007 (Q083 to Q085) | `design/ui-architecture.md` ends `\| **Approved** \| Met \|` |
| Cut 1 build | Done at 87f448f4a6b | C1-01 to C1-31 committed, whole suite 496 passed through the lock, golden unchanged since C1-03 |
| Cut 1 review | Done | Fable medium Z2 r1 REVISE 0/4/9, fix round, Opus medium re-check PASS 0/0/4, then N1 and N4 fixed and N2 and N3 recorded |
| Cut 2 build | Done at eb97668426e | C2-01 to C2-31 committed except C2-04, whole suite 1024 passed through the lock, golden unchanged since C2-02 |
| Cut 2 review | Done | Opus medium Z2 r1 PASS 0/0/2 under Q127, its three fix rows built in 020.011 |
| Unit close | Done 2026-12-05 | C2-04's 29 component pictures, the 87 shots of each cut equal, the whole suite 1090 passed through the lock at the integration head, every acceptance row Met |

### Deviations and findings

| Item | Note |
|------|------|
| The style form changed between versions | The first version picked the JSON file. The coordinator's ruling on review r1 recommends a readable Rust sheet and keeps the file as the operator's alternative |
| Review r1 worked by the orchestrator | Two Vibe workers did the read-only checks (sibling checks, move map). The orchestrator decided and wrote the docs, because each edit was a decision a brief would have had to spell out |
| Scaffold written by the orchestrator | The draft docs were shorter than a worker brief |
| Operator amendment of 2026-12-03: screenshots split into desktop and mobile (Q090) | The 29 component PNGs go to `components/desktop/` or `components/mobile/` by their grid, so the completion criterion counts both folders. `components/index.md` stays where it was |
| Q127 review criterion | The review criterion accepts a `fable` or an `opus` row at medium effort, as 020.006 and 020.007 do. Cut 1's Z2 ran on Fable and its re-check and cut 2's Z2 on Opus medium |
| The crate moved under the skill (020.012) | The commands of AC-011, AC-012 and AC-014 that compare a cut's base with its end read the old path `.skilled/crates/bots-tui/` at those shas, and the head commands read the new one |
| `screens/body.rs` calls the pane screens | The architecture test allows it, because body is the dispatcher that picks the pane. The design's rule named only the screens root |
| `TOO_SMALL` lives in `src/layout/frame.rs` | It sits beside the floor, with a `pub use` in `components/too_small.rs` that keeps the move map's path, because a component file may hold no glyph |
| Five unit tests replaced at C1-26 | They only read the removed theme tables. `mono_resets_every_colour`, `ascii_glyphs_are_ascii`, `every_marker_has_an_ascii_counterpart`, `focus_mark_and_rule_follow_ascii` and `mono_draws_the_same_symbols` gave way to `colors_match_the_sheet_inks`, `sheet_stand_ins_are_ascii`, `sheet_glyphs_are_one_cell`, `sheet_mono_holds_no_colour` and the golden's ascii and mono frames |
| The orchestrator made four small edits by hand | The T009 base record and the section 11 cites, one tense in the component reference and two lines of the copied capture harness |
| The 020 parent's amendment landed in this worktree, by the coordinator's ruling on the cut 1 review | Commit `9c9469db752` re-points PD-3, PD-23, the Files to Change rows and the Shared files table of the 020 `spec.md` to the folders cut 1 made, and the 24 sibling checks of design section 19 in 002 to 009, each re-run at the head. The checks that read `state.rs`, `keys.rs` or `cli.rs` wait for cut 2 |
<!-- /ANCHOR:log -->
