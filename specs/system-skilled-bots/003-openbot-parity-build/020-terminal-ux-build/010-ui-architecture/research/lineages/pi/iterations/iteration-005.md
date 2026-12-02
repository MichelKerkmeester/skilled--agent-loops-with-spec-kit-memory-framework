# Iteration 5: RQ5 component library and gallery, RQ6 folder layout and module graph

## Focus

Two remaining questions at once, because they share the same decision: RQ5 ranks the component-library and gallery options (a library that draws every component in every state from fixtures, PNG captures in the skill folder, a short component reference document), and RQ6 ranks the folder layout and module graph, the enforced import direction, the split plan for the four large files, and the tests that prove no drawn byte and no key changed.

## Actions Taken

1. Read child 008's `spec.md` scope, decisions D2, D4-D8 and the specified shot rows for the existing capture harness, its inventory, its sizes and its 87 required slugs.
2. Listed every test target in `tests/` with its line count and a sample of its test functions, to establish what already proves drawn bytes and keys.
3. Read `tests/common/frames.rs` for the design-frame loader and `tests/render_keys.rs` for the "every bound label is drawn" test.
4. Reused iteration 1's inventory of drawn parts, iteration 3's `Widget`/`TestBackend` evidence and iteration 4's style ranking as the inputs to the layout options.
5. Ranked both question sets and checked each rank against the topic's hard limits (no new dependency, no drawn byte or key change, no layer without a user today, nothing under `.skilled` changed by this research).

## Findings

1. The crate already has the seed of a component contract, so a library is a naming and splitting job, not an invention: `view/panes.rs` defines one `Pane { name, verb }`, one `Body { title, lines, detail }`, one `Geometry { list, rule, detail, visible, width }` and one `Composer`, and every list tab builds one of them; `view/mod.rs` adds the palette, help and confirm-line panels. A named component library would put a name on each of these and on the row and detail builders that currently live as private functions. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:119] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:127] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:137] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:151]

2. The gallery already exists as a specification, without the name: child 008 requires 87 state slugs, an `inventory.md` "of every screen and UI state derived from the crate source", four sizes (140x40 wide, 100x30 narrow, 23x8 floor, 24x8 tight), mono and ASCII rows, and a re-runnable harness in `scratch/capture` that drives the real binary through tmux. A component gallery that draws every component in every state would reuse its fixtures, its sizes and its settle rule rather than invent a second harness. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:83] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:99] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:102]

3. There is a real conflict about where PNGs may land: the topic asks for captures in `.skilled/skills/system-skilled-bots/assets/screenshots/components/`, while 008's D2 says the harness "writes no file under `.skilled/`" because it is spec-folder tooling under `$H`, and its out-of-scope list repeats "Any file under `.skilled/`". Both statements cannot hold for one harness; either the gallery capture is a separate, skill-owned step with its own owner, or 008's D2 is amended. This is recorded as contradictory evidence, not resolved here. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:103] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:126]

4. The crate's test surface already proves drawn bytes and keys, which is what a restructure must not change: `tests/common/frames.rs` loads a design frame by heading and size from `design/mockups.md` and pads it to width, so a test compares drawn rows against the design text; `tests/render_keys.rs` carries `every_bound_label_is_drawn`, and `tests/pty_smoke.rs` drives a real pseudo-terminal including answer flow, hangup and SIGTERM paths. The crate's own README states each code folder carries its own README, so a component reference has a place to live. [SOURCE: .skilled/crates/bots-tui/tests/common/frames.rs:14] [SOURCE: .skilled/crates/bots-tui/tests/render_keys.rs:195] [SOURCE: .skilled/crates/bots-tui/tests/pty_smoke.rs:685] [SOURCE: .skilled/crates/bots-tui/README.md:40]

5. The import graph has exactly one forbidden edge today and it is small: `state.rs:18` imports `view::overlay::ListLayout` because the reducer needs `layout` to know whether a picked row is fully visible and to page the list. Every other view → state import runs the allowed direction. So "one direction of dependency" is a one-edge fix plus a guard, not a rewrite. [SOURCE: .skilled/crates/bots-tui/src/state.rs:18] [SOURCE: .skilled/crates/bots-tui/src/README.md:47]

6. The four large files split along seams that already exist in their own structure: `state.rs` (6400 lines) by reducer domain (status, activity, inbox, routines, chat, palette, overlay, help) with its shared `wrap`, `palette_listed`, `context_stack` and `cond` helpers moved to a named support module; `keys.rs` (2264) by key context (main, list, palette, overlay, exit) keeping one `rows()` order because footer labels and `render_keys` depend on that order; `view/panes.rs` (2051) by tab (activity, inbox, routines, chat) plus the shared row/detail/composer builders; `cli.rs` (1497) by verb family (read, answer, chat) over the one `Program` spawn seam. [SOURCE: .skilled/crates/bots-tui/src/state.rs:13] [SOURCE: .skilled/crates/bots-tui/src/keys.rs:11] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:22] [SOURCE: .skilled/crates/bots-tui/src/cli.rs:829]

