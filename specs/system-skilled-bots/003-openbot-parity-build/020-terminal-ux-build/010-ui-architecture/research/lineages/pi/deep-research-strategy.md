# Deep Research Strategy

**Topic**: Research how to make the bots-ui terminal app (the Rust ratatui 0.30 crate at `.skilled/crates/bots-tui`) as easy to style as a web page with CSS, give it a library of named visual components with a gallery, and give it clear file names, folders, and one direction of dependency between state, logic and drawing.

**Session**: fanout-pi-1796250711087-ks73d0 (lineage `pi`, generation 1)
**Spec folder**: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture
**Iteration budget**: 5 | **Convergence threshold**: 0.05 | **Stop policy**: max-iterations | **Depth mode**: default

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] RQ1 component inventory: every visual part the bots-tui crate draws with its drawing function, file and line, inputs, states and every style decision with its file and line
- [x] RQ2 how others organise styling, components, galleries and folders: context repos with a terminal part and outside projects such as Textual TCSS, Lip Gloss, Bubbles, ratatui templates, helix, gitui, yazi, zellij, lazygit
- [x] RQ3 what ratatui 0.30 and the crate's existing dependencies give without a new dependency for style patching, widgets, symbol sets and buffer assertions
- [x] RQ4 ranked styling options with cost, risk and crate needs, weighed against the state-root rule, child 020.005 theme ownership and NO_COLOR, --ascii, TERM=dumb and colour tiers
- [x] RQ5 ranked component library and gallery options that draw every component in every state from fixtures into PNG captures, plus a component reference document
- [x] RQ6 ranked layout and module-graph options with an enforced import direction, a split plan for state.rs, keys.rs, view/panes.rs and cli.rs, and the tests that prove no drawn byte or key changes

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS

- Not implementing any change: the crate under `.skilled/crates/bots-tui` and everything else under `.skilled` is read-only for this run.
- Not choosing the new visual look (owned by child 020.009) or the key bindings (owned by child 020.001).
- Not adding a dependency to `Cargo.toml`.
- Not copying Anthropic or Orca branding.
- Not enabling any bot to start, queue, schedule or answer another bot.

---

## 5. STOP CONDITIONS

- Five iterations reached (stop policy `max-iterations`).
- All six questions answered with cited evidence.
- Every remaining-path blocker is recorded as UNKNOWN with the reason it could not be checked.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- RQ1 component inventory: every visual part the bots-tui crate draws with its drawing function, file and line, inputs, states and every style decision with its file and line
- RQ2 how others organise styling, components, galleries and folders: context repos with a terminal part and outside projects such as Textual TCSS, Lip Gloss, Bubbles, ratatui templates, helix, gitui, yazi, zellij, lazygit
- RQ3 what ratatui 0.30 and the crate's existing dependencies give without a new dependency for style patching, widgets, symbol sets and buffer assertions
- RQ4 ranked styling options with cost, risk and crate needs, weighed against the state-root rule, child 020.005 theme ownership and NO_COLOR, --ascii, TERM=dumb and colour tiers
- RQ5 ranked component library and gallery options that draw every component in every state from fixtures into PNG captures, plus a component reference document
- RQ6 ranked layout and module-graph options with an enforced import direction, a split plan for state.rs, keys.rs, view/panes.rs and cli.rs, and the tests that prove no drawn byte or key changes

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- grepping for the drawing primitives before reading gave a one-line proof of where drawing lives, which turned the largest file (`state.rs`, 6400 lines) into a non-target and freed the budget for `panes.rs` and `overlay.rs` where the parts actually are. (iteration 1)
- manifest-first detection answered "which has a terminal part" in one grep per repository, before any file reading, which is why the eight non-terminal repositories cost almost nothing. (iteration 2)
- reading the facade's `Cargo.toml` features first settled "what is already on" in one file; without it the widget and crossterm findings would have been guesses. (iteration 3)
- reading the owning child's decision rows before ranking turned the palette question from a design choice into a fixed constraint, which removed two candidate designs (palette-in-file and theme-in-file) before any cost was estimated. (iteration 4)
- reading 008's decisions before ranking the gallery turned most of the gallery design into reuse (fixtures, sizes, settle rule, 87 slugs), so the ranking measured only the genuinely new part: naming the components and the PNG destination. (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- the first attempt to count "style numbers outside theme.rs" with a broad numeric regex returned about two hundred hits because test modules are full of fixture numbers; the honest result is the smaller list of structural decisions, not the regex count, and the finding now says both. (iteration 1)
- fetching rendered GitHub pages produced navigation soup; raw README and book files carried the real mechanism, so the evidence that survived is the raw set plus two documentation sites whose text is in the HTML. (iteration 2)
- the first lookup assumed `src/style.rs` in the `ratatui` package; 0.30 splits into `ratatui-core`, so the path was wrong and the second attempt found the real files by listing the sibling crates. (iteration 3)
- the first ranking draft put "small style file the app reads" at rank 1 by ease alone; the state-root and no-state-file evidence moved it to rank 3 and made the combined option the only one that keeps both the ease and the existing guarantees. (iteration 4)
- the first layout draft put `components/` inside `view/` and kept the `state` → `view` edge, which would have left the one forbidden import in place; the DAG in finding 7 only appeared after listing each folder's allowed imports first. (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### `insta` as the snapshot library: it is a new dev-dependency, and the crate already has design-frame goldens and a fixture loader that do the same job without a crate. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: `insta` as the snapshot library: it is a new dev-dependency, and the crate already has design-frame goldens and a fixture loader that do the same job without a crate.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `insta` as the snapshot library: it is a new dev-dependency, and the crate already has design-frame goldens and a fixture loader that do the same job without a crate.

