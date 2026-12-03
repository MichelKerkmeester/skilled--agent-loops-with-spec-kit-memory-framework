# Iteration 4: RQ4 and RQ5 — ranked styling options and ranked component-library and gallery options

## Focus

RQ4: rank the styling options (tokens in Rust only, a small style file the app reads, a per-user override file, live reload, per-component style blocks, and any better combination), each with cost, risk and what it needs from the crate, weighed against the state-root owner-only rule, 020.005 TX-17's four palettes, and `NO_COLOR`, `--ascii`, `TERM=dumb` and the 16, 256 and truecolor tiers. RQ5: rank the component-library and gallery options, each with cost, risk and test strategy, against the 008 capture harness. Both are ranked together because a style file's shape and a component library's shape decide each other.

## Actions Taken

1. `grep -n "TX-17" -A 12` over `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md` for the owning row and its deliverables.
2. `grep -n "PD-4 |PD-5 |PD-18 "` over `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md` for the three frozen rows.
3. `sed -n '90,120p'` of `.skilled/crates/bots-tui/src/lib.rs` for `env_mono` and `with_env_mono`.
4. `grep -n "pub struct Options" -A 12` and `grep -n "ascii"` over `.skilled/crates/bots-tui/src/lib.rs` for the two drawing flags.
5. `grep -n "state root|state-root|state_root"` over the 020 `spec.md`, the 010 `spec.md` and the 003 parent `spec.md` for the owner-only rule.
6. `grep -n "harness|capture|png|PNG|shot"` over `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md` and `grep -n "T0|T1"` over its `tasks.md` for the harness file list and its write boundary.
7. `grep -n "^| REQ-|^| NFR-|^| B[0-9]"` over the 010 `spec.md` for the eight boundaries and the five requirements the ranking must satisfy.
8. Reused iteration 3's vendored-source anchors for `Style::patch`, `Style`'s `const` builder, `Color::from_str`, `TestBackend::assert_buffer_lines`, `Buffer::diff`, `Widget` and `StatefulWidget` rather than re-reading them.

## Findings

1. PD-5 defines all four palettes as `SYSTEM` with a handful of slots overridden: `dark` is SYSTEM with `dim` and `stopped` set to `Color::Gray`; `light` is SYSTEM with `dim` and `stopped` set to `Color::Black`, `accent`, `working` and `scheduled` set to `Color::Blue`, and `stale` and `needs_you` set to `Color::Magenta`; `mono` is today's MONO. A palette is therefore already a patch over a base, not four independent tables. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:110]

2. PD-4 fixes the flag surface as `--theme <system|dark|light|mono>` with `system` as the default plus `--mouse` off by default, and says the `ui` verb in the bots CLI passes both through. A styling option that adds a second flag or a second file path is adding surface beside a frozen one. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:109]

3. PD-18 makes Mono win over `--theme`: `NO_COLOR`, `TERM=dumb` or a stdout that is not a terminal each force Mono first, whatever `--theme` says, and the theme list then shows Mono only. The crate already implements the environment half at `src/lib.rs:103` in `env_mono`, and `with_env_mono` at `src/lib.rs:91` only ever adds mono, so a flag on argv survives an empty `NO_COLOR`. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:103]

4. The two drawing flags are a two-field `Options` struct, `mono` and `ascii`, at `src/lib.rs:68-73`, and `--ascii` is parsed at `src/lib.rs:134`. Any styling option must keep both fields meaningful, because `Theme::new(&options)` reads exactly those two at `src/theme.rs:159`. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:68]

5. The state-root rule is stated twice in this child's own spec: boundary B5 says "A style file under the state root, if the design has one, is owner only (the state-root rule D4)", and NFR-S01 says "Any file the app would read for style is owner only and is never executed". The parent 003 spec adds that the state root is the unit of backup and that `bots status --rebuild` is its only repair. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/spec.md:127]

6. Boundary B8 forbids "no option, trait or layer without a present user", and B3 says TX-17 owns the four palettes and `--theme` while this child owns the shape they fill. Together they rule out any styling option whose only justification is future flexibility. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/spec.md:130]

