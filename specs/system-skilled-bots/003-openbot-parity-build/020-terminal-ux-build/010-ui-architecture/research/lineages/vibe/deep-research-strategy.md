# Deep Research Strategy - 010-ui-architecture (lineage: vibe)

## 1. OVERVIEW

### Purpose

Persistent brain for this fan-out lineage's research run. Records what to investigate, what worked, what failed, and where to focus next. Read at every iteration.

### Usage

- **Init:** written once at run open with Topic, Key Questions, Known Context, and Research Boundaries.
- **Per iteration:** the iteration narrative carries the evidence; the reducer refreshes What Worked/Failed, answered questions, carried-forward questions, ruled-out directions, and Next Focus.
- **Mutability:** analyst-owned sections remain stable; machine-owned sections are rewritten by the reducer after each iteration.

---

## 2. TOPIC

Research how to make the bots-ui terminal app (the Rust ratatui 0.30 crate at .skilled/crates/bots-tui) as easy to style as a web page with CSS, how to give it a proper library of named visual components with a gallery, and how to give it clear file names, folders and one direction of dependency between state, logic and drawing. Six research questions RQ1-RQ6 cover the component inventory, how others organise styling and galleries, what ratatui 0.30 gives without a new dependency, ranked styling options, ranked component-library and gallery options, and ranked layout and module-graph options.

---

<!-- ANCHOR:key-questions -->
## 3. KEY QUESTIONS (remaining)
- [x] What is the app's full component inventory, with the draw site, inputs, states and every style decision located by file and line, and which modules import which today
- [x] How do the context repos and the named outside projects organise styling, named components, component galleries and folder layout, and which of them has a terminal part
- [x] What does ratatui 0.30 plus std and the crate's existing dependencies already give for style patching, symbol sets, widgets and buffer assertions, with no new dependency
- [x] Which styling option ranks first once cost, risk, the state-root owner-only rule, 020.005 TX-17 palettes and the NO_COLOR, --ascii, TERM=dumb and colour-tier constraints are weighed
- [x] Which component-library and gallery option ranks first once cost, risk and test strategy are weighed against the 008 capture harness
- [x] Which folder layout and module graph ranks first, how the four large files split, and which tests prove no drawn byte and no key changed

<!-- /ANCHOR:key-questions -->

---

## 4. NON-GOALS

- No product code, no crate edit, no Cargo.toml change. This is research only.
- No new look (that is 020.009) and no key change (that is 020.001).
- No Anthropic or Orca branding copied.
- Nothing that lets a bot start, queue, schedule or answer another bot.

---

## 5. STOP CONDITIONS

- `config.stopPolicy` is `max-iterations` with `maxIterations` 5, so the loop stops at the cap and the synthesis records `maxIterationsReached`.
- Convergence below `convergenceThreshold` 0.05 before the cap is telemetry only; the loop broadens review angles instead of synthesizing early.

---

<!-- ANCHOR:answered-questions -->
## 6. ANSWERED QUESTIONS
- What is the app's full component inventory, with the draw site, inputs, states and every style decision located by file and line, and which modules import which today
- How do the context repos and the named outside projects organise styling, named components, component galleries and folder layout, and which of them has a terminal part
- What does ratatui 0.30 plus std and the crate's existing dependencies already give for style patching, symbol sets, widgets and buffer assertions, with no new dependency
- Which styling option ranks first once cost, risk, the state-root owner-only rule, 020.005 TX-17 palettes and the NO_COLOR, --ascii, TERM=dumb and colour-tier constraints are weighed
- Which component-library and gallery option ranks first once cost, risk and test strategy are weighed against the 008 capture harness
- Which folder layout and module graph ranks first, how the four large files split, and which tests prove no drawn byte and no key changed

<!-- /ANCHOR:answered-questions -->

---

<!-- MACHINE-OWNED: START -->
<!-- ANCHOR:what-worked -->
## 7. WHAT WORKED
- `grep -n` line maps plus targeted `sed` ranges produced a complete inventory from an 18,706-line crate in nine calls. The line map is the durable artifact; the file bodies are not needed once the map exists. (iteration 1)
- the per-repo `grep -rl` over `Cargo.toml` answered "which of them has a terminal part" in one call and with a hard fact rather than a directory-name guess. The same call also eliminated six repos from further reading, which is why the iteration stayed inside budget. (iteration 2)
- reading the vendored source instead of the docs site produced the exact resolved version and the exact feature set, which is what decides whether `Color: Deserialize` is available. The docs site would have shown the latest version and hidden the feature gate. (iteration 3)
- reading PD-4, PD-5 and PD-18 before ranking turned the ranking from a preference into a constraint check. PD-5's "SYSTEM with a few slots overridden" is what makes rank 1 admissible, because a token table over a patched palette is the same shape the spec already froze. (iteration 4)
- reading the five-section banners before the function list turned the split from a judgement into a measurement. Each file already declares where its types end and its logic begins, so the cut lines are the banner lines and no function is split. (iteration 5)

