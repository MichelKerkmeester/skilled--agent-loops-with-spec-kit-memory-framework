// ───────────────────────────────────────────────────────────────────
// MODULE: Terminal Screen Crate
// ───────────────────────────────────────────────────────────────────

//! The terminal screen for skilled bots.
//! It reads the bots CLI's JSON verbs and draws them, one frame at a time.

/// The draw loop.
pub mod app;
/// The bots CLI client.
pub mod cli;
/// Where a copy goes: the clipboard tool, the tmux buffer or OSC 52.
pub mod clipboard;
/// The component library, one visual part per file.
pub mod components;
/// The data workers.
pub mod data;
/// The terminal events and the clock.
pub mod event;
/// The draft opened in the operator's editor, an adapted port of a Codex file under Apache-2.0.
pub mod external_editor;
/// The names every module shares.
pub mod ids;
/// The pseudo-terminal interposer that takes the colour-scheme reports out before crossterm reads.
pub mod input;
/// The key table.
pub mod keys;
/// Where things go on the screen.
pub mod layout;
/// The payload model.
pub mod model;
/// Desktop notifications, an adapted port of a Codex file under Apache-2.0.
pub mod notify_osc;
/// Paste-burst detection, an adapted port of a Codex file under Apache-2.0.
pub mod paste_burst;
/// What stands where on the screen.
pub mod screens;
/// The in-app text selection and the text it holds.
pub mod selection;
/// The screen state.
pub mod state;
/// How the app looks and the sizes it draws at.
pub mod style;
/// The terminal guard.
pub mod terminal;
/// Pure functions over strings.
pub mod text;
/// How the state changes: the reducer.
pub mod update;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::ffi::OsStr;
use std::io::IsTerminal;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

