// ───────────────────────────────────────────────────────────────────
// MODULE: Frame View
// ───────────────────────────────────────────────────────────────────

//! The frame: banner, header, tabs, panes, footer and overlay.

pub mod overlay;
pub mod panes;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Clear, Padding, Paragraph};
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::components::{banner, footer_keys, rule, status_line, tab_bar, too_small};
use crate::layout::palette::{
    confirm_fit, confirm_text, confirm_view, palette_inner, palette_window, ConfirmFit,
};
use crate::state::{BotId, Size, State, Verb};
use crate::style::metrics::{MIN_COLS, MIN_ROWS, PANEL_PADDING};
use crate::theme::Theme;
use crate::Options;

// A test under `tests/` calls the band split through the view, so the path stays here.
pub use crate::layout::frame::{bands, Bands};
// The panel geometry keeps its old path, so a caller that already names it keeps resolving.
pub use crate::layout::palette::{palette_confirm_shown, palette_rect, window_start};
// A test under `tests/` names the header through the view, so the old path stays here.
pub use crate::components::header;
// A test under `tests/` names the too-small line through the view, so the old path stays here.
pub use crate::components::too_small::TOO_SMALL;
// A test under `tests/` and one in `keys.rs` name the footer key lines through the view, so the
// old path stays here.
pub use crate::components::footer_keys as footer;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the shell bands, and the overlay or the palette when one is open.
///
/// Nothing is drawn until the first resize arrives, so the frame before the loop knows its size
/// stays empty.
pub fn draw(frame: &mut Frame, state: &State, opts: &Options) {
    let area = frame.area();
    frame.render_widget(Clear, area);
    if state.size == Size::default() {
        return;
    }
    let theme = Theme::new(opts);
    if area.width < MIN_COLS || area.height < MIN_ROWS {
        too_small::draw(frame, area);
    } else {
        draw_shell(frame, area, state, &theme);
    }
    // The last pass of an ASCII frame, so no path that draws can leave a byte at or above 0x80.
    if theme.ascii {
        ascii_pass(frame, area);
    }
}

/// Draws the seven bands, the overlay, the palette and the help panel.
fn draw_shell(frame: &mut Frame, area: Rect, state: &State, theme: &Theme) {
    let b = bands(area);
    header::draw_header(frame, b.header, state, theme);
    tab_bar::draw_tabs(frame, b.tabs, state, theme);
    rule::draw(frame, b.rule, theme);
    status_line::draw_status(frame, b.status, state, theme);
    footer_keys::draw(frame, b.footer, state, theme);
    // The pane draws before the palette, so an open palette covers the body.
    panes::draw(frame, b.body, state, theme);
    banner::draw(frame, b.banner, state, theme);
    // The overlay draws after the pane, so it covers the body.
    overlay::draw(frame, b.body, state, theme);
    if state.palette.is_some() {
        draw_palette(frame, b.body, state, theme);
    }
    // The panel draws over the palette, so the keys it lists never sit under another panel.
    if state.help.is_some() {
        draw_help(frame, b.body, state, theme);
    }
}

/// Replaces every non-ASCII cell symbol in the frame area with its ASCII fallback.
///
/// A replaced symbol that covered more than one cell leaves a space in each cell to its right,
/// so the row keeps its width.
fn ascii_pass(frame: &mut Frame, area: Rect) {
    let buffer = frame.buffer_mut();
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            if buffer[(x, y)].symbol().is_ascii() {
                continue;
            }
            let symbol = buffer[(x, y)].symbol().to_string();
            let Some(fallback) = crate::theme::ascii_symbol(&symbol) else {
                continue;
            };
            let covered = UnicodeWidthStr::width(symbol.as_str()).max(1);
            buffer[(x, y)].set_symbol(fallback);
            for step in 1..covered {
                let next = x.saturating_add(u16::try_from(step).unwrap_or(u16::MAX));
                if next >= area.right() {
                    break;
                }
                buffer[(next, y)].set_symbol(" ");
            }
        }
    }
}

