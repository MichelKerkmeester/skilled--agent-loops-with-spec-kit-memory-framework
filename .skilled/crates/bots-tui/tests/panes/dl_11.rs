// ───────────────────────────────────────────────────────────────────
// MODULE: Linked Reply Tests
// ───────────────────────────────────────────────────────────────────

//! A reply that holds a web address writes a whole hyperlink pair into every cell the address
//! covers, so any part of the address a redraw paints still opens and closes on the page it named.
//! Taking the pairs out of every cell leaves the frame the same one drawn with no link at all, so
//! a link adds a target and never a glyph. An address of another scheme, a mono screen and an ASCII
//! screen each write no sequence, so nothing a payload holds hands the terminal a target the link
//! pass never vetted.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::Terminal;

use super::support::*;
use bots_tui::ids::{BotId, Tab};
use bots_tui::state::{Payload, State};
use bots_tui::style::look::Tier;
use bots_tui::Options;

/// The address a linked reply holds, which is the target the pair must name.
const URL: &str = "https://example.com/notes";

/// The closing sequence a terminal reads after a link's last cell, which returns it to plain text.
const CLOSE: &str = "\x1b]8;;\x1b\\";

/// The sentence a case reads its address in, with a word on each side so the link is a run inside
/// a row rather than the whole row.
fn reply(address: &str) -> String {
    format!("the notes are at {address} today")
}

/// The opening sequence a terminal reads before a link's first cell, so a case names the exact
/// bytes the address has to become.
fn opens(address: &str) -> String {
    format!("\x1b]8;;{address}\x1b\\")
}

/// The options a link case reads at: the richest tier, where every surface draws, and the
/// terminal's link bit as the case asks.
fn colour(links: bool) -> Options {
    Options {
        tier: Tier::Rgb,
        links,
        ..Options::default()
    }
}

/// The same frame on a mono screen, where the words and glyphs alone carry every meaning.
fn mono(links: bool) -> Options {
    Options {
        mono: true,
        tier: Tier::Rgb,
        links,
        ..Options::default()
    }
}

/// The same frame in ASCII, which keeps every byte the screen draws below 0x80.
fn ascii(links: bool) -> Options {
    Options {
        ascii: true,
        tier: Tier::Rgb,
        links,
        ..Options::default()
    }
}

/// Draws the whole shell at the state's own size, so a case reads the cells a terminal receives.
fn shell(state: &State, options: &Options) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(state.size.cols, state.size.rows))
        .expect("the test terminal opens");
    terminal
        .draw(|frame| bots_tui::screens::draw(frame, state, options))
        .expect("the frame draws");
    terminal.backend().buffer().clone()
}

/// The chat tab at eighty by twenty-four with the fixture's bot chosen and its transcript landed,
/// the last reply's text set to the sentence a case hands in, so the drawn rows hold that address.
fn chat_state(reply: &str) -> State {
    let mut state = base(80, 24, Tab::Chat);
    let mut transcript = chat_fixture();
    if let Some(last) = transcript.messages.last_mut() {
        last.text = reply.to_string();
    }
    state.chat_view.bot = Some(BotId(transcript.conversation_id.clone()));
    land(&mut state, Payload::Chat(transcript));
    state
}

/// The cells of a frame whose symbol holds an escape byte, in the order the terminal reads them,
/// so a case counts the sequences a frame wrote and names where they landed.
fn escaped(cells: &Buffer) -> Vec<(u16, u16)> {
    let area = cells.area;
    (area.top()..area.bottom())
        .flat_map(|y| (area.left()..area.right()).map(move |x| (x, y)))
        .filter(|&(x, y)| cells[(x, y)].symbol().contains('\x1b'))
        .collect()
}

/// One cell's symbol with every OSC 8 sequence taken out, so a case compares the glyphs a reader
/// sees rather than the bytes the terminal reads.
fn visible(symbol: &str) -> String {
    let mut out = String::new();
    let mut rest = symbol;
    loop {
        let Some(at) = rest.find("\x1b]8;") else {
            out.push_str(rest);
            return out;
        };
        out.push_str(&rest[..at]);
        let Some(len) = rest[at + 4..].find("\x1b\\") else {
            // A sequence the closing bytes never finish reads as no link at all, so it stays in
            // the cell rather than swallowing the glyphs after it.
            out.push_str(&rest[at..]);
            return out;
        };
        rest = &rest[at + 4 + len + 2..];
    }
}

