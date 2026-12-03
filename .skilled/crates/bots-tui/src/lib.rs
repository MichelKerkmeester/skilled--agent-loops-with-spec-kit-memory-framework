// ───────────────────────────────────────────────────────────────────
// MODULE: Terminal Screen Crate
// ───────────────────────────────────────────────────────────────────

//! The terminal screen for skilled bots.
//! It reads the bots CLI's JSON verbs and draws them, one frame at a time.

/// The draw loop.
pub mod app;
/// The bots CLI client.
pub mod cli;
/// The component library, one visual part per file.
pub mod components;
/// The data workers.
pub mod data;
/// The terminal events and the clock.
pub mod event;
/// The key table.
pub mod keys;
/// Where things go on the screen.
pub mod layout;
/// The payload model.
pub mod model;
/// What stands where on the screen.
pub mod screens;
/// The screen state.
pub mod state;
/// How the app looks and the sizes it draws at.
pub mod style;
/// The terminal guard.
pub mod terminal;
/// Pure functions over strings.
pub mod text;
/// The old theme path, kept until every caller names the style module.
pub use crate::style as theme;

/// The old view paths, kept until every caller names the new ones.
pub mod view {
    /// The footer key lines.
    pub use crate::components::footer_keys as footer;
    /// The header band.
    pub use crate::components::header;
    /// The one line the too-small screen draws.
    pub use crate::components::too_small::TOO_SMALL;
    /// The band split and its bands.
    pub use crate::layout::frame::{bands, Bands};
    /// The panel geometry the palette and the lists share.
    pub use crate::layout::palette::{palette_confirm_shown, palette_rect, window_start};
    /// The frame draw.
    pub use crate::screens::draw;
    /// The old pane body path.
    pub mod panes {
        pub use crate::screens::body::draw;
    }
}

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::ffi::OsStr;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The payload contract major this binary reads.
pub const CONTRACT: u32 = 1;

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The parsed command line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Args {
    /// The checkout the bots CLI reads.
    pub repo: PathBuf,
    /// The skilled tree the bots CLI lives in.
    pub skilled_tree: PathBuf,
    /// Draw without colour.
    pub mono: bool,
    /// Draw with ASCII glyphs only.
    pub ascii: bool,
    /// Ring the terminal bell when a read finds more open inbox items than the read before.
    pub bell: bool,
    /// Print the version line and leave.
    pub version: bool,
}

/// The two drawing flags the view needs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Draw without colour.
    pub mono: bool,
    /// Draw with ASCII glyphs only.
    pub ascii: bool,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Args {
    /// Copies the two drawing flags out of the parsed arguments.
    pub fn options(&self) -> Options {
        Options {
            mono: self.mono,
            ascii: self.ascii,
        }
    }

    /// Adds mono when the environment asks for it, keeping a `--mono` already parsed.
    ///
    /// The environment can only add mono, so a flag on argv survives an empty `NO_COLOR`.
    pub fn with_env_mono(mut self, no_color: Option<&OsStr>, term: Option<&OsStr>) -> Args {
        self.mono = self.mono || env_mono(no_color, term);
        self
    }
}

/// Whether the environment asks for mono.
///
/// `NO_COLOR` asks for it when it is set to a value that is not empty, and `TERM` asks for it
/// when it is `dumb`.
pub fn env_mono(no_color: Option<&OsStr>, term: Option<&OsStr>) -> bool {
    let no_color = no_color.is_some_and(|value| !value.is_empty());
    no_color || term == Some(OsStr::new("dumb"))
}

/// The one line `--version` prints.
pub fn version_line() -> String {
    format!(
        "bots-ui {} contract {}",
        env!("CARGO_PKG_VERSION"),
        CONTRACT
    )
}

/// Parses argv into the arguments the loop needs.
///
/// Parsing reads no environment variable, so every flag here comes from argv alone. The binary
/// adds mono from `NO_COLOR` and `TERM` after parsing, in `main_with_env`.
///
/// # Errors
///
/// Returns an error when the option list names an unknown flag or a flag misses its value or
/// when `--repo` or `--skilled-tree` is absent and no version was asked for.
pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut rest = argv.iter();
    while let Some(option) = rest.next() {
        match option.as_str() {
            "--repo" => args.repo = PathBuf::from(next_value(&mut rest, "--repo")?),
            "--skilled-tree" => {
                args.skilled_tree = PathBuf::from(next_value(&mut rest, "--skilled-tree")?)
            }
            "--mono" => args.mono = true,
            "--ascii" => args.ascii = true,
            "--bell" => args.bell = true,
            "--version" => args.version = true,
            other => return Err(format!("unknown option: {other}")),
        }
    }

    // A version request answers before the loop needs a checkout, so the two paths are only
    // required when the screen is about to run.
    if !args.version {
        if args.repo.as_os_str().is_empty() {
            return Err("--repo is required".to_string());
        }
        if args.skilled_tree.as_os_str().is_empty() {
            return Err("--skilled-tree is required".to_string());
        }
    }

    Ok(args)
}