<!-- /ANCHOR:what-worked -->

---

<!-- ANCHOR:what-failed -->
## 8. WHAT FAILED
- `cat` on `theme.rs` and on the whole `src` tree overflowed the output budget twice and lost the middle of the file. The root cause is that the tool truncates at 16,000 characters, so any read must be pre-sliced. (iteration 1)
- three guessed raw-file paths (gitui, zellij, Claude Code docs) returned 404 or empty. The root cause is that a raw path is a guess about a repository's layout, and a 404 costs a call without producing evidence. (iteration 2)
- the first two greps assumed `ratatui-0.30.2/src/style/` exists. It does not, because 0.30 split the crate. The root cause is that a version bump changed the crate layout, so a path assumption from an older version is wrong. (iteration 3)
- the first `grep` for "state root" over the 020 `spec.md` returned nothing, because the rule is stated in this child's own `spec.md` as B5 and NFR-S01, not in the parent. The root cause is that the rule is restated per child rather than inherited by name. (iteration 4)
- the first attempt to list `state.rs`'s core-logic functions with a plain `grep -n` returned line numbers relative to the whole file but the `sed` range shifted them, so the offsets had to be added back with `awk`. The root cause is that `grep -n` on a piped range numbers from the range, not the file. (iteration 5)

<!-- /ANCHOR:what-failed -->

---

<!-- ANCHOR:exhausted-approaches -->
## 9. EXHAUSTED APPROACHES (do not retry)
### `https://docs.claude.com/en/docs/claude-code/settings` yields no theme text, so Claude Code's theme settings are UNKNOWN. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: `https://docs.claude.com/en/docs/claude-code/settings` yields no theme text, so Claude Code's theme settings are UNKNOWN.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `https://docs.claude.com/en/docs/claude-code/settings` yields no theme text, so Claude Code's theme settings are UNKNOWN.

### `https://raw.githubusercontent.com/gitui-org/gitui/master/assets/theme.ron` and two other guessed paths all return 404, so gitui's theme file path is UNKNOWN from a plain fetch. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: `https://raw.githubusercontent.com/gitui-org/gitui/master/assets/theme.ron` and two other guessed paths all return 404, so gitui's theme file path is UNKNOWN from a plain fetch.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `https://raw.githubusercontent.com/gitui-org/gitui/master/assets/theme.ron` and two other guessed paths all return 404, so gitui's theme file path is UNKNOWN from a plain fetch.

### `https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-utils/assets/themes/default.yaml` returns 404, so zellij's theme asset path is UNKNOWN from a plain fetch. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: `https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-utils/assets/themes/default.yaml` returns 404, so zellij's theme asset path is UNKNOWN from a plain fetch.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-utils/assets/themes/default.yaml` returns 404, so zellij's theme asset path is UNKNOWN from a plain fetch.

### `ratatui::style::Style` has no string parser, so a "CSS-like text file parsed by ratatui" option does not exist. Any text format needs the crate's own parser. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: `ratatui::style::Style` has no string parser, so a "CSS-like text file parsed by ratatui" option does not exist. Any text format needs the crate's own parser.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `ratatui::style::Style` has no string parser, so a "CSS-like text file parsed by ratatui" option does not exist. Any text format needs the crate's own parser.

### `symbols` does not carry the crate's own state markers (`·`, `✓`, `✗`, `!`, `–`, `○`, `↻`, `?`), so the `GLYPHS` table at `src/theme.rs:55` cannot be replaced by a ratatui constant. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: `symbols` does not carry the crate's own state markers (`·`, `✓`, `✗`, `!`, `–`, `○`, `↻`, `?`), so the `GLYPHS` table at `src/theme.rs:55` cannot be replaced by a ratatui constant.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: `symbols` does not carry the crate's own state markers (`·`, `✓`, `✗`, `!`, `–`, `○`, `↻`, `?`), so the `GLYPHS` table at `src/theme.rs:55` cannot be replaced by a ratatui constant.

