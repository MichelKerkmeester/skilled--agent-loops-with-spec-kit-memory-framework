# Iteration 4: RQ4 ranked styling options against the theme ownership and the environment rules

## Focus

RQ4: rank the styling options (tokens in Rust only, a small style file the app reads, a per-user override file, live reload, per-component style blocks, and any better combination), each with cost, risk and what it needs from the crate, weighed against three fixed constraints: child 020.005's TX-17 owns `--theme` and the four palettes of PD-5, PD-18 makes `NO_COLOR`, `TERM=dumb` and a non-tty force Mono first, and the crate today opens no state file of its own while the state root is owner-only.

## Actions Taken

1. Read child `020-terminal-ux-build/spec.md` rows PD-4, PD-5 and PD-18, and child `005-rendering-and-theme/spec.md` rows TX-17, D9 and D10.
2. Read `.skilled/crates/bots-tui/README.md` statements that the binary opens no state file, and the terminal-screen feature catalog line that the screen opens no state file of its own.
3. Read the bots runtime statement that the state root is owner-only, for the ownership rule a style file would land under.
4. Reused iteration 3's source evidence for `Style::patch`, `Color::from_str`, the disabled `serde` feature and `env_mono`, and iteration 2's evidence for the override-file patterns (gitui `theme.ron`, lazygit `gui.theme`, helix `theme = "<name>"`) and Orca's closed token vocabulary.
5. Ranked the six candidate options by what each needs from the crate, then by its effect on PD-18 and on the no-state-file rule.

## Findings

1. The theme surface is already owned by another child, in fixed terms: PD-4 sets `--theme <system|dark|light|mono>` with `system` as default and a `--mouse` flag, PD-5 fixes the four palettes concretely (dark is SYSTEM with `dim` and `stopped` `Color::Gray`; light changes six roles; mono is today's MONO), and PD-18 makes Mono win over `--theme` when `NO_COLOR` is set, `TERM` is `dumb`, or stdout is not a terminal. A styling system that also selected colours would collide with all three. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:109] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:110] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:123]

2. TX-17's own decision rows say the same thing from the other side: D9 repeats that `--theme` takes the four names and defaults to `system`, that `NO_COLOR`, `TERM=dumb` and a non-tty force Mono first whatever `--theme` says, and that only then does `--theme` pick a theme; in-scope is "the four palettes of PD-5, the `ui` verb pass-through, and `Alt+T` in `main`". [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:96] [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md:120]

3. The crate's contract today is that it owns nothing on disk: the README says "The binary opens no state file. It reads `NO_COLOR` and `TERM` to decide whether to draw mono, and every other choice comes from argv", and the feature catalog repeats that the screen "opens no state file of its own". A style file the app reads would be the first file it opens, so it is a contract change, not a free addition. [SOURCE: .skilled/crates/bots-tui/README.md:21] [SOURCE: .skilled/crates/bots-tui/README.md:37] [SOURCE: .skilled/skills/system-skilled-bots/feature-catalog/terminal-screen/terminal-screen.md:18]

4. The ownership rule around the state root is owner-only: the runtime writes its own files under a root that only the owner can read, and the terminal screen is explicitly not one of those writers. So a style file placed under the state root would be a file the app owns there, and by that rule it must be the only writer of it, created owner-only, and never shared with a bot. [SOURCE: .skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md:66]

5. Option: tokens in Rust only (a `style` module with one named style per component, built by `Style::patch` over the palette roles). Cost S: it moves the ~30 scattered literals from iteration 1 into one table and adds no file, no parser and no watcher. Risk low: nothing new can be malformed at run time, and the four palettes stay the only colour source. Its only shortfall is that the operator still edits Rust to restyle. [SOURCE: .skilled/crates/bots-tui/src/theme.rs:113] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:471]