use crate::event::Swallow;
use crate::ids::EpochMs;
use crate::keys::SelectKey;
use crate::style::look::{polarity_of, Ground, ThemeName, Tier};
use crate::terminal::QueryEnd;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The payload contract major this binary reads.
pub const CONTRACT: u32 = 1;

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The environment values the binary reads, handed in rather than read where they are used, so a
/// test can name them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Env<'a> {
    /// `NO_COLOR`, which asks for mono when it holds a value.
    pub no_color: Option<&'a OsStr>,
    /// `TERM`, which names a dumb terminal and the 256-colour table.
    pub term: Option<&'a OsStr>,
    /// `COLORTERM`, which names a truecolor terminal.
    pub colorterm: Option<&'a OsStr>,
    /// `TERM_PROGRAM`, which names the key the terminal selects text with.
    pub term_program: Option<&'a OsStr>,
    /// `BOTS_NO_BG_QUERY`, which asks the start not to query the terminal's background.
    pub no_bg_query: Option<&'a OsStr>,
    /// `BOTS_NO_MOTION`, which asks the screen to draw the working mark still.
    pub no_motion: Option<&'a OsStr>,
}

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
    /// The colour tier the terminal takes.
    pub tier: Tier,
    /// Post a notice, or ring the terminal bell, when a read finds a waiting item no notice named.
    pub bell: bool,
    /// Also post a notice for each failed run, which turns the bell on as well.
    pub bell_failed: bool,
    /// Capture the mouse, so the wheel scrolls and a click acts. On unless `--no-mouse`, a dumb
    /// terminal or a terminal that is not one turns it off.
    pub mouse: bool,
    /// The key the terminal takes to select text while the mouse is captured.
    pub select: SelectKey,
    /// The terminal is known to read an OSC 8 hyperlink pair, so a web link may carry one.
    pub links: bool,
    /// Leave the start-up background query unsent, so the screen draws from the fixed greys.
    pub no_bg_query: bool,
    /// Draw the working mark still and keep the loop on its one-second clock, for a slow link or a
    /// screen reader, where each spinner step is a redraw.
    pub no_motion: bool,
    /// Draw the Nerd Font icons. The font is never detected, so only the flag turns them on.
    pub nerd_font: bool,
    /// The theme the screen opens in.
    pub theme: ThemeName,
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
    /// The colour tier the terminal takes.
    pub tier: Tier,
    /// The mouse is captured, so help names the wheel and the click.
    pub mouse: bool,
    /// The key the terminal takes to select text while the mouse is captured.
    pub select: SelectKey,
    /// The terminal is known to read an OSC 8 hyperlink pair, so a web link may carry one.
    pub links: bool,
    /// The theme the screen opens in. A forced mono still wins over it.
    pub theme: ThemeName,
    /// What the terminal reported about its background at start.
    pub ground: Ground,
    /// The working mark stands still and the loop never ticks faster for it.
    pub no_motion: bool,
    /// The terminal has a Nerd Font, so the marks that carry an icon draw it.
    pub nerd_font: bool,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Args {
    /// Copies the drawing flags and the tier out of the parsed arguments.
    pub fn options(&self) -> Options {
        Options {
            mono: self.mono,
            ascii: self.ascii,
            tier: self.tier,
            mouse: self.mouse,
            select: self.select,
            links: self.links,
            theme: self.theme,
            ground: Ground::default(),
            no_motion: self.no_motion,
            nerd_font: self.nerd_font,
        }
    }

    /// Turns mouse capture off for a dumb terminal, which cannot report the mouse.
    pub fn with_env_mouse(mut self, term: Option<&OsStr>) -> Args {
        self.mouse = self.mouse && term != Some(OsStr::new("dumb"));
        self
    }

    /// Turns mouse capture off unless both stdout and stdin are terminals, so a piped screen or
    /// one fed by a program never writes the capture sequence.
    pub fn with_tty_mouse(mut self, stdout_is_terminal: bool, stdin_is_terminal: bool) -> Args {
        self.mouse = self.mouse && stdout_is_terminal && stdin_is_terminal;
        self
    }

    /// Takes the key the terminal named by `TERM_PROGRAM` selects text with.
    pub fn with_env_select(mut self, term_program: Option<&OsStr>) -> Args {
        self.select = select_key(term_program);
        self
    }

    /// Records whether the terminal named by `TERM_PROGRAM` reads an OSC 8 hyperlink pair.
    pub fn with_env_links(mut self, term_program: Option<&OsStr>) -> Args {
        self.links = link_terminal(term_program);
        self
    }

    /// Turns motion off when the environment asks for it, keeping a `--no-motion` already parsed.
    ///
    /// The value has to be exactly `1`, as for the background query switch.
    pub fn with_env_no_motion(mut self, value: Option<&OsStr>) -> Args {
        self.no_motion = self.no_motion || value == Some(OsStr::new("1"));
        self
    }

    /// Turns the start-up background query off when the environment asks for it.
    ///
    /// The value has to be exactly `1`, so an empty variable and a `0` both leave the query on.
    pub fn with_env_no_bg_query(mut self, value: Option<&OsStr>) -> Args {
        self.no_bg_query = value == Some(OsStr::new("1"));
        self
    }

    /// Adds mono when the environment asks for it, keeping a `--mono` already parsed.
    ///
    /// The environment can only add mono, so a flag on argv survives an empty `NO_COLOR`.
    pub fn with_env_mono(mut self, no_color: Option<&OsStr>, term: Option<&OsStr>) -> Args {
        self.mono = self.mono || env_mono(no_color, term);
        self
    }

    /// Adds mono when stdout is not a terminal, keeping a mono already set.
    ///
    /// A piped or redirected screen is read by a program or a file rather than a person, so it
    /// draws the same frames NO_COLOR draws and writes no colour.
    pub fn with_tty_mono(mut self, stdout_is_terminal: bool) -> Args {
        self.mono = self.mono || !stdout_is_terminal;
        self
    }

    /// Takes the colour tier the environment's terminal can show.
    ///
    /// The environment only reports what the terminal takes, so the tier it names replaces the
    /// default rather than adding to it.
    pub fn with_env_tier(mut self, colorterm: Option<&OsStr>, term: Option<&OsStr>) -> Args {
        self.tier = env_tier(colorterm, term);
        self
    }
}

/// The key the terminal named by `TERM_PROGRAM` takes to select text past a captured mouse:
/// Fn in macOS Terminal, Option in iTerm2 and Shift, xterm's own bypass, everywhere else.
pub fn select_key(term_program: Option<&OsStr>) -> SelectKey {
    match term_program.and_then(OsStr::to_str) {
        Some("Apple_Terminal") => SelectKey::Fn,
        Some("iTerm.app") => SelectKey::Option,
        _ => SelectKey::Shift,
    }
}