/// Takes the argument that follows an option, refusing a missing one and a flag.
fn next_value<'a>(
    rest: &mut std::slice::Iter<'a, String>,
    option: &str,
) -> Result<&'a str, String> {
    match rest.next() {
        Some(value) if !value.starts_with("--") => Ok(value.as_str()),
        _ => Err(format!("{option} needs a value")),
    }
}

/// Runs the screen and returns its exit code.
///
/// The guard restores the terminal however the loop leaves, so it outlives the terminal and
/// is dropped last.
pub fn run(args: Args) -> i32 {
    let guard = match terminal::Guard::install(Arc::new(terminal::CrosstermModes)) {
        Ok(guard) => guard,
        Err(error) => {
            eprintln!("bots-ui: the terminal did not open: {error}");
            return 1;
        }
    };

    let mut terminal =
        match ratatui::Terminal::new(ratatui::backend::CrosstermBackend::new(std::io::stdout())) {
            Ok(terminal) => terminal,
            Err(error) => {
                drop(guard);
                eprintln!("bots-ui: the terminal did not open: {error}");
                return 1;
            }
        };

    let code = app::run(
        &mut terminal,
        Box::new(event::TerminalEvents::new(Box::new(event::SystemClock))),
        cli::Program::production(&args.skilled_tree, &args.repo),
        args.options(),
        args.bell,
    );

    // A hung-up terminal fails ratatui's own cursor restore, and its drop would then report the
    // failure on the same dead terminal and panic. The guard shows the cursor either way.
    if terminal.show_cursor().is_ok() {
        drop(terminal);
    } else {
        std::mem::forget(terminal);
    }
    drop(guard);
    code
}

/// The whole binary, from argv to exit code.
pub fn main_with(argv: &[String]) -> i32 {
    main_with_env(argv, None, None)
}

/// The whole binary, from argv and the two environment values to exit code.
///
/// The environment is passed in rather than read here, so a test can name it. It can only add
/// mono, and only on the path that runs the screen.
pub fn main_with_env(argv: &[String], no_color: Option<&OsStr>, term: Option<&OsStr>) -> i32 {
    match parse_args(argv) {
        Ok(args) => {
            if args.version {
                // A reader that has already gone must not turn a version request into a panic,
                // so the write result is dropped and the exit code stays clean.
                let _ = writeln!(std::io::stdout(), "{}", version_line());
                0
            } else {
                run(args.with_env_mono(no_color, term))
            }
        }
        Err(message) => {
            eprintln!("bots-ui: {message}");
            eprintln!(
                "usage: bots-ui --repo <path> --skilled-tree <path> [--mono] [--ascii] [--bell] | --version"
            );
            2
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod args {
    use super::*;

    /// The argv a case passes, so the case reads as the command line it names.
    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn version_flag_prints_the_contract() {
        let parsed = parse_args(&strings(&["--version"])).expect("--version parses");
        assert!(parsed.version);
        assert!(version_line().ends_with(" contract 1"));
        assert_eq!(main_with(&strings(&["--version"])), 0);
    }

    #[test]
    fn mono_flag_selects_mono() {
        let parsed = parse_args(&strings(&[
            "--repo",
            "/r",
            "--skilled-tree",
            "/s",
            "--mono",
        ]))
        .expect("the flags parse");
        assert_eq!(parsed.repo, PathBuf::from("/r"));
        assert_eq!(parsed.skilled_tree, PathBuf::from("/s"));
        let options = parsed.options();
        assert!(options.mono);
        assert!(!options.ascii);
    }

    #[test]
    fn ascii_flag_selects_the_ascii_glyphs() {
        let parsed = parse_args(&strings(&[
            "--repo",
            "/r",
            "--skilled-tree",
            "/s",
            "--ascii",
        ]))
        .expect("the flags parse");
        let options = parsed.options();
        assert!(options.ascii);
        assert!(theme::Theme::new(&options).ascii);
    }

    #[test]
    fn bell_flag_is_off_until_argv_asks_for_it() {
        let quiet = parse_args(&strings(&["--repo", "/r", "--skilled-tree", "/s"]))
            .expect("the flags parse");
        assert!(!quiet.bell);

        let ringing = parse_args(&strings(&[
            "--repo",
            "/r",
            "--skilled-tree",
            "/s",
            "--bell",
        ]))
        .expect("the flags parse");
        assert!(ringing.bell);
    }

    #[test]
    fn unknown_option_is_a_usage_error() {
        assert_eq!(
            parse_args(&strings(&["--bogus"])),
            Err("unknown option: --bogus".to_string())
        );
        assert_eq!(main_with(&strings(&["--bogus"])), 2);
    }

    #[test]
    fn repo_and_tree_are_required() {
        assert_eq!(parse_args(&[]), Err("--repo is required".to_string()));
        assert_eq!(
            parse_args(&strings(&["--repo", "/r"])),
            Err("--skilled-tree is required".to_string())
        );
        assert_eq!(
            parse_args(&strings(&["--repo", "--mono"])),
            Err("--repo needs a value".to_string())
        );
    }
}
