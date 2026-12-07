// ───────────────────────────────────────────────────────────────────
// MODULE: Conversation Fixture Tests
// ───────────────────────────────────────────────────────────────────

//! The six seeded conversations under `tests/fixtures/conversations/`, each landed on the chat
//! tab and drawn, so a frame shows what a long, realistic transcript draws today.
//!
//! Each test pins the lines a reader would check by eye: the caption's message count, the turns
//! that must survive whole, and the markers a renderer must strip. Block quotes, tables, rules and
//! task items draw as structure rather than as the characters that typed them. A link draws its
//! text and then its target, so the reader can read and open both.

mod common;
#[path = "chat/support.rs"]
mod support;

use std::sync::{Arc, Mutex};

use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui::{Terminal, TerminalOptions, Viewport};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use bots_tui::ids::Surface;
use bots_tui::keys::Key;
use bots_tui::model::Transcript;
use bots_tui::screens;
use bots_tui::state::{Msg, Payload, State};
use bots_tui::update::update;
use bots_tui::Options;

/// A size tall enough that every turn of the longest reply fits on screen at once.
const TALL: (u16, u16) = (140, 400);

/// The desktop size the published chat frames are drawn at.
const DESKTOP: (u16, u16) = (140, 40);

/// One conversation fixture, parsed from the bytes `bots chat --transcript --json` prints.
fn conversation(name: &str) -> Transcript {
    let path = format!(
        "{}/tests/fixtures/conversations/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("{path} did not read: {error}"),
    };
    match serde_json::from_str(&text) {
        Ok(transcript) => transcript,
        Err(error) => panic!("{path} did not parse: {error}"),
    }
}

/// A chat state at one size with one conversation fixture landed on the chat surface.
fn state_with(name: &str, (cols, rows): (u16, u16)) -> State {
    let mut state = support::base(cols, rows);
    support::land(&mut state, Surface::Chat, Payload::Chat(conversation(name)));
    state
}

/// The drawn frame of one fixture at one size, one string per row.
fn frame(name: &str, size: (u16, u16)) -> Vec<String> {
    let state = state_with(name, size);
    support::draw_frame(&state, size.0, size.1)
}

/// The rows that hold a text, so a failure names what the frame drew instead.
fn rows_with<'a>(rows: &'a [String], text: &str) -> Vec<&'a String> {
    rows.iter().filter(|row| row.contains(text)).collect()
}

/// Asserts the frame holds a text on at least one row.
fn assert_drawn(rows: &[String], text: &str) {
    assert!(
        !rows_with(rows, text).is_empty(),
        "the frame never drew {text:?}:\n{}",
        rows.join("\n")
    );
}

/// Asserts the frame holds a text on no row.
fn assert_absent(rows: &[String], text: &str) {
    let found = rows_with(rows, text);
    assert!(found.is_empty(), "the frame drew {text:?} on {found:?}");
}

#[test]
fn markdown_every_block_strips_inline_marks_and_draws_lists_and_code() {
    let rows = frame("markdown-every-block.json", TALL);
    assert_drawn(&rows, "· 6 messages");
    // Headings lose their hashes, inline marks lose their delimiters.
    assert_drawn(&rows, "● Sprint 47 Digest");
    assert_absent(&rows, "# Sprint 47");
    assert_drawn(
        &rows,
        "The release pipeline stayed green all week, and the flaky auth suite",
    );
    assert_absent(&rows, "**release pipeline**");
    assert_drawn(&rows, "pinned vite@5.4.2 in the lockfile");
    // Nested bullets, a numbered list and a task list each keep their own marker.
    assert_drawn(
        &rows,
        "◦ Shadow traffic mirrors real jobs with no side effects",
    );
    assert_drawn(
        &rows,
        "  ◦ Compare queue depth against the legacy worker every hour",
    );
    assert_drawn(
        &rows,
        "1. Watch the shadow-diff dashboard during peak hours",
    );
    // A fenced block draws its body and none of its fences.
    assert_drawn(
        &rows,
        "node scripts/queue/drain.js --tenant canary --dry-run",
    );
    assert_absent(&rows, "```");
}

/// A block quote draws behind a bar with no `>`, a table aligns its columns with its header
/// above a rule and no pipe, and a thematic break draws as a rule across the text.
#[test]
fn markdown_quotes_tables_and_rules_draw_as_structure() {
    let rows = frame("markdown-every-block.json", TALL);
    assert_drawn(
        &rows,
        "\u{258e} Retro theme of the sprint: fewer handoffs, smaller diffs.",
    );
    assert_absent(&rows, "> Retro theme");
    assert_drawn(&rows, "Percentile  Legacy worker  Queue v2");
    assert_drawn(&rows, &"\u{2500}".repeat(35));
    assert_drawn(&rows, "p50         120 ms         96 ms");
    assert_drawn(&rows, "p99         980 ms         890 ms");
    assert_absent(&rows, "| --- |");
    assert_absent(&rows, "| p99 |");
    let literal = rows
        .iter()
        .filter(|row| {
            let row = row.trim_end().trim_end_matches('\u{2502}').trim_end();
            row.ends_with("\u{2502}   ---")
        })
        .count();
    assert_eq!(literal, 0, "the rule still draws as a literal ---");
}