### `openhuman-tui/src/views/` could not be listed: `render.rs` declares `mod views;` but no `src/views` directory appeared under a shallow listing, so the split inside `views` is UNKNOWN. What is confirmed is the declaration and the two region functions in `render.rs`. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: `openhuman-tui/src/views/` could not be listed: `render.rs` declares `mod views;` but no `src/views` directory appeared under a shallow listing, so the split inside `views` is UNKNOWN. What is confirmed is the declaration and the two region functions in `render.rs`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `openhuman-tui/src/views/` could not be listed: `render.rs` declares `mod views;` but no `src/views` directory appeared under a shallow listing, so the split inside `views` is UNKNOWN. What is confirmed is the declaration and the two region functions in `render.rs`.

### `Style::from_str` does not exist; only `Color` implements `FromStr`. So a style file cannot hand a whole `Style` string to ratatui, but it can hand each colour string to `Color::from_str` and each modifier name to a lookup over the nine `Modifier` flags. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: `Style::from_str` does not exist; only `Color` implements `FromStr`. So a style file cannot hand a whole `Style` string to ratatui, but it can hand each colour string to `Color::from_str` and each modifier name to a lookup over the nine `Modifier` flags.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `Style::from_str` does not exist; only `Color` implements `FromStr`. So a style file cannot hand a whole `Style` string to ratatui, but it can hand each colour string to `Color::from_str` and each modifier name to a lookup over the nine `Modifier` flags.

### A component reference generated from the code: the code carries no doc comments per drawn part today, so generation would invent a structure before the components exist; a short hand-written reference that names each element and its states is the smaller first step. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:168] -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A component reference generated from the code: the code carries no doc comments per drawn part today, so generation would invent a structure before the components exist; a short hand-written reference that names each element and its states is the smaller first step. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:168]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A component reference generated from the code: the code carries no doc comments per drawn part today, so generation would invent a structure before the components exist; a short hand-written reference that names each element and its states is the smaller first step. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:168]

### A CSS-like selector engine with specificity and a cascade: TCSS gets that from a widget DOM with classes and ids, and this crate has no widget tree to select into; the nearest honest equivalent is a component id keyed style table. [SOURCE: https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/CSS.md] -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A CSS-like selector engine with specificity and a cascade: TCSS gets that from a widget DOM with classes and ids, and this crate has no widget tree to select into; the nearest honest equivalent is a component id keyed style table. [SOURCE: https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/CSS.md]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A CSS-like selector engine with specificity and a cascade: TCSS gets that from a widget DOM with classes and ids, and this crate has no widget tree to select into; the nearest honest equivalent is a component id keyed style table. [SOURCE: https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/CSS.md]

