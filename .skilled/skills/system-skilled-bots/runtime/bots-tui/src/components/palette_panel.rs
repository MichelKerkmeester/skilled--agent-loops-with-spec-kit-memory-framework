// ───────────────────────────────────────────────────────────────────
// MODULE: Palette Panel
// ───────────────────────────────────────────────────────────────────

//! The command menu: the bold rule it docks under, its title line with the position of its
//! selection, the filter line, its entries and the confirm line under them.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::components::{palette_confirm, panel};
use crate::layout::overlay::rule_rows;
use crate::layout::palette::menu;
use crate::state::{MenuEntry, State};
use crate::style::look::{Look, Surface};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Draws the command menu at the bottom of the main pane, as tall as its own content.
pub fn draw_palette(frame: &mut Frame, body: Rect, state: &State, look: &Look) {
    let Some(palette) = state.palette.as_ref() else {
        return;
    };
    let placed = menu(state, body);
    let rect = placed.panel;
    if rect.width == 0 || rect.height == 0 {
        return;
    }
    let entries = crate::state::palette_listed(state);
    // The panel covers the pane rows it took, so nothing the pane drew under it shows through the
    // blank rows that space its parts.
    frame.render_widget(Clear, rect);
    // The panel reads as a sheet raised over the page, with its rule as the edge the sheet stands
    // under, so the rule keeps the page's look and every row below it is raised.
    let rule = rule_rows(body);
    let (rows, raised) = panel::raise(frame, rect, rule, look);
    if rule > 0 {
        frame.render_widget(
            Paragraph::new(panel::rule_line(look, rect.width)),
            Rect { height: 1, ..rect },
        );
    }
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(usize::from(rows.height));
    lines.push(title_line(
        &raised,
        &entries,
        palette.selected,
        usize::from(rect.width),
    ));
    lines.push(Line::default());
    lines.push(Line::styled(
        format!("/{}", crate::text::printable(&palette.filter)),
        raised.role(|roles| roles.row),
    ));
    lines.push(Line::default());
    // A filter that matches nothing says so, so an empty panel never reads as a slow one.
    if entries.is_empty() && !palette.filter.is_empty() {
        lines.push(Line::styled(
            format!(
                "Nothing matches {}.",
                crate::text::printable(&palette.filter)
            ),
            raised.role(|roles| roles.row),
        ));
    }
    // A row no match armed is a row Enter ignores, so the mark waits for the key that arms one.
    let armed = crate::state::palette_armed(state);
    // A key's label can be longer than the sheet's name column, so the column grows to the longest
    // name plus one blank and every detail still starts in the same one.
    let columns = entries
        .iter()
        .map(|entry| UnicodeWidthStr::width(entry.command.name()) + 1)
        .max()
        .unwrap_or(0)
        .max(look.spacing().palette_name);
    // The command word the operator is typing, the part of the filter before its first space.
    let needle = palette.filter.split(' ').next().unwrap_or("");
    for (at, entry) in entries.iter().enumerate() {
        if at < placed.window.0 || at >= placed.window.1 {
            continue;
        }
        let marked = armed && at == palette.selected;
        let entry_look = match marked {
            true => raised.on(Surface::Selection),
            false => raised,
        };
        lines.push(entry_line(&entry_look, entry, marked, columns, needle));
    }
    if placed.confirm {
        if let Some(confirm) = palette.confirm.as_ref() {
            lines.push(Line::default());
            lines.extend(palette_confirm::lines(
                confirm,
                &crate::state::bot_name_with_id(state, &confirm.1 .0),
                usize::from(rect.width),
                raised.role(|roles| roles.row),
            ));
        }
    }
    // The armed entry is built on the selection surface so its inks are chosen against the band,
    // and the band runs across the panel's whole width.
    crate::components::pane_frame::band(frame, rows, &lines, look);
    frame.render_widget(Paragraph::new(lines), rows);
}

/// The menu's title line: its name at the panel's first column and the position of its selection
/// at the panel's last, so the count reads on the line that names the list it counts.
fn title_line(look: &Look, entries: &[MenuEntry], selected: usize, width: usize) -> Line<'static> {
    let name = "Commands";
    // An empty list names the position zero, because no entry is the one Enter would run.
    let at = match entries.is_empty() {
        true => 0,
        false => selected.min(entries.len().saturating_sub(1)) + 1,
    };
    let count = format!("{at} of {}", entries.len());
    let gap = width.saturating_sub(name.len().saturating_add(count.len()));
    Line::from(vec![
        Span::styled(name, strong(look)),
        Span::raw(" ".repeat(gap)),
        Span::styled(count, look.role(|roles| roles.row_meta)),
    ])
}