/// A task item draws its state as a mark in place of the brackets: a done glyph for a checked
/// item and the idle mark for an open one.
#[test]
fn markdown_task_items_draw_a_mark_for_their_state() {
    let rows = frame("markdown-every-block.json", TALL);
    assert_drawn(&rows, "\u{2713} Shadow mode enabled in staging");
    assert_drawn(&rows, "\u{25cb} Production canary tenants selected");
    assert_absent(&rows, "[x]");
    assert_absent(&rows, "[ ]");
}

#[test]
fn markdown_link_draws_its_text_then_its_target() {
    let rows = frame("markdown-every-block.json", TALL);
    assert_drawn(&rows, "team handbook (https://example.com/docs)");
    assert_absent(&rows, "[team handbook]");
    assert_absent(&rows, "](https://");
}

#[test]
fn code_languages_draw_every_block_body_without_fences_or_tags() {
    let rows = frame("code-languages.json", TALL);
    assert_drawn(&rows, "· 12 messages");
    assert_drawn(
        &rows,
        "pub(crate) fn backoff_delay(attempt: u32) -> Duration {",
    );
    assert_drawn(&rows, "def backoff_delay(attempt: int, base_ms: int = 250");
    assert_drawn(&rows, "export function isWebhookEvent(value: unknown)");
    assert_drawn(&rows, "  base_delay_ms: 250");
    assert_drawn(&rows, "ERROR ingest::worker giving up after 5 attempts");
    assert_drawn(
        &rows,
        "+        self.max_attempts = cfg.retry.max_attempts.max(1);",
    );
    assert_absent(&rows, "```");
    for tag in [
        "```rust",
        "```python",
        "```typescript",
        "```yaml",
        "```diff",
    ] {
        assert_absent(&rows, tag);
    }
    // The command line over 120 characters wraps at the pane edge rather than running past it.
    let start = rows_with(
        &rows,
        "curl -sS -X POST 'https://ingest.internal.example.com",
    );
    assert_eq!(start.len(), 1, "the long command line starts on one row");
    assert_drawn(
        &rows,
        "'content-type: application/json' --data @payload.json",
    );
}

#[test]
fn long_wrapped_follows_the_tail_at_the_desktop_size() {
    let rows = frame("long-wrapped.json", DESKTOP);
    assert_drawn(&rows, "· 40 messages");
    assert_drawn(&rows, "Locked. Final checklist lands at 08:00");
    assert_absent(&rows, "Release week for 2.14.0 starts today");
}

#[test]
fn long_wrapped_wraps_every_long_paragraph_inside_the_pane() {
    let rows = frame("long-wrapped.json", TALL);
    assert_drawn(&rows, "Release week for 2.14.0 starts today");
    assert_drawn(&rows, "Locked. Final checklist lands at 08:00");
    // Both paragraphs run past the pane edge, so the words after the break must land on the
    // row under the paragraph's first row. A renderer that cut the row instead would lose them.
    for (first, carried) in [
        (
            "▎ Morning. Release week for 2.14.0 starts today",
            "queue, docs, and everything still blocking sign-off.",
        ),
        (
            "● Here is the Monday picture. Release candidate 2.14.0-rc3",
            "full regression suite now, with the smoke tier already green.",
        ),
    ] {
        let at = match rows.iter().position(|row| row.contains(first)) {
            Some(at) => at,
            None => panic!("the frame never drew {first:?}"),
        };
        assert!(
            !rows[at].contains(carried),
            "{carried:?} should not fit on the first row: {}",
            rows[at]
        );
        assert!(
            rows.get(at + 1).is_some_and(|next| next.contains(carried)),
            "{carried:?} should wrap onto the row under {first:?}, got {:?}",
            rows.get(at + 1)
        );
    }
}

#[test]
fn cjk_and_emoji_draw_wide_text_and_the_turns_after_it() {
    let rows = frame("cjk-and-emoji.json", TALL);
    assert_drawn(&rows, "· 8 messages");
    // A wide character takes two cells and the second cell reads as a space in a row string,
    // so the wide-text checks compare the row with its spaces taken out.
    let packed: Vec<String> = rows.iter().map(|row| row.replace(' ', "")).collect();
    assert_drawn(&packed, "おはようございます");
    assert_drawn(&packed, "어제머지된PR은세개였고");
    assert_drawn(&packed, "好的，先把仪表盘的渲染问题定位出来");
    // The fixture writes the accent as a combining mark, and the frame keeps it on its letter.
    assert_drawn(&packed, "cafe\u{301}");
    assert_drawn(&packed, "ممتاز،");
    assert_drawn(&packed, "exportfunctionnormalizePageSize");
    // The last turn, after every wide line, still lands whole.
    assert_drawn(&packed, "両方とも二言語で書きます");
    assert_drawn(&packed, "16時までにマージできます");
}

