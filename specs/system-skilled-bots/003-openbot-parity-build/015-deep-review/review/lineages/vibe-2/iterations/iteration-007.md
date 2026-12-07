# Review Iteration 007

## Dispatcher

- Mode: review, lineage `vibe-2`, session `fanout-vibe-2-1795942815799-kltu0c`, generation 1, lineageMode `new`.
- Frontier node: `F-1-007` (depth 1 of 3), dimension `maintainability`.
- Operator review focus: cross-phase records two phases both write, docs that name a verb, flag, field or file the code lacks, and tests that assert a stale shape. This iteration addressed the focus through the record a phase 014 rebuttal filed: seeded row `F014` claims the crate follows neither of two Rust rules, and the evidence shows one of the two was fixed by the style pass while the other still holds. The row's own line numbers are stale, which is itself the drift the focus names.
- Sources read: `.skilled/crates/bots-tui/src/{lib,main,cli,terminal}.rs`, `.skilled/skills/sk-code/sk-code-skilled/references/rust/style-guide/overview-and-file-header.md`, `review/seeded-findings.json`.

## Files Reviewed

- `.skilled/crates/bots-tui/src/lib.rs:1-12`
- `.skilled/crates/bots-tui/src/main.rs:1-12`
- `.skilled/crates/bots-tui/src/cli.rs:190-205`
- `.skilled/crates/bots-tui/src/terminal.rs:200-225,375-390`
- `.skilled/skills/sk-code/sk-code-skilled/references/rust/style-guide/overview-and-file-header.md:45-100`

## Findings - New

### P0 Findings

None.

### P1 Findings

None.

### P2 Findings

1. **Neither crate root declares the safety attribute the style guide requires** -- `.skilled/crates/bots-tui/src/lib.rs:1` -- `lib.rs` opens with the `// MODULE:` header at `:1-3` and `main.rs` with its own at `:1-3`, and neither file carries a crate-root attribute of any kind. The crate holds five `unsafe` blocks — `terminal.rs:207,211,217,382` and `cli.rs:198` — so it is a boundary crate rather than a pure-core one, and `references/rust/style-guide/overview-and-file-header.md:53` requires `#![deny(unsafe_op_in_unsafe_fn)]` at the crate root for that case, with `:75-76` fixing the placement as "at the crate root" and "before the module header". The blocks themselves are sound: each carries a `// SAFETY:` comment and the crate passes fmt, clippy and its tests, so this is a checklist gap rather than a live defect. Confirms the second half of seeded `F014` (source `F-01`) and refutes its first half: 18 files under `src/` do carry the `// MODULE:` header the row says is missing, `lib.rs:2` and `main.rs:2` among them, so the style pass fixed that half after the row was filed. The row's cited lines are stale for the same reason — it names `cli.rs:176` and `terminal.rs:176,180,186,347`, while the blocks now sit at `cli.rs:198` and `terminal.rs:207,211,217,382`.
   Finding class: maintainability
   Scope proof: `src/lib.rs`, `src/main.rs`, `src/cli.rs` and `src/terminal.rs` are all in `review-scope-files.txt`; the style guide is cited as the rule the row names.
   Affected surface hints: `.skilled/crates/bots-tui/src/lib.rs`, `.skilled/crates/bots-tui/src/main.rs`
   Case: a reviewer applies the Rust checklist to the crate, reaches the crate-root attribute item, finds neither root declares one, and cannot tell from the file whether the omission was considered or overlooked.

## Traceability Checks

| Protocol | Status | Evidence | Summary |
|----------|--------|----------|---------|
| `spec_code` | pass | `overview-and-file-header.md:52-54,74-76` against `lib.rs:1-3` and `main.rs:1-3` | The rule is stated for both crate kinds and the crate is the boundary kind, so the applicable attribute is `#![deny(unsafe_op_in_unsafe_fn)]`; neither root declares it. |
| `checklist_evidence` | partial | `review/seeded-findings.json` row F014 | Eleven of the 24 seeded rows reached (F003, F004, F005, F006, F007, F008, F009, F010, F011, F013, F014). F014 is confirmed in part and refuted in part. 13 rows not yet reached. |

## Integration Evidence

- `.skilled/skills/sk-code/sk-code-skilled/references/rust/style-guide/overview-and-file-header.md:51-54` states the rule as "No `unsafe` without a documented invariant and tests", with `#![forbid(unsafe_code)]` for a pure-core crate and `#![deny(unsafe_op_in_unsafe_fn)]` for a boundary crate. `:74-76` fixes the placement before the module header, which is the order the crate's own header convention already follows.
- `.skilled/crates/bots-tui/README.md:245` states the crate is MIT and `:33` fixes the design-copy order; neither bears on the attribute, so the finding rests on the style guide alone.

## Edge Cases

- The seeded row rates `F014` P1 while its own source rates it P2 (`ownSeverity: "P2"`). The evidence supports P2: the blocks carry SAFETY comments, the crate passes fmt, clippy and its tests, and the missing attribute changes no behaviour. The finding records the downgrade rather than carrying the seeded P1 forward.
- The reducer's Next Focus named `F-1-002` for maintainability, while the only maintainability evidence this iteration reached is in `F-1-007`. The iteration worked `F-1-007` because the seeded row and the style guide are both there, and records the deviation here rather than splitting one finding across two nodes.
- The row's line numbers no longer match the code. That is expected after the style pass and is recorded as part of the finding rather than as a separate defect, because a seeded row's line numbers are a snapshot of when it was filed.

## Confirmed-Clean Surfaces

- `src/lib.rs:1-3` and `src/main.rs:1-3` both carry the `// MODULE:` header in the box form the style guide fixes at `overview-and-file-header.md:71-73`, with the module documentation after it and before the imports.
- 18 files under `src/` carry a `// MODULE:` header, so the header rule is met across the crate rather than only at the two roots.
- `terminal.rs:207,211,217,382` and `cli.rs:198`: each `unsafe` block carries an adjacent `// SAFETY:` comment stating the invariant, which is the other half of the style guide's rule at `:54`.

## Ruled Out

- **No file under `src/` carries the mandatory `// MODULE:` header.** Ruled out: 18 files carry it, `lib.rs:2` and `main.rs:2` among them, so this half of seeded `F014` no longer holds.
- **An `unsafe` block lacks a documented invariant.** Ruled out: every one of the five carries an adjacent `// SAFETY:` comment.
- **The crate is a pure-core crate and so needs `#![forbid(unsafe_code)]`.** Ruled out: it calls `libc::sigaction` at `terminal.rs:207-217`, so it is the boundary kind and the applicable attribute is `#![deny(unsafe_op_in_unsafe_fn)]`.

## Next Focus

- Dimension: maintainability
- Frontier node: F-1-002
- Focus area: `.skilled/skills/system-skilled-bots/runtime/lib/{runner,dispatch,apps,posture,isolation,delivery}.ts` for pattern compliance and safe follow-on change cost; then the remaining seeded rows F001, F002, F015 to F024
- Reason: maintainability is now covered on `F-1-007`; the reducer's rotation names `F-1-002` for the same dimension, and the remaining seeded rows are mostly playbook and router coverage gaps that belong to it.
- Rotation status: `F-1-007` all four dimensions complete; `F-1-002` maintainability next.
- Blocked/productive carry-forward: productive — reading the seeded row against the style guide separated the half that was fixed from the half that still holds.
- Required evidence: file:line for every finding; each seeded row reached cited by its F id.

Review verdict: CONDITIONAL