/// One entry: the mark the selected row opens with, its verb padded to the sheet's column so every
/// command starts in the same one, and the command the verb runs, muted.
fn entry_line(
    look: &Look,
    entry: &MenuEntry,
    marked: bool,
    columns: usize,
    needle: &str,
) -> Line<'static> {
    let name = entry.command.name();
    let mark = match marked {
        true => Span::styled(
            format!("{} ", look.glyph(|glyphs| glyphs.focus_mark)),
            strong(look),
        ),
        false => Span::raw("  "),
    };
    let row = look.role(|roles| roles.row);
    let mut spans = vec![mark];
    // The letters the filter matched draw in the menu's bold, so the operator sees why the entry
    // is listed, each initial on its own for an abbreviation. Ascii and mono keep the weight,
    // since it is a modifier and not a colour.
    let matched = matched_letters(name, needle);
    let mut run = String::new();
    let mut bold = false;
    for (at, c) in name.chars().enumerate() {
        let here = matched.contains(&at);
        if here != bold && !run.is_empty() {
            let style = if bold { strong(look) } else { row };
            spans.push(Span::styled(std::mem::take(&mut run), style));
        }
        bold = here;
        run.push(c);
    }
    if !run.is_empty() {
        spans.push(Span::styled(run, if bold { strong(look) } else { row }));
    }
    let pad = columns.saturating_sub(UnicodeWidthStr::width(name));
    spans.push(Span::styled(" ".repeat(pad), row));
    spans.push(Span::styled(
        crate::text::printable(&entry.detail),
        look.role(|roles| roles.row_meta),
    ));
    Line::from(spans)
}

/// The character positions of a name the needle matches, case-blind: one run at the start of a
/// word where one matches, as the menu ranks it, else one run at the first place it lands inside
/// a word, and only where no run matches, the initials of the name's words that spell it.
fn matched_letters(name: &str, needle: &str) -> Vec<usize> {
    let chars: Vec<char> = name.chars().collect();
    match match_span(&chars, needle) {
        Some((from, to)) => (from..to).collect(),
        None => crate::state::initials_at(name, needle).unwrap_or_default(),
    }
}

/// The one run of a name's characters the needle matches, case-blind: at the start of a word
/// where one matches, and else at the first place it lands inside a word.
fn match_span(name: &[char], needle: &str) -> Option<(usize, usize)> {
    let needle: Vec<char> = needle.chars().collect();
    if needle.is_empty() || needle.len() > name.len() {
        return None;
    }
    let same = |at: usize| {
        needle
            .iter()
            .enumerate()
            .all(|(k, n)| name[at + k].to_lowercase().eq(n.to_lowercase()))
    };
    let starts = 0..=name.len() - needle.len();
    let at = starts
        .clone()
        .find(|&at| (at == 0 || name[at - 1] == ' ') && same(at))
        .or_else(|| starts.clone().find(|&at| same(at)))?;
    Some((at, at + needle.len()))
}