6. Option: a small style file the app reads, layered over the Rust tokens with `Style::patch`. Cost M: one JSON document, a closed schema, a loader and a startup error path; JSON is the only format the crate can read without a new dependency (`serde_json`), and colour values can be parsed by `Color::from_str`. Risk medium: absolute colours in the file would break Mono-first unless the loader refuses colour values while Mono is forced, and a malformed file needs a stated fallback. [SOURCE: .skilled/crates/bots-tui/Cargo.toml:14] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:286] [SOURCE: specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md:5]

7. Option: a per-user override file. Cost M-L: a second path, a home-directory lookup, precedence against the app-owned file, and a documented "unknown key refused" rule. Risk higher than a single app file: the machine's user config is outside the repository and outside the packet, so it cannot be exercised by the crate's frame tests without a seam, and two override sources make "why is this cell yellow" unanswerable without both files. Evidence that the pattern is real: gitui reads an override-only `theme.ron` from `$XDG_CONFIG_HOME/gitui/`, lazygit reads `gui.theme` from its user config, and helix reads `themes/<name>.toml` from `~/.config/helix/themes`. [SOURCE: https://raw.githubusercontent.com/gitui-org/gitui/master/THEMES.md] [SOURCE: https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/Config.md] [SOURCE: https://raw.githubusercontent.com/helix-editor/helix/master/book/src/themes.md]

8. Option: live reload. Cost L: it needs a watcher (a polling thread over the file's mtime, or a `notify`-style dependency), and the crate has no watcher today; its loop is event-driven from crossterm with a tick, so a poll would either ride that tick or add a thread. Risk high: a half-written file read mid-save is a new failure mode, and every watcher path needs a test that the frame did not change when the file did not. [SOURCE: .skilled/crates/bots-tui/src/event.rs:95] [SOURCE: .skilled/crates/bots-tui/src/app.rs:1]

9. Option: per-component style blocks. Cost S-M: it is tokens-in-Rust with the table keyed by component name rather than by region, so it is the same mechanism as finding 5 with a different organising key; it becomes valuable once the component library of RQ5 exists, because each component can carry its own default style block. Risk low-medium: the risk is duplication if a component's block repeats another's instead of patching a shared base. [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:127] [SOURCE: .skilled/crates/bots-tui/src/view/panes.rs:324]

10. Rank 1 is the combination: a Rust `style` module of per-component style blocks that reference the palette roles (never absolute colours), plus one optional JSON style file at a path the operator names with an explicit flag, read once at startup, applied with `Style::patch` over the Rust blocks, closed against unknown keys, and ignored while Mono is forced. It costs one file and one flag more than tokens-only, adds no dependency (serde_json, `Color::from_str`), and leaves TX-17's `--theme`, PD-5's palettes and PD-18's Mono-first order untouched, because the file can only re-point a component at a role or add a modifier, and it is read after the palette is chosen. [SOURCE: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md:123] [SOURCE: .skilled/crates/bots-tui/src/lib.rs:101] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs:471]

11. The colour-tier question has no user today: no 16/256/truecolor detection exists in the crate, `Color::Rgb` is never constructed, and the only environment rule is `env_mono`. A style system that introduced tiers would add a layer nothing currently asks for; the honest ranking is to keep absolute colours out of the first version and let `Color::from_str`'s named and indexed values carry a style file, with RGB as a later option only if a user asks. [SOURCE: .skilled/crates/bots-tui/src/lib.rs:101] [SOURCE: /Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs:286]

12. The ranking that follows from findings 5-11: 1) Rust per-component style blocks + one optional app-named JSON override, read once, roles-first; 2) Rust per-component style blocks alone; 3) the JSON style file alone, with the tokens still inline in the view; 4) a per-user override file; 5) a per-component block duplicated per palette; 6) live reload. Cost rises and risk rises faster than the ease each adds, and only rank 1 keeps every existing guarantee cheap to state. [INFERENCE: based on findings 5-11, the Rust token table is the only option whose failure modes are all compile-time, and the single override file is the only add-on that does not require a new dependency or a new writer under the state root]

## Ruled Out