### A `Component` trait with event handlers: it moves key handling into components, which is 020.001's surface and breaks B2. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A `Component` trait with event handlers: it moves key handling into components, which is 020.001's surface and breaks B2.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A `Component` trait with event handlers: it moves key handling into components, which is 020.001's surface and breaks B2.

### A CSS-like text format parsed by ratatui: `Style` and `Modifier` have no `FromStr`, so ratatui cannot parse it and the crate would need its own parser. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A CSS-like text format parsed by ratatui: `Style` and `Modifier` have no `FromStr`, so ratatui cannot parse it and the crate would need its own parser.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A CSS-like text format parsed by ratatui: `Style` and `Modifier` have no `FromStr`, so ratatui cannot parse it and the crate would need its own parser.

### A gallery binary or a `--gallery` product flag: both produce the same output as a test-based gallery with strictly more surface. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A gallery binary or a `--gallery` product flag: both produce the same output as a test-based gallery with strictly more surface.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A gallery binary or a `--gallery` product flag: both produce the same output as a test-based gallery with strictly more surface.

### A new test type for the restructure: the frame, key, pty and captured-frame oracles already exist, so a new type would be a layer with no present user. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: A new test type for the restructure: the frame, key, pty and captured-frame oracles already exist, so a new type would be a layer with no present user.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A new test type for the restructure: the frame, key, pty and captured-frame oracles already exist, so a new type would be a layer with no present user.

### A per-user override file: the state root is owner-only, so the second file has no distinct user and fails B8. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: A per-user override file: the state root is owner-only, so the second file has no distinct user and fails B8.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: A per-user override file: the state root is owner-only, so the second file has no distinct user and fails B8.

### Fetching `https://ratatui.rs/recipes/layout/styling/` and `https://ratatui.rs/concepts/style/`: both return 404, so the styling vocabulary was taken from `docs.rs/ratatui/0.30.0` and the concept pages that do resolve. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Fetching `https://ratatui.rs/recipes/layout/styling/` and `https://ratatui.rs/concepts/style/`: both return 404, so the styling vocabulary was taken from `docs.rs/ratatui/0.30.0` and the concept pages that do resolve.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Fetching `https://ratatui.rs/recipes/layout/styling/` and `https://ratatui.rs/concepts/style/`: both return 404, so the styling vocabulary was taken from `docs.rs/ratatui/0.30.0` and the concept pages that do resolve.

### Keeping `ListLayout` in `view/overlay.rs` and accepting the cycle: it is seven call sites in `state` against one definition, so moving the definition is the smaller change. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Keeping `ListLayout` in `view/overlay.rs` and accepting the cycle: it is seven call sites in `state` against one definition, so moving the definition is the smaller change.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Keeping `ListLayout` in `view/overlay.rs` and accepting the cycle: it is seven call sites in `state` against one definition, so moving the definition is the smaller change.

### Live reload: no present user, and with no new dependency it needs a poll loop plus a reload path through `State`. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Live reload: no present user, and with no new dependency it needs a poll loop plus a reload path through `State`.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Live reload: no present user, and with no new dependency it needs a poll loop plus a reload path through `State`.

### Looking for a `pub use` facade that already hides the module layout: `src/lib.rs` declares the ten modules directly with no re-export layer, so a folder split does change those ten lines. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Looking for a `pub use` facade that already hides the module layout: `src/lib.rs` declares the ten modules directly with no re-export layer, so a folder split does change those ten lines.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a `pub use` facade that already hides the module layout: `src/lib.rs` declares the ten modules directly with no re-export layer, so a folder split does change those ten lines.

### Looking for a ratatui-provided component registry or gallery: there is none. The Component Architecture page describes a pattern, not a shipped type. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Looking for a ratatui-provided component registry or gallery: there is none. The Component Architecture page describes a pattern, not a shipped type.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a ratatui-provided component registry or gallery: there is none. The Component Architecture page describes a pattern, not a shipped type.

### Looking for a ratatui-provided style-file parser: there is none. `Color::from_str` is the only string parser in the style module. -- BLOCKED (iteration 4, 1 attempts)
- What was tried: Looking for a ratatui-provided style-file parser: there is none. `Color::from_str` is the only string parser in the style module.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a ratatui-provided style-file parser: there is none. `Color::from_str` is the only string parser in the style module.

