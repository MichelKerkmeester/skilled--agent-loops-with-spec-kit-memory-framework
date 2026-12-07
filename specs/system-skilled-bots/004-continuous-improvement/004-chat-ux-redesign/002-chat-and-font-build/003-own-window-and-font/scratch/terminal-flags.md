# Terminal launch flags

How each terminal opens a new window that runs `bots ui --terminal here --nerd-font` in the font family `JetBrainsMono NF`, with the window marker `BOTS_UI_WINDOW=1` in its environment so the inner run stays in place. Read and tried on 2026-12-07.

| Terminal | Source | Argv | Status |
|----------|--------|------|--------|
| Ghostty 1.4.0 | `ghostty --help`: "On macOS, launching the terminal emulator from the CLI is not supported and only actions are supported. Use `open -na Ghostty.app` instead, or `open -na ghostty.app --args --foo=bar --baz=quz` to pass arguments." `ghostty +show-config --default --docs`, entry `initial-command`: "`ghostty -e fish --with --custom --args` … Disables shell expansion since the input is expected to already be shell-expanded". `ghostty --help`: "`--font-family=\"Fira Code\"`". `open --help`: "`--env VAR` Add an environment variable to the launched process" | `open -na Ghostty.app --env BOTS_UI_WINDOW=1 --args --font-family=JetBrainsMono NF -e <node> <bots.cjs> ui --terminal here --nerd-font …` | **Tried here.** A probe in place of `bots ui` saw `BOTS_UI_WINDOW=1`, `TERM_PROGRAM=ghostty`, and each argument whole: `one`, `two words`, `it's $HOME`. `ghostty +list-fonts --family="JetBrainsMono NF"` lists the Nerd Font family's faces, while `JetBrainsMono N` and `Nope Font` list none, so the family resolves exactly |
| WezTerm | wezterm.org/cli/start.html: `wezterm start [OPTIONS] [PROG]...`, "Instead of executing your shell, run PROG", `--always-new-process` "don't try to ask an existing wezterm GUI instance to start the command". wezterm.org/cli/general.html: `wezterm [OPTIONS] [COMMAND]` with `--config <name=value>` "Override specific configuration values". wezterm.org/config/files.html "Configuration Overrides": `wezterm --config 'exit_behavior="Hold"'`. wezterm.org/config/lua/config/font.html: "You will typically use wezterm.font … to specify the font" | `wezterm --config font=wezterm.font("JetBrainsMono NF") start --always-new-process -- <node> <bots.cjs> ui --terminal here --nerd-font …`, with `BOTS_UI_WINDOW=1` in the spawned env | **Inferred, not tried.** Each part is documented, but no page shows a `--config` value that calls `wezterm.font(...)` or says the value is read as Lua. WezTerm is not installed here |
| kitty | sw.kovidgoyal.net/kitty/invocation/: `kitty [options] [program-to-run ...]`, `-o`/`--override` "Override individual configuration options … Syntax: name=value". sw.kovidgoyal.net/kitty/faq/ (macOS command-line options): run "`/Applications/kitty.app/Contents/MacOS/kitty`" from a terminal with options. sw.kovidgoyal.net/kitty/kittens/choose-fonts/: `font_family family="Fira Code"` | `<kitty.app>/Contents/MacOS/kitty -o font_family=family="JetBrainsMono NF" <node> <bots.cjs> ui --terminal here --nerd-font …`, with `BOTS_UI_WINDOW=1` in the spawned env | **Inferred, not tried.** The quoted `family=` form is documented for the config file, not shown inside `-o`. kitty is not installed here |
| Terminal.app | Its scripting dictionary, `sdef /System/Applications/Utilities/Terminal.app`: `do script` "Runs a UNIX shell script or command", and the tab property `font name` "The name of the font used to display the tab's contents" | `osascript -e <script> JetBrainsMonoNF-Regular env BOTS_UI_WINDOW=1 <node> <bots.cjs> ui --terminal here --nerd-font …`. The script takes the font from `item 1 of argv` and builds the command line from `quoted form of` every later item, then runs `do script` and sets `font name` on the new tab | **Tried here.** A probe saw `BOTS_UI_WINDOW=1`, `TERM_PROGRAM=Apple_Terminal` and each argument whole, and `get font name of selected tab of front window` read back `JetBrainsMonoNF-Regular` |

Notes:

- Ghostty's `-e` and kitty's program arguments take the program and its arguments as separate words, so nothing is quoted. Terminal.app's `do script` runs a line in the user's shell, so every word goes through `quoted form of`, and the paths travel as `argv` items, never pasted into the script text.
- Terminal.app takes the PostScript name `JetBrainsMonoNF-Regular`, which the installed `~/Library/Fonts/JetBrainsMonoNerdFont-Regular.ttf` carries.
- The marker goes in through `open --env` for Ghostty and through `env` on the command line for Terminal.app, because neither inherits the caller's environment.

## As built

`runtime/lib/ui-window.ts` builds these rows with three changes from the probes above, each from a source named here:

- Ghostty gets `--quit-after-last-window-closed=true` after the font. Ghostty's bundled reference, `Contents/Resources/ghostty/doc/ghostty.5.md`, entry `quit-after-last-window-closed`: "This defaults to `false` on macOS". Every `open -na` starts a new instance, so without the flag each closed screen left an idle Ghostty running, which the live run below showed.
- The same reference, entry `font-family`: "Setting any of these as CLI arguments will automatically clear the values set in configuration files", so a user's own configured font does not stay ahead of `JetBrainsMono NF`.
- `PATH` travels beside the marker, as `open --env PATH=…` for Ghostty and an `env PATH=…` word for Terminal.app, because both start through Launch Services with launchd's short PATH and the screen runs `node` and the executor CLIs by name. WezTerm and kitty start as children of `bots ui` and inherit it.
- Ghostty is opened by its found bundle path (`open -na /Applications/Ghostty.app`), where the probe used the bare name; `open -a` takes either.

## Live run of `bots ui` on this Mac, 2026-12-07

From a Terminal.app tab: `node .skilled/bin/bots.cjs ui` printed `bots: opened the screen in a new ghostty window` and exited 0. `ps` then showed `/Applications/Ghostty.app/Contents/MacOS/ghostty --font-family=JetBrainsMono NF -e <node> <bots.cjs> ui --repo <worktree> --skilled-tree <worktree> --terminal here --nerd-font`, the argv the module builds, before the quit flag was added.

The window did not show the screen. A screenshot showed the macOS Gatekeeper prompt "“Ghostty” is an app downloaded from the Internet. Are you sure you want to open it?" for the Homebrew cask installed at 12:40, so the command inside never started. `xattr` lists `com.apple.quarantine` on the bundle. Approving that prompt is the operator's, so the on-screen check of the font and icons waits for it.