/// Draws the command menu panel over the body.
pub fn draw_palette(frame: &mut Frame, body: Rect, state: &State, theme: &Theme) {
    let Some(palette) = state.palette.as_ref() else {
        return;
    };
    let rect = palette_rect(body);
    // The body outside the panel draws blank, so no pane cell shows beside the panel.
    frame.render_widget(Clear, body);
    let colors = theme.colors();
    let text = Style::default().fg(colors.text);
    let entries = crate::state::palette_listed(state);
    let armed = crate::state::palette_armed(state);
    // The border carries the position, so the panel says where the selection sits without a scrollbar.
    // A list where no row is armed names the match count instead, because the position would name a row Enter ignores.
    let position = match entries.len() {
        0 => " 0 matches ".to_string(),
        matches if !armed => format!(" {matches} matches "),
        matches => format!(" {} of {} ", palette.selected + 1, matches),
    };
    let block = Block::bordered()
        .title(" Commands ")
        .title_top(Line::from(position).right_aligned())
        .padding(Padding::horizontal(PANEL_PADDING))
        .style(text);
    let inner = palette_inner(rect);
    let visible = (inner.height as usize).saturating_sub(2);
    let (start, end) = palette_window(palette.selected, palette.scroll, visible, entries.len());
    // A confirm line the panel cannot hold whole takes the whole view instead, so the command it
    // names is read in full before the next key sends it.
    if let Some(confirm) = &palette.confirm {
        if !matches!(confirm_fit(state, body), Some(ConfirmFit::Panel)) {
            draw_confirm_line(frame, body, confirm, text);
            return;
        }
    }
    frame.render_widget(block, rect);

    let mut lines = vec![
        Line::from(format!("/{}", crate::text::printable(&palette.filter))),
        Line::from(""),
    ];
    // A filter that matches nothing says so, so an empty panel never reads as a slow one.
    if entries.is_empty() && !palette.filter.is_empty() {
        lines.push(Line::styled(
            format!(
                "Nothing matches {}.",
                crate::text::printable(&palette.filter)
            ),
            text,
        ));
    }
    for (i, entry) in entries.iter().enumerate().take(end).skip(start) {
        if armed && i == palette.selected {
            // The mark sits beside the reverse video, so the selection still reads without it.
            lines.push(Line::styled(
                format!(
                    "{} {:<9}{}",
                    theme.focus_mark(),
                    entry.command.name(),
                    crate::text::printable(&entry.detail)
                ),
                text.add_modifier(Modifier::REVERSED),
            ));
        } else {
            lines.push(Line::styled(
                format!(
                    "  {:<9}{}",
                    entry.command.name(),
                    crate::text::printable(&entry.detail)
                ),
                text,
            ));
        }
    }
    // A command that acts on a bot says so before it runs, so the panel names what the next key sends.
    if let Some((verb, bot)) = &palette.confirm {
        lines.push(Line::from(""));
        for row in crate::state::wrap(&confirm_text(*verb, bot, true), usize::from(inner.width)) {
            lines.push(Line::styled(row, text));
        }
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

/// Draws the confirm line alone over the view a short panel covers, with no frame and no label.
///
/// The view is the body and the two rows under it, because a panel's own inner rows are gone at the
/// smallest sizes and the line must still be read whole before the next key sends it.
fn draw_confirm_line(frame: &mut Frame, body: Rect, confirm: &(Verb, BotId), style: Style) {
    let view = confirm_view(body);
    frame.render_widget(Clear, view);
    let (verb, bot) = confirm;
    let rows: Vec<Line> =
        crate::state::wrap(&confirm_text(*verb, bot, false), usize::from(view.width))
            .into_iter()
            .map(|row| Line::styled(row, style))
            .collect();
    frame.render_widget(Paragraph::new(rows), view);
}

/// Draws the help panel over the body, its border naming the tab and the rows it hides.
pub fn draw_help(frame: &mut Frame, body: Rect, state: &State, theme: &Theme) {
    let rect = palette_rect(body);
    // The body outside the panel draws blank, so no pane cell shows beside the panel.
    frame.render_widget(Clear, body);
    let lines = crate::state::help_lines(state);
    let visible = crate::state::help_visible(state);
    let scroll = state.help.as_ref().map_or(0, |help| help.scroll);
    let start = scroll.min(lines.len());
    let end = start.saturating_add(visible).min(lines.len());
    let above = start;
    let below = lines.len().saturating_sub(end);
    let mut block = Block::bordered()
        .title(format!(" {} ", crate::state::help_title(state)))
        .padding(Padding::horizontal(PANEL_PADDING))
        .style(Style::default().fg(theme.colors().text));
    // A hidden row is counted on the border, so the panel says what it does not draw.
    if above > 0 {
        block = block.title_top(Line::from(format!(" \u{2191}{above} ")).right_aligned());
    }
    if below > 0 {
        block = block.title_bottom(Line::from(format!(" \u{2193}{below} ")).right_aligned());
    }
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    let rows: Vec<Line> = lines[start..end]
        .iter()
        .map(|line| Line::from(crate::text::printable(line)))
        .collect();
    frame.render_widget(Paragraph::new(rows), inner);
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Palette;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    /// Draws one frame at the given size and returns each row's text.
    fn rows_with(state: &State, opts: &Options, width: u16, height: u16) -> Vec<String> {
        let mut terminal =
            Terminal::new(TestBackend::new(width, height)).expect("the test terminal opens");
        terminal
            .draw(|frame| draw(frame, state, opts))
            .expect("the frame draws");
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    /// Draws one frame with the default options and returns each row's text.
    fn rows(state: &State, width: u16, height: u16) -> Vec<String> {
        rows_with(state, &Options::default(), width, height)
    }

    /// A state that has seen one resize, so the shell draws it.
    fn sized(width: u16, height: u16) -> State {
        State {
            size: Size {
                cols: width,
                rows: height,
            },
            ..State::default()
        }
    }

    /// The first row the too-small screen draws at this width.
    fn too_small_row(width: u16) -> String {
        let mut row: String = TOO_SMALL.chars().take(usize::from(width)).collect();
        while row.chars().count() < usize::from(width) {
            row.push(' ');
        }
        row
    }

    /// Below the floor the shell draws the one line and nothing else.
    #[test]
    fn too_small_draws_the_resize_line() {
        for (width, height) in [(23, 8), (24, 7), (30, 7), (5, 3), (1, 1)] {
            let drawn = rows(&sized(width, height), width, height);
            assert_eq!(drawn[0], too_small_row(width), "at {width}x{height}");
            for row in &drawn[1..] {
                assert_eq!(row.trim_end(), "", "at {width}x{height}");
            }
        }
        for width in 1..=30 {
            for height in 1..=10 {
                let _ = rows(&sized(width, height), width, height);
            }
        }
    }

    /// A state that has seen no resize draws nothing at all.
    #[test]
    fn no_size_draws_the_empty_frame() {
        let drawn = rows(&State::default(), 80, 24);
        let blank = " ".repeat(80);
        for row in &drawn {
            assert_eq!(row, &blank);
        }
    }

    /// The rule fills its band in the glyph the theme names.
    #[test]
    fn rule_spans_the_width() {
        let state = sized(80, 24);
        assert_eq!(rows(&state, 80, 24)[2], "\u{2500}".repeat(80));
        let ascii = Options {
            mono: false,
            ascii: true,
        };
        assert_eq!(rows_with(&state, &ascii, 80, 24)[2], "-".repeat(80));
    }

    /// The panel lands on the rows the frame position names, with the selection marked.
    #[test]
    fn palette_panel_draws_at_the_frame_position() {
        let mut state = sized(80, 24);
        state.active_tab = crate::state::Tab::Routines;
        // A landed routine names the bot its verbs act on, so the filter has three commands to count.
        state.routines.rows = vec![crate::model::Routine {
            bot_id: crate::state::BotId("digest".to_string()),
            ..crate::model::Routine::default()
        }];
        state.routines_view.selected = Some(crate::state::BotId("digest".to_string()));
        state.palette = Some(Palette {
            filter: "r".to_string(),
            ..Palette::default()
        });
        let drawn = rows(&state, 80, 24);
        assert!(drawn[3].contains("\u{250c} Commands "), "{}", drawn[3]);
        assert!(drawn[3].contains(" 1 of 3 \u{2510}"), "{}", drawn[3]);
        assert!(drawn[4].contains("\u{2502} /r"), "{}", drawn[4]);
        assert!(
            drawn[6].contains("\u{2502} \u{203a} run      bots run -- digest"),
            "{}",
            drawn[6]
        );
        assert!(
            drawn[7].contains("\u{2502}   resume   bots resume -- digest"),
            "{}",
            drawn[7]
        );
        assert!(drawn[19].contains("\u{2514}"), "{}", drawn[19]);
        assert!(!drawn[2].contains('\u{250c}'), "{}", drawn[2]);
    }
}