### A module-privacy enforcement of the import direction was tested against Rust semantics and rejected: sibling modules in one crate can name each other through `crate::`, so privacy cannot express "state may not import components"; only `pub(in crate::…)` re-export tricks could, at the cost of contorting the tree for the compiler's benefit rather than the reader's. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A module-privacy enforcement of the import direction was tested against Rust semantics and rejected: sibling modules in one crate can name each other through `crate::`, so privacy cannot express "state may not import components"; only `pub(in crate::…)` re-export tricks could, at the cost of contorting the tree for the compiler's benefit rather than the reader's.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A module-privacy enforcement of the import direction was tested against Rust semantics and rejected: sibling modules in one crate can name each other through `crate::`, so privacy cannot express "state may not import components"; only `pub(in crate::…)` re-export tricks could, at the cost of contorting the tree for the compiler's benefit rather than the reader's.

### A per-user file with no app-owned file (rank 4 alone): it cannot be tested through the crate's frame tests without injecting a home path, and it makes the app's own defaults invisible; the evidence from gitui and lazygit shows the pattern works only when the default is complete and the user file is override-only. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A per-user file with no app-owned file (rank 4 alone): it cannot be tested through the crate's frame tests without injecting a home path, and it makes the app's own defaults invisible; the evidence from gitui and lazygit shows the pattern works only when the default is complete and the user file is override-only.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A per-user file with no app-owned file (rank 4 alone): it cannot be tested through the crate's frame tests without injecting a home path, and it makes the app's own defaults invisible; the evidence from gitui and lazygit shows the pattern works only when the default is complete and the user file is override-only.

### A storybook-style web gallery: it needs a browser, a server and a templating layer, and Orca's fixture explorer is a web app; the terminal equivalent is a binary that draws into a terminal or a buffer, which `TestBackend` already gives. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-explorer.tsx:1] -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A storybook-style web gallery: it needs a browser, a server and a templating layer, and Orca's fixture explorer is a web app; the terminal equivalent is a binary that draws into a terminal or a buffer, which `TestBackend` already gives. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-explorer.tsx:1]
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A storybook-style web gallery: it needs a browser, a server and a templating layer, and Orca's fixture explorer is a web app; the terminal equivalent is a binary that draws into a terminal or a buffer, which `TestBackend` already gives. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-explorer.tsx:1]

### A workspace split into `bots-tui-core` and `bots-tui-view`: it changes the manifest and the build for a layering rule that a source-reading test can enforce for free. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A workspace split into `bots-tui-core` and `bots-tui-view`: it changes the manifest and the build for a layering rule that a source-reading test can enforce for free.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A workspace split into `bots-tui-core` and `bots-tui-view`: it changes the manifest and the build for a layering rule that a source-reading test can enforce for free.

### Absolute colours in the style file as the first version: they break PD-18's Mono-first rule and cannot be verified against the four palettes. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Absolute colours in the style file as the first version: they break PD-18's Mono-first rule and cannot be verified against the four palettes.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Absolute colours in the style file as the first version: they break PD-18's Mono-first rule and cannot be verified against the four palettes.

### Assuming `ratatui` has a `Style` deserializer available by default: the `serde` feature is off and the crate's `Cargo.toml` does not enable it, so the deserialization claim would have been wrong without the feature check. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Assuming `ratatui` has a `Style` deserializer available by default: the `serde` feature is off and the crate's `Cargo.toml` does not enable it, so the deserialization claim would have been wrong without the feature check.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Assuming `ratatui` has a `Style` deserializer available by default: the `serde` feature is off and the crate's `Cargo.toml` does not enable it, so the deserialization claim would have been wrong without the feature check.

### Enabling `ratatui/serde` to store `Style` directly: it would deserialize `Style` but still leave the closed-key validation and the Mono-first rule to hand-written code, so it does not remove the loader, only its field mapping. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Enabling `ratatui/serde` to store `Style` directly: it would deserialize `Style` but still leave the closed-key validation and the Mono-first rule to hand-written code, so it does not remove the loader, only its field mapping.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Enabling `ratatui/serde` to store `Style` directly: it would deserialize `Style` but still leave the closed-key validation and the Mono-first rule to hand-written code, so it does not remove the loader, only its field mapping.