/// Whether the terminal named by `TERM_PROGRAM` reads an OSC 8 hyperlink pair.
///
/// Only the terminals known to read the pair are listed, by their exact `TERM_PROGRAM` value, so
/// a name no list holds keeps its link text plain rather than risk bytes it would draw as noise.
pub fn link_terminal(term_program: Option<&OsStr>) -> bool {
    matches!(
        term_program.and_then(OsStr::to_str),
        Some("Orca" | "iTerm.app" | "WezTerm" | "ghostty")
    )
}

/// Whether the environment asks for mono.
///
/// `NO_COLOR` asks for it when it is set to a value that is not empty, and `TERM` asks for it
/// when it is `dumb`.
pub fn env_mono(no_color: Option<&OsStr>, term: Option<&OsStr>) -> bool {
    let no_color = no_color.is_some_and(|value| !value.is_empty());
    no_color || term == Some(OsStr::new("dumb"))
}

/// The colour tier the environment's terminal can take.
///
/// `COLORTERM` names a truecolor terminal, and otherwise a `TERM` that names the 256-colour table
/// takes it. Every other terminal takes the 16 words, so the screen never draws a value the
/// terminal cannot show.
pub fn env_tier(colorterm: Option<&OsStr>, term: Option<&OsStr>) -> Tier {
    let truecolor = colorterm
        .is_some_and(|value| value == OsStr::new("truecolor") || value == OsStr::new("24bit"));
    if truecolor {
        return Tier::Rgb;
    }
    let table = term.is_some_and(|value| value.to_string_lossy().contains("256color"));
    if table {
        return Tier::C256;
    }
    Tier::C16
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
    let mut args = Args {
        mouse: true,
        ..Args::default()
    };
    let mut rest = argv.iter();
    while let Some(option) = rest.next() {
        match option.as_str() {
            "--repo" => args.repo = PathBuf::from(next_value(&mut rest, "--repo")?),
            "--skilled-tree" => {
                args.skilled_tree = PathBuf::from(next_value(&mut rest, "--skilled-tree")?)
            }
            "--mono" => args.mono = true,
            "--ascii" => args.ascii = true,
            "--no-motion" => args.no_motion = true,
            "--nerd-font" => args.nerd_font = true,
            "--bell" => args.bell = true,
            "--bell-failed" => {
                args.bell = true;
                args.bell_failed = true;
            }
            // The mouse is on by default, so `--mouse` changes nothing and stays accepted for the
            // scripts that pass it.
            "--mouse" => {}
            "--no-mouse" => args.mouse = false,
            "--theme" => {
                let value = next_value(&mut rest, "--theme")?;
                args.theme = ThemeName::parse(value).ok_or_else(|| {
                    format!("unknown theme: {value} (system, dark, light or mono)")
                })?;
            }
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

/// The offset from UTC in seconds of an instant in the machine's own time zone.
///
/// The binary installs this function on its state, so every clock the screen draws is the one the
/// operator reads. A test hands the state a fixed offset instead, because a zone read from the
/// machine would make the same test draw differently on two hosts.
pub fn local_offset(at: EpochMs) -> i64 {
    // SAFETY: `localtime_r` writes into the `tm` handed to it and returns a pointer to that same
    // struct, so the pointer is never read and the struct outlives the call. A null return means
    // the instant could not be broken down, which reads as UTC.
    unsafe {
        let seconds = at.div_euclid(1_000) as libc::time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&seconds, &mut tm).is_null() {
            return 0;
        }
        tm.tm_gmtoff
    }
}

/// Whether the start can ask the terminal for its background colour.
///
/// The query costs a wait and leaves an answer that may arrive late, so it only goes out where its
/// answer can change a frame and where silence is harmless: a screen that draws colour from the
/// terminal's own theme, at a tier that reads the page, on a terminal at both ends that can reply.
pub fn should_query(stdin_tty: bool, stdout_tty: bool, args: &Args) -> bool {
    stdin_tty
        && stdout_tty
        && !args.mono
        && !args.ascii
        && args.tier != Tier::C16
        && !args.no_bg_query
        && args.theme == ThemeName::System
}

/// How the background read ended picks the rule the key loop starts under.
///
/// A window that ended inside a reply must start the rule already open, because the reply's
/// opener was read in the window and never reaches the key loop.
fn swallow_for(end: QueryEnd) -> Swallow {
    match end {
        QueryEnd::Answered => Swallow::Off,
        QueryEnd::TimedOut => Swallow::Armed,
        QueryEnd::TimedOutInsideReply => Swallow::Open,
    }
}

/// Runs the screen and returns its exit code.
///
/// The guard restores the terminal however the loop leaves, so it outlives the terminal and
/// is dropped last.
pub fn run(args: Args) -> i32 {
    // A screen that crashed with its editor open left its draft file behind, so a start removes
    // every draft whose screen is gone. The sweep reads every name in the shared temp folder,
    // which on a busy machine holds hundreds of thousands and takes seconds to list, so it runs on
    // a thread of its own rather than hold back the first frame. Nothing waits on it: it removes
    // only the drafts of screens that are gone, never this one's, and a sweep cut short by an
    // exit is finished by the next start.
    let temp = std::env::temp_dir();
    let _ = std::thread::Builder::new()
        .name("bots-ui-sweep".to_string())
        .spawn(move || external_editor::sweep_stale_drafts(&temp));
    // A screen that may ask the terminal for its background also follows its colour-scheme
    // reports, so a switch between light and dark redraws the frame at once. A terminal that never
    // reports keeps the start-up reading.
    let wants_follow = should_query(
        std::io::stdin().is_terminal(),
        std::io::stdout().is_terminal(),
        &args,
    );
    // A colour-scheme report must never reach crossterm's reader, which would hold it and lose
    // every key after it, so a pseudo-terminal goes in front of that reader before its first read
    // and before the guard sets raw mode, which then lands on the pseudo-terminal. It goes in
    // whenever stdin is a terminal, so even a report the screen never asked for costs no key. A screen that
    // cannot put it in does not turn the reports on. It is declared before the guard, so it is
    // uninstalled after the guard has turned every mode off.
    let interposer = if std::io::stdin().is_terminal() {
        input::install().ok()
    } else {
        None
    };
    let follow = wants_follow && interposer.is_some();
    input::set_following(follow);
    // Focus reports are always asked for: they decide when a run counts as seen and when a notice
    // is worth posting, and a terminal that never sends one keeps the screen's behaviour unchanged.
    let guard = match terminal::Guard::install_reporting(
        Arc::new(terminal::CrosstermModes),
        args.mouse,
        true,
        follow,
    ) {
        Ok(guard) => guard,
        Err(error) => {
            eprintln!("bots-ui: the terminal did not open: {error}");
            return 1;
        }
    };

    // The query goes out once the guard holds the terminal, so the answer is read before the loop
    // reads a key. A terminal that answers lets the look derive its fills from the page it draws
    // on, and one that stays silent keeps the fixed greys.
    let (ground, swallow) = if follow {
        let reply = terminal::query_background(terminal::BG_WINDOW);
        let ground = Ground {
            polarity: reply.page.map(polarity_of).unwrap_or_default(),
            page: reply.page,
        };
        // An answer that misses the window reaches the loop as key presses, so the loop holds what
        // could be that answer and drops only what proves to be it.
        (ground, swallow_for(reply.end))
    } else {
        (Ground::default(), Swallow::Off)
    };
    // The copy thread starts only after the query, so the answer the query read off the real
    // terminal never reaches the pseudo-terminal. A thread that cannot start leaves the key loop
    // with no input at all, so the screen stops here rather than draw a frame that takes no key.
    if interposer.is_some() {
        if let Err(error) = input::start() {
            drop(guard);
            drop(interposer);
            eprintln!("bots-ui: the terminal did not open: {error}");
            return 1;
        }
    }

    let mut terminal = match ratatui::Terminal::new(components::pane_frame::LinkRuns::new(
        ratatui::backend::CrosstermBackend::new(std::io::stdout()),
    )) {
        Ok(terminal) => terminal,
        Err(error) => {
            drop(guard);
            eprintln!("bots-ui: the terminal did not open: {error}");
            return 1;
        }
    };

    let exit = app::run_to_exit(
        &mut terminal,
        Box::new(event::TerminalEvents::new(Box::new(event::SystemClock)).with_swallow(swallow)),
        cli::Program::production(&args.skilled_tree, &args.repo),
        Options {
            ground,
            ..args.options()
        },
        app::Bell {
            items: args.bell,
            failed: args.bell_failed,
        },
        Some(guard.bracket()),
    );

    // A hung-up terminal fails ratatui's own cursor restore, and its drop would then report the
    // failure on the same dead terminal and panic. The guard shows the cursor either way.
    if terminal.show_cursor().is_ok() {
        drop(terminal);
    } else {
        std::mem::forget(terminal);
    }
    drop(guard);
    drop(interposer);
    // The modes are off once the guard is gone, so the conversation lands in the shell's own
    // scrollback, or on the pipe stdout names, as plain lines.
    if let Some(text) = &exit.print {
        print_conversation(text, &mut std::io::stdout(), &mut std::io::stderr());
    }
    exit.code
}

/// Writes the conversation the menu's `print` asked for, or one line on `err` when it holds no
/// message, so an empty print still says why nothing came out. A reader that has gone is not an
/// error worth a panic, so the write results are dropped.
pub fn print_conversation(text: &str, out: &mut dyn Write, err: &mut dyn Write) {
    if text.is_empty() {
        let _ = writeln!(err, "bots-ui: print: the conversation holds no message");
        return;
    }
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

/// The whole binary, from argv to exit code.
pub fn main_with(argv: &[String]) -> i32 {
    main_with_env(argv, &Env::default())
}

/// The whole binary, from argv and the environment to exit code.
///
/// The environment is passed in rather than read here, so a test can name it. It can only add
/// mono, it also picks the colour tier, and both apply on the path that runs the screen alone.
/// A stdout that is not a terminal adds mono as well. `BOTS_NO_BG_QUERY=1` keeps the start-up
/// background query off.
pub fn main_with_env(argv: &[String], env: &Env) -> i32 {
    match parse_args(argv) {
        Ok(args) => {
            if args.version {
                // A reader that has already gone must not turn a version request into a panic,
                // so the write result is dropped and the exit code stays clean.
                let _ = writeln!(std::io::stdout(), "{}", version_line());
                0
            } else {
                run(args
                    .with_env_mono(env.no_color, env.term)
                    .with_tty_mono(std::io::stdout().is_terminal())
                    .with_env_tier(env.colorterm, env.term)
                    .with_env_mouse(env.term)
                    .with_tty_mouse(
                        std::io::stdout().is_terminal(),
                        std::io::stdin().is_terminal(),
                    )
                    .with_env_select(env.term_program)
                    .with_env_links(env.term_program)
                    .with_env_no_bg_query(env.no_bg_query)
                    .with_env_no_motion(env.no_motion))
            }
        }
        Err(message) => {
            eprintln!("bots-ui: {message}");
            eprintln!(
                "usage: bots-ui --repo <path> --skilled-tree <path> [--mono] [--ascii] [--bell] [--bell-failed] [--no-mouse] [--no-motion] [--nerd-font] [--theme system|dark|light|mono] | --version"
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

    /// `--no-motion` and `BOTS_NO_MOTION=1` each hold the working mark still, and any other value
    /// of the switch leaves the motion on.
    #[test]
    fn no_motion_comes_from_the_flag_or_the_switch() {
        let base = strings(&["--repo", "/r", "--skilled-tree", "/s"]);
        let mut flagged = base.clone();
        flagged.push("--no-motion".to_string());
        let parsed = parse_args(&flagged).expect("--no-motion parses");
        assert!(parsed.no_motion);
        assert!(parsed.options().no_motion);
        let plain = parse_args(&base).expect("the flags parse");
        assert!(!plain.options().no_motion);
        let switched = plain.clone().with_env_no_motion(Some(OsStr::new("1")));
        assert!(switched.options().no_motion);
        for value in ["", "0", "yes"] {
            let kept = plain.clone().with_env_no_motion(Some(OsStr::new(value)));
            assert!(!kept.no_motion, "{value:?} turned motion off");
        }
        // The switch only adds the flag, so an unset switch keeps a parsed `--no-motion`.
        assert!(parsed.with_env_no_motion(None).no_motion);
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
        assert!(style::Theme::new(&options).ascii);
    }

    /// `--nerd-font` turns the icon tier on and reaches the theme, and a screen without the flag
    /// keeps the icons off.
    #[test]
    fn nerd_font_flag_turns_the_icons_on() {
        let parsed = parse_args(&strings(&[
            "--repo",
            "/r",
            "--skilled-tree",
            "/s",
            "--nerd-font",
        ]))
        .expect("the flags parse");
        let options = parsed.options();
        assert!(options.nerd_font);
        assert!(style::Theme::new(&options).nerd_font);
        let plain = parse_args(&strings(&["--repo", "/r", "--skilled-tree", "/s"]))
            .expect("the flags parse");
        assert!(!plain.options().nerd_font);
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
        assert!(
            !ringing.bell_failed,
            "the failed kind stays off under --bell"
        );

        let failed = parse_args(&strings(&[
            "--repo",
            "/r",
            "--skilled-tree",
            "/s",
            "--bell-failed",
        ]))
        .expect("the flags parse");
        assert!(
            failed.bell && failed.bell_failed,
            "--bell-failed turns both on"
        );
    }

    /// The mouse is captured by default, `--no-mouse` turns it off, `--mouse` is still accepted
    /// and changes nothing, and the choice reaches the view's options.
    #[test]
    fn tx_26_the_mouse_is_on_by_default_and_no_mouse_turns_it_off() {
        let parse = |extra: &[&str]| {
            let mut argv = vec!["--repo", "/r", "--skilled-tree", "/s"];
            argv.extend_from_slice(extra);
            parse_args(&strings(&argv)).expect("the flags parse")
        };
        let plain = parse(&[]);
        assert!(plain.mouse);
        assert!(plain.options().mouse);
        assert!(!parse(&["--no-mouse"]).mouse);
        assert!(!parse(&["--no-mouse"]).options().mouse);
        assert!(parse(&["--mouse"]).mouse);
        assert!(!parse(&["--mouse", "--no-mouse"]).mouse);
    }

    /// A dumb terminal, a piped stdout and an input that is not a terminal never capture the
    /// mouse, whatever argv says.
    #[test]
    fn tx_26_a_dumb_piped_or_closed_terminal_never_captures_the_mouse() {
        let on = parse_args(&strings(&["--repo", "/r", "--skilled-tree", "/s"]))
            .expect("the flags parse");
        assert!(!on.clone().with_env_mouse(Some(OsStr::new("dumb"))).mouse);
        assert!(on.clone().with_env_mouse(Some(OsStr::new("xterm"))).mouse);
        assert!(on.clone().with_env_mouse(None).mouse);
        assert!(!on.clone().with_tty_mouse(false, true).mouse);
        assert!(!on.clone().with_tty_mouse(true, false).mouse);
        assert!(on.clone().with_tty_mouse(true, true).mouse);
    }

    /// The key that selects text past the captured mouse follows the terminal: Fn in macOS
    /// Terminal, Option in iTerm2 and Shift elsewhere, and it reaches the view's options.
    #[test]
    fn tx_26_the_selection_key_follows_the_terminal() {
        assert_eq!(
            select_key(Some(OsStr::new("Apple_Terminal"))),
            SelectKey::Fn
        );
        assert_eq!(select_key(Some(OsStr::new("iTerm.app"))), SelectKey::Option);
        assert_eq!(select_key(Some(OsStr::new("WezTerm"))), SelectKey::Shift);
        assert_eq!(select_key(None), SelectKey::Shift);
        let args = parse_args(&strings(&["--repo", "/r", "--skilled-tree", "/s"]))
            .expect("the flags parse")
            .with_env_select(Some(OsStr::new("iTerm.app")));
        assert_eq!(args.options().select, SelectKey::Option);
    }

    /// Only the terminals that answer an OSC 8 pair are named, so a value the list does not hold
    /// and a name written in another case both wrap no link.
    #[test]
    fn link_terminal_reads_the_allow_list() {
        for name in ["Orca", "iTerm.app", "WezTerm", "ghostty"] {
            assert!(link_terminal(Some(OsStr::new(name))), "{name} reads a link");
        }
        for name in ["Apple_Terminal", "tmux", "vscode", "iterm.app"] {
            assert!(
                !link_terminal(Some(OsStr::new(name))),
                "{name} reads no link"
            );
        }
        assert!(!link_terminal(None), "no TERM_PROGRAM reads no link");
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

    /// The environment picks the richest tier the terminal names, so a plain terminal never gets a
    /// value it cannot draw and a truecolor one keeps the palette's own channels.
    #[test]
    fn vr_01_tier_follows_colorterm_then_term() {
        for (colorterm, term, want) in [
            (Some("truecolor"), Some("xterm"), Tier::Rgb),
            (Some("24bit"), None, Tier::Rgb),
            (None, Some("xterm-256color"), Tier::C256),
            (Some("yes"), Some("screen-256color"), Tier::C256),
            (None, Some("xterm"), Tier::C16),
            (None, None, Tier::C16),
        ] {
            let colorterm = colorterm.map(OsStr::new);
            let term = term.map(OsStr::new);
            assert_eq!(env_tier(colorterm, term), want, "COLORTERM {colorterm:?}");
        }
        assert_eq!(Options::default().tier, Tier::C16);
    }

    /// A piped or redirected screen writes the frames NO_COLOR writes, so the flag alone decides
    /// mono when the stdout is a person's terminal.
    #[test]
    fn tx_23_a_stdout_that_is_not_a_terminal_adds_mono() {
        assert!(Args::default().with_tty_mono(false).mono);
        assert!(!Args::default().with_tty_mono(true).mono);
        assert!(
            Args {
                mono: true,
                ..Args::default()
            }
            .with_tty_mono(true)
            .mono
        );
    }

    /// The start-up background query costs a wait, so it goes out only where the screen can draw
    /// the answer and the terminal can give one: any single condition below is enough to skip it.
    #[test]
    fn dl_02_the_query_is_gated() {
        let args = |extra: &[&str]| {
            let mut argv = vec!["--repo", "/r", "--skilled-tree", "/s"];
            argv.extend_from_slice(extra);
            parse_args(&strings(&argv))
                .expect("the flags parse")
                .with_env_tier(None, Some(OsStr::new("xterm-256color")))
        };
        let c16 = args(&[]).with_env_tier(None, Some(OsStr::new("xterm")));
        let off = args(&[]).with_env_no_bg_query(Some(OsStr::new("1")));
        let cases = [
            (true, true, args(&[]), true),
            (false, true, args(&[]), false),
            (true, false, args(&[]), false),
            (true, true, args(&["--mono"]), false),
            (true, true, args(&["--ascii"]), false),
            (true, true, c16, false),
            (true, true, off, false),
            (true, true, args(&["--theme", "light"]), false),
            (true, true, args(&["--theme", "dark"]), false),
            (true, true, args(&["--theme", "mono"]), false),
        ];
        for (stdin_tty, stdout_tty, parsed, want) in cases {
            assert_eq!(
                should_query(stdin_tty, stdout_tty, &parsed),
                want,
                "stdin {stdin_tty} stdout {stdout_tty}: {parsed:?}"
            );
        }

        let asked = |value: &str| Args::default().with_env_no_bg_query(Some(OsStr::new(value)));
        assert!(asked("1").no_bg_query);
        assert!(!asked("0").no_bg_query);
        assert!(!Args::default().with_env_no_bg_query(None).no_bg_query);
    }

    /// Only a window that ended inside a reply starts the rule open, and each other end keeps its
    /// own rule, so a change to the map reaches a test rather than passing unseen.
    #[test]
    fn dl_02_each_window_end_picks_its_swallow() {
        assert_eq!(swallow_for(QueryEnd::Answered), Swallow::Off);
        assert_eq!(swallow_for(QueryEnd::TimedOut), Swallow::Armed);
        assert_eq!(swallow_for(QueryEnd::TimedOutInsideReply), Swallow::Open);
    }
}
