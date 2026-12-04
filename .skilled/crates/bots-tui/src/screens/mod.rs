// ───────────────────────────────────────────────────────────────────
// MODULE: Screens
// ───────────────────────────────────────────────────────────────────

//! What stands where on the screen, and the order the frame draws in.
//! Every runtime string in a pane passes through the theme's sanitizer before it reaches a cell.

/// The activity tab's pane.
pub mod activity;
/// The body band, which picks the pane of the active tab.
pub mod body;
/// The chat tab's pane.
pub mod chat;
/// The inbox tab's pane.
pub mod inbox;
/// The routines tab's pane.
pub mod routines;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::components::detail_block::chat_detail;
use crate::components::{
    footer_keys, header, overlay_panel, panel, rule, sidebar, status_line, too_small,
};
use crate::ids::Tab;
use crate::layout::frame::{bands, split_body};
use crate::layout::overlay;
use crate::state::{ActivityKey, Size, State};
use crate::style::ascii::ascii_symbol;
use crate::style::look::Look;
use crate::style::metrics::{MIN_COLS, MIN_ROWS};
use crate::style::Theme;
use crate::Options;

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
    let mut theme = Theme::new(opts);
    // A theme picked from the list replaces the one the screen opened with, and a forced mono
    // still wins over either.
    if let Some(name) = state.theme {
        theme = theme.with_name(name);
    }
    if area.width < MIN_COLS || area.height < MIN_ROWS {
        too_small::draw(frame, area, &theme.look());
    } else {
        draw_shell(frame, area, state, &theme);
        draw_search_marks(frame, state, &theme.look());
        draw_selection(frame, state, &theme.look());
    }
    // The last pass of an ASCII frame, so no path that draws can leave a byte at or above 0x80.
    if theme.ascii {
        ascii_pass(frame, area);
    }
}

/// Patches every transcript cell that draws the transcript search's text, case aside, with the
/// selected-row role, so each match stands out in colour and in Mono alike.
fn draw_search_marks(frame: &mut Frame, state: &State, look: &Look) {
    let Some(search) = &state.transcript_search else {
        return;
    };
    if search.query.is_empty() || state.active_tab != Tab::Chat || state.viewer.is_some() {
        return;
    }
    let needle: Vec<char> = search.query.to_lowercase().chars().collect();
    let area = crate::layout::frame::body_rect(state);
    let role = look.role(|roles| roles.row_selected);
    for (y, kind) in crate::screens::chat::transcript_rows(state, look, area) {
        if kind.is_none() {
            continue;
        }
        let buffer = frame.buffer_mut();
        // Each drawn character with the first cell it takes, a wide one's second cell skipped.
        let mut cells: Vec<(u16, char, u16)> = Vec::new();
        let mut x = area.x;
        while x < area.right() {
            let symbol = buffer.cell((x, y)).map_or(" ", |cell| cell.symbol());
            let width = UnicodeWidthStr::width(symbol).max(1) as u16;
            for c in symbol.to_lowercase().chars() {
                cells.push((x, c, width));
            }
            x = x.saturating_add(width);
        }
        let mut at = 0;
        while at + needle.len() <= cells.len() {
            if cells[at..at + needle.len()]
                .iter()
                .zip(&needle)
                .all(|((_, c, _), n)| c == n)
            {
                for (column, _, width) in &cells[at..at + needle.len()] {
                    for step in 0..*width {
                        if let Some(cell) = buffer.cell_mut((column + step, y)) {
                            cell.set_style(role);
                        }
                    }
                }
                at += needle.len();
            } else {
                at += 1;
            }
        }
    }
}

/// Patches the cells the in-app selection covers with the selection role, over whatever they draw.
fn draw_selection(frame: &mut Frame, state: &State, look: &Look) {
    let Some(selection) = &state.selection else {
        return;
    };
    crate::components::selection_mark::draw(
        frame,
        selection.region,
        |column, row| selection.covers(column, row),
        look,
    );
}

