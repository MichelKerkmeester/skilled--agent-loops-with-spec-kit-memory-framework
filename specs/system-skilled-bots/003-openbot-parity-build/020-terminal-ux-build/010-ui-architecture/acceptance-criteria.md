---
title: "Acceptance Criteria: Phase 10: ui-architecture"
description: "The criteria the ui-architecture child must satisfy before it may close: the research, the design, its approval and the build."
trigger_phrases:
  - "ui architecture acceptance criteria"
importance_tier: "important"
contextType: "implementation"
_memory:
  continuity:
    packet_pointer: "system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture"
    last_updated_at: "2026-12-02T23:23:00Z"
    last_updated_by: "scaffold"
    recent_action: "Added the build criteria from the design"
    next_safe_action: "Design review, then the operator approval"
    blockers: []
    key_files: []
    session_dedup:
      fingerprint: "sha256:0000000000000000000000000000000000000000000000000000000000000000"
      session_id: "scaffold-010-ui-architecture"
      parent_session_id: null
    completion_pct: 0
    open_questions: []
    answered_questions: []
---
<!-- SPECKIT_TEMPLATE_SOURCE: acceptance-criteria | v2.4 -->
# Acceptance Criteria: Phase 10: ui-architecture

<!-- HVR_REFERENCE: .skilled/skills/sk-doc/sk-create-with-human-voice/references/hvr-rules.md -->

> This document decides whether the packet may close. A packet is closeable when
> every row below is `Met`, `Waived` or `Superseded`. A `Waived` or `Superseded`
> row MUST name an ADR that exists in `decision-record.md`.

---

<!-- ANCHOR:metadata -->
## 1. METADATA

**Packet:** `system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture`
**Level:** 2
**Status:** Draft
**Date:** 2026-12-03
<!-- /ANCHOR:metadata -->

---

<!-- ANCHOR:criteria -->
## 2. CRITERIA

One row per criterion. `AC-ID` is stable once written: supersede a criterion, never renumber it. A new row takes the highest AC-ID plus one.