#[test]
fn failed_turn_marks_the_failure_the_park_and_the_redaction() {
    let rows = frame("failed-turn.json", TALL);
    assert_drawn(&rows, "· 12 messages");
    assert_drawn(&rows, "✗ failed: executor exited 1");
    assert_drawn(
        &rows,
        "● needs you: Deploy to staging now? (item 20261130T101500Z-1a2b3c4d)",
    );
    assert_drawn(&rows, "● Retry succeeded.");
    assert_drawn(&rows, "[redacted:");
    assert_drawn(&rows, "deploy-token]");
    let resent = rows_with(
        &rows,
        "▎ good. now deploy the payments service to staging so I can demo the refund flow",
    );
    assert_eq!(resent.len(), 2, "the failed line and its resend both draw");
}

#[test]
fn empty_reply_draws_a_placeholder_for_both_blank_replies() {
    let rows = frame("empty-reply.json", TALL);
    assert_drawn(&rows, "· 6 messages");
    let placeholders = rows_with(&rows, "● (empty reply)");
    assert_eq!(
        placeholders.len(),
        2,
        "the empty reply and the whitespace-only reply each draw one placeholder"
    );
    assert_drawn(&rows, "▎ any flaky tests left in the last CI run?");
}

// ───────────────────────────────────────────────────────────────────
// THE FRAME TWO DRAWS WRITE, REPLAYED INTO A TERMINAL
// ───────────────────────────────────────────────────────────────────

/// The size the keycap row was measured at, wide enough that the reply that holds the keycaps
/// sits inside the pane and the transcript runs past it.
const MEASURED: (u16, u16) = (100, 50);

