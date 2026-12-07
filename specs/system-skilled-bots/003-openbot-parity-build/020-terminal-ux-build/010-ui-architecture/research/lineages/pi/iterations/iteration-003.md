# Iteration 3: RQ3 what ratatui 0.30 and the existing dependencies give without a new dependency

## Focus

RQ3: read the vendored ratatui 0.30.2 source and the crates it is built from for the primitives a styling system could stand on (`Style` and style patching, `Stylize`, `Modifier`, `Color` parsing, `Block`, symbol sets, `Widget`/`StatefulWidget`), the testing surface (`TestBackend`, `Buffer` assertions), and which of the six dependencies the crate already has can parse a file at all.

## Actions Taken

1. Located the vendored source: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2`, and found it is a facade over `ratatui-core-0.1.2`, `ratatui-widgets-0.3.2`, `ratatui-crossterm-0.1.2` and `ratatui-macros-0.7.2`.
2. Read `ratatui-0.30.2/Cargo.toml` features, `src/lib.rs` re-exports and `src/prelude.rs`.
3. Read `ratatui-core-0.1.2/src/style.rs` for the `Style` struct, `Style::patch` and the `Modifier` flags, and `src/style/stylize.rs` for the `Stylize` trait.
4. Read `ratatui-core-0.1.2/src/style/color.rs` for `impl FromStr for Color` and the hex parser.
5. Listed `ratatui-widgets-0.3.2/src` and read `src/tabs.rs` for a widget's contract and defaults; read `src/block.rs` title methods and `ratatui-core/src/symbols/border.rs` for the border sets.
6. Read `ratatui-core-0.1.2/src/backend/test.rs` and `src/buffer/buffer.rs` for `TestBackend::assert_buffer`/`assert_buffer_lines`, `Buffer::cell`, `cell_mut`, `set_string` and `diff`; read `src/widgets/widget.rs` for the `Widget` trait contract.
7. Read `ratatui-0.30.2/src/prelude.rs` for the layout types re-exported, and checked the crate's own `main.rs`, `lib.rs` and `Cargo.toml` for how it already reads environment variables and parses arguments.

## Findings

1. ratatui 0.30.2 is a thin facade: it re-exports `ratatui_core::{buffer, layout, style, symbols, text}`, `ratatui_widgets::border`, `ratatui_core::terminal::{Frame, Terminal}`, and `ratatui_crossterm::crossterm`; its default feature set is `all-widgets`, `crossterm`, `layout-cache`, `macros` and `underline-color`, and `serde` is an available but disabled feature. The crate's `Cargo.toml` asks for `ratatui = "0.30"` with default features, so the crate already has every widget and the crossterm backend. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/src/lib.rs:479] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/Cargo.toml:60] [SOURCE: .skilled/crates/bots-tui/Cargo.toml:15]

2. `Style` is a five-field value (`fg`, `bg`, `underline_color`, `add_modifier`, `sub_modifier`) with a `patch` method that merges another style into it: colours become `other.fg.or(self.fg)`, added modifiers are inserted after removing the other's subtracted ones, and subtracted modifiers are removed after inserting the other's added ones. That is a cascade with an explicit add/subtract pair, which is exactly what a layered style source needs (`base.patch(component).patch(user)`). [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:239] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:471]

3. The `Stylize` trait exists and is the chained shorthand (`fg`, `bg`, `bold`, `patch`, and the rest) implemented for anything that can become a `Style`; the widgets use it too, e.g. `Tabs`' default highlight is `Style::new().reversed()`. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/stylize.rs:233] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/tabs.rs:15]

4. `Color` parses itself from a string with no helper crate: `impl FromStr for Color` lowercases, strips spaces/hyphens/underscores, maps `bright` to `light`, `grey` to `gray`, accepts 16 named colours plus `reset`, falls back to `u8::from_str` for the 256-colour index, and then to `#RRGGBB` hex through `parse_hex_color`. A style file can therefore store colours as text and need no new parser for the value type. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:286] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:330]

5. `Modifier` is a bitflags value with nine flags: `BOLD`, `DIM`, `ITALIC`, `UNDERLINED`, `SLOW_BLINK`, `RAPID_BLINK`, `REVERSED`, `HIDDEN` and `CROSSED_OUT`. A style file's weight and emphasis vocabulary can therefore be these nine names exactly, with no invented vocabulary. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:105]

6. The widget catalogue already in the crate without adding anything: `Block`, `Paragraph`, `List`, `Table`, `Tabs`, `Gauge`, `Sparkline`, `Scrollbar` (with `ScrollbarState`), `Chart`, `BarChart`, `Calendar`, `Canvas`, `Clear`, `Fill`, `Logo` and `Mascot`, all under `ratatui-widgets`. The crate imports only `Paragraph`, `Block`, `Clear` and `Padding` today, so a richer component layer needs no new crate, only new uses. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/lib.rs:1] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/scrollbar.rs:83] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/tabs.rs:16]

7. `Block` carries the chrome vocabulary the view already hand-rolls: `title`, `title_top`, `title_bottom`, `title_style`, plus borders and padding, and the symbol sets `PLAIN`, `ROUNDED` and `THICK` live in `symbols::border` with `symbols::DOT` used as a divider in the `Tabs` example. So border style, title position and glyph set are each a named value today. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/block.rs:366] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/symbols/border.rs:43]

8. `TestBackend` is part of the core backend surface and asserts whole buffers: `TestBackend::assert_buffer(&self, expected: &Buffer)` and `assert_buffer_lines`, plus `resize`. `Buffer` exposes `cell(position)`, `cell_mut`, `set_string`, `content` and `diff`, so a test can compare a drawn cell's symbol and style exactly, not only a row of text. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/backend/test.rs:32] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/backend/test.rs:155] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/buffer/buffer.rs:179] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/buffer/buffer.rs:324]

