// ───────────────────────────────────────────────────────────────────
// MODULE: Frame View
// ───────────────────────────────────────────────────────────────────

//! The frame: banner, header, tabs, panes, footer and overlay.

pub mod banner;
pub mod footer;
pub mod header;
pub mod overlay;
pub mod panes;
pub mod tabs;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Padding, Paragraph};
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::state::{BotId, Size, State, Verb};
use crate::style::metrics::{
    CHROME_ROWS, MIN_COLS, MIN_ROWS, PANEL_MARGIN, PANEL_MAX_COLS, PANEL_PADDING,
};
use crate::theme::Theme;
use crate::Options;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The one line the shell draws when the terminal is below the floor.
pub const TOO_SMALL: &str = "Too small · Ctrl+D exit";

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The seven rows the shell splits the frame into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bands {
    /// The title row.
    pub header: Rect,
    /// The tab bar row.
    pub tabs: Rect,
    /// The rule under the tab bar.
    pub rule: Rect,
    /// The rows the panes draw into.
    pub body: Rect,
    /// The row a banner draws into.
    pub banner: Rect,
    /// The status row.
    pub status: Rect,
    /// The two key lines.
    pub footer: Rect,
}

/// How much of the confirm line the frame can show whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConfirmFit {
    /// The panel draws the line under its entries.
    Panel,
    /// The line takes the body and the two rows under it.
    Compact,
    /// No room shows the line whole, so the next key must not send.
    Hidden,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Splits the frame into the seven bands, with the body taking the rows the other six leave.
pub fn bands(area: Rect) -> Bands {
    let h = area.height;
    Bands {
        header: Rect::new(area.x, area.y, area.width, 1),
        tabs: Rect::new(area.x, area.y.saturating_add(1), area.width, 1),
        rule: Rect::new(area.x, area.y.saturating_add(2), area.width, 1),
        body: Rect::new(
            area.x,
            area.y.saturating_add(3),
            area.width,
            h.saturating_sub(CHROME_ROWS),
        ),
        banner: Rect::new(
            area.x,
            area.y.saturating_add(h.saturating_sub(4)),
            area.width,
            1,
        ),
        status: Rect::new(
            area.x,
            area.y.saturating_add(h.saturating_sub(3)),
            area.width,
            1,
        ),
        footer: Rect::new(
            area.x,
            area.y.saturating_add(h.saturating_sub(2)),
            area.width,
            h.min(2),
        ),
    }
}

/// The body rectangle a frame of the state's size draws into.
///
/// It goes through `bands`, so the state and the frame never disagree about where the body sits.
fn body_rect(state: &State) -> Rect {
    bands(Rect::new(0, 0, state.size.cols, state.size.rows)).body
}

/// The panel's rectangle: the body's whole height, centred across it and never wider than the body allows.
pub fn palette_rect(body: Rect) -> Rect {
    let width = body.width.saturating_sub(PANEL_MARGIN).min(PANEL_MAX_COLS);
    let x = body.x.saturating_add(body.width.saturating_sub(width) / 2);
    Rect::new(x, body.y, width, body.height)
}

/// The panel's inner rectangle: the border and its one-column padding taken off.
fn palette_inner(rect: Rect) -> Rect {
    Block::bordered()
        .padding(Padding::horizontal(PANEL_PADDING))
        .inner(rect)
}

/// The entry rows the panel draws: the first one and the one past the last.
fn palette_window(selected: usize, scroll: usize, visible: usize, len: usize) -> (usize, usize) {
    let start = window_start(selected, scroll, visible);
    (start, start.saturating_add(visible).min(len))
}

/// The first entry the panel draws, moved only as far as keeps the selection in view.
pub fn window_start(selected: usize, scroll: usize, visible: usize) -> usize {
    if visible == 0 {
        return 0;
    }
    if selected < scroll {
        selected
    } else if selected >= scroll.saturating_add(visible) {
        selected.saturating_add(1).saturating_sub(visible)
    } else {
        scroll
    }
}