7. Rank 1 for styling is a `Style` token table in Rust: one `const` per named component role, layered with `Style::patch` over the palette the theme selects. Cost S, risk low. It is admissible because `Style` is a `const fn` builder (`ratatui-core-0.1.2/src/style.rs:300-471`), `patch` already defines "other wins where set, base survives where not" (`:471`), `Colors` already carries 13 semantic slots (`src/theme.rs:113`), and PD-5's four palettes are already patches over SYSTEM. It adds no file, no parser, no flag and no state-root question, so it satisfies B1, B3, B4, B5 and B8 at once. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:471]

8. Rank 2 for styling is the same token table plus a small JSON style file the app reads from the state root, owner only, parsed with `serde_json`. Cost M, risk medium. It is the closest answer to the operator's "easy to style like CSS", and it needs no new dependency because `serde_json` already parses at 20 call sites (`src/model.rs:20`) and `Color::from_str` already parses a colour name (`ratatui-core-0.1.2/src/style/color.rs:286`). Its cost is that `Style` and `Modifier` have no `FromStr` (`ratatui-core-0.1.2/src/style.rs:239`), so the modifier names need a hand-written match, and it creates a second source of colour truth beside PD-5's four palettes. [SOURCE: .skilled/crates/bots-tui/src/model.rs:20]

9. Rank 3 for styling is per-component style blocks in that same file, keyed by component name. Cost M to L, risk high. It cannot land before the component library exists, because the key set is the component-name registry, and it multiplies the surface a user can break from 13 colour roles to one block per component. [INFERENCE: based on finding 8's file option and iteration 1's finding that no component registry exists today]

10. Rank 4 for styling is a per-user override file beside the app's own. Cost M, risk high. The state root is owner-only, so "per-user" and "owner" are the same person on this product, which means the second file has no distinct user and fails B8. It also needs a precedence rule that PD-4 and PD-5 do not define. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/spec.md:127]

11. Rank 5 for styling is live reload. Cost L, risk high. With no new dependency it needs a poll loop, a reload path through `State`, and a way to prove no drawn byte changed on the normal path; and no present user has asked to edit styles while the app runs, so it fails B8. [INFERENCE: based on B1's no-new-dependency limit and B8's present-user rule]

12. Rank 1 for the component library and gallery is a `src/components/` module of plain functions returning `Line` or `Text`, one function per named component, plus a gallery test that draws every component in every state from fixtures through `TestBackend` and asserts with `assert_buffer_lines`. Cost M, risk low to medium. It is admissible because `TestBackend::assert_buffer_lines` already exists (`ratatui-core-0.1.2/src/backend/test.rs:199`), `Buffer::diff` gives a cell-level diff (`src/buffer/buffer.rs:471`), and child 008's 87-row inventory already names every state with its source line, so the fixture list is written. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/backend/test.rs:199]

13. Rank 2 for the component library is the same module with a `Widget` impl per component. Cost M, risk medium. `Widget` is a one-method trait (`ratatui-core-0.1.2/src/widgets/widget.rs:70`) so the impl is cheap, but our components are pure functions of `&State` and `&Theme`, so a `Widget` impl would carry a borrowed state and add a lifetime for no present user, which B8 forbids. [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/widgets/widget.rs:70]

14. Rank 3 for the component library is a `Component` trait with `init`, `handle_events` and `draw` as ratatui's own Component Architecture page describes. Cost L, risk high. It moves key handling into components, which is 020.001's surface and would break B2's "no key changes", and it needs an `Action` type and a registry, which is a layer with no present user. [SOURCE: https://ratatui.rs/concepts/application-patterns/component-architecture/]

15. Rank 4 for the component library is a gallery binary at `src/bin/gallery.rs`, and rank 5 is a `--gallery` runtime flag on `bots-ui`. Cost M and S to M, risk medium each. The binary adds a second `[[bin]]` entry and a second thing to keep compiling; the flag adds product surface no operator asked for and must be proven not to change any drawn byte of the normal path. Both are reachable from rank 1's test, so both are strictly more surface for the same output. [INFERENCE: based on finding 12's test-based gallery and B8's present-user rule]

