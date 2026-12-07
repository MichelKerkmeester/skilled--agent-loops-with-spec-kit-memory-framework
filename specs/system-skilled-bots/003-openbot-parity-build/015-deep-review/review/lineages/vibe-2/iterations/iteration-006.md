# Review Iteration 006

## Dispatcher

- Mode: review, lineage `vibe-2`, session `fanout-vibe-2-1795942815799-kltu0c`, generation 1, lineageMode `new`.
- Frontier node: `F-1-007` (depth 1 of 3), dimension `traceability`.
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus through the flag half: the crate README's FLAGS section is the one place a reader looks for the binary's flag set, and it lists two of the five flags `lib.rs` parses. The KEYS table, the exit-code table and the too-small screen row were checked against `keys.rs` and `lib.rs` in the same pass and all hold.
- Sources read: `.skilled/crates/bots-tui/README.md:85-201`, `.skilled/crates/bots-tui/src/lib.rs:100-215`, `.skilled/crates/bots-tui/src/keys.rs:1-130,240-260,300-370,560-600,1280-1320`, `.skilled/crates/bots-tui/src/view/overlay.rs:140-165`, `.skilled/bin/bots.cjs:1975-2020`, `review/seeded-findings.json`.

## Files Reviewed

- `.skilled/crates/bots-tui/README.md:85-201`
- `.skilled/crates/bots-tui/src/lib.rs:100-215`
- `.skilled/crates/bots-tui/src/keys.rs:1-130,240-260,300-370,560-600,1280-1320`
- `.skilled/crates/bots-tui/src/view/overlay.rs:140-165`
- `.skilled/bin/bots.cjs:1975-2020`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **The FLAGS section lists two of the five flags the binary parses** -- `.skilled/crates/bots-tui/README.md:105` -- The section titled `## 6. FLAGS` holds a two-row table, `--mono` and `--ascii` (`README.md:107-110`). `lib.rs:108-114` parses five: `--repo`, `--skilled-tree`, `--mono`, `--ascii` and `--version`. All three missing flags are documented elsewhere in the same file — `--version` at `README.md:101`, and `--repo` and `--skilled-tree` at `README.md:189-201` §10 EXIT CODES and in the `ui` verb's description at `README.md:21` — so no flag is undocumented. The defect is that the one section a reader goes to for the flag set answers with the display subset and says nothing about the other three, and the section carries no qualifier that would tell the reader it is a display-flags table. `lib.rs:190-192` prints the full set in its own usage line, so the binary and the doc disagree about what the flag list is.
   Finding class: traceability
   Scope proof: `README.md:105-112` and `lib.rs:108-114` are both in `review-scope-files.txt`.
   Affected surface hints: `.skilled/crates/bots-tui/README.md`
   Case: a reader wants to know what `bots-ui` accepts, opens the FLAGS section, sees two flags, and concludes the binary takes no `--repo`; running `bots-ui --mono` then exits 2 with `--repo is required`.

## Traceability Checks

| Protocol | Status | Evidence | Summary |
|----------|--------|----------|---------|
| `spec_code` | pass | `README.md:114-157` against `keys.rs:1-130,240-260,300-370` | Every key row in the KEYS table resolves to a binding in the context the row names, including the too-small screen's single `Ctrl+D` row against `keys.rs:244` and the assertion at `keys.rs:1312` that `Ctrl+C` resolves to nothing there. |
| `checklist_evidence` | partial | `review/seeded-findings.json` rows F003, F004, F005, F006, F007, F008, F009, F010, F011, F013 | Ten of the 24 seeded rows reached; 14 not yet reached. No seeded row names the crate's FLAGS section. |

## Integration Evidence

- `.skilled/bin/bots.cjs:2005-2013` builds the child's argv as `--repo`, `--skilled-tree`, then `--mono` when `NO_COLOR` is set and `--ascii` when the verb was given it. The two flags the README's FLAGS section lists are exactly the two the verb adds, which is why the section reads as complete to its author and incomplete to a reader.
- `.skilled/crates/bots-tui/src/lib.rs:190-192` prints `usage: bots-ui --repo <path> --skilled-tree <path> [--mono] [--ascii] | --version`, which is the full five-flag set the README's FLAGS section should match.

## Edge Cases

- The FLAGS section's two rows are the two flags the `ui` verb passes, so the section is accurate about the display flags and silent about the rest. The finding states that precisely rather than claiming the doc is wrong about `--mono` or `--ascii`.
- `--version` is documented at `README.md:101` in the RUN section, so a reader who reads the file end to end does learn all five flags. The finding is about the section that promises the flag list, not about the file as a whole.
- The overlay's numbered options are capped at nine in both places: `view/overlay.rs:145-152` takes nine and numbers them from one, and `keys.rs:335` binds `KeyMatch::Digit`. The README's "`1` to `9`" row is therefore exact, and an item with more than nine options gets the `more` line at `overlay.rs:153-161` pointing at the CLI.

## Confirmed-Clean Surfaces

- `README.md:114-157` §7 KEYS: every row resolves in the context it names, including `Alt+1` to `Alt+4` against `keys.rs:21-48,101-128`, the palette's `Ctrl+P` and `?`, and the too-small screen's single `Ctrl+D` row against `keys.rs:244`.
- `keys.rs:564-579` `Context` has the seven variants the README's "seven contexts" claim names, and `keys.rs:1312` asserts `Ctrl+C` resolves to nothing in `TooSmall`, which is what the README's too-small row implies by listing only `Ctrl+D`.
- `README.md:189-201` §10 EXIT CODES matches `lib.rs:178-197` and `main.rs:9` for 0, 1, 2 and 101, and `terminal.rs:204` installs the three handlers the 128+N row describes.
- `README.md:101` documents `--version` and its output shape, which `lib.rs:88-96` prints and `bots.cjs:2001` parses.
- `view/overlay.rs:145-161` caps the numbered options at nine and adds a `more` line for the rest, matching the README's `1` to `9` row.

## Ruled Out

- **The KEYS table names a binding the code lacks.** Ruled out: every row resolves in the context it names, and the too-small screen's single row matches `keys.rs:244` and the assertion at `keys.rs:1312`.
- **The overlay can draw a tenth numbered option the key table cannot reach.** Ruled out: `overlay.rs:145-152` takes nine and `keys.rs:335` binds a digit, so the tenth option is drawn as a `more` line rather than a number.
- **The exit-code table names a code the binary does not return.** Ruled out: `lib.rs:178-197` returns 0, 1 and 2, `main.rs:9` passes the code out, and 101 is Rust's panic default.
- **`--version` is undocumented.** Ruled out: `README.md:101` documents it and its output shape.

## Next Focus

- Dimension: maintainability
- Frontier node: F-1-007
- Focus area: `.skilled/crates/bots-tui/src/{state,keys,view/panes}.rs` for pattern compliance and safe follow-on change cost; then the remaining seeded rows F001, F002, F014 to F024
- Reason: traceability closed `F-1-007` with one P2. Maintainability is the last uncovered dimension, and the remaining seeded rows are mostly playbook and router coverage gaps that belong to it.
- Rotation status: `F-1-007` correctness, security and traceability complete; maintainability next.
- Blocked/productive carry-forward: productive — reading the FLAGS section against the parser found the one doc gap the earlier crate passes had not.
- Required evidence: file:line for every finding; each seeded row reached cited by its F id.

Review verdict: CONDITIONAL