/// The confirm line's text, with the panel's label when the panel draws it.
fn confirm_text(verb: Verb, bot: &BotId, labelled: bool) -> String {
    let line = format!(
        "Send bots {} -- {}? Nothing is sent before Enter or y.",
        verb.word(),
        crate::text::printable(&bot.0)
    );
    if labelled {
        format!("confirm  {line}")
    } else {
        line
    }
}

/// The view the compact confirm line draws into: the body and the two rows under it.
fn confirm_view(body: Rect) -> Rect {
    Rect::new(body.x, body.y, body.width, body.height.saturating_add(2))
}

/// How the frame can show the confirm line whole, or `None` when no confirm is set.
///
/// The panel spends two rows on the filter line and the blank row under it, one row per entry it
/// draws, one blank row and then the confirm's own rows. A line that does not fit there falls back
/// to the compact view, and a line that does not fit that either is hidden.
fn confirm_fit(state: &State, body: Rect) -> Option<ConfirmFit> {
    let palette = state.palette.as_ref()?;
    let (verb, bot) = palette.confirm.clone()?;
    let inner = palette_inner(palette_rect(body));
    let entries = crate::state::palette_listed(state);
    let visible = usize::from(inner.height).saturating_sub(2);
    let (start, end) = palette_window(palette.selected, palette.scroll, visible, entries.len());
    let shown = end.saturating_sub(start);
    let full = confirm_text(verb, &bot, true);
    let rows = crate::state::wrap(&full, usize::from(inner.width)).len();
    if usize::from(inner.height) >= 2 + shown + 1 + rows {
        return Some(ConfirmFit::Panel);
    }
    let view = confirm_view(body);
    let compact = confirm_text(verb, &bot, false);
    if crate::state::wrap(&compact, usize::from(view.width)).len() <= usize::from(view.height) {
        return Some(ConfirmFit::Compact);
    }
    Some(ConfirmFit::Hidden)
}

/// Whether the frame shows the confirm line whole, so the next key may send the verb it names.
///
/// A line the operator cannot read whole must not send, so the key handler asks this first.
pub fn palette_confirm_shown(state: &State) -> bool {
    matches!(
        confirm_fit(state, body_rect(state)),
        Some(ConfirmFit::Panel | ConfirmFit::Compact)
    )
}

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
        let line = Rect::new(area.x, area.y, area.width, area.height.min(1));
        frame.render_widget(Paragraph::new(TOO_SMALL), line);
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
    draw_header(frame, b.header, state, theme);
    draw_tabs(frame, b.tabs, state, theme);
    let rule = theme.rule().repeat(usize::from(b.rule.width));
    frame.render_widget(
        Paragraph::new(rule).style(Style::default().fg(theme.colors().dim)),
        b.rule,
    );
    footer::draw_status(frame, b.status, state, theme);
    footer::draw(frame, b.footer, state, theme);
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

/// Draws the header row, dropping the title whole when the flag cannot sit beside it.
///
/// The flag is the row's warning, so it keeps its place and the title gives way rather than
/// letting the two overwrite each other.
fn draw_header(frame: &mut Frame, area: Rect, state: &State, theme: &Theme) {
    let flag = header::flag(state);
    let fits = match flag.as_deref() {
        Some(flag) => {
            let title = header::title(state);
            UnicodeWidthStr::width(title.as_str()) + 1 + UnicodeWidthStr::width(flag)
                <= usize::from(area.width)
        }
        None => true,
    };
    if fits {
        header::draw(frame, area, state, theme);
        return;
    }
    let Some(flag) = flag else {
        return;
    };
    let colors = theme.colors();
    let color = if flag == "status failed" {
        colors.error
    } else {
        colors.stale
    };
    frame.render_widget(
        Paragraph::new(flag)
            .style(Style::default().fg(color))
            .alignment(Alignment::Right),
        area,
    );
}