9. `Widget` is the one drawing contract: "a type that can be drawn on a `Buffer` in a given `Rect`", implemented for references to internal widgets since 0.26, with `StatefulWidget` for anything that keeps state between draws. A component library can therefore be expressed as `Widget` implementations, but it does not have to be: the current `Body`/`paint` pair is a composition, not a `Widget`, and both are legal. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/widgets/widget.rs:6] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/src/prelude.rs:45]

10. Layout constants are already typed: `Constraint` (`layout/constraint.rs:72`), `Layout` (`layout/layout.rs:202`), `Flex` (`layout/flex.rs:26`), and `Rect`/`Margin` via the prelude. A named layout (a "screen shape") can be a data value built from `Constraint` rather than a set of arithmetic literals, with no new dependency. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/layout/constraint.rs:72] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/layout/layout.rs:202]

11. Of the crate's six dependencies, only `serde` and `serde_json` parse a file format: `serde` with `derive` and `serde_json` can read a JSON style document with structs, while `crossterm`, `unicode-width`, `libc` and `ratatui` itself read no configuration format. So a style file has exactly one no-new-dependency format today, JSON, and every other format (TOML, RON, KDL, YAML) would need a new crate. [SOURCE: .skilled/crates/bots-tui/Cargo.toml:14] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/Cargo.toml:70]

12. `ratatui`'s own `serde` feature exists but is off in this crate; enabling it is a feature change in `Cargo.toml`, not a new dependency, because `serde` is already a direct dependency. It would let `Style` and `Color` deserialize directly, at the cost of changing a feature line in a file the task says must not gain a dependency. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/Cargo.toml:70] [SOURCE: .skilled/crates/bots-tui/Cargo.toml:15]

13. The crate's environment handling today is one rule in one function: `env_mono` returns true when `NO_COLOR` is set to a non-empty value or when `TERM` is exactly `dumb`, and `--mono`/`--ascii` are argv flags; no 16-, 256- or truecolor capability detection exists anywhere in the crate, and `Color::Rgb` is never constructed. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:101] [SOURCE: .skilled/crates/bots-tui/src/lib.rs:91] [SOURCE: .skilled/crates/bots-tui/src/main.rs:9]

14. The crate already parses argv by hand rather than through a parser crate: `parse_args(argv: &[String]) -> Result<Args, String>` matches strings and rejects unknown flags, so a hand-parsed `key = value` style file would follow the crate's own precedent rather than introduce a parser it has avoided. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:124] [SOURCE: .skilled/crates/bots-tui/src/lib.rs:217]

## Ruled Out

- Reading every ratatui widget source: the widget directory listing plus `tabs.rs` and `block.rs` already answer "what exists and what it costs", and reading `list.rs`/`table.rs` would only matter once a component is chosen for them.
- Assuming `ratatui` has a `Style` deserializer available by default: the `serde` feature is off and the crate's `Cargo.toml` does not enable it, so the deserialization claim would have been wrong without the feature check.

## Dead Ends

- `Style::from_str` does not exist; only `Color` implements `FromStr`. So a style file cannot hand a whole `Style` string to ratatui, but it can hand each colour string to `Color::from_str` and each modifier name to a lookup over the nine `Modifier` flags.

## Edge Cases

- Ambiguous input: "what carries over with no new dependency" could include feature flags inside an existing dependency. The narrow interpretation taken is: no new crate and no new dependency line; a disabled feature on an existing dependency is reported separately in finding 12 rather than counted as free.
- Contradictory evidence: none; the facade re-exports and the crate's `Cargo.toml` agree that the crossterm backend and all widgets are already on.
- Missing dependencies: none; the vendored sources were all present.
- Partial success: none.

## Sources Consulted

- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/Cargo.toml`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/src/lib.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/src/prelude.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/stylize.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/widgets/widget.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/backend/test.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/buffer/buffer.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/layout/constraint.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/layout/layout.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/symbols/border.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/tabs.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/block.rs`
- `.skilled/crates/bots-tui/Cargo.toml`
- `.skilled/crates/bots-tui/src/lib.rs`
- `.skilled/crates/bots-tui/src/main.rs`

## Assessment

- New information ratio: 0.95
- Questions addressed: RQ3 what ratatui 0.30 and the existing dependencies give without a new dependency
- Questions answered: RQ3 what ratatui 0.30 and the crate's existing dependencies give without a new dependency for style patching, widgets, symbol sets and buffer assertions

## Reflection

- What worked and why: reading the facade's `Cargo.toml` features first settled "what is already on" in one file; without it the widget and crossterm findings would have been guesses.
- What did not work and why: the first lookup assumed `src/style.rs` in the `ratatui` package; 0.30 splits into `ratatui-core`, so the path was wrong and the second attempt found the real files by listing the sibling crates.
- What I would do differently: start from the facade's `lib.rs` re-exports, which name every sub-crate, before opening any path.

## Questions Answered

- RQ3 what ratatui 0.30 and the crate's existing dependencies give without a new dependency for style patching, widgets, symbol sets and buffer assertions

## Questions Remaining

- RQ4 ranked styling options
- RQ5 ranked component library and gallery options
- RQ6 ranked layout and module-graph options

## Recommended Next Focus

RQ4: read child 020.005 `spec.md` and the PD-4, PD-5 and PD-18 rows of the 020 `spec.md` for the `--theme` ownership and the four palettes, then rank the styling options (Rust tokens only, one small style file, a per-user override, live reload, per-component blocks) against the state-root rule, `NO_COLOR`, `--ascii`, `TERM=dumb` and the colour tiers.