- A CSS-like selector engine with specificity and a cascade: TCSS gets that from a widget DOM with classes and ids, and this crate has no widget tree to select into; the nearest honest equivalent is a component id keyed style table. [SOURCE: https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/CSS.md]
- Absolute colours in the style file as the first version: they break PD-18's Mono-first rule and cannot be verified against the four palettes.
- Live reload as a first version: no watcher dependency exists, and a restart already re-reads argv, so the ease it adds does not pay for the failure mode.

## Dead Ends

- A per-user file with no app-owned file (rank 4 alone): it cannot be tested through the crate's frame tests without injecting a home path, and it makes the app's own defaults invisible; the evidence from gitui and lazygit shows the pattern works only when the default is complete and the user file is override-only.
- Enabling `ratatui/serde` to store `Style` directly: it would deserialize `Style` but still leave the closed-key validation and the Mono-first rule to hand-written code, so it does not remove the loader, only its field mapping.

## Edge Cases

- Ambiguous input: "easy to style as CSS" could mean a real stylesheet with selectors, or the same ease by another mechanism. The interpretation taken is the second, because there is no DOM and the topic says the same ease is what counts; the selector-engine option is recorded in Ruled Out rather than ranked.
- Contradictory evidence: none. The 020 spec, 005 spec and the crate README agree on where `--theme` lives and that the binary opens no state file.
- Missing dependencies: none; every source needed for the ranking was present.
- Partial success: none.

## Sources Consulted

- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/spec.md`
- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/005-rendering-and-theme/spec.md`
- `.skilled/crates/bots-tui/README.md`
- `.skilled/skills/system-skilled-bots/feature-catalog/terminal-screen/terminal-screen.md`
- `.skilled/skills/system-skilled-bots/skilled-bot-execution/references/messaging-channels.md`
- `.skilled/crates/bots-tui/Cargo.toml`
- `.skilled/crates/bots-tui/src/lib.rs`
- `.skilled/crates/bots-tui/src/event.rs`
- `.skilled/crates/bots-tui/src/theme.rs`
- `.skilled/crates/bots-tui/src/view/panes.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style.rs`
- `/Users/michelkerkmeester/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ratatui-core-0.1.2/src/style/color.rs`
- `https://raw.githubusercontent.com/Textualize/textual/main/docs/guide/CSS.md`
- `https://raw.githubusercontent.com/gitui-org/gitui/master/THEMES.md`
- `https://raw.githubusercontent.com/jesseduffield/lazygit/master/docs/Config.md`
- `https://raw.githubusercontent.com/helix-editor/helix/master/book/src/themes.md`
- `specs/system-skilled-bots/context/orca-main/docs/reference/plugin-theme-tokens.md`

## Assessment

- New information ratio: 0.9
- Questions addressed: RQ4 ranked styling options
- Questions answered: RQ4 ranked styling options with cost, risk and crate needs, weighed against the state-root rule, child 020.005 theme ownership and NO_COLOR, --ascii, TERM=dumb and colour tiers

## Reflection

- What worked and why: reading the owning child's decision rows before ranking turned the palette question from a design choice into a fixed constraint, which removed two candidate designs (palette-in-file and theme-in-file) before any cost was estimated.
- What did not work and why: the first ranking draft put "small style file the app reads" at rank 1 by ease alone; the state-root and no-state-file evidence moved it to rank 3 and made the combined option the only one that keeps both the ease and the existing guarantees.
- What I would do differently: state the constraint set first and rank inside it, rather than rank on ease and then subtract for constraints.

## Questions Answered

- RQ4 ranked styling options with cost, risk and crate needs, weighed against the state-root rule, child 020.005 theme ownership and NO_COLOR, --ascii, TERM=dumb and colour tiers

## Questions Remaining

- RQ5 ranked component library and gallery options
- RQ6 ranked layout and module-graph options

## Recommended Next Focus

RQ5: read child 008's capture harness (`spec.md` deliverables: `scratch/capture/capture.sh`, `render.py`, `window.sh`, `sheet.py`, `shots-before.tsv`, `payloads/`, `inventory.md`) and rank the component-library and gallery options against it: a `components` module with one drawable per named part, a fixture-driven gallery binary or example, PNG capture reuse, and a short component reference document.