### Looking for a single layout-constant module: the 13 named constants are spread over five modules, so there is no one place to extend. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Looking for a single layout-constant module: the 13 named constants are spread over five modules, so there is no one place to extend.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for a single layout-constant module: the 13 named constants are spread over five modules, so there is no one place to extend.

### Looking for an existing component abstraction to extend: there is none. No trait, no `Component` type, no registry, no builder. Any component library is new construction, not a refactor of an existing seam. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Looking for an existing component abstraction to extend: there is none. No trait, no `Component` type, no registry, no builder. Any component library is new construction, not a refactor of an existing seam.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for an existing component abstraction to extend: there is none. No trait, no `Component` type, no registry, no builder. Any component library is new construction, not a refactor of an existing seam.

### Looking for an existing module-boundary check in the crate: there is none. `tests/` holds behaviour tests only, so the allow-list test is new construction. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Looking for an existing module-boundary check in the crate: there is none. `tests/` holds behaviour tests only, so the allow-list test is new construction.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Looking for an existing module-boundary check in the crate: there is none. `tests/` holds behaviour tests only, so the allow-list test is new construction.

### Moving `Tab` into `keys`: `Tab` is a screen concept and `keys` only needs it because `Action::SelectTab` carries it, so moving it into `keys` would make `state` import `keys` for a screen type. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Moving `Tab` into `keys`: `Tab` is a screen concept and `keys` only needs it because `Action::SelectTab` carries it, so moving it into `keys` would make `state` import `keys` for a screen type.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Moving `Tab` into `keys`: `Tab` is a screen concept and `keys` only needs it because `Action::SelectTab` carries it, so moving it into `keys` would make `state` import `keys` for a screen type.

### Reading `orca-main`'s `components.json` as a terminal component registry: it is a shadcn web config with Tailwind CSS variables and React aliases, so it says nothing about terminal components. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Reading `orca-main`'s `components.json` as a terminal component registry: it is a shadcn web config with Tailwind CSS variables and React aliases, so it says nothing about terminal components.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading `orca-main`'s `components.json` as a terminal component registry: it is a shadcn web config with Tailwind CSS variables and React aliases, so it says nothing about terminal components.

### Reading `ratatui-0.30.2/src/style/` directly: the directory does not exist, because 0.30 split `style` into `ratatui-core`. The first two greps failed on that path before the facade re-export at `src/lib.rs:517` explained where the module lives. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Reading `ratatui-0.30.2/src/style/` directly: the directory does not exist, because 0.30 split `style` into `ratatui-core`. The first two greps failed on that path before the facade re-export at `src/lib.rs:517` explained where the module lives.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading `ratatui-0.30.2/src/style/` directly: the directory does not exist, because 0.30 split `style` into `ratatui-core`. The first two greps failed on that path before the facade re-export at `src/lib.rs:517` explained where the module lives.

### Reading whole source files with `cat` to build the inventory: the files are up to 6400 lines and the output was truncated twice, so the inventory was built from `grep -n` line maps plus targeted `sed` ranges instead. This worked and is the approach later iterations should reuse. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Reading whole source files with `cat` to build the inventory: the files are up to 6400 lines and the output was truncated twice, so the inventory was built from `grep -n` line maps plus targeted `sed` ranges instead. This worked and is the approach later iterations should reuse.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Reading whole source files with `cat` to build the inventory: the files are up to 6400 lines and the output was truncated twice, so the inventory was built from `grep -n` line maps plus targeted `sed` ranges instead. This worked and is the approach later iterations should reuse.

### Relying on `Color`'s serde impls for a JSON style file: they are behind a non-default `serde` feature, so using them would mean changing the crate's feature set, which the hard limits forbid. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Relying on `Color`'s serde impls for a JSON style file: they are behind a non-default `serde` feature, so using them would mean changing the crate's feature set, which the hard limits forbid.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Relying on `Color`'s serde impls for a JSON style file: they are behind a non-default `serde` feature, so using them would mean changing the crate's feature set, which the hard limits forbid.

### Splitting `src/state.rs` by line count alone: the file's own five-section banners already mark the seams, and a line-count cut would split a function. -- BLOCKED (iteration 5, 1 attempts)
- What was tried: Splitting `src/state.rs` by line count alone: the file's own five-section banners already mark the seams, and a line-count cut would split a function.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Splitting `src/state.rs` by line count alone: the file's own five-section banners already mark the seams, and a line-count cut would split a function.

