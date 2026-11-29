# Review Iteration 005

## Dispatcher

- Mode: review, lineage `vibe-2`, session `fanout-vibe-2-1795942815799-kltu0c`, generation 1, lineageMode `new`.
- Frontier node: `F-1-002` (depth 1 of 3), dimension `traceability`.
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus through all three halves at once: the crate's design copy is a record phase 003 and phase 010 both write, the state index names a Chat state the code no longer draws, and `tests/panes/chat.rs:32` asserts that state's text is absent. It also reached three seeded rows the earlier iterations had not: F003, F004 and F006, plus F011.
- Sources read: `.skilled/crates/bots-tui/design/mockups.md`, `.skilled/crates/bots-tui/design/chat-mockups.md`, `.skilled/crates/bots-tui/tests/panes/chat.rs`, `.skilled/crates/bots-tui/src/view/panes.rs`, `.skilled/crates/bots-tui/README.md`, `.skilled/skills/system-skilled-bots/runtime/lib/README.md`, `.skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py`, `.github/workflows/bots-runtime.yml`, `review/seeded-findings.json`.

## Files Reviewed

- `.skilled/crates/bots-tui/design/mockups.md:40-60,305-390`
- `.skilled/crates/bots-tui/design/chat-mockups.md:1-40`
- `.skilled/crates/bots-tui/tests/panes/chat.rs:1-60`
- `.skilled/crates/bots-tui/src/view/panes.rs:1070-1250`
- `.skilled/crates/bots-tui/README.md:41-71,203-247`
- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:15,45-84`
- `.skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py:162-200,277-303,1160-1180`
- `.github/workflows/bots-runtime.yml:176-195`

## Findings - New

### P0 Findings

None.

### P1 Findings

1. **The design state index still documents the Chat tab as a phase 010 placeholder** -- `.skilled/crates/bots-tui/design/mockups.md:50` -- The state index lists state 4 as "Shell, Chat tab, placeholder" with "One line naming phase 010, no state", and the frame at `mockups.md:311-350` draws that line twice, at 80x24 and 120x40, with the caption "The chat pane lands with phase 010 (`bots chat <id>`)". Phase 010 landed: `src/view/panes.rs:1070-1250` draws the bot picker, the message list, the draft line and the per-mode footer, `design/chat-mockups.md` holds the thirteen real Chat states, and `tests/panes/chat.rs:32` asserts the drawn body does **not** contain `phase 010`. So the code, the test and the second design document all say the placeholder is gone while the first design document still presents it as a current state. The crate README points a reader at it in the present tense: `README.md:237` says `design/mockups.md` "holds one frame per screen state at 80x24 and 120x40". The defect is structural rather than local, because `.github/workflows/bots-runtime.yml:186` diffs the crate copy against `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, so the crate copy cannot be corrected alone and the packet source must change first. Confirms seeded `F006` (source `L1-1`).
   Finding class: traceability
   Scope proof: `design/mockups.md`, `design/chat-mockups.md`, `tests/panes/chat.rs` and `src/view/panes.rs` are all in `review-scope-files.txt`; the packet source is cited as the cross-phase record the CI job pins.
   Affected surface hints: `.skilled/crates/bots-tui/design/mockups.md`, `specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md`, `.skilled/crates/bots-tui/README.md`
   Case: a reader follows `README.md:237` to `design/mockups.md` to learn what the Chat tab draws, finds state 4 described as a placeholder that names phase 010, and concludes the tab is unbuilt while `bots ui` draws a working chat pane.
   ```json
   {"type":"traceability","claim":"design/mockups.md:50 and :311-350 still document the Chat tab as a phase 010 placeholder, while src/view/panes.rs:1070-1250 draws the real pane, design/chat-mockups.md holds its thirteen states, and tests/panes/chat.rs:32 asserts the placeholder text is absent.","evidenceRefs":["design/mockups.md:50","design/mockups.md:311-350","src/view/panes.rs:1070-1250","tests/panes/chat.rs:32","design/chat-mockups.md:1-40","README.md:237",".github/workflows/bots-runtime.yml:186"],"counterevidenceSought":"Read the whole state index and both Chat frames for a note that marks state 4 as historical, and grepped the crate for any remaining phase-010 placeholder the code might still draw. The index carries no historical marker, and the only phase-010 mention left in the crate is the test that asserts its absence.","alternativeExplanation":"The frame may be kept deliberately as the phase 003 record of what the tab looked like before phase 010. That explains its presence but not its place in a table titled THE STATE INDEX whose column is 'What the frame settles', nor the README's present-tense claim that the file holds one frame per screen state.","finalSeverity":"P1","confidence":"high","downgradeTrigger":"Downgrade to P2 if design/mockups.md gains a header that declares the file the phase 003 record and points a reader at design/chat-mockups.md for the current Chat states, so the index no longer reads as current."}
   ```

### P2 Findings

