# Iteration 3: RQ3 — what ratatui 0.30 gives without a new dependency

## Focus

RQ3: what ratatui 0.30 plus std and the crate's existing dependencies already give for style patching, `Stylize`, `Style` and `Modifier`, `Block`, symbol sets, `Widget` and `StatefulWidget`, `TestBackend` and buffer assertions, and which existing dependency already parses a file format. Read from the vendored source under `~/.cargo/registry/src` rather than the docs site, because the crate's exact resolved version is what carries over.

## Actions Taken

1. `ls -d ~/.cargo/registry/src/*/ratatui-0.30*` and `ls` of the crate root, which showed that 0.30.2 is a facade with only `init.rs`, `lib.rs`, `prelude.rs`, `widgets.rs` and `widgets/` in `src/`.
2. `grep -n "pub use |pub mod "` over `ratatui-0.30.2/src/lib.rs` to find where `style`, `symbols`, `text`, `widgets`, `border` and `TestBackend` actually live.
3. `ls -d ~/.cargo/registry/src/*/ratatui-*` to enumerate the split crates: `ratatui-core-0.1.2`, `ratatui-widgets-0.3.2`, `ratatui-crossterm-0.1.2`, `ratatui-macros-0.7.2`, `ratatui-termina-0.1.0`, `ratatui-termwiz-0.1.2`.
4. `ls` and `grep -n "pub use |pub mod "` over `ratatui-core-0.1.2/src/style.rs` and `src/style/`.
5. `grep -n "pub struct Style|pub const fn |pub fn "` over `ratatui-core-0.1.2/src/style.rs` for the `Style` builder surface, and `grep -n "const BOLD|const DIM|const REVERSED|..."` for the `Modifier` bit set.
6. `sed -n '455,500p'` of `ratatui-core-0.1.2/src/style.rs` for the `patch` body and its doc example, and `grep -n "^impl.*From<.*> for Style"` for the conversion set.
7. `grep -n "pub trait Stylize|fn "` over `ratatui-core-0.1.2/src/style/stylize.rs`.
8. `grep -n "pub fn |pub struct TestBackend"` over `ratatui-core-0.1.2/src/backend/test.rs`, and `grep -n "pub fn assert_buffer|assert_buffer_lines|diff|content"` over `src/buffer/buffer.rs`.
9. `grep -rn "pub trait Widget|pub trait StatefulWidget"` over `ratatui-core-0.1.2/src/`.
10. `grep -n "pub const fn |pub fn "` over `ratatui-widgets-0.3.2/src/block.rs`.
11. `grep -n "pub const "` over `ratatui-core-0.1.2/src/symbols/border.rs` and `src/symbols/block.rs`, and `grep -n` for the `Color` variants in `src/style/color.rs`.
12. `grep -n "impl FromStr for Color|ParseColorError|serde"` over `ratatui-core-0.1.2/src/style/color.rs`.
13. `grep -n "^\[features\]" -A 30` over `ratatui-0.30.2/Cargo.toml` and `ratatui-core-0.1.2/Cargo.toml` for the default feature set.
14. `grep -rn "serde_json::"` and `grep -rn "derive(.*Deserialize"` over `.skilled/crates/bots-tui/src` to see what the crate already parses.

## Findings

1. ratatui 0.30.2 is a facade crate, not a monolith: `src/` holds only `init.rs`, `lib.rs`, `prelude.rs`, `widgets.rs` and `widgets/`, and `src/lib.rs:517` re-exports `pub use ratatui_core::{style, symbols, text}` while `:518` declares `pub mod widgets` and `:519` re-exports `pub use ratatui_widgets::border`. The resolved split crates are `ratatui-core-0.1.2`, `ratatui-widgets-0.3.2`, `ratatui-crossterm-0.1.2` and `ratatui-macros-0.7.2`. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/src/lib.rs:517]

2. `Style` is a `const fn` builder with exactly the surface a style token needs: `new` at `ratatui-core-0.1.2/src/style.rs:300`, `reset` at `:312`, `fg` at `:335`, `bg` at `:352`, `underline_color` at `:387`, `add_modifier` at `:408`, `remove_modifier` at `:430`, `has_modifier` at `:448` and `patch` at `:471`. Every one is `const`, so a token table can be a `const` array. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:300]

3. `Style::patch` is the layering primitive a per-component style block needs. Its body at `ratatui-core-0.1.2/src/style.rs:471` is `self.fg = other.fg.or(self.fg); self.bg = other.bg.or(self.bg);` plus a merge of the add/sub modifier bit sets, so "other wins where it is set, base survives where it is not" is already the defined semantics, and the doc example asserts `Style::default().patch(style_1).patch(style_2) == Style::default().patch(combined)`. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:471]

4. `Style` already converts from the pieces a token file would hold: `From<Color>` at `ratatui-core-0.1.2/src/style.rs:565`, `From<(Color, Color)>` at `:582`, `From<Modifier>` at `:600`, `From<(Modifier, Modifier)>` at `:620`, `From<(Color, Modifier)>` at `:638`, `From<(Color, Color, Modifier)>` at `:656` and `From<(Color, Color, Modifier, Modifier)>` at `:674`. A style block can therefore be a tuple of already-parsed values with no adapter type. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:565]