/// The glyphs a frame leaves once every OSC 8 sequence is taken out, so a case compares what a
/// reader sees whatever the terminal was told to link.
fn visible_text(cells: &Buffer) -> Vec<String> {
    let area = cells.area;
    (area.top()..area.bottom())
        .map(|y| {
            (area.left()..area.right())
                .map(|x| visible(cells[(x, y)].symbol()))
                .collect()
        })
        .collect()
}

// ───────────────────────────────────────────────────────────────────
// 1. THE TESTS
// ───────────────────────────────────────────────────────────────────

/// A reply that holds a web address writes the whole hyperlink pair into every cell the address
/// covers, so any part of the address a redraw paints still opens and closes on the page the reply
/// named, and the frame shows the same glyphs with the pairs as without them.
#[test]
fn dl_11_an_http_url_carries_an_osc8_pair() {
    let state = chat_state(&reply(URL));
    // The address has to stand on a drawn row before its pairs can be read, so the frame with no
    // link proves the reply landed where a case can find it.
    let bare = visible_text(&shell(&state, &colour(false)));
    assert!(
        bare.iter().any(|row| row.contains(URL)),
        "no row of the frame with no link draws {URL:?}"
    );
    let linked = shell(&state, &colour(true));
    let written = escaped(&linked);
    let address: Vec<char> = URL.chars().collect();
    assert_eq!(
        written.len(),
        address.len(),
        "the address covers {} cell(s) holding an escape rather than {}: {:?}",
        written.len(),
        address.len(),
        written
            .iter()
            .map(|&(x, y)| linked[(x, y)].symbol())
            .collect::<Vec<_>>()
    );
    let (start, row) = written[0];
    for (index, (&(column, drawn), &expected)) in written.iter().zip(&address).enumerate() {
        assert_eq!(
            (column, drawn),
            (start + index as u16, row),
            "the address's char {index} sits at {:?} rather than at column {} of row {row}",
            (column, drawn),
            start + index as u16
        );
        let symbol = linked[(column, drawn)].symbol();
        assert!(
            symbol.starts_with(&opens(URL)),
            "the address's char {index} at {:?} draws {symbol:?} with no opening sequence",
            (column, drawn)
        );
        assert!(
            symbol.ends_with(CLOSE),
            "the address's char {index} at {:?} draws {symbol:?} with no closing sequence",
            (column, drawn)
        );
        let glyphs = visible(symbol);
        assert_eq!(
            glyphs,
            expected.to_string(),
            "the address's char {index} at {:?} shows {glyphs:?} rather than {expected:?}",
            (column, drawn)
        );
    }
    assert_eq!(
        visible_text(&linked),
        bare,
        "the pairs change the glyphs the frame draws"
    );
}

/// No target but a web address is written, and neither a mono screen nor an ASCII screen can carry
/// one, so every case here draws a whole frame with no escape byte in any cell.
#[test]
fn dl_11_other_schemes_mono_and_ascii_write_none() {
    for address in ["javascript:alert(1)", "file:///etc/passwd"] {
        let drawn = shell(&chat_state(&reply(address)), &colour(true));
        let written = escaped(&drawn);
        assert!(
            written.is_empty(),
            "{address:?} writes {} sequence cell(s) at {written:?}",
            written.len()
        );
    }
    let state = chat_state(&reply(URL));
    let screens: [(&str, Options); 3] = [
        ("a mono screen", mono(true)),
        ("an ASCII screen", ascii(true)),
        ("a frame with no link", colour(false)),
    ];
    for (screen, options) in screens {
        let drawn = shell(&state, &options);
        let written = escaped(&drawn);
        assert!(
            written.is_empty(),
            "{screen} writes {} sequence cell(s) at {written:?} for {URL:?}",
            written.len()
        );
    }
}