/// Draws the five bands, the bots sidebar, the overlay, the palette and the help panel.
fn draw_shell(frame: &mut Frame, area: Rect, state: &State, theme: &Theme) {
    let b = bands(area);
    let look = theme.look();
    // A bar too narrow to hold its own warning hands the flag back, and the status row draws it.
    let overflow = header::draw_top_bar(frame, b.top, state, &look);
    rule::draw(frame, b.rule, state, &look);
    status_line::draw_status_row(frame, b.status, state, &look, overflow.as_deref());
    footer_keys::draw(frame, b.footer, state, &look);
    let split = split_body(b.body, state.sidebar());
    draw_sidebar(frame, split.sidebar, state, &look);
    draw_divider(frame, b.body, split.divider, &look);
    // Every pane and every panel draws into the main rectangle, so a column of bots stays whole
    // and a panel never opens across the divider. A panel that is open takes the bottom of that
    // rectangle, so the pane above it is laid out in the rows it keeps and the list it holds
    // scrolls within them.
    let (main, _) = overlay::split(split.main, state);
    // The command menu and the help panel take the bottom of that rectangle under one rule as
    // well, so the pane above them is laid out in the rows they keep too.
    let main = crate::layout::palette::pane(state, main);
    // The Chat tab's fields dock to the bottom of that rectangle under one rule as well, so the
    // transcript and the composer above them keep the rows they leave.
    let fields = chat_fields(state, &look, split.main);
    // A fields panel that would leave the pane no row docks above the Chat input instead, so the
    // input keeps its row and the panel takes the rows over the transcript.
    let mut fields_main = split.main;
    let main = match &fields {
        Some(lines) => {
            let kept = overlay::dock(main, rows_of(lines)).0;
            if kept.height == 0 && crate::layout::palette::chat_input_drawn(state) {
                fields_main = crate::layout::palette::above_input(state, main);
                main
            } else {
                kept
            }
        }
        None => main,
    };
    body::draw(frame, main, state, theme);
    let panels = crate::layout::palette::panels_main(state, split.main);
    // The overlay draws after the pane, so it covers the rows it took.
    overlay_panel::draw(frame, split.main, state, &look);
    if state.palette.is_some() {
        crate::components::palette_panel::draw_palette(frame, panels, state, &look);
    }
    // The panel draws over the palette, so the keys it lists never sit under another panel.
    if state.help.is_some() {
        crate::components::help_panel::draw_help(frame, panels, state, &look);
    }
    if state.themes.is_some() {
        crate::components::theme_list::draw_themes(frame, panels, state, &look);
    }
    if let Some(lines) = fields {
        draw_chat_fields(frame, fields_main, lines, &look);
    }
    if state.viewer.is_some() {
        draw_viewer(frame, b.body, b.footer, state, &look);
    }
}

/// Draws the transcript viewer over the whole body, the sidebar and any panel included, and its
/// keys over the footer, since no other key acts while it is open.
fn draw_viewer(frame: &mut Frame, body: Rect, footer: Rect, state: &State, look: &Look) {
    frame.render_widget(Clear, body);
    let inner = Rect::new(
        body.x.saturating_add(1),
        body.y,
        body.width.saturating_sub(2),
        body.height,
    );
    frame.render_widget(
        Paragraph::new(crate::screens::chat::viewer_body(state, look)),
        inner,
    );
    frame.render_widget(Clear, footer);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let up = look.glyph(|glyphs| glyphs.arrow_up);
    let down = look.glyph(|glyphs| glyphs.arrow_down);
    let keys = format!(
        "{up}{down} scroll {separator} PgUp/PgDn page {separator} Home End jump {separator} Esc/Ctrl+O close"
    );
    let width = usize::from(footer.width.saturating_sub(1));
    let line = Line::styled(
        crate::text::clip(&keys, width, look.glyph(|glyphs| glyphs.ellipsis)),
        look.role(|roles| roles.footer),
    );
    frame.render_widget(
        Paragraph::new(line),
        Rect::new(
            footer.x.saturating_add(1),
            footer.y,
            footer.width.saturating_sub(1),
            footer.height.min(1),
        ),
    );
}

/// The Chat tab's fields while their panel is open: the conversation, its newest reply and what it
/// holds, laid out at the panel's width, under a title in the pane title's weight.
fn chat_fields(state: &State, look: &Look, main: Rect) -> Option<Vec<Line<'static>>> {
    if !crate::state::chat_fields_open(state) {
        return None;
    }
    let width = usize::from(overlay::dock(main, 0).1.width);
    let mut lines = chat_detail(
        state,
        state.chat_view.bot.as_ref(),
        state.chat.pane_state(),
        width,
        look,
    );
    if let Some(title) = lines.first_mut() {
        title.style = look.role(|roles| roles.pane_title);
    }
    Some(lines)
}