5. `Modifier` is a nine-bit set with named constants `BOLD`, `DIM`, `ITALIC`, `UNDERLINED`, `SLOW_BLINK`, `RAPID_BLINK`, `REVERSED`, `HIDDEN` and `CROSSED_OUT` at `ratatui-core-0.1.2/src/style.rs:105-113`. Our crate uses only `REVERSED` and `DIM` today, so six of the nine are unused vocabulary a style file could expose. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:105]

6. `Stylize` is a trait with `bg`, `fg`, `reset`, `add_modifier` and `remove_modifier` at `ratatui-core-0.1.2/src/style/stylize.rs:233-243`, implemented for `&str`, `String`, `Span`, `Line` and `Style` itself. It is the shorthand path, not a second styling system: it produces the same `Style`. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/stylize.rs:233]

7. `Color` is a 16-named-variant enum plus `Rgb(u8, u8, u8)` at `ratatui-core-0.1.2/src/style/color.rs:122` and `Indexed(u8)` at `:126`, with `Reset` at `:72` and the sixteen ANSI names at `:74-109`. The 16, 256 and truecolor tiers are therefore already three constructors of one type, and `Reset` is the mono tier. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:122]

8. `Color` implements `FromStr` with `type Err = ParseColorError` at `ratatui-core-0.1.2/src/style/color.rs:286`, and `ParseColorError` is a unit struct at `:249`. A style file can therefore name a colour as a string and let ratatui parse it, with no new parser and no new dependency. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:286]

9. `Style` and `Modifier` have no `FromStr`: `grep` for `impl FromStr for Style` and `impl FromStr for Modifier` over `ratatui-core-0.1.2/src/style.rs` returns nothing. So a style file can parse its colours through ratatui but must parse its modifier names and its structure itself. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:239]

10. `Color`'s serde impls are behind a feature that is off by default: `#[cfg(feature = "serde")] impl serde::Serialize for Color` at `ratatui-core-0.1.2/src/style/color.rs:141` and `Deserialize` at `:154`, while `ratatui-0.30.2/Cargo.toml:74` lists the default feature set as `all-widgets`, `crossterm`, `layout-cache`, `macros`, `underline-color` and `ratatui-core-0.1.2/Cargo.toml:65` lists `default = []`. So `Color: Deserialize` is not available to this crate as declared. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:141]

11. `Block` is a full const builder: `new` at `ratatui-widgets-0.3.2/src/block.rs:270`, `bordered` at `:293`, `title` at `:366`, `title_top` at `:397`, `title_bottom` at `:426`, `title_style` at `:445`, `title_alignment` at `:471`, `title_position` at `:494`, `border_style` at `:520`, `style` at `:562`, `borders` at `:581`, `border_type` at `:606`, `border_set` at `:626`, `padding` at `:660`, `merge_borders` at `:707`, `shadow` at `:731` and `inner` at `:762`. Our crate uses only `bordered`, `title`, `title_top`, `title_bottom`, `padding` and `inner`. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/block.rs:270]

12. `symbols::border` ships ten named border sets: `PLAIN` at `ratatui-core-0.1.2/src/symbols/border.rs:43`, `ROUNDED` at `:62`, `DOUBLE` at `:81`, `THICK` at `:100`, `LIGHT_DOUBLE_DASHED` at `:119`, `HEAVY_DOUBLE_DASHED` at `:129`, `LIGHT_TRIPLE_DASHED` at `:139`, `HEAVY_TRIPLE_DASHED` at `:149`, `LIGHT_QUADRUPLE_DASHED` at `:159` and `HEAVY_QUADRUPLE_DASHED` at `:169`. A border style is therefore a named set, not a hand-built glyph table. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/symbols/border.rs:43]

13. `symbols::block` ships `THREE_LEVELS` at `ratatui-core-0.1.2/src/symbols/block.rs:29` and `NINE_LEVELS` at `:41`, and `symbols` also carries `bar`, `braille`, `half_block`, `line`, `marker`, `merge`, `pixel`, `scrollbar` and `shade` modules at `src/symbols.rs:5-15`. The crate's own `GLYPHS` table at `src/theme.rs:55` duplicates a small part of what `symbols` already names. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/symbols/block.rs:29]

14. `Widget` is declared at `ratatui-core-0.1.2/src/widgets/widget.rs:70` and `StatefulWidget` at `src/widgets/stateful_widget.rs:124`. Both are one-method traits over `render(self, area, buf)`, so a named component can implement `Widget` and stay a plain value with no registry. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/widgets/widget.rs:70]