### Hunting for a terminal part in `OpenBot-main`, `OpenGhost-main`, `turnstone-main`, `hermes-muse-main`, `rakazo-main`, `buzz-main`, `OpenMausBot-main` and `tinychannels-main` beyond the manifest and directory greps: none declares `ratatui` or `ink`, and the topic only asks which of them has a terminal part and where, so a deeper read would cost budget with no answer to change. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Hunting for a terminal part in `OpenBot-main`, `OpenGhost-main`, `turnstone-main`, `hermes-muse-main`, `rakazo-main`, `buzz-main`, `OpenMausBot-main` and `tinychannels-main` beyond the manifest and directory greps: none declares `ratatui` or `ink`, and the topic only asks which of them has a terminal part and where, so a deeper read would cost budget with no answer to change.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Hunting for a terminal part in `OpenBot-main`, `OpenGhost-main`, `turnstone-main`, `hermes-muse-main`, `rakazo-main`, `buzz-main`, `OpenMausBot-main` and `tinychannels-main` beyond the manifest and directory greps: none declares `ratatui` or `ink`, and the topic only asks which of them has a terminal part and where, so a deeper read would cost budget with no answer to change.

### Live reload as a first version: no watcher dependency exists, and a restart already re-reads argv, so the ease it adds does not pay for the failure mode. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Live reload as a first version: no watcher dependency exists, and a restart already re-reads argv, so the ease it adds does not pay for the failure mode.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Live reload as a first version: no watcher dependency exists, and a restart already re-reads argv, so the ease it adds does not pay for the failure mode.

### Looking for a hidden component layer (a `components/`, `widgets/` or `style/` module): `src/` holds only `app.rs`, `cli.rs`, `data.rs`, `event.rs`, `keys.rs`, `lib.rs`, `main.rs`, `model.rs`, `state.rs`, `terminal.rs`, `theme.rs` and `view/`, so the "library of named visual components" the operator asked for does not exist as a module boundary; the nearest thing is the private `Body`/`Pane`/`Geometry`/`Composer` structs inside `view/panes.rs`. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Looking for a hidden component layer (a `components/`, `widgets/` or `style/` module): `src/` holds only `app.rs`, `cli.rs`, `data.rs`, `event.rs`, `keys.rs`, `lib.rs`, `main.rs`, `model.rs`, `state.rs`, `terminal.rs`, `theme.rs` and `view/`, so the "library of named visual components" the operator asked for does not exist as a module boundary; the nearest thing is the private `Body`/`Pane`/`Geometry`/`Composer` structs inside `view/panes.rs`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a hidden component layer (a `components/`, `widgets/` or `style/` module): `src/` holds only `app.rs`, `cli.rs`, `data.rs`, `event.rs`, `keys.rs`, `lib.rs`, `main.rs`, `model.rs`, `state.rs`, `terminal.rs`, `theme.rs` and `view/`, so the "library of named visual components" the operator asked for does not exist as a module boundary; the nearest thing is the private `Body`/`Pane`/`Geometry`/`Composer` structs inside `view/panes.rs`.

### Reading `src/state.rs` in full (6400 lines) to find drawing code: the `use crate::` grep and the zero counts for `Style::default`/`render_widget` in every non-view module already prove drawing does not happen there, so a full read would spend the budget without changing the inventory. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading `src/state.rs` in full (6400 lines) to find drawing code: the `use crate::` grep and the zero counts for `Style::default`/`render_widget` in every non-view module already prove drawing does not happen there, so a full read would spend the budget without changing the inventory.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading `src/state.rs` in full (6400 lines) to find drawing code: the `use crate::` grep and the zero counts for `Style::default`/`render_widget` in every non-view module already prove drawing does not happen there, so a full read would spend the budget without changing the inventory.

### Reading every ratatui widget source: the widget directory listing plus `tabs.rs` and `block.rs` already answer "what exists and what it costs", and reading `list.rs`/`table.rs` would only matter once a component is chosen for them. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Reading every ratatui widget source: the widget directory listing plus `tabs.rs` and `block.rs` already answer "what exists and what it costs", and reading `list.rs`/`table.rs` would only matter once a component is chosen for them.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading every ratatui widget source: the widget directory listing plus `tabs.rs` and `block.rs` already answer "what exists and what it costs", and reading `list.rs`/`table.rs` would only matter once a component is chosen for them.