16. RQ5's requested PNG destination conflicts with child 008's frozen decision D2. RQ5 asks for captures in `.skilled/skills/system-skilled-bots/assets/screenshots/components/`, while 008's D2 says the harness "writes no file under `.skilled/`" and keeps its output under the spec folder's `captures/` tree. Recorded as a conflict, not resolved by this lineage: the admissible reading is that the component gallery's PNGs join 008's `captures/` tree, and the skill-folder path needs an amendment to 008's D2 before any build writes there. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:106]

## Ruled Out

- A per-user override file: the state root is owner-only, so the second file has no distinct user and fails B8.
- Live reload: no present user, and with no new dependency it needs a poll loop plus a reload path through `State`.
- A `Component` trait with event handlers: it moves key handling into components, which is 020.001's surface and breaks B2.
- A gallery binary or a `--gallery` product flag: both produce the same output as a test-based gallery with strictly more surface.
- A CSS-like text format parsed by ratatui: `Style` and `Modifier` have no `FromStr`, so ratatui cannot parse it and the crate would need its own parser.

## Dead Ends

- Looking for a ratatui-provided style-file parser: there is none. `Color::from_str` is the only string parser in the style module.
- Looking for a ratatui-provided component registry or gallery: there is none. The Component Architecture page describes a pattern, not a shipped type.

## Edge Cases

- Ambiguous input: RQ4 asks for "any combination you find better" than the five named options. Selected interpretation: the ranking treats "tokens in Rust only" as the base and each other option as an additive layer on it, so a combination is ranked by its most expensive layer. That is why rank 2 is "tokens plus a file" rather than a separate sixth option.
- Contradictory evidence: RQ5's PNG destination (`.skilled/skills/system-skilled-bots/assets/screenshots/components/`) contradicts child 008's D2 ("writes no file under `.skilled/`"). Both are recorded in finding 16; the frozen decision is treated as binding and the RQ5 path as needing an amendment.
- Missing dependencies: none. Every spec row and every vendored anchor resolved.
- Partial success: none. Both RQ4 and RQ5 are answered with a ranked table and a stated reason for rank 1.

## Sources Consulted

- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:109`, `:110`, `:123`
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:96`, `:105`
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/spec.md:123`, `:127`, `:130`, `:167`
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/spec.md:50`, `:106`
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/008-screen-captures/tasks.md:69`
- `specs/system-skilled-bots/003-openbot-parity-build/spec.md:133`
- `.skilled/crates/bots-tui/src/lib.rs:68`, `:91`, `:103`, `:134`
- `.skilled/crates/bots-tui/src/theme.rs:113`, `:159`
- `.skilled/crates/bots-tui/src/model.rs:20`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:239`, `:300`, `:471`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:286`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/backend/test.rs:199`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/buffer/buffer.rs:471`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/widgets/widget.rs:70`
- `https://ratatui.rs/concepts/application-patterns/component-architecture/`

## Assessment

- New information ratio: 0.85
- Questions addressed: RQ4 (ranked styling options), RQ5 (ranked component-library and gallery options)
- Questions answered: RQ4, RQ5

## Reflection

- What worked and why: reading PD-4, PD-5 and PD-18 before ranking turned the ranking from a preference into a constraint check. PD-5's "SYSTEM with a few slots overridden" is what makes rank 1 admissible, because a token table over a patched palette is the same shape the spec already froze.
- What did not work and why: the first `grep` for "state root" over the 020 `spec.md` returned nothing, because the rule is stated in this child's own `spec.md` as B5 and NFR-S01, not in the parent. The root cause is that the rule is restated per child rather than inherited by name.
- What I would do differently: grep the child's own `spec.md` for its boundary rows first, because those rows are the admissibility test and they are shorter than the parent spec.

## Recommended Next Focus

RQ6: rank the folder layout and module graph, say what each module may import, name a check that fails when a module breaks it, plan the split of `src/state.rs` (6400 lines), `src/keys.rs` (2264), `src/view/panes.rs` (2051) and `src/cli.rs` (1497) with their risks, and name the tests that prove no drawn byte and no key changed. Read the crate's `tests/` files and `design/README.md` for the frame fixtures, and child 008's `captures/before` for the captured frames.