7. A layout that satisfies one direction: `state` (no UI import, and it owns the small `PromptLayout` value the reducer needs), `style` (imports `theme` only), `components` (imports `style`, `theme` and state data types), `screens` (imports `components` and `state`), and `app`/`view` (imports `screens`). That is a DAG with one honest consequence: the list-layout maths moves out of `view/overlay.rs` into `state` or into a `layout` module that both sides import, which is the one real code move the restructure forces. [SOURCE: .skilled/crates/bots-tui/src/state.rs:18] [SOURCE: .skilled/crates/bots-tui/src/view/overlay.rs:164]

8. The check that makes the direction enforceable without a dependency is a Rust test that reads the crate's own sources and asserts a per-folder allow-list of `use crate::` targets, with the current one forbidden edge as its first failing case until it is fixed. The crate already parses its own argv by hand, and 008 already reads the crate source to derive its inventory, so a source-reading test matches the repository's own habits. A module-privacy trick cannot do this in Rust between siblings, and `cargo` layering is a workspace change with more blast radius than the rule is worth. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:124] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:83]

9. Rank 1 for the component library: one `components` module with a named element per drawn part (header, tab bar, tab segment, rule, list pane body, activity row, inbox row, routine block, chat label, chat line, composer, detail block, detail field, banner, status row, footer key line, command palette, confirm line, help panel, overlay panel), each element a pure function from `(state data, theme, width)` to `Body`/`Line`s, plus a `--gallery` mode (or an `examples/gallery.rs`) that draws every element in every state from the crate's existing `tests/fixtures/payloads`, plus reuse of 008's harness for PNG, plus one component reference document. Cost M and risk low: the drawing code moves without changing a drawn byte if the same helpers are reused, and each element's states come from the same `PaneState`/`Phase`/`Role` enums that exist today. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:503] [SOURCE: .skilled/crates/bots-tui/tests/fixtures/payloads/README.md:1]

10. Rank 2 for the library: components as `Widget` implementations. Cost M-L and risk medium: `Widget` is a real contract (`draw(self, area, buf)`), but the current code composes `Body` values because several parts need a width and a theme rather than a buffer, and `StatefulWidget` would be needed for the composer's caret and the list windows, so the conversion adds a second drawing style beside the existing one. Rank 3: a gallery binary with no components module, which gives pictures without names; rank 4: buffer golden tests only, which prove bytes but produce no gallery and no reference. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/widgets/widget.rs:6] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/backend/test.rs:155]

11. The gallery's test strategy has three layers that all exist: per-element buffer tests through `TestBackend` (a component drawn at a fixed size in each state), the design-frame tests for whole screens (`tests/common/frames.rs` over `design/mockups.md`), and the 008 captured `.ans`/`.txt` frames as the pixel-level record. A PNG is a capture artifact, never the assertion; the assertion stays the buffer or the frame text. [SOURCE: .skilled/crates/bots-tui/tests/common/frames.rs:14] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:104]

12. Rank 1 for the layout: `src/screens/` (one module per tab: activity, inbox, routines, chat), `src/components/` (the named elements), `src/style/` (the style table of RQ4), `src/state/` (the reducer split by domain), keeping `theme.rs`, `keys.rs`, `cli.rs`, `data.rs`, `model.rs`, `event.rs`, `app.rs`, `terminal.rs` at the root, plus the source-reading guard test. Cost M-L, risk medium, and the risk is concentrated in the `state` ↔ list-layout edge and in the `keys.rs` table order. Rank 2: the same split kept inside `view/` (`view/screens`, `view/components`, `view/style`), which is cheaper but leaves `state` importing a view path unless the layout value moves anyway. Rank 3: keep the flat tree and add only the guard. Rank 4: split the crate into workspace crates, which costs a manifest and a build change for no drawn-byte benefit. [SOURCE: .skilled/crates/bots-tui/src/view/README.md:1] [SOURCE: .skilled/crates/bots-tui/Cargo.toml:1]

13. The move can be proved byte-identical by the tests that already exist plus two new ones: the design-frame tests and `render_keys` run unchanged before and after (they assert text, not module paths), `pty_smoke` proves keys and the answer flow unchanged, and the new `architecture` test proves the import rule. A frame captured by 008 before and after the move, at the same size and scenario, is the independent check that no drawn byte moved; a `keys` table snapshot from `keys::rows()` before and after is the independent check that no key moved. [SOURCE: .skilled/crates/bots-tui/tests/panes/snapshot.rs:1] [SOURCE: .skilled/crates/bots-tui/tests/chat/snapshot.rs:1] [SOURCE: .skilled/crates/bots-tui/tests/end_to_end.rs:33]