### Treating `theme.rs` as the style home: it holds colours and glyphs only, so a "move the style numbers into theme.rs" framing would have missed 46 decision sites in seven other files. -- BLOCKED (iteration 1, 1 attempts)
- What was tried: Treating `theme.rs` as the style home: it holds colours and glyphs only, so a "move the style numbers into theme.rs" framing would have missed 46 decision sites in seven other files.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating `theme.rs` as the style home: it holds colours and glyphs only, so a "move the style numbers into theme.rs" framing would have missed 46 decision sites in seven other files.

### Treating the six context repos without `ratatui`/`crossterm` as terminal references: they declare neither dependency, so they cannot show a terminal styling pattern. -- BLOCKED (iteration 2, 1 attempts)
- What was tried: Treating the six context repos without `ratatui`/`crossterm` as terminal references: they declare neither dependency, so they cannot show a terminal styling pattern.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Treating the six context repos without `ratatui`/`crossterm` as terminal references: they declare neither dependency, so they cannot show a terminal styling pattern.

### Using `Style::from_str` or `Modifier::from_str`: neither impl exists, so a style file cannot lean on ratatui to parse its structure. -- BLOCKED (iteration 3, 1 attempts)
- What was tried: Using `Style::from_str` or `Modifier::from_str`: neither impl exists, so a style file cannot lean on ratatui to parse its structure.
- Why blocked: Repeated iteration evidence ruled this direction out.
- Do NOT retry: Using `Style::from_str` or `Modifier::from_str`: neither impl exists, so a style file cannot lean on ratatui to parse its structure.

<!-- /ANCHOR:exhausted-approaches -->

---

<!-- ANCHOR:ruled-out-directions -->
## 10. RULED OUT DIRECTIONS
- Looking for a single layout-constant module: the 13 named constants are spread over five modules, so there is no one place to extend. (iteration 1)
- Looking for an existing component abstraction to extend: there is none. No trait, no `Component` type, no registry, no builder. Any component library is new construction, not a refactor of an existing seam. (iteration 1)
- Reading whole source files with `cat` to build the inventory: the files are up to 6400 lines and the output was truncated twice, so the inventory was built from `grep -n` line maps plus targeted `sed` ranges instead. This worked and is the approach later iterations should reuse. (iteration 1)
- Treating `theme.rs` as the style home: it holds colours and glyphs only, so a "move the style numbers into theme.rs" framing would have missed 46 decision sites in seven other files. (iteration 1)
- `https://docs.claude.com/en/docs/claude-code/settings` yields no theme text, so Claude Code's theme settings are UNKNOWN. (iteration 2)
- `https://raw.githubusercontent.com/gitui-org/gitui/master/assets/theme.ron` and two other guessed paths all return 404, so gitui's theme file path is UNKNOWN from a plain fetch. (iteration 2)
- `https://raw.githubusercontent.com/zellij-org/zellij/main/zellij-utils/assets/themes/default.yaml` returns 404, so zellij's theme asset path is UNKNOWN from a plain fetch. (iteration 2)
- Fetching `https://ratatui.rs/recipes/layout/styling/` and `https://ratatui.rs/concepts/style/`: both return 404, so the styling vocabulary was taken from `docs.rs/ratatui/0.30.0` and the concept pages that do resolve. (iteration 2)
- Reading `orca-main`'s `components.json` as a terminal component registry: it is a shadcn web config with Tailwind CSS variables and React aliases, so it says nothing about terminal components. (iteration 2)
- Treating the six context repos without `ratatui`/`crossterm` as terminal references: they declare neither dependency, so they cannot show a terminal styling pattern. (iteration 2)
- `ratatui::style::Style` has no string parser, so a "CSS-like text file parsed by ratatui" option does not exist. Any text format needs the crate's own parser. (iteration 3)
- `symbols` does not carry the crate's own state markers (`·`, `✓`, `✗`, `!`, `–`, `○`, `↻`, `?`), so the `GLYPHS` table at `src/theme.rs:55` cannot be replaced by a ratatui constant. (iteration 3)
- Reading `ratatui-0.30.2/src/style/` directly: the directory does not exist, because 0.30 split `style` into `ratatui-core`. The first two greps failed on that path before the facade re-export at `src/lib.rs:517` explained where the module lives. (iteration 3)
- Relying on `Color`'s serde impls for a JSON style file: they are behind a non-default `serde` feature, so using them would mean changing the crate's feature set, which the hard limits forbid. (iteration 3)
- Using `Style::from_str` or `Modifier::from_str`: neither impl exists, so a style file cannot lean on ratatui to parse its structure. (iteration 3)
- A `Component` trait with event handlers: it moves key handling into components, which is 020.001's surface and breaks B2. (iteration 4)
- A CSS-like text format parsed by ratatui: `Style` and `Modifier` have no `FromStr`, so ratatui cannot parse it and the crate would need its own parser. (iteration 4)
- A gallery binary or a `--gallery` product flag: both produce the same output as a test-based gallery with strictly more surface. (iteration 4)
- A per-user override file: the state root is owner-only, so the second file has no distinct user and fails B8. (iteration 4)
- Live reload: no present user, and with no new dependency it needs a poll loop plus a reload path through `State`. (iteration 4)
- Looking for a ratatui-provided component registry or gallery: there is none. The Component Architecture page describes a pattern, not a shipped type. (iteration 4)
- Looking for a ratatui-provided style-file parser: there is none. `Color::from_str` is the only string parser in the style module. (iteration 4)
- A new test type for the restructure: the frame, key, pty and captured-frame oracles already exist, so a new type would be a layer with no present user. (iteration 5)
- Keeping `ListLayout` in `view/overlay.rs` and accepting the cycle: it is seven call sites in `state` against one definition, so moving the definition is the smaller change. (iteration 5)
- Looking for a `pub use` facade that already hides the module layout: `src/lib.rs` declares the ten modules directly with no re-export layer, so a folder split does change those ten lines. (iteration 5)
- Looking for an existing module-boundary check in the crate: there is none. `tests/` holds behaviour tests only, so the allow-list test is new construction. (iteration 5)
- Moving `Tab` into `keys`: `Tab` is a screen concept and `keys` only needs it because `Action::SelectTab` carries it, so moving it into `keys` would make `state` import `keys` for a screen type. (iteration 5)
- Splitting `src/state.rs` by line count alone: the file's own five-section banners already mark the seams, and a line-count cut would split a function. (iteration 5)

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