### The theme mechanism for zellij, atuin and television could not be confirmed from the pages fetched: zellij's README only links a configuration page, atuin's README does not mention themes, and television's README shows per-channel `cable/*.toml` config. Those three are UNKNOWN here rather than inferred. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: The theme mechanism for zellij, atuin and television could not be confirmed from the pages fetched: zellij's README only links a configuration page, atuin's README does not mention themes, and television's README shows per-channel `cable/*.toml` config. Those three are UNKNOWN here rather than inferred.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: The theme mechanism for zellij, atuin and television could not be confirmed from the pages fetched: zellij's README only links a configuration page, atuin's README does not mention themes, and television's README shows per-channel `cable/*.toml` config. Those three are UNKNOWN here rather than inferred.

### Treating `theme.rs` as the style registry for widths: the search for width and padding literals returned no hits in `theme.rs`, so the file cannot be the width owner today. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating `theme.rs` as the style registry for widths: the search for width and padding literals returned no hits in `theme.rs`, so the file cannot be the width owner today.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating `theme.rs` as the style registry for widths: the search for width and padding literals returned no hits in `theme.rs`, so the file cannot be the width owner today.

### Treating GitHub HTML pages as the evidence source: the rendered HTML is mostly navigation; raw `README`/book files carried the mechanism in a few kilobytes, so each claim cites the raw document where one existed. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating GitHub HTML pages as the evidence source: the rendered HTML is mostly navigation; raw `README`/book files carried the mechanism in a few kilobytes, so each claim cites the raw document where one existed.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating GitHub HTML pages as the evidence source: the rendered HTML is mostly navigation; raw `README`/book files carried the mechanism in a few kilobytes, so each claim cites the raw document where one existed.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- Looking for a hidden component layer (a `components/`, `widgets/` or `style/` module): `src/` holds only `app.rs`, `cli.rs`, `data.rs`, `event.rs`, `keys.rs`, `lib.rs`, `main.rs`, `model.rs`, `state.rs`, `terminal.rs`, `theme.rs` and `view/`, so the "library of named visual components" the operator asked for does not exist as a module boundary; the nearest thing is the private `Body`/`Pane`/`Geometry`/`Composer` structs inside `view/panes.rs`. (iteration 1)
- Reading `src/state.rs` in full (6400 lines) to find drawing code: the `use crate::` grep and the zero counts for `Style::default`/`render_widget` in every non-view module already prove drawing does not happen there, so a full read would spend the budget without changing the inventory. (iteration 1)
- Treating `theme.rs` as the style registry for widths: the search for width and padding literals returned no hits in `theme.rs`, so the file cannot be the width owner today. (iteration 1)
- `openhuman-tui/src/views/` could not be listed: `render.rs` declares `mod views;` but no `src/views` directory appeared under a shallow listing, so the split inside `views` is UNKNOWN. What is confirmed is the declaration and the two region functions in `render.rs`. (iteration 2)
- Hunting for a terminal part in `OpenBot-main`, `OpenGhost-main`, `turnstone-main`, `hermes-muse-main`, `rakazo-main`, `buzz-main`, `OpenMausBot-main` and `tinychannels-main` beyond the manifest and directory greps: none declares `ratatui` or `ink`, and the topic only asks which of them has a terminal part and where, so a deeper read would cost budget with no answer to change. (iteration 2)
- The theme mechanism for zellij, atuin and television could not be confirmed from the pages fetched: zellij's README only links a configuration page, atuin's README does not mention themes, and television's README shows per-channel `cable/*.toml` config. Those three are UNKNOWN here rather than inferred. (iteration 2)
- Treating GitHub HTML pages as the evidence source: the rendered HTML is mostly navigation; raw `README`/book files carried the mechanism in a few kilobytes, so each claim cites the raw document where one existed. (iteration 2)
- `Style::from_str` does not exist; only `Color` implements `FromStr`. So a style file cannot hand a whole `Style` string to ratatui, but it can hand each colour string to `Color::from_str` and each modifier name to a lookup over the nine `Modifier` flags. (iteration 3)
- Assuming `ratatui` has a `Style` deserializer available by default: the `serde` feature is off and the crate's `Cargo.toml` does not enable it, so the deserialization claim would have been wrong without the feature check. (iteration 3)
- Reading every ratatui widget source: the widget directory listing plus `tabs.rs` and `block.rs` already answer "what exists and what it costs", and reading `list.rs`/`table.rs` would only matter once a component is chosen for them. (iteration 3)
- A CSS-like selector engine with specificity and a cascade: TCSS gets that from a widget DOM with classes and ids, and this crate has no widget tree to select into; the nearest honest equivalent is a component id keyed style table. [SOURCE: https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/CSS.md] (iteration 4)
- A per-user file with no app-owned file (rank 4 alone): it cannot be tested through the crate's frame tests without injecting a home path, and it makes the app's own defaults invisible; the evidence from gitui and lazygit shows the pattern works only when the default is complete and the user file is override-only. (iteration 4)
- Absolute colours in the style file as the first version: they break PD-18's Mono-first rule and cannot be verified against the four palettes. (iteration 4)
- Enabling `ratatui/serde` to store `Style` directly: it would deserialize `Style` but still leave the closed-key validation and the Mono-first rule to hand-written code, so it does not remove the loader, only its field mapping. (iteration 4)
- Live reload as a first version: no watcher dependency exists, and a restart already re-reads argv, so the ease it adds does not pay for the failure mode. (iteration 4)
- `insta` as the snapshot library: it is a new dev-dependency, and the crate already has design-frame goldens and a fixture loader that do the same job without a crate. (iteration 5)
- A component reference generated from the code: the code carries no doc comments per drawn part today, so generation would invent a structure before the components exist; a short hand-written reference that names each element and its states is the smaller first step. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:168] (iteration 5)
- A module-privacy enforcement of the import direction was tested against Rust semantics and rejected: sibling modules in one crate can name each other through `crate::`, so privacy cannot express "state may not import components"; only `pub(in crate::…)` re-export tricks could, at the cost of contorting the tree for the compiler's benefit rather than the reader's. (iteration 5)
- A storybook-style web gallery: it needs a browser, a server and a templating layer, and Orca's fixture explorer is a web app; the terminal equivalent is a binary that draws into a terminal or a buffer, which `TestBackend` already gives. [SOURCE: specs/system-skilled-bots/context/orca-main/src/renderer/src/component-fixtures/component-fixture-explorer.tsx:1] (iteration 5)
- A workspace split into `bots-tui-core` and `bots-tui-view`: it changes the manifest and the build for a layering rule that a source-reading test can enforce for free. (iteration 5)