1. **A state-root-relative path in the runtime README is read as a repository path** -- `.skilled/skills/system-skilled-bots/runtime/lib/README.md:84` -- The `channel-queue.ts` row says the durable send queue lives "under `channels/queue/`", which is a path under the identity's state root, not under the repository. `check_readme_references.py:277-303` `looks_like_path` returns true for any token that contains a slash and ends with one, so `channels/queue/` is treated as a repository path; the resolver tries it from the README folder and each folder above it, and no `channels/queue` directory exists anywhere under `.skilled`. The README carries no `readme-check` block, so there is no `allow-ref` entry to excuse it (`check_readme_references.py:1160-1180`). Confirms seeded `F011` (source `C-06`) in substance and downgrades it from P1 to P2: no CI job and no `validate.sh` path invokes the checker, so the unresolved reference fails no gate today. The seeded row names two such paths; only `channels/queue/` survives the checker's own path test, because `.local/state` and `secrets/index.lock` carry no trailing slash and no suffix in `KNOWN_SUFFIXES` (`check_readme_references.py:162-174`), so `looks_like_path` returns false for both.
   Finding class: traceability
   Scope proof: `runtime/lib/README.md` is in `review-scope-files.txt`; the checker is cited as the tool the row's claim is about.
   Affected surface hints: `.skilled/skills/system-skilled-bots/runtime/lib/README.md`, `.skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py`
   Case: a maintainer runs `check_readme_references.py` over `runtime/lib/README.md` and gets an unresolved-reference failure for `channels/queue/`, a path that is correct in the doc because it is relative to the state root rather than the repository.

## Traceability Checks

| Protocol | Status | Evidence | Summary |
|----------|--------|----------|---------|
| `spec_code` | pass | `design/chat-mockups.md` against `src/view/panes.rs:1070-1250` and `tests/panes/chat.rs:32` | The Chat tab's thirteen states are the ones the pane draws, and the test asserts the superseded placeholder is absent. The stale record is `design/mockups.md`, not the code. |
| `checklist_evidence` | partial | `review/seeded-findings.json` rows F003, F004, F006, F011 | Ten of the 24 seeded rows reached: F003, F004, F005, F006, F007, F008, F009, F010, F011, F013. F003 and F004 are the same two defects as F007 and F008 from a second source and are recorded as duplicates rather than re-filed. 14 rows not yet reached. |

## Integration Evidence

- `.github/workflows/bots-runtime.yml:186` diffs `design/mockups.md` against the phase 003 packet source and `:187` diffs `design/chat-mockups.md` against the phase 010 source. Both diffs are empty, so the crate copies are faithful; the P1 above is a defect in the phase 003 source that the diff propagates rather than a drift between the two.
- `.skilled/skills/sk-doc/sk-create-readme/scripts/check_readme_references.py` is the tool the `F011` row is about. It is not invoked by `.github/workflows/bots-runtime.yml` and not invoked by `.skilled/skills/system-spec-kit/runtime/cli/spec/validate.sh`, which is why the finding is P2 rather than P1.

## Edge Cases

- `F003` ("L4-1: The overview says the folder holds '32 flat modules'", `README.md:15`) and `F004` ("L4-2: The FILES table is the doc's per-module inventory", `README.md:47`) describe the same two defects iteration 1 filed as `V2-R1-P2-001` and `V2-R1-P1-003` from a different source. They are confirmed and recorded as duplicates rather than filed again, so the registry does not carry one defect twice.
- `F011` names two state-root-relative paths. Only one survives the checker's own `looks_like_path` test, so the finding states the one that does and records why the other two tokens are not paths to the checker. The seeded row's count is therefore corrected rather than repeated.
- The P1's fix cannot land in the crate alone: `.github/workflows/bots-runtime.yml:186` would fail the moment the crate copy diverged from the packet source. The finding names the packet source as the file to change first, which is the order `README.md:33` states.

## Confirmed-Clean Surfaces

- `design/chat-mockups.md` holds the Chat tab's thirteen states and is byte-equal to the phase 010 packet source, so the second design document is current.
- `src/view/panes.rs:1070-1250` draws the bot picker, the message list, the draft line and the per-mode footer, which is the shape `design/chat-mockups.md` fixes.
- `tests/panes/chat.rs:32` asserts the drawn body does not contain `phase 010`, so the test encodes the current shape rather than the stale one.
- `runtime/lib/README.md:15` and `:45-84` were re-read against the folder listing: the module count and the FILES table are the two defects iteration 1 filed, and no third defect was found in the same rows.

## Ruled Out

- **The crate's design copy has drifted from the packet source.** Ruled out: both diffs at `.github/workflows/bots-runtime.yml:186-187` are empty.
- **A test asserts the superseded Chat placeholder.** Ruled out: `tests/panes/chat.rs:32` asserts its absence, which is the current shape.
- **`F011`'s two paths both fail the checker.** Ruled out: `check_readme_references.py:277-303` treats only `channels/queue/` as a path; `.local/state` and `secrets/index.lock` fail its suffix and trailing-slash tests.
- **The unresolved reference fails a gate.** Ruled out: no CI job and no `validate.sh` path invokes `check_readme_references.py`.

## Next Focus

- Dimension: maintainability
- Frontier node: F-1-002
- Focus area: `.skilled/skills/system-skilled-bots/runtime/lib/{runner,dispatch,apps,posture,isolation,delivery}.ts` for pattern compliance and safe follow-on change cost; then the remaining seeded rows F001, F002, F014 to F024
- Reason: traceability closed `F-1-002` with one P1 and one P2. Maintainability is the last uncovered dimension, and the remaining seeded rows are mostly playbook and router coverage gaps that belong to it.
- Rotation status: `F-1-002` correctness, security and traceability complete; maintainability next.
- Blocked/productive carry-forward: productive — reading the design index against the test that asserts its absence found the cross-phase record the focus asks for.
- Required evidence: file:line for every finding; each seeded row reached cited by its F id.

Review verdict: CONDITIONAL