/// The menu's one bold weight: the row role with the weight the sheet adds to a row a key acts on.
fn strong(look: &Look) -> Style {
    look.role(|roles| roles.row)
        .patch(look.role(|roles| roles.row_selected))
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::state::{Palette, Size};
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    /// The look a frame is drawn with.
    fn look() -> Look {
        Look::new(&SHEET, Tier::C16, false, false)
    }

    /// A state at the given size with the command menu open on the given filter.
    fn state_with(filter: &str, width: u16, height: u16) -> State {
        State {
            size: Size {
                cols: width,
                rows: height,
            },
            palette: Some(Palette {
                filter: filter.to_string(),
                ..Palette::default()
            }),
            ..State::default()
        }
    }

    /// Draws the menu into the whole frame and returns each row's text.
    ///
    /// The body the panel docks to is the frame's own area, because nothing above it moves the
    /// rows a docked panel takes.
    fn drawn(state: &State, width: u16, height: u16) -> Vec<String> {
        let mut terminal =
            Terminal::new(TestBackend::new(width, height)).expect("the test terminal opens");
        let look = look();
        terminal
            .draw(|frame| draw_palette(frame, frame.area(), state, &look))
            .expect("the panel draws");
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    /// The menu's rule stands on its own first row across the panel's width, and no cell under it
    /// draws a box, because the panel's only frame is the rule.
    #[test]
    fn menu_docks_under_one_rule_with_no_box() {
        // The list's keys are entries too, so the filter keeps the one command this layout reads.
        let state = state_with("filter", 80, 19);
        let rows = drawn(&state, 80, 19);
        assert_eq!(rows[13].trim_end(), format!(" {}", "\u{2500}".repeat(78)));
        for row in &rows[14..] {
            for corner in ['\u{250c}', '\u{2510}', '\u{2502}', '\u{2514}', '\u{2518}'] {
                assert!(!row.contains(corner), "{row:?}");
            }
        }
        assert!(rows[14].starts_with(" Commands"), "{:?}", rows[14]);
        assert!(rows[14].trim_end().ends_with("1 of 1"), "{:?}", rows[14]);
    }

    /// The filter line and the one entry stand at the panel's first column, with the mark in front
    /// of the entry Enter runs and the command it would send muted beside the verb.
    #[test]
    fn menu_names_its_filter_its_selection_and_the_command_it_runs() {
        // Two letters keep the one command, since r refresh holds an f inside a word.
        let state = state_with("fi", 80, 19);
        let rows = drawn(&state, 80, 19);
        assert!(rows[14].trim_end().ends_with("1 of 1"), "{:?}", rows[14]);
        assert_eq!(rows[16].trim_end(), " /fi");
        assert_eq!(
            rows[18].trim_end(),
            " \u{276f} filter   rows whose bot id contains <text>"
        );
    }

    /// A filter that matches nothing says so under its blank row, so an empty menu never reads as
    /// a slow one.
    #[test]
    fn menu_says_when_nothing_matches() {
        let state = state_with("zz", 80, 19);
        let rows = drawn(&state, 80, 19);
        assert!(rows[14].trim_end().ends_with("0 of 0"), "{:?}", rows[14]);
        assert_eq!(rows[16].trim_end(), " /zz");
        assert_eq!(rows[18].trim_end(), " Nothing matches zz.");
    }

    /// The columns of one drawn row that carry the menu's bold, read from the frame's cells.
    fn bold_columns(filter: &str, label: &str) -> Vec<usize> {
        let state = state_with(filter, 80, 19);
        let mut terminal =
            Terminal::new(TestBackend::new(80, 19)).expect("the test terminal opens");
        let look = look();
        terminal
            .draw(|frame| draw_palette(frame, frame.area(), &state, &look))
            .expect("the panel draws");
        let buffer = terminal.backend().buffer();
        let bold = strong(&look).add_modifier;
        let y = (0..19u16)
            .find(|&y| {
                (0..80u16)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
                    .contains(label)
            })
            .expect("the entry is drawn");
        let row: String = (0..80u16).map(|x| buffer[(x, y)].symbol()).collect();
        let from = row.find(label).expect("the label is on the row");
        let start = row[..from].chars().count();
        (0..label.chars().count())
            .filter(|at| {
                let x = u16::try_from(start + at).expect("the column fits");
                buffer[(x, y)].modifier.contains(bold)
            })
            .collect()
    }

    /// An abbreviation draws each initial it matched in the menu's bold and no other letter, and a
    /// run of letters draws the whole run, so the operator sees why each entry is listed.
    #[test]
    fn menu_bolds_every_matched_letter() {
        assert!(!strong(&look()).add_modifier.is_empty());
        // `nw` spells the initials of `next waiting`, at the sixth and eleventh characters.
        assert_eq!(bold_columns("nw", "Alt+N next waiting"), vec![6, 11]);
        // `ref` runs from the start of `refresh`, so the lone `r` key before it stays plain.
        assert_eq!(bold_columns("ref", "r refresh"), vec![2, 3, 4]);
    }

    /// A pane shorter than the menu keeps the head alone and takes no row of its own, so the panel
    /// is never taller than the pane it docks to.
    #[test]
    fn menu_never_takes_more_than_the_pane() {
        let state = state_with("", 24, 1);
        let placed = menu(&state, Rect::new(0, 0, 24, 1));
        assert_eq!(placed.panel, Rect::new(1, 0, 22, 1));
        assert_eq!(placed.window, (0, 0));
    }
}