<!-- /ANCHOR:ruled-out-directions -->

---

<!-- ANCHOR:divergence-frontier -->
## 10A. SATURATED DIRECTIONS AND DIVERGENCE FRONTIER
- Completed pivots: 0
- Failed pivots: 0
- Audited overrides: 0
- Saturated: none yet
- Pivot lineage: none yet
- Remaining frontier: none recorded

<!-- /ANCHOR:divergence-frontier -->

---

<!-- ANCHOR:carried-forward-open-questions -->
## 11A. CARRIED-FORWARD OPEN QUESTIONS
[None yet]

<!-- /ANCHOR:carried-forward-open-questions -->

---

<!-- ANCHOR:next-focus -->
## 11. NEXT FOCUS
[All tracked questions are resolved]

<!-- /ANCHOR:next-focus -->

---

<!-- MACHINE-OWNED: END -->
## 12. KNOWN CONTEXT

Resource map: not present for this spec folder; skipping coverage gate.

Bounded context snapshot:

- Source pointers: `.skilled/crates/bots-tui/src/{lib,main,app,event,keys,state,model,data,cli,terminal,theme}.rs` and `src/view/{mod,header,tabs,banner,footer,panes,overlay}.rs`; `README.md`, `src/README.md`, `src/view/README.md`; `tests/`.
- Related children: `020.005` rendering and theme (TX-17 owns `--theme` and the four palettes), `020.008` screen captures (existing capture harness), `020.009` the new look, `020.001` keys.
- Integration points: `ratatui` 0.30.2 source under `~/.cargo/registry/src`, the crate's `Cargo.toml` dependency set, the state-root rule for app-owned files.
- Constraints: read-only research; no new dependency; no drawn byte or key change in a restructure; no option, trait or layer without a user that exists today.

---

## 13. RESEARCH BOUNDARIES

- Max iterations: 5
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branch: new (fan-out lineage, no resume)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A
- Canonical pause sentinel: `research/.deep-research-pause`
- Current generation: 1
- Started: 2026-12-02