/// The rows a panel's lines take, as the dock counts them.
fn rows_of(lines: &[Line<'static>]) -> u16 {
    u16::try_from(lines.len()).unwrap_or(u16::MAX)
}

/// Draws the Chat tab's fields docked to the bottom of the main pane under one rule.
fn draw_chat_fields(frame: &mut Frame, main: Rect, lines: Vec<Line<'static>>, look: &Look) {
    let (_, rect) = overlay::dock(main, rows_of(&lines));
    if rect.width == 0 || rect.height == 0 {
        return;
    }
    // The panel's rows are cleared across the whole pane, so nothing the pane drew in the columns
    // beside the panel's inset stands next to its lines.
    frame.render_widget(Clear, Rect::new(main.x, rect.y, main.width, rect.height));
    let mut drawn: Vec<Line<'static>> = Vec::with_capacity(lines.len() + 1);
    if overlay::rule_rows(main) > 0 {
        drawn.push(panel::rule_line(look, rect.width));
    }
    drawn.extend(lines);
    frame.render_widget(
        Paragraph::new(drawn).style(look.role(|roles| roles.detail)),
        rect,
    );
}

/// Draws the column of bots into its rectangle, marking the bot the main pane draws.
fn draw_sidebar(frame: &mut Frame, column: Option<Rect>, state: &State, look: &Look) {
    let Some(area) = column else {
        return;
    };
    // The shell's own column keeps every tile, because the design names a bot by it wherever the
    // column has the width to spend on one.
    let lines = sidebar::sidebar_lines_with_tiles(
        state,
        look,
        shown_bot(state),
        usize::from(area.width),
        usize::from(area.height),
        true,
    );
    crate::components::pane_frame::band(frame, area, &lines, look);
    frame.render_widget(Paragraph::new(lines), area);
}

/// Draws the divider down every row of the body, so the column of bots and the pane read as two
/// parts of one screen.
fn draw_divider(frame: &mut Frame, body: Rect, divider: Option<u16>, look: &Look) {
    let Some(column) = divider else {
        return;
    };
    let glyph = look.glyph(|glyphs| glyphs.divider);
    let style = look.role(|roles| roles.divider);
    let buffer = frame.buffer_mut();
    for row in 0..body.height {
        if let Some(cell) = buffer.cell_mut((column, body.y.saturating_add(row))) {
            cell.set_symbol(glyph);
            cell.set_style(style);
        }
    }
}

/// The bot the main pane draws, which the sidebar marks: the bot the selected row belongs to on a
/// list tab and the bot whose conversation the chat pane shows.
fn shown_bot(state: &State) -> Option<&str> {
    match state.active_tab {
        Tab::Activity => state.activity_view.selected.as_ref().map(|key| match key {
            ActivityKey::Run { bot_id, .. } | ActivityKey::Slot { bot_id, .. } => bot_id.as_str(),
        }),
        Tab::Inbox => {
            let id = state.inbox_view.selected.as_ref()?;
            state
                .inbox
                .rows
                .iter()
                .find(|item| &item.id == id)
                .map(|item| item.bot_id.as_str())
        }
        Tab::Routines => state
            .routines_view
            .selected
            .as_ref()
            .map(|bot| bot.0.as_str()),
        Tab::Chat => state.chat_view.bot.as_ref().map(|bot| bot.0.as_str()),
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
            let Some(fallback) = ascii_symbol(&symbol) else {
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

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::frame::TOO_SMALL;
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

    /// The rule fills its band in the glyph the theme names, heavy under the tab it shows.
    #[test]
    fn rule_spans_the_width() {
        let state = sized(80, 24);
        let light = "\u{2500}".repeat(7);
        let heavy = "\u{2501}".repeat(12);
        let rest = "\u{2500}".repeat(61);
        assert_eq!(rows(&state, 80, 24)[1], format!("{light}{heavy}{rest}"));
        let ascii = Options {
            mono: false,
            ascii: true,
            ..Options::default()
        };
        assert_eq!(
            rows_with(&state, &ascii, 80, 24)[1],
            format!("{}{}{}", "-".repeat(7), "=".repeat(12), "-".repeat(61))
        );
    }

    /// The command menu docks under one bold rule at the bottom of the pane, its title line
    /// counting its entries and the row Enter runs marked, with no box around any of it.
    #[test]
    fn palette_panel_docks_under_one_rule_at_the_bottom_of_the_pane() {
        let mut state = sized(80, 24);
        state.active_tab = crate::ids::Tab::Routines;
        state.palette = Some(Palette {
            filter: "fil".to_string(),
            ..Palette::default()
        });
        let drawn = rows(&state, 80, 24);
        // The body is rows 2 to 20, and a five-row menu plus its rule takes the last six of them.
        assert_eq!(drawn[15].trim_end(), format!(" {}", "\u{2500}".repeat(78)));
        assert!(drawn[16].starts_with(" Commands"), "{}", drawn[16]);
        assert!(drawn[16].trim_end().ends_with("1 of 1"), "{}", drawn[16]);
        assert_eq!(drawn[18].trim_end(), " /fil");
        assert_eq!(
            drawn[20].trim_end(),
            " \u{276f} filter   rows whose bot id contains <text>"
        );
        for row in &drawn[15..] {
            assert!(!row.contains('\u{250c}'), "{row}");
            assert!(!row.contains('\u{2502}'), "{row}");
        }
        assert!(!drawn[14].contains("Commands"), "{}", drawn[14]);
    }

    /// The help panel docks under one bold rule as well, so the pane above it keeps its own rows
    /// and the keys stand at the panel's first column.
    #[test]
    fn help_panel_docks_under_one_rule_at_the_bottom_of_the_pane() {
        let mut state = sized(80, 24);
        state.help = Some(crate::state::Help::default());
        let placed = crate::layout::palette::help(&state, Rect::new(0, 2, 80, 19));
        let drawn = rows(&state, 80, 24);
        let at = usize::from(placed.panel.y);
        assert_eq!(drawn[at].trim_end(), format!(" {}", "\u{2500}".repeat(78)));
        assert!(drawn[at + 1].starts_with(' '), "{}", drawn[at + 1]);
        assert!(drawn[at + 1].trim_end().len() > 1, "{}", drawn[at + 1]);
        for row in &drawn[at..] {
            assert!(!row.contains('\u{250c}'), "{row}");
            assert!(!row.contains('\u{2502}'), "{row}");
        }
    }
}
