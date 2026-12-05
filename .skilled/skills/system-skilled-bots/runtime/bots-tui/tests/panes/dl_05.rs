// ───────────────────────────────────────────────────────────────────
// MODULE: Active Tab Run Tests
// ───────────────────────────────────────────────────────────────────

//! The active tab's run is cut out of the chrome strip and stands on the page, so the tab reads as
//! joined to the page under it while the strip keeps its fill on the columns beside it.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Color;
use ratatui::Terminal;

use super::support::*;
use bots_tui::components::tab_bar;
use bots_tui::ids::Tab;
use bots_tui::state::{Payload, State};
use bots_tui::style::look::Tier;
use bots_tui::Options;

/// The dark chrome fill at truecolor.
const DARK: Color = Color::Rgb(0x30, 0x30, 0x30);

/// The two sizes the run is read at: the mockup frame and the portrait one.
const SIZES: [(u16, u16); 2] = [(80, 24), (46, 36)];

/// Draws the shell at one size with the given tab active and returns its state and its buffer.
fn shell(cols: u16, rows: u16, tab: Tab, opts: &Options) -> (State, Buffer) {
    let mut state = base(cols, rows, tab);
    land(&mut state, Payload::Activity(activity_fixture()));
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| bots_tui::screens::draw(frame, &state, opts))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer().clone();
    (state, buffer)
}

/// The active tab's run leaves the strip and stands on the page, so no cell of it carries the fill
/// while the columns beside it do, and a screen that draws no fill keeps every word where the
/// cut-out draws it.
#[test]
fn dl_05_active_tab_run_stands_on_the_page() {
    for (cols, rows) in SIZES {
        for tab in [Tab::Activity, Tab::Inbox, Tab::Routines, Tab::Chat] {
            let dark = Options {
                tier: Tier::Rgb,
                ..Options::default()
            };
            let (state, cells) = shell(cols, rows, tab, &dark);
            let (start, length) = tab_bar::underline_span(&state, cols);
            let end = start + length;

            for x in start..end {
                assert_eq!(
                    cells[(x, 0)].bg,
                    Color::Reset,
                    "{cols}x{rows} {tab:?} column {x} inside the cut-out carries the fill"
                );
            }
            if start > 0 {
                assert_eq!(
                    cells[(start - 1, 0)].bg,
                    DARK,
                    "{cols}x{rows} {tab:?} column {} before the cut-out carries no fill",
                    start - 1
                );
            }
            if end < cols {
                assert_eq!(
                    cells[(end, 0)].bg,
                    DARK,
                    "{cols}x{rows} {tab:?} column {end} after the cut-out carries no fill"
                );
            }

            let mono = Options {
                mono: true,
                tier: Tier::Rgb,
                ..Options::default()
            };
            let (_, plain) = shell(cols, rows, tab, &mono);
            for x in 0..cols {
                assert_eq!(
                    cells[(x, 0)].symbol(),
                    plain[(x, 0)].symbol(),
                    "{cols}x{rows} {tab:?} column {x} draws another word than the page does"
                );
            }
        }
    }
}