/// Draws the tab bar, shortened from the left when the whole line is wider than the row.
///
/// The active tab is the one part the bar cannot lose, so the segments before it give way until
/// its bracketed label ends inside the row.
fn draw_tabs(frame: &mut Frame, area: Rect, state: &State, theme: &Theme) {
    let active = state.active_tab;
    let line = tabs::tab_line(active);
    let width = usize::from(area.width);
    if UnicodeWidthStr::width(line.as_str()) <= width {
        tabs::draw(frame, area, state, theme);
        return;
    }
    let segments = tabs::segments(active);
    let active_index = tabs::TABS
        .iter()
        .position(|(tab, _)| *tab == active)
        .unwrap_or(0);
    let start = (0..=active_index)
        .find(|start| shortened_width(&segments, *start, active_index) <= width)
        .unwrap_or(active_index);
    let text = Style::default().fg(theme.colors().text);
    let mut spans = vec![Span::styled(" ", text)];
    for (index, segment) in segments.iter().enumerate().skip(start) {
        if index > start {
            spans.push(Span::styled(" ", text));
        }
        let style = if index == active_index {
            text.add_modifier(Modifier::REVERSED)
        } else {
            text
        };
        spans.push(Span::styled(segment.clone(), style));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// The display width of a shortened bar: the leading space, the kept segments and their joins.
fn shortened_width(segments: &[String], start: usize, active: usize) -> usize {
    let kept: usize = segments[start..=active]
        .iter()
        .map(|segment| UnicodeWidthStr::width(segment.as_str()))
        .sum();
    1 + kept + active.saturating_sub(start)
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
// 5. TESTS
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

    /// The seven bands sit on the rows the shell names, and the body takes what is left.
    #[test]
    fn bands_split_the_seven_rows() {
        let b = bands(Rect::new(0, 0, 80, 24));
        assert_eq!(b.header, Rect::new(0, 0, 80, 1));
        assert_eq!(b.tabs, Rect::new(0, 1, 80, 1));
        assert_eq!(b.rule, Rect::new(0, 2, 80, 1));
        assert_eq!(b.body, Rect::new(0, 3, 80, 17));
        assert_eq!(b.banner, Rect::new(0, 20, 80, 1));
        assert_eq!(b.status, Rect::new(0, 21, 80, 1));
        assert_eq!(b.footer, Rect::new(0, 22, 80, 2));

        let b = bands(Rect::new(0, 0, 120, 40));
        assert_eq!(b.body, Rect::new(0, 3, 120, 33));
        assert_eq!(b.banner, Rect::new(0, 36, 120, 1));
        assert_eq!(b.status, Rect::new(0, 37, 120, 1));
        assert_eq!(b.footer, Rect::new(0, 38, 120, 2));
    }

    /// Every small frame splits without an underflow, down to a zero-sized one.
    #[test]
    fn bands_never_underflow() {
        for width in 0..=30 {
            for height in 0..=10 {
                let b = bands(Rect::new(0, 0, width, height));
                assert_eq!(b.header.width, width);
                assert_eq!(b.footer.width, width);
            }
        }
    }

    /// The panel is centred across the body, as tall as the body and capped at a hundred columns.
    #[test]
    fn palette_rect_matches_the_frame() {
        assert_eq!(
            palette_rect(Rect::new(0, 3, 80, 17)),
            Rect::new(1, 3, 78, 17)
        );
        assert_eq!(
            palette_rect(Rect::new(0, 3, 120, 33)),
            Rect::new(10, 3, 100, 33)
        );
        assert_eq!(palette_rect(Rect::new(0, 3, 80, 3)).height, 3);
    }

    /// The window moves only when the selection would leave it.
    #[test]
    fn window_start_keeps_the_selection_visible() {
        assert_eq!(window_start(0, 0, 4), 0);
        assert_eq!(window_start(5, 0, 4), 2);
        assert_eq!(window_start(1, 3, 4), 1);
        assert_eq!(window_start(3, 0, 4), 0);
        assert_eq!(window_start(7, 1, 0), 0);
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