| AC-ID | REQ | Given / When / Then | Verification | Status | Waiver |
|-------|-----|---------------------|--------------|--------|--------|
| AC-001 | REQ-001 | Given the fan-out finished, When `research/research.md` is read, Then each of the three parts has one ranked options table | `rg -c '^## .*Ranked options' $C/research/research.md` prints `3` | Met | - |
| AC-002 | REQ-002 | Given the crate at the research head, When the inventory table is checked, Then every row's file and line resolves | The check of every row is recorded in `implementation-summary.md`, and `rg -c '^## .*Component inventory' $C/research/research.md` prints `1` | Met | - |
| AC-003 | REQ-003 | Given the synthesis, When each kept citation is opened, Then it resolves or is marked unverified | The counts checked and dropped are in `implementation-summary.md` | Met | - |
| AC-004 | REQ-004 | Given the design, When its last line is read, Then it is the approval line and reads Met only after the operator approves | `tail -n 1 $C/design/ui-architecture.md` prints `\| **Approved** \| Met \|` | Met | Operator approval of 2026-12-03 06:03, Q083 to Q085, recorded in the design's Answer row |
| AC-005 | REQ-005 | Given the final state, When the validator runs, Then it passes | `bash .skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh $C --strict` prints `RESULT: PASSED` | Met | - |
| AC-006 | REQ-006 | Given the crate after cut 1, When a drawing file is scanned and any one entry of the sheet is changed, Then no file under `src/components/` or `src/screens/` holds a look and the changed entry shows in a drawn cell | `cargo test --locked --manifest-path $CR/Cargo.toml --test architecture components_hold_no_look`, `cargo test --locked --manifest-path $CR/Cargo.toml --test gallery every_key_reaches_a_cell` and `cargo test --locked --manifest-path $CR/Cargo.toml --lib sheet_` each report `1 or more passed`, and the literal debt list in `tests/architecture.rs` is empty. They failed before the build: the tests did not exist and `src/style/` did not exist. Read at cut 1 (87f448f4a6b): `--test architecture components_hold_no_look` reports 1 passed, `--test gallery every_key_reaches_a_cell` reports 1 passed and `--lib sheet_` reports 5 passed, and `LOOK_DEBT` in `tests/architecture.rs` is `&[]` | Met | - |
| AC-007 | REQ-007 | Given the sheet, When a hex value is malformed or a glyph is not one cell or a stand-in is not ASCII, Then the build fails at the line or a `sheet_` test names the key | In a scratch copy, `hex("#80808g")` in `src/style/sheet.rs` makes `cargo build --locked` fail with `a colour is #RRGGBB`, and `cargo test --locked --manifest-path $CR/Cargo.toml --lib sheet_glyphs_are_one_cell sheet_stand_ins_are_ascii` reports 2 passed on the shipped sheet. With the JSON file instead, design section 5.2's six tests pass. Read at cut 1 (87f448f4a6b): in a scratch copy `hex("#80808g")` in `src/style/sheet.rs` fails the build with `evaluation panicked: a colour is #RRGGBB, with hex digits only` at `src/style/sheet.rs:11`, and `--lib -- sheet_glyphs_are_one_cell sheet_stand_ins_are_ascii` reports 2 passed | Met | - |
| AC-008 | REQ-008 | Given `src/components/`, When the gallery runs, Then each of the 29 files has an entry for every state of design section 7 | `ls $CR/src/components/*.rs \| grep -vc mod.rs` prints `29`, `cargo test --locked --manifest-path $CR/Cargo.toml --test gallery` passes, and deleting one entry in a scratch copy fails `every_component_has_every_state`. Read at cut 1 (87f448f4a6b): `ls $CR/src/components/*.rs \| grep -vc mod.rs` prints 29, `--test gallery` reports 4 passed, and removing the `loading` entry in a scratch copy fails `every_component_has_every_state` | Met | - |
| AC-009 | REQ-009 | Given the skill's assets after cut 2, When the folder is listed, Then it holds 29 PNG files and the reference document, and the README links it | `find $SK/assets/screenshots/components/desktop $SK/assets/screenshots/components/mobile -name '*.png' 2>/dev/null \| wc -l` prints `29`, `rg -c '\.png' $SK/assets/screenshots/components/index.md` prints `29`, and `rg -c 'screenshots/components/index.md' $SK/README.md` prints `1` | Unmet | - |
| AC-010 | REQ-010 | Given the sources, When the import check runs, Then every module imports only what design section 4 allows and the four large files are gone | `cargo test --locked --manifest-path $CR/Cargo.toml --test architecture imports_follow_the_table` passes with an empty debt list, a wrong import in a scratch copy fails it, and `ls $CR/src/state.rs $CR/src/keys.rs $CR/src/cli.rs $CR/src/theme.rs $CR/src/view` prints five `No such file` lines | Unmet | - |
| AC-011 | REQ-011 | Given the golden taken before each cut's first move and the key dump of cut 2, When the crate at that cut's end runs them, Then nothing differs | `cargo test --locked --manifest-path $CR/Cargo.toml --test golden` passes, `git diff --stat <commit of C1-03> <commit of C1-32> -- $CR/tests/golden/` prints nothing, and `git diff --stat <commit of C2-02> -- $CR/tests/golden/` prints nothing | Unmet | - |
| AC-012 | REQ-012 | Given each cut's base, When the whole gate runs at that cut's end, Then every test name of that base runs and passes with its assertions | `cargo fmt --check` and clippy with `-D warnings` exit 0, the whole suite through `$L` passes, `cargo test --locked --manifest-path $CR/Cargo.toml -- --list` names every test of that cut's base list (`$C/scratch/base-tests-cut1.txt` kept at T009, `$C/scratch/base-tests-cut2.txt` kept at C2-01), by name without its module path, or the summary names the test that replaces it, and `git diff -M $BASE1 $END1 -- $CR/tests \| rg '^-.*assert'` and `git diff -M $BASE2 HEAD -- $CR/tests \| rg '^-.*assert'` print nothing | Unmet | - |
| AC-013 | REQ-013 | Given each cut's base binary and that cut's end binary and the same payloads on the same day, When 020.008's 87 shots are drawn from both, Then their text is equal | For cut 1 (`$BASE1` and `$END1`) and for cut 2 (`$BASE2` and the final head), `diff` of the two `.ans` sets prints nothing after `[0-9]+[smhd]\b` is masked, and each set counts 87 | Unmet | - |
| AC-014 | REQ-014 | Given each cut's base, When the manifest and the drawing modes are checked at that cut's end, Then no dependency changed and Mono and ASCII hold | `git diff --stat $BASE1 $END1 -- $CR/Cargo.toml $CR/Cargo.lock` and `git diff --stat $BASE2 HEAD -- $CR/Cargo.toml $CR/Cargo.lock` print nothing, and the golden's Mono and ASCII frames pass (AC-011) | Unmet | - |
| AC-015 | REQ-015 | Given the documents, When a moved path is looked for, Then none remains and every code folder has its README | the scan of T019 prints nothing, and `test_readme_manifest.py` prints no `FAILURES` | Unmet | - |
| AC-016 | REQ-016 | Given the build's diff, When one Fable 5.2 medium review reads it, Then it records a pass and no open fail | `rg -c '\| fable \| medium \| pass \|$' $C/evidence/review.md` prints at least `1`, and `rg -c '\| fail \|$' $C/evidence/review.md` prints nothing | Unmet | - |
| AC-017 | REQ-017 | Given the frame writer, When it runs on the unchanged crate and on a scratch copy with one changed glyph, Then it writes nothing in the first and the compared frame rows in the second, and CI never runs it | `bash $CR/design/write-frames.sh` exits 0 and `git status --short $CR/design` prints nothing, in a scratch copy with `○` changed to `◌` the script writes rows into `design/mockups.md`, and `rg -c 'BOTS_FRAMES_WRITE\|write-frames' .github/workflows/bots-runtime.yml` prints nothing. Read at cut 1 (87f448f4a6b): `bash design/write-frames.sh` exits 0 and `git status --short` of the design folders prints nothing, in a scratch copy with `○` changed to `◌` the writer rewrote 3 rows of `design/mockups.md`, and `rg -c 'BOTS_FRAMES_WRITE\|write-frames' .github/workflows/bots-runtime.yml` prints nothing | Met | - |

Every command runs from the repository root with `C` as this folder and `CR`, `SK`, `L`, `BASE1`, `END1` and `BASE2` as `tasks.md` defines them. AC-006 to AC-017 are the build and cannot pass before it. AC-006, AC-007, AC-008 and AC-017 close with cut 1, the rest with cut 2. AC-012, AC-013 and AC-014 hold a part for each cut: the cut-1 part is read at C1-32 and the row closes with cut 2.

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

Cut 1 is built and closes AC-006, AC-007, AC-008 and AC-017, and the rest wait for cut 2 or the build review.
<!-- /ANCHOR:closure -->
