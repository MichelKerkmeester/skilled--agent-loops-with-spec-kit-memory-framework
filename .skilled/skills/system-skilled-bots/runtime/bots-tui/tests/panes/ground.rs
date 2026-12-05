// ───────────────────────────────────────────────────────────────────
// MODULE: Live Background Tests
// ───────────────────────────────────────────────────────────────────

//! A background the terminal reports while the screen runs replaces the start-up reading, so the
//! frame follows a switch between light and dark, and a theme named at start ignores it.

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

/// A true-colour screen that opened on a dark page.
fn dark_start() -> Options {
    Options {
        tier: Tier::Rgb,
        ground: Ground {
            polarity: Polarity::Dark,
            page: Some((30, 30, 30)),
        },
        ..Options::default()
    }
}

/// A light page reported while the screen runs draws the frame as a screen that opened on that
/// page does, and a dark one reported after it draws it back.
#[test]
fn a_reported_background_redraws_the_frame_for_its_polarity() {
    let mut state = base(100, 30, Tab::Activity);
    let opened_dark = buffer(&state, dark_start());
    update(
        &mut state,
        Msg::Background {
            page: (250, 250, 250),
        },
    );
    let followed = buffer(&state, dark_start());
    let opened_light = buffer(
        &base(100, 30, Tab::Activity),
        Options {
            ground: Ground {
                polarity: Polarity::Light,
                page: Some((250, 250, 250)),
            },
            ..dark_start()
        },
    );
    assert_ne!(
        followed, opened_dark,
        "the frame did not follow the light page"
    );
    assert_eq!(followed, opened_light);
    update(&mut state, Msg::Background { page: (30, 30, 30) });
    assert_eq!(buffer(&state, dark_start()), opened_dark);
}

/// A theme named at start is the operator's choice, so a reported background changes nothing.
#[test]
fn a_theme_named_at_start_ignores_a_reported_background() {
    let mut state = base(100, 30, Tab::Activity);
    state.launch_theme = ThemeName::Dark;
    let opts = Options {
        theme: ThemeName::Dark,
        ..dark_start()
    };
    let before = buffer(&state, opts);
    update(
        &mut state,
        Msg::Background {
            page: (250, 250, 250),
        },
    );
    assert_eq!(state.live_page, None);
    assert_eq!(buffer(&state, opts), before);
}