### Bounded Context Snapshot

- Source pointers: `.skilled/crates/bots-tui/src` (lib.rs, main.rs, app.rs, event.rs, keys.rs, state.rs, model.rs, data.rs, cli.rs, terminal.rs, theme.rs, view/{mod,header,tabs,banner,footer,panes,overlay}.rs), `.skilled/crates/bots-tui/Cargo.toml`, `.skilled/crates/bots-tui/tests`, `.skilled/crates/bots-tui/README.md`, `src/README.md`, `src/view/README.md`.
- Reuse candidates: `specs/system-skilled-bots/context/openhuman-main/crates/openhuman-tui` (a ratatui app), `specs/system-skilled-bots/context/orca-main` (STYLEGUIDE, styleguide, plugin-theme-tokens, components.json, src/renderer), and the other context repos named in the topic.
- Integration points: child `020.005` TX-17 owns `--theme` and the four palettes; child `020.008` owns the screen-capture harness; child `020.009` owns the new look; child `020.001` owns the keys.
- Constraints and risks: no new dependency, no drawn byte and no key may change, no option or layer without a present user, read-only research, writes confined to this lineage directory.

---

## 13. RESEARCH BOUNDARIES
- Max iterations: 5
- Convergence threshold: 0.05
- Per-iteration budget: 24 tool calls, 10 minutes
- Progressive synthesis: true
- research/research.md ownership: workflow-owned canonical synthesis output
- Lifecycle branches: `new`, `resume`, `restart`, `completed-continue` through `--extend=N` and `--extend-minutes=M` (live)
- Deferred lifecycle branch: `fork` (not runtime-wired)
- Machine-owned sections: reducer controls Sections 3, 6, 7-11A, including Section 10A pivot lineage
- Question injection surface: `research/inbox.jsonl`
- Question conflict owner: reducer registry; `question_conflict` events surface inbox/registry disagreements for operator decision
- Canonical pause sentinel: `research/.deep-research-pause`
- Capability matrix: `.skilled/skills/system-deep-loop/deep-research/assets/runtime-capabilities.json`
- Capability matrix doc: `.skilled/skills/system-deep-loop/deep-research/references/guides/capability-matrix.md`
- Capability resolver: `.skilled/skills/system-deep-loop/deep-research/scripts/runtime-capabilities.cjs`
- Current generation: 1
- Started: 2026-12-02T22:31:50.000Z