15. `TestBackend` already carries the whole gallery assertion surface: `new` at `ratatui-core-0.1.2/src/backend/test.rs:71`, `with_lines` at `:84`, `resize` at `:138`, `assert_buffer` at `:155`, `assert_scrollback` at `:169`, `assert_scrollback_empty` at `:179`, `assert_buffer_lines` at `:199`, `assert_scrollback_lines` at `:216` and `assert_cursor_position` at `:233`. `Buffer::diff` at `src/buffer/buffer.rs:471` and `diff_iter` at `:506` give a cell-level diff, and `content` at `:108` gives the raw cell slice. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/backend/test.rs:155]

16. The crate already parses JSON with `serde_json` at 20 call sites (`src/model.rs` 13, `src/cli.rs` 7) and already derives `serde::Deserialize` at `src/state.rs:33` and `src/model.rs:20`. A JSON style file therefore needs no new dependency and no new parser, only a new `Deserialize` struct. [SOURCE: .skilled/crates/bots-tui/src/model.rs:20]

## Ruled Out

- Reading `ratatui-0.30.2/src/style/` directly: the directory does not exist, because 0.30 split `style` into `ratatui-core`. The first two greps failed on that path before the facade re-export at `src/lib.rs:517` explained where the module lives.
- Relying on `Color`'s serde impls for a JSON style file: they are behind a non-default `serde` feature, so using them would mean changing the crate's feature set, which the hard limits forbid.
- Using `Style::from_str` or `Modifier::from_str`: neither impl exists, so a style file cannot lean on ratatui to parse its structure.

## Dead Ends

- `ratatui::style::Style` has no string parser, so a "CSS-like text file parsed by ratatui" option does not exist. Any text format needs the crate's own parser.
- `symbols` does not carry the crate's own state markers (`·`, `✓`, `✗`, `!`, `–`, `○`, `↻`, `?`), so the `GLYPHS` table at `src/theme.rs:55` cannot be replaced by a ratatui constant.

## Edge Cases

- Ambiguous input: RQ3 says "the ratatui 0.30.2 source is under ~/.cargo/registry/src". The resolved tree holds seven `ratatui-*` crates, so "the source" is the facade plus `ratatui-core` plus `ratatui-widgets`. Selected interpretation: cite the crate that actually declares each item, and name the facade re-export that makes it reachable as `ratatui::…`.
- Contradictory evidence: none. The facade re-exports and the split-crate declarations agree.
- Missing dependencies: none. Every crate named in RQ3 resolved on disk.
- Partial success: none. All six sub-questions of RQ3 are answered with a file and line.

## Sources Consulted

- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/src/lib.rs:517`, `:518`, `:519`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-0.30.2/Cargo.toml:74`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/Cargo.toml:65`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:105`, `:239`, `:300`, `:312`, `:335`, `:352`, `:387`, `:408`, `:430`, `:448`, `:471`, `:565`, `:582`, `:600`, `:620`, `:638`, `:656`, `:674`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/stylize.rs:233`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:72`, `:122`, `:126`, `:141`, `:154`, `:249`, `:286`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/symbols.rs:5`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/symbols/border.rs:43`, `:62`, `:81`, `:100`, `:119`, `:129`, `:139`, `:149`, `:159`, `:169`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/symbols/block.rs:29`, `:41`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/widgets/widget.rs:70`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/widgets/stateful_widget.rs:124`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/backend/test.rs:71`, `:84`, `:138`, `:155`, `:169`, `:179`, `:199`, `:216`, `:233`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/buffer/buffer.rs:108`, `:471`, `:506`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-widgets-0.3.2/src/block.rs:270`, `:293`, `:366`, `:397`, `:426`, `:445`, `:471`, `:494`, `:520`, `:562`, `:581`, `:606`, `:626`, `:660`, `:707`, `:731`, `:762`
- `.skilled/crates/bots-tui/src/model.rs:20`
- `.skilled/crates/bots-tui/src/state.rs:33`
- `.skilled/crates/bots-tui/src/theme.rs:55`

## Assessment

- New information ratio: 1.0
- Questions addressed: RQ3 (style patching, Stylize, Style and Modifier, Block, symbol sets, Widget and StatefulWidget, TestBackend and buffer assertions, which existing dependency parses a file format)
- Questions answered: RQ3

## Reflection

- What worked and why: reading the vendored source instead of the docs site produced the exact resolved version and the exact feature set, which is what decides whether `Color: Deserialize` is available. The docs site would have shown the latest version and hidden the feature gate.
- What did not work and why: the first two greps assumed `ratatui-0.30.2/src/style/` exists. It does not, because 0.30 split the crate. The root cause is that a version bump changed the crate layout, so a path assumption from an older version is wrong.
- What I would do differently: read the facade's `src/lib.rs` re-exports first, before any module path, so every later grep targets the crate that actually declares the item.

## Recommended Next Focus

RQ4 and RQ5: rank the styling options and the component-library and gallery options, each with cost, risk and evidence, weighing the state-root owner-only rule, 020.005 TX-17's four palettes, `NO_COLOR`, `--ascii`, `TERM=dumb` and the 16, 256 and truecolor tiers. Read `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md` and the PD-4, PD-5 and PD-18 rows of the 020 `spec.md` first, because those rows decide which options are even admissible.
