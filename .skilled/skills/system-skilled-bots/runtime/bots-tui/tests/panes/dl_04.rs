// ───────────────────────────────────────────────────────────────────
// MODULE: Chrome Top Bar Tests
// ───────────────────────────────────────────────────────────────────

//! The top bar row stands on the chrome fill at every width, so the strip reads as the window's
//! own chrome, and a screen whose look draws no fill keeps the row exactly as it drew before.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Color;
use ratatui::Terminal;

use super::support::*;
use bots_tui::components::tab_bar;
use bots_tui::ids::Tab;
use bots_tui::state::{Payload, State};
use bots_tui::style::look::{Ground, Polarity, Tier};
use bots_tui::Options;

/// The dark chrome fill at truecolor.
const DARK: Color = Color::Rgb(0x30, 0x30, 0x30);

/// The dark chrome fill at the 256-colour table.
const DARK_256: Color = Color::Indexed(236);

/// The light chrome fill at truecolor.
const LIGHT: Color = Color::Rgb(0xda, 0xda, 0xda);

/// Draws the shell at one size with the given options and returns its state and its buffer.
fn shell(cols: u16, rows: u16, opts: &Options) -> (State, Buffer) {
    let mut state = base(cols, rows, Tab::Activity);
    land(&mut state, Payload::Activity(activity_fixture()));
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| bots_tui::screens::draw(frame, &state, opts))
        .expect("the frame draws");
    let buffer = terminal.backend().buffer().clone();
    (state, buffer)
}

/// Every column of the top row but the span a later cut-out takes stands on the chrome pair, and
/// a mono screen keeps the row it drew before, so the strip moves no glyph in those frames.
#[test]
fn dl_04_top_bar_row_carries_the_chrome_fill() {
    for (cols, rows) in [(80u16, 24u16), (120, 40), (46, 36), (92, 12)] {
        let size = format!("{cols}x{rows}");

        let dark = Options {
            tier: Tier::Rgb,
            ..Options::default()
        };
        let (state, cells) = shell(cols, rows, &dark);
        // The active tab's chip and the quiet chips behind the other tabs draw their own fills, so
        // the strip's fill is read on every other column.
        let (start, length) = tab_bar::underline_span(&state, cols);
        let chips = tab_bar::row(&state, cols).chips;
        let skip = |x: &u16| {
            (start..start + length).contains(x)
                || chips.iter().any(|&(from, to)| (from..to).contains(x))
        };
        for x in 0..cols {
            if skip(&x) {
                continue;
            }
            let cell = &cells[(x, 0)];
            assert_eq!(cell.bg, DARK, "{size} truecolor dark col {x}");
            // A blank draws no glyph, so only the fill shows there and its foreground stays the
            // cell's own. Every cell that draws a word carries the chrome pair's ink.
            if cell.symbol() != " " {
                assert_ne!(cell.fg, Color::Reset, "{size} truecolor dark col {x}");
            }
        }

        let table = Options {
            tier: Tier::C256,
            ..Options::default()
        };
        let (_, cells) = shell(cols, rows, &table);
        for x in 0..cols {
            if skip(&x) {
                continue;
            }
            assert_eq!(cells[(x, 0)].bg, DARK_256, "{size} c256 col {x}");
        }

        let light = Options {
            tier: Tier::Rgb,
            ground: Ground {
                polarity: Polarity::Light,
                page: None,
            },
            ..Options::default()
        };
        let (_, cells) = shell(cols, rows, &light);
        for x in 0..cols {
            if skip(&x) {
                continue;
            }
            assert_eq!(cells[(x, 0)].bg, LIGHT, "{size} truecolor light col {x}");
        }

        let mono = Options {
            mono: true,
            tier: Tier::Rgb,
            ..Options::default()
        };
        let (_, cells) = shell(cols, rows, &mono);
        for x in 0..cols {
            assert_eq!(cells[(x, 0)].bg, Color::Reset, "{size} mono col {x}");
        }
    }
}