/// A writer that keeps every byte a frame writes, so a test can replay the stream.
struct Sink(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Sink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .expect("the sink lock is not poisoned")
            .extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The bytes two frames write: the fixture's transcript as it stands, then one PgUp up.
///
/// Both frames go through the terminal's own diff and the crossterm backend, so the second
/// stream is the incremental write a scrolled screen sends, not a fresh frame.
fn scrolled_bytes(state: &mut State, (cols, rows): (u16, u16)) -> Vec<u8> {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    // A fixed viewport names its area, so the backend never asks a real terminal how big it is.
    let mut terminal = Terminal::with_options(
        CrosstermBackend::new(Sink(Arc::clone(&bytes))),
        TerminalOptions {
            viewport: Viewport::Fixed(Rect::new(0, 0, cols, rows)),
        },
    )
    .expect("the test terminal opens");
    terminal
        .draw(|frame| screens::draw(frame, state, &Options::default()))
        .expect("the first frame draws");
    update(state, Msg::Key(Key::PageUp));
    terminal
        .draw(|frame| screens::draw(frame, state, &Options::default()))
        .expect("the scrolled frame draws");
    let written = bytes.lock().expect("the sink lock is not poisoned").clone();
    written
}

/// A printed run split into the glyphs a terminal shows, each with the width it takes.
///
/// A variation selector, a combining mark and a zero-width joiner carry no column of their own,
/// so each joins the glyph before it and the joined glyph takes the width the whole run of them
/// shows in.
fn glyphs(run: &str) -> Vec<(String, usize)> {
    let mut glyphs: Vec<(String, usize)> = Vec::new();
    for c in run.chars() {
        let joins = match glyphs.last() {
            Some((last, _)) => last.ends_with('\u{200d}') || UnicodeWidthChar::width(c) == Some(0),
            None => false,
        };
        match glyphs.last_mut() {
            Some((last, width)) if joins => {
                last.push(c);
                *width = UnicodeWidthStr::width(last.as_str()).max(1);
            }
            _ => glyphs.push((
                c.to_string(),
                UnicodeWidthChar::width(c).unwrap_or(0).max(1),
            )),
        }
    }
    glyphs
}

/// The text one frame row shows, the blank cell under a wide glyph contributing nothing.
///
/// Every covered cell in a drawn row holds one space, so the columns a glyph takes are dropped
/// by one per column the glyph covers.
fn shown_row(row: &str) -> String {
    let mut shown = String::new();
    let mut covered = 0;
    for (glyph, width) in glyphs(row) {
        if covered > 0 {
            covered -= 1;
            continue;
        }
        shown.push_str(&glyph);
        covered = width.saturating_sub(1);
    }
    shown
}

/// A terminal grid as a frame's bytes leave it: a cursor the writes move, and every glyph printed
/// at that cursor taking the columns it shows in.
struct Screen {
    cols: usize,
    cells: Vec<Vec<Option<String>>>,
    x: usize,
    y: usize,
}

impl Screen {
    /// A grid of untouched cells at one size.
    fn new((cols, rows): (u16, u16)) -> Self {
        Self {
            cols: usize::from(cols),
            cells: vec![vec![None; usize::from(cols)]; usize::from(rows)],
            x: 0,
            y: 0,
        }
    }

    /// Takes one stream of bytes the way a terminal takes it: a cursor move lands the cursor,
    /// and a printed glyph starts at the cursor and leaves it on the column after its last.
    ///
    /// Every escape sequence whose last byte is not `H` sets a colour or an attribute, so it
    /// moves nothing.
    fn replay(&mut self, bytes: &[u8]) {
        let chars: Vec<char> = String::from_utf8_lossy(bytes).chars().collect();
        let mut at = 0;
        while at < chars.len() {
            if chars[at] == '\u{1b}' && chars.get(at + 1) == Some(&'[') {
                let mut end = at + 2;
                while end < chars.len() && !('\u{40}'..='\u{7e}').contains(&chars[end]) {
                    end += 1;
                }
                if chars.get(end) == Some(&'H') {
                    let params: String = chars[at + 2..end].iter().collect();
                    let mut parts = params.split(';');
                    let row = parts.next().and_then(|value| value.parse().ok());
                    let col = parts.next().and_then(|value| value.parse().ok());
                    self.y = usize::from(row.unwrap_or(1u16).saturating_sub(1));
                    self.x = usize::from(col.unwrap_or(1u16).saturating_sub(1));
                }
                at = end + 1;
                continue;
            }
            let mut end = at;
            while end < chars.len() && chars[end] != '\u{1b}' {
                end += 1;
            }
            let run: String = chars[at..end].iter().collect();
            for (glyph, width) in glyphs(&run) {
                self.print(&glyph, width);
            }
            at = end;
        }
    }

    /// Prints one glyph at the cursor and leaves the cursor on the column after it.
    fn print(&mut self, glyph: &str, width: usize) {
        if self.y >= self.cells.len() || self.x >= self.cols {
            return;
        }
        let row = &mut self.cells[self.y];
        // A glyph printed over a wide glyph's own first column leaves that glyph with no second
        // column, so the column it covered shows blank.
        let start = self.x;
        if let Some(drawing) = row[start].clone() {
            for step in 1..UnicodeWidthStr::width(drawing.as_str()).max(1) {
                if start + step < self.cols {
                    row[start + step] = Some(" ".to_string());
                }
            }
        }
        // A glyph printed over another one's covered column leaves that one with no first
        // column either.
        if row[start].as_deref() == Some("") && start > 0 {
            row[start - 1] = Some(" ".to_string());
        }
        let mut last = start;
        for step in 0..width {
            let column = start + step;
            if column >= self.cols {
                break;
            }
            row[column] = Some(if step == 0 {
                glyph.to_string()
            } else {
                String::new()
            });
            last = column;
        }
        self.x = last + 1;
    }

    /// The text one row shows, the columns a wide glyph covers contributing nothing.
    fn row(&self, row: usize) -> String {
        let Some(cells) = self.cells.get(row) else {
            return String::new();
        };
        cells
            .iter()
            .map(|cell| match cell {
                Some(symbol) => symbol.as_str(),
                None => " ",
            })
            .collect()
    }
}

/// A keycap row keeps every character after it when a scroll writes the frame as a diff over the
/// frame before it.
///
/// The fixture's reply reads `1️⃣ リリース候補…` on one row. A diff that writes the keycap's
/// covered column as a blank leaves the terminal's cursor one column behind where the cell list
/// says it is, so the write that follows lands on the character after the space and takes it.
#[test]
fn a_keycap_row_keeps_every_character_after_a_scroll() {
    let mut state = state_with("cjk-and-emoji.json", MEASURED);
    let bytes = scrolled_bytes(&mut state, MEASURED);
    let mut screen = Screen::new(MEASURED);
    screen.replay(&bytes);
    let drawn = support::draw_frame(&state, MEASURED.0, MEASURED.1);
    let row = drawn
        .iter()
        .position(|row| row.replace(' ', "").contains("朝会のメモは三件です"))
        .expect("the scrolled frame draws the reply that holds the keycaps");
    assert_eq!(
        screen.row(row),
        shown_row(&drawn[row]),
        "the scrolled write lost a character from row {row}"
    );
    assert!(
        screen
            .row(row)
            .contains("1️⃣ リリース候補の切り出し、2️⃣ ダッシュボードの描画崩れ、3️⃣"),
        "row {row} drew {:?}",
        screen.row(row)
    );
}
