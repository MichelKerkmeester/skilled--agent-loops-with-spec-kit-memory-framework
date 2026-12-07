// ───────────────────────────────────────────────────────────────────
// MODULE: Live Colour Scheme Tests
// ───────────────────────────────────────────────────────────────────

//! A colour-scheme report the terminal sends while the screen runs redraws the frame for that
//! side, so the frame follows a switch between light and dark at once, and a theme named at start
//! ignores it.

use super::support::*;
use bots_tui::ids::Tab;
use bots_tui::state::{Msg, State};
use bots_tui::style::look::{Ground, Polarity, ThemeName, Tier};
use bots_tui::update::update;
use bots_tui::Options;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::Terminal;

/// The drawn buffer of one state, styles and all.
fn buffer(state: &State, opts: Options) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("the test terminal opens");
    terminal
        .draw(|frame| bots_tui::screens::draw(frame, state, &opts))
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

/// A true-colour screen that opened on this ground.
fn start_on(polarity: Polarity, page: Option<(u8, u8, u8)>) -> Options {
    Options {
        tier: Tier::Rgb,
        ground: Ground { polarity, page },
        ..Options::default()
    }
}

/// A true-colour screen that opened on a dark page.
fn dark_start() -> Options {
    start_on(Polarity::Dark, Some((30, 30, 30)))
}

/// A light report draws the frame as a screen that opened light with no page reading does, and a
/// dark report after it draws the frame back on the dark page the start measured.
#[test]
fn a_scheme_report_redraws_the_frame_for_its_side() {
    let mut state = base(100, 30, Tab::Activity);
    let opened_dark = buffer(&state, dark_start());
    update(&mut state, Msg::ColorScheme { dark: false });
    let followed = buffer(&state, dark_start());
    let opened_light = buffer(
        &base(100, 30, Tab::Activity),
        start_on(Polarity::Light, None),
    );
    assert_ne!(
        followed, opened_dark,
        "the frame did not follow the light report"
    );
    assert_eq!(followed, opened_light);
    update(&mut state, Msg::ColorScheme { dark: true });
    assert_eq!(buffer(&state, dark_start()), opened_dark);
}

/// A terminal that never answered the start-up query still follows its reports, from the fixed
/// pairs of one side to the other.
#[test]
fn a_silent_start_follows_a_report_too() {
    let mut state = base(100, 30, Tab::Activity);
    let silent = start_on(Polarity::Dark, None);
    let before = buffer(&state, silent);
    update(&mut state, Msg::ColorScheme { dark: false });
    assert_ne!(buffer(&state, silent), before);
    assert_eq!(
        buffer(&state, silent),
        buffer(
            &base(100, 30, Tab::Activity),
            start_on(Polarity::Light, None)
        )
    );
}

/// A theme named at start is the operator's choice, so a report changes nothing.
#[test]
fn a_theme_named_at_start_ignores_a_scheme_report() {
    let mut state = base(100, 30, Tab::Activity);
    state.launch_theme = ThemeName::Dark;
    let opts = Options {
        theme: ThemeName::Dark,
        ..dark_start()
    };
    let before = buffer(&state, opts);
    update(&mut state, Msg::ColorScheme { dark: false });
    assert_eq!(buffer(&state, opts), before);
}