14. Both rank-1 answers stay inside the hard limits: no new dependency (the guard test reads text with `std`, the gallery uses the existing fixture payloads and `TestBackend`), no drawn byte or key change (the moves are pure relocations, and the tests above are the proof), no option, trait or layer without a user (every element named in finding 9 is drawn today, and the gallery's only new surface is a flag or an example target), and the new look stays with 020.009 while the keys stay with 020.001, because neither answer changes a colour, a glyph or a binding. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/spec.md:2] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/research/fanout-research-topic.txt:1] [SOURCE: .skilled/crates/bots-tui/Cargo.toml:14]

## Ruled Out

- A storybook-style web gallery: it needs a browser, a server and a templating layer, and Orca's fixture explorer is a web app; the terminal equivalent is a binary that draws into a terminal or a buffer, which `TestBackend` already gives. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-explorer.tsx:1]
- `insta` as the snapshot library: it is a new dev-dependency, and the crate already has design-frame goldens and a fixture loader that do the same job without a crate.
- A workspace split into `bots-tui-core` and `bots-tui-view`: it changes the manifest and the build for a layering rule that a source-reading test can enforce for free.
- A component reference generated from the code: the code carries no doc comments per drawn part today, so generation would invent a structure before the components exist; a short hand-written reference that names each element and its states is the smaller first step. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:168]

## Dead Ends

- A module-privacy enforcement of the import direction was tested against Rust semantics and rejected: sibling modules in one crate can name each other through `crate::`, so privacy cannot express "state may not import components"; only `pub(in crate::…)` re-export tricks could, at the cost of contorting the tree for the compiler's benefit rather than the reader's.

## Edge Cases

- Ambiguous input: "component library" could mean a public Rust API for third parties, or an internal vocabulary the crate uses on every screen. The narrow interpretation taken is internal: every named element is drawn today, and no public API is proposed, because no user outside this binary exists.
- Contradictory evidence: the PNG destination conflict in finding 3 (topic asks for `.skilled/.../assets/screenshots/components/`, 008 D2 bars a write under `.skilled/`). Both sides are cited and the conflict is left open for the plan to resolve by naming the owner of the skill-folder asset.
- Missing dependencies: none.
- Partial success: none.

## Sources Consulted

- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md`
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/spec.md`
- `.skilled/crates/bots-tui/README.md`
- `.skilled/crates/bots-tui/src/README.md`
- `.skilled/crates/bots-tui/src/view/README.md`
- `.skilled/crates/bots-tui/src/state.rs`
- `.skilled/crates/bots-tui/src/keys.rs`
- `.skilled/crates/bots-tui/src/cli.rs`
- `.skilled/crates/bots-tui/src/view/panes.rs`
- `.skilled/crates/bots-tui/src/view/overlay.rs`
- `.skilled/crates/bots-tui/tests/common/frames.rs`
- `.skilled/crates/bots-tui/tests/render_keys.rs`
- `.skilled/crates/bots-tui/tests/pty_smoke.rs`
- `.skilled/crates/bots-tui/tests/end_to_end.rs`
- `.skilled/crates/bots-tui/tests/fixtures/payloads/README.md`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/widgets/widget.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/backend/test.rs`
- `specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-explorer.tsx`

## Assessment

- New information ratio: 0.85
- Questions addressed: RQ5 component library and gallery options; RQ6 layout and module-graph options
- Questions answered: RQ5 ranked component library and gallery options that draw every component in every state from fixtures into PNG captures, plus a component reference document; RQ6 ranked layout and module-graph options with an enforced import direction, a split plan for state.rs, keys.rs, view/panes.rs and cli.rs, and the tests that prove no drawn byte or key changes

## Reflection

- What worked and why: reading 008's decisions before ranking the gallery turned most of the gallery design into reuse (fixtures, sizes, settle rule, 87 slugs), so the ranking measured only the genuinely new part: naming the components and the PNG destination.
- What did not work and why: the first layout draft put `components/` inside `view/` and kept the `state` → `view` edge, which would have left the one forbidden import in place; the DAG in finding 7 only appeared after listing each folder's allowed imports first.
- What I would do differently: for a layout question, write the allow-list before the folder names, not after.

## Questions Answered

- RQ5 ranked component library and gallery options that draw every component in every state from fixtures into PNG captures, plus a component reference document
- RQ6 ranked layout and module-graph options with an enforced import direction, a split plan for state.rs, keys.rs, view/panes.rs and cli.rs, and the tests that prove no drawn byte or key changes

## Questions Remaining

- None of the six questions. The synthesis still has to carry the inventories, the tables and the rejected patterns into `research.md`.

## Recommended Next Focus

Synthesis. Compile `research.md` in the required order and with the required exact table headers, carrying: the component inventory table from iterations 1 and 2, the module imports section, the how-others table, the ratatui capability section, the three ranked option tables with a why-rank-1 paragraph each, the `state.rs` split section, the test strategy, and the rejected patterns table, plus the open contradiction about the PNG destination.
