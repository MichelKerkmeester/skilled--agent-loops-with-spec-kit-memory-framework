// ───────────────────────────────────────────────────────────────────
// MODULE: Component Gallery
// ───────────────────────────────────────────────────────────────────

//! Draws every component of the library in every state from a fixture, so one run with
//! `-- --nocapture` shows the whole library in a real terminal.
//! A test proves no component, no state and no sheet key goes unread, and the same output lands
//! under the target folder, so two runs can be compared.

// ───────────────────────────────────────────────────────────────────
// 1. MODULES
// ───────────────────────────────────────────────────────────────────

// The pane and chat tests each own a support module that builds their states, and the gallery
// entries read the same fixtures. Both reach the shared helpers through `super`, so this file
// loads them as its own modules and sits beside `common` as their crate root.
#[path = "chat/support.rs"]
mod chat_support;
mod common;
#[path = "panes/support.rs"]
mod pane_support;

// One module per group of components, each returning the entries it owns.
#[path = "gallery/chat.rs"]
mod chat;
#[path = "gallery/frame.rs"]
mod frame;
#[path = "gallery/lists.rs"]
mod lists;
#[path = "gallery/panels.rs"]
mod panels;
#[path = "gallery/states.rs"]
mod states;

// ───────────────────────────────────────────────────────────────────
// 2. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::fmt::Debug;
use std::path::Path;

use ratatui::backend::TestBackend;
use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::Frame;
use ratatui::Terminal;

use bots_tui::style::look::{
    idx, BorderKind, Borders, Colour, Glyph, Glyphs, Inks, Look, Role, Roles, Sheet, Spacing, Tier,
};
use bots_tui::style::sheet::SHEET;

// ───────────────────────────────────────────────────────────────────
// 3. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The state count of each component, alphabetical, so a component cannot lose a state unnoticed.
///
/// A component is a file under `src/components`, named without its `.rs`, and its count is the
/// number of gallery entries it holds. The counts add up to the library's 161 states.
const STATES: [(&str, usize); 36] = [
    ("activity_row", 12),
    ("chat_status", 3),
    ("composer", 7),
    ("detail_block", 6),
    ("empty_state", 8),
    ("error_body", 2),
    ("first_run", 2),
    ("footer_keys", 9),
    ("group_heading", 5),
    ("header", 6),
    ("health_page", 2),
    ("help_panel", 2),
    ("highlight", 2),
    ("inbox_row", 5),
    ("loading", 1),
    ("markdown", 3),
    ("overlay_panel", 10),
    ("palette_confirm", 2),
    ("palette_panel", 5),
    ("panel", 4),
    ("pane_frame", 4),
    ("pane_title", 3),
    ("picker_row", 4),
    ("routine_row", 2),
    ("rule", 3),
    ("scroll_marker", 6),
    ("selection_mark", 1),
    ("sidebar", 6),
    ("status_line", 7),
    ("status_mark", 8),
    ("tab_bar", 4),
    ("theme_list", 2),
    ("too_small", 1),
    ("turn", 8),
    ("welcome", 5),
    ("working_line", 1),
];

/// The columns and rows a draw gets beyond its own area, a margin in which a draw that escapes the
/// area lands in a cell a test can see.
const MARGIN: u16 = 2;

/// The variable that turns the Nerd Font icons on in the shown gallery. The font is never
/// detected, so a run that renders the frames in a Nerd Font face asks for the icons by name.
const NERD_FONT: &str = "BOTS_GALLERY_NERD_FONT";

/// The sequence that ends a row, so no colour or weight runs past the row that set it.
const RESET: &str = "\u{1b}[0m";

/// The SGR code of each weight the gallery prints, in the order a terminal reads them.
const WEIGHTS: [(Modifier, &str); 5] = [
    (Modifier::BOLD, "1"),
    (Modifier::DIM, "2"),
    (Modifier::ITALIC, "3"),
    (Modifier::UNDERLINED, "4"),
    (Modifier::REVERSED, "7"),
];

// ───────────────────────────────────────────────────────────────────
// 4. TYPES
// ───────────────────────────────────────────────────────────────────

/// Draws one state of one component into an area with a look, from a fixture and a fixed clock.
type Draw = Box<dyn Fn(&mut Frame, Rect, &Look)>;

/// One state of one component, with the fixture behind it and the area it draws in.
pub struct Entry {
    /// The component's file name without `.rs`, so an entry and a module cannot drift apart.
    pub component: &'static str,
    /// The state this entry draws, unique within its component.
    pub state: &'static str,
    /// The columns the component draws in.
    pub cols: u16,
    /// The rows the component draws in.
    pub rows: u16,
    /// Draws this state into the given area with the given look, from a fixture and a fixed clock.
    pub draw: Draw,
}

/// One line of a sheet struct: the name a failure reads, the value the sheet holds and the pick
/// that reaches that one line.
type Line<T, S> = (&'static str, T, fn(&mut S) -> &mut T);

/// One sheet key with a copy of the sheet that moves it alone.
struct Key {
    /// The name a failure reads, made of the sheet struct's name and the line's own.
    name: String,
    /// The sheet whose one line differs from the sheet the gallery draws with.
    sheet: Sheet,
    /// Draw the copy with the ASCII stand-ins, because the line this key moves is a stand-in.
    ascii: bool,
}

// ───────────────────────────────────────────────────────────────────
// 5. ENTRIES AND DRAWS
// ───────────────────────────────────────────────────────────────────

/// Every gallery entry, in the order the five files list their components.
fn all() -> Vec<Entry> {
    frame::entries()
        .into_iter()
        .chain(lists::entries())
        .chain(chat::entries())
        .chain(states::entries())
        .chain(panels::entries())
        .collect()
}

/// The three colour tiers a frame is drawn at, so no value is proved unread by the one tier a
/// terminal without richer colour takes.
const TIERS: [Tier; 3] = [Tier::C16, Tier::C256, Tier::Rgb];

/// One look over the sheet at a tier, with the ASCII stand-ins on when a stand-in has a cell to
/// reach.
fn look_at(tier: Tier, ascii: bool) -> Look {
    Look::new(&SHEET, tier, false, ascii)
}

/// The look the gallery draws with: the sheet, the 16-colour tier and neither flag set.
fn default_look() -> Look {
    look_at(Tier::C16, false)
}

/// The look the shown gallery draws with: the default look, with the Nerd Font icons on when the
/// run sets `BOTS_GALLERY_NERD_FONT` to `1`. A picture rendered in a Nerd Font face then shows the
/// icons the screen draws under `--nerd-font`, and a plain run prints the frames it always did.
fn shown_look(nerd_font: Option<&str>) -> Look {
    default_look().with_nerd_font(matches!(nerd_font, Some("1")))
}

/// The component file names under `src/components`, less `mod.rs`, so a new file cannot go unseen.
fn component_files() -> Vec<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/components");
    let entries = std::fs::read_dir(&folder).expect("the component folder reads");
    let mut files: Vec<String> = Vec::new();
    for entry in entries {
        let path = entry.expect("the component folder entry reads").path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(component) = name.strip_suffix(".rs") else {
            continue;
        };
        if component == "mod" {
            continue;
        }
        files.push(component.to_string());
    }
    files.sort();
    files
}

/// One entry drawn into a test terminal a margin larger than its area, so a draw that reaches past
/// its area lands in a cell the caller can see.
fn draw_entry(entry: &Entry, look: &Look) -> Buffer {
    let cols = entry.cols + MARGIN;
    let rows = entry.rows + MARGIN;
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    let area = Rect::new(0, 0, entry.cols, entry.rows);
    terminal
        .draw(|frame| (entry.draw)(frame, area, look))
        .expect("the gallery frame draws");
    terminal.backend().buffer().clone()
}

/// Every entry drawn with one look, in the order the gallery lists them.
fn draw_all(entries: &[Entry], look: &Look) -> Vec<Buffer> {
    entries
        .iter()
        .map(|entry| draw_entry(entry, look))
        .collect()
}

/// Every cell one entry gets wrong: an area that stays blank, or a draw that lands outside it.
fn draw_problems(entry: &Entry, look: &Look) -> Vec<String> {
    let buffer = draw_entry(entry, look);
    let mut problems: Vec<String> = Vec::new();
    let mut drawn: usize = 0;
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            let blank = buffer[(x, y)] == Cell::EMPTY;
            let inside = x < entry.cols && y < entry.rows;
            if inside && !blank {
                drawn += 1;
            }
            if !inside && !blank {
                problems.push(format!(
                    "{} {}: the cell ({x}, {y}) lies outside the {}x{} area",
                    entry.component, entry.state, entry.cols, entry.rows
                ));
            }
        }
    }
    if drawn == 0 {
        problems.push(format!(
            "{} {}: no cell of the {}x{} area draws",
            entry.component, entry.state, entry.cols, entry.rows
        ));
    }
    problems
}

// ───────────────────────────────────────────────────────────────────
// 6. SHEET KEYS
// ───────────────────────────────────────────────────────────────────

/// Fails when a pick reaches a line other than the value beside it, so a copy that moves one line
/// cannot quietly move a second.
fn pick_reaches<T: Copy + Debug + PartialEq, S: Copy>(lines: &[Line<T, S>], sheet: S) {
    for (name, value, pick) in lines {
        let mut copy = sheet;
        assert_eq!(
            *pick(&mut copy),
            *value,
            "the {name} pick reaches its own line"
        );
    }
}

/// Every ink line of the sheet, destructured so an ink the sheet gains fails to compile here.
fn every_ink() -> [Line<Colour, Inks>; 21] {
    let Inks {
        text,
        dim,
        accent,
        stale,
        error,
        needs_you,
        working,
        scheduled,
        done,
        stopped,
        failed,
        recurring,
        unknown,
        tile_ink,
        tile_band,
        code,
        keyword,
        literal,
        added,
        tab_ink,
        tab_fill,
    } = SHEET.colors;
    let lines: [Line<Colour, Inks>; 21] = [
        ("text", text, |inks| &mut inks.text),
        ("dim", dim, |inks| &mut inks.dim),
        ("accent", accent, |inks| &mut inks.accent),
        ("stale", stale, |inks| &mut inks.stale),
        ("error", error, |inks| &mut inks.error),
        ("needs_you", needs_you, |inks| &mut inks.needs_you),
        ("working", working, |inks| &mut inks.working),
        ("scheduled", scheduled, |inks| &mut inks.scheduled),
        ("done", done, |inks| &mut inks.done),
        ("stopped", stopped, |inks| &mut inks.stopped),
        ("failed", failed, |inks| &mut inks.failed),
        ("recurring", recurring, |inks| &mut inks.recurring),
        ("unknown", unknown, |inks| &mut inks.unknown),
        ("tile_ink", tile_ink, |inks| &mut inks.tile_ink),
        ("tile_band", tile_band, |inks| &mut inks.tile_band),
        ("code", code, |inks| &mut inks.code),
        ("keyword", keyword, |inks| &mut inks.keyword),
        ("literal", literal, |inks| &mut inks.literal),
        ("added", added, |inks| &mut inks.added),
        ("tab_ink", tab_ink, |inks| &mut inks.tab_ink),
        ("tab_fill", tab_fill, |inks| &mut inks.tab_fill),
    ];
    pick_reaches(&lines, SHEET.colors);
    lines
}

/// Every role line of the sheet, destructured so a role the sheet gains fails to compile here.
fn every_role() -> [Line<Role, Roles>; 60] {
    let Roles {
        app_title,
        flag_failed,
        flag_stale,
        tab,
        tab_active,
        tab_chip,
        tab_count,
        pane_rule,
        pane_rule_focus,
        pane_title_focus,
        footer_key,
        tile_selected,
        pane_title,
        divider,
        group_heading,
        row,
        row_closed,
        row_meta,
        tile,
        row_selected,
        row_band,
        selection,
        detail,
        mark_needs_you,
        mark_working,
        mark_scheduled,
        mark_done,
        mark_done_unseen,
        mark_stopped,
        mark_failed,
        mark_recurring,
        mark_unknown,
        turn_text,
        turn_failed,
        composer_frame,
        turn_bar,
        composer,
        composer_rule,
        composer_rule_typing,
        hint,
        note,
        status,
        status_failed,
        footer,
        panel,
        panel_rule,
        panel_sending,
        panel_refused,
        md_bold,
        md_italic,
        md_code,
        md_heading,
        md_bullet,
        md_block,
        code_keyword,
        code_string,
        code_comment,
        code_number,
        code_added,
        code_removed,
    } = SHEET.roles;
    let lines: [Line<Role, Roles>; 60] = [
        ("app_title", app_title, |roles| &mut roles.app_title),
        ("flag_failed", flag_failed, |roles| &mut roles.flag_failed),
        ("flag_stale", flag_stale, |roles| &mut roles.flag_stale),
        ("tab", tab, |roles| &mut roles.tab),
        ("tab_active", tab_active, |roles| &mut roles.tab_active),
        ("tab_chip", tab_chip, |roles| &mut roles.tab_chip),
        ("tab_count", tab_count, |roles| &mut roles.tab_count),
        ("pane_rule", pane_rule, |roles| &mut roles.pane_rule),
        ("pane_rule_focus", pane_rule_focus, |roles| {
            &mut roles.pane_rule_focus
        }),
        ("pane_title_focus", pane_title_focus, |roles| {
            &mut roles.pane_title_focus
        }),
        ("footer_key", footer_key, |roles| &mut roles.footer_key),
        ("tile_selected", tile_selected, |roles| {
            &mut roles.tile_selected
        }),
        ("pane_title", pane_title, |roles| &mut roles.pane_title),
        ("divider", divider, |roles| &mut roles.divider),
        ("group_heading", group_heading, |roles| {
            &mut roles.group_heading
        }),
        ("row", row, |roles| &mut roles.row),
        ("row_closed", row_closed, |roles| &mut roles.row_closed),
        ("row_meta", row_meta, |roles| &mut roles.row_meta),
        ("tile", tile, |roles| &mut roles.tile),
        ("row_selected", row_selected, |roles| {
            &mut roles.row_selected
        }),
        ("row_band", row_band, |roles| &mut roles.row_band),
        ("selection", selection, |roles| &mut roles.selection),
        ("detail", detail, |roles| &mut roles.detail),
        ("mark_needs_you", mark_needs_you, |roles| {
            &mut roles.mark_needs_you
        }),
        ("mark_working", mark_working, |roles| {
            &mut roles.mark_working
        }),
        ("mark_scheduled", mark_scheduled, |roles| {
            &mut roles.mark_scheduled
        }),
        ("mark_done", mark_done, |roles| &mut roles.mark_done),
        ("mark_done_unseen", mark_done_unseen, |roles| {
            &mut roles.mark_done_unseen
        }),
        ("mark_stopped", mark_stopped, |roles| {
            &mut roles.mark_stopped
        }),
        ("mark_failed", mark_failed, |roles| &mut roles.mark_failed),
        ("mark_recurring", mark_recurring, |roles| {
            &mut roles.mark_recurring
        }),
        ("mark_unknown", mark_unknown, |roles| {
            &mut roles.mark_unknown
        }),
        ("turn_text", turn_text, |roles| &mut roles.turn_text),
        ("turn_failed", turn_failed, |roles| &mut roles.turn_failed),
        ("composer_frame", composer_frame, |roles| {
            &mut roles.composer_frame
        }),
        ("turn_bar", turn_bar, |roles| &mut roles.turn_bar),
        ("composer", composer, |roles| &mut roles.composer),
        ("composer_rule", composer_rule, |roles| {
            &mut roles.composer_rule
        }),
        ("composer_rule_typing", composer_rule_typing, |roles| {
            &mut roles.composer_rule_typing
        }),
        ("hint", hint, |roles| &mut roles.hint),
        ("note", note, |roles| &mut roles.note),
        ("status", status, |roles| &mut roles.status),
        ("status_failed", status_failed, |roles| {
            &mut roles.status_failed
        }),
        ("footer", footer, |roles| &mut roles.footer),
        ("panel", panel, |roles| &mut roles.panel),
        ("panel_rule", panel_rule, |roles| &mut roles.panel_rule),
        ("panel_sending", panel_sending, |roles| {
            &mut roles.panel_sending
        }),
        ("panel_refused", panel_refused, |roles| {
            &mut roles.panel_refused
        }),
        ("md_bold", md_bold, |roles| &mut roles.md_bold),
        ("md_italic", md_italic, |roles| &mut roles.md_italic),
        ("md_code", md_code, |roles| &mut roles.md_code),
        ("md_heading", md_heading, |roles| &mut roles.md_heading),
        ("md_bullet", md_bullet, |roles| &mut roles.md_bullet),
        ("md_block", md_block, |roles| &mut roles.md_block),
        ("code_keyword", code_keyword, |roles| {
            &mut roles.code_keyword
        }),
        ("code_string", code_string, |roles| &mut roles.code_string),
        ("code_comment", code_comment, |roles| {
            &mut roles.code_comment
        }),
        ("code_number", code_number, |roles| &mut roles.code_number),
        ("code_added", code_added, |roles| &mut roles.code_added),
        ("code_removed", code_removed, |roles| {
            &mut roles.code_removed
        }),
    ];
    pick_reaches(&lines, SHEET.roles);
    lines
}

/// Every glyph line of the sheet, destructured so a glyph the sheet gains fails to compile here.
fn every_glyph() -> [Line<Glyph, Glyphs>; 31] {
    let Glyphs {
        needs_you,
        working,
        scheduled,
        done,
        stopped,
        failed,
        recurring,
        unknown,
        focus_mark,
        overlay_mark,
        composer_prompt,
        reply,
        rule,
        divider,
        separator,
        nested,
        arrow_to,
        arrow_up,
        arrow_down,
        ellipsis,
        list_bullet,
        quote_bar,
        idle,
        fold_closed,
        fold_open,
        corner_top_left,
        corner_top_right,
        corner_bottom_left,
        corner_bottom_right,
        bot,
        branch,
    } = SHEET.glyphs;
    let lines: [Line<Glyph, Glyphs>; 31] = [
        ("needs_you", needs_you, |glyphs| &mut glyphs.needs_you),
        ("working", working, |glyphs| &mut glyphs.working),
        ("scheduled", scheduled, |glyphs| &mut glyphs.scheduled),
        ("done", done, |glyphs| &mut glyphs.done),
        ("stopped", stopped, |glyphs| &mut glyphs.stopped),
        ("failed", failed, |glyphs| &mut glyphs.failed),
        ("recurring", recurring, |glyphs| &mut glyphs.recurring),
        ("unknown", unknown, |glyphs| &mut glyphs.unknown),
        ("focus_mark", focus_mark, |glyphs| &mut glyphs.focus_mark),
        ("overlay_mark", overlay_mark, |glyphs| {
            &mut glyphs.overlay_mark
        }),
        ("composer_prompt", composer_prompt, |glyphs| {
            &mut glyphs.composer_prompt
        }),
        ("reply", reply, |glyphs| &mut glyphs.reply),
        ("rule", rule, |glyphs| &mut glyphs.rule),
        ("divider", divider, |glyphs| &mut glyphs.divider),
        ("separator", separator, |glyphs| &mut glyphs.separator),
        ("nested", nested, |glyphs| &mut glyphs.nested),
        ("arrow_to", arrow_to, |glyphs| &mut glyphs.arrow_to),
        ("arrow_up", arrow_up, |glyphs| &mut glyphs.arrow_up),
        ("arrow_down", arrow_down, |glyphs| &mut glyphs.arrow_down),
        ("ellipsis", ellipsis, |glyphs| &mut glyphs.ellipsis),
        ("list_bullet", list_bullet, |glyphs| &mut glyphs.list_bullet),
        ("quote_bar", quote_bar, |glyphs| &mut glyphs.quote_bar),
        ("idle", idle, |glyphs| &mut glyphs.idle),
        ("fold_closed", fold_closed, |glyphs| &mut glyphs.fold_closed),
        ("fold_open", fold_open, |glyphs| &mut glyphs.fold_open),
        ("corner_top_left", corner_top_left, |glyphs| {
            &mut glyphs.corner_top_left
        }),
        ("corner_top_right", corner_top_right, |glyphs| {
            &mut glyphs.corner_top_right
        }),
        ("corner_bottom_left", corner_bottom_left, |glyphs| {
            &mut glyphs.corner_bottom_left
        }),
        ("corner_bottom_right", corner_bottom_right, |glyphs| {
            &mut glyphs.corner_bottom_right
        }),
        ("bot", bot, |glyphs| &mut glyphs.bot),
        ("branch", branch, |glyphs| &mut glyphs.branch),
    ];
    pick_reaches(&lines, SHEET.glyphs);
    lines
}

/// Every column width of the sheet, destructured so a width the sheet gains fails to compile here.
fn every_spacing() -> [Line<usize, Spacing>; 2] {
    let Spacing {
        chat_detail_label,
        palette_name,
    } = SHEET.spacing;
    let lines: [Line<usize, Spacing>; 2] = [
        ("chat_detail_label", chat_detail_label, |spacing| {
            &mut spacing.chat_detail_label
        }),
        ("palette_name", palette_name, |spacing| {
            &mut spacing.palette_name
        }),
    ];
    pick_reaches(&lines, SHEET.spacing);
    lines
}

/// Every key of the sheet with a copy of it that a drawn frame can show, one copy per key.
///
/// A copy moves one line only, so a cell that moves with it is a cell that reads that line.
fn every_key() -> Vec<Key> {
    let mut keys: Vec<Key> = Vec::new();

    for (name, _, pick) in every_ink() {
        let mut sheet = SHEET;
        *pick(&mut sheet.colors) = idx(201);
        keys.push(Key {
            name: format!("ink {name}"),
            sheet,
            ascii: false,
        });
    }

    for (name, _, pick) in every_role() {
        let mut sheet = SHEET;
        let role = pick(&mut sheet.roles);
        // A role that is already italic would not move under italic, so it takes reverse video.
        role.weights |= if role.weights.contains(Modifier::ITALIC) {
            Modifier::REVERSED
        } else {
            Modifier::ITALIC
        };
        keys.push(Key {
            name: format!("role {name}"),
            sheet,
            ascii: false,
        });
    }

    for (name, _, pick) in every_glyph() {
        let mut glyph_sheet = SHEET;
        pick(&mut glyph_sheet.glyphs).glyph = "Z";
        keys.push(Key {
            name: format!("glyph {name}"),
            sheet: glyph_sheet,
            ascii: false,
        });

        // The ellipsis stands for cut text, so its stand-in is the three dots `clip` measures.
        let stand_in = if name == "ellipsis" { "ZZZ" } else { "Z" };
        let mut stand_in_sheet = SHEET;
        pick(&mut stand_in_sheet.glyphs).stand_in = stand_in;
        keys.push(Key {
            name: format!("stand-in {name}"),
            sheet: stand_in_sheet,
            ascii: true,
        });
    }

    for (name, _, pick) in every_spacing() {
        let mut sheet = SHEET;
        *pick(&mut sheet.spacing) += 3;
        keys.push(Key {
            name: format!("spacing {name}"),
            sheet,
            ascii: false,
        });
    }

    // One border kind exists, so no copy can differ. The match names every kind, so a second
    // kind does not compile until it adds its copy here.
    let Borders { panel } = SHEET.borders;
    match panel {
        BorderKind::Plain => {}
    }

    keys
}

// ───────────────────────────────────────────────────────────────────
// 7. TERMINAL OUTPUT
// ───────────────────────────────────────────────────────────────────

/// The sequence that sets one cell's colours and weights whole, so no earlier cell's style runs
/// into it and a cell with no style still resets both colours.
fn sgr(cell: &Cell) -> String {
    let mut codes = vec![code(cell.fg, false), code(cell.bg, true)];
    for (weight, number) in WEIGHTS {
        if cell.modifier.contains(weight) {
            codes.push(number.to_string());
        }
    }
    format!("\u{1b}[{}m", codes.join(";"))
}

/// The SGR code of one colour, as a foreground or a background, so a printed frame reads the way
/// the sheet drew it.
fn code(colour: Color, background: bool) -> String {
    let base: i32 = match colour {
        Color::Reset => 39,
        Color::Black => 30,
        Color::Red => 31,
        Color::Green => 32,
        Color::Yellow => 33,
        Color::Blue => 34,
        Color::Magenta => 35,
        Color::Cyan => 36,
        Color::Gray => 37,
        Color::DarkGray => 90,
        Color::LightRed => 91,
        Color::LightGreen => 92,
        Color::LightYellow => 93,
        Color::LightBlue => 94,
        Color::LightMagenta => 95,
        Color::LightCyan => 96,
        Color::White => 97,
        Color::Indexed(index) => return format!("{};5;{index}", if background { 48 } else { 38 }),
        Color::Rgb(red, green, blue) => {
            return format!(
                "{};2;{red};{green};{blue}",
                if background { 48 } else { 38 }
            );
        }
    };
    (base + if background { 10 } else { 0 }).to_string()
}

/// One row of cells as ANSI, each change of style written once and a reset at the row's end.
fn ansi_row(buffer: &Buffer, y: u16, cols: u16) -> String {
    let mut row = String::new();
    let mut held = String::new();
    for x in 0..cols {
        let cell = &buffer[(x, y)];
        let style = sgr(cell);
        if style != held {
            row.push_str(&style);
            held = style;
        }
        row.push_str(cell.symbol());
    }
    row.push_str(RESET);
    row
}

/// One row of cells as the symbols they draw, with the trailing blanks taken off.
fn plain_row(buffer: &Buffer, y: u16, cols: u16) -> String {
    let mut row = String::new();
    for x in 0..cols {
        row.push_str(buffer[(x, y)].symbol());
    }
    row.trim_end().to_string()
}

/// The lines as one file body, so a written gallery reads like the printed one.
fn body(lines: &[String]) -> String {
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

// ───────────────────────────────────────────────────────────────────
// 8. TESTS
// ───────────────────────────────────────────────────────────────────

/// Every component file has a row of state counts, every row names a file, every component holds
/// the number of entries its row names and no two entries draw the same state.
#[test]
fn every_component_has_every_state() {
    let entries = all();
    let files = component_files();
    let mut problems: Vec<String> = Vec::new();

    for file in &files {
        match STATES.iter().find(|row| row.0 == file.as_str()) {
            None => problems.push(format!("src/components/{file}.rs has no row in STATES")),
            Some((_, states)) => {
                let drawn = entries
                    .iter()
                    .filter(|entry| entry.component == file.as_str())
                    .count();
                if drawn != *states {
                    problems.push(format!(
                        "{file} draws {drawn} states, and STATES names {states}"
                    ));
                }
            }
        }
    }

    for (component, _) in STATES {
        if !files.iter().any(|file| file == component) {
            problems.push(format!(
                "STATES names {component}, which no file under src/components holds"
            ));
        }
    }

    for (index, entry) in entries.iter().enumerate() {
        if !STATES
            .iter()
            .any(|(component, _)| *component == entry.component)
        {
            problems.push(format!(
                "{} {} has no row in STATES",
                entry.component, entry.state
            ));
        }
        let seen = entries[..index]
            .iter()
            .any(|seen| seen.component == entry.component && seen.state == entry.state);
        if seen {
            problems.push(format!(
                "{} draws the state {:?} twice",
                entry.component, entry.state
            ));
        }
    }

    assert!(
        problems.is_empty(),
        "the gallery's state table:\n{}",
        problems.join("\n")
    );
}

/// Every entry draws a cell inside its area and none outside it, so a blank state and a draw that
/// escapes its area both fail.
#[test]
fn every_state_draws() {
    let look = default_look();
    let mut problems: Vec<String> = Vec::new();
    for entry in all() {
        problems.extend(draw_problems(&entry, &look));
    }
    assert!(
        problems.is_empty(),
        "the gallery's drawn states:\n{}",
        problems.join("\n")
    );
}

/// Every key of the sheet moves a cell of some drawn state at some tier the app draws at, so a
/// key no component reads fails and the failure names that key.
///
/// The three tiers are swept because a value can be resolved at one and hidden at another: the
/// 16-colour tier leaves the tile's band to the terminal and draws the stand-in beside it, so a
/// role that only the richer tiers resolve would read as a key nothing draws.
#[test]
fn every_key_reaches_a_cell() {
    let entries = all();
    let plain: Vec<Vec<Buffer>> = TIERS
        .iter()
        .map(|tier| draw_all(&entries, &look_at(*tier, false)))
        .collect();
    let ascii: Vec<Vec<Buffer>> = TIERS
        .iter()
        .map(|tier| draw_all(&entries, &look_at(*tier, true)))
        .collect();
    let mut missing: Vec<String> = Vec::new();

    for key in every_key() {
        let moved = TIERS.iter().enumerate().any(|(at, tier)| {
            let look = Look::new(Box::leak(Box::new(key.sheet)), *tier, false, key.ascii);
            let before = if key.ascii { &ascii[at] } else { &plain[at] };
            entries
                .iter()
                .enumerate()
                .any(|(index, entry)| draw_entry(entry, &look) != before[index])
        });
        if !moved {
            missing.push(key.name);
        }
    }

    assert!(
        missing.is_empty(),
        "these keys reach no cell of any drawn state:\n{}",
        missing.join("\n")
    );
}

/// Every component and every state of it printed as ANSI, so `-- --nocapture` shows the library in
/// the terminal, and the same frames written under the target folder for a later comparison. Each
/// file takes the component's name in kebab case, because a picture rendered from it keeps the
/// stem and the repository's names are kebab case. `BOTS_GALLERY_NERD_FONT=1` draws them with
/// the Nerd Font icons on.
#[test]
fn gallery_shows_every_component() {
    let entries = all();
    let look = shown_look(std::env::var(NERD_FONT).ok().as_deref());
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("gallery");
    std::fs::create_dir_all(&folder).expect("the gallery folder is made under the target tmpdir");

    for (component, _) in STATES {
        let mut ansi: Vec<String> = vec![component.to_string()];
        let mut plain: Vec<String> = vec![component.to_string()];
        for entry in entries.iter().filter(|entry| entry.component == component) {
            let buffer = draw_entry(entry, &look);
            ansi.push(format!("  {}", entry.state));
            plain.push(format!("  {}", entry.state));
            for y in 0..entry.rows {
                ansi.push(ansi_row(&buffer, y, entry.cols));
                plain.push(plain_row(&buffer, y, entry.cols));
            }
        }
        for line in &ansi {
            println!("{line}");
        }
        let stem = component.replace('_', "-");
        let ansi_path = folder.join(format!("{stem}.ans"));
        std::fs::write(&ansi_path, body(&ansi)).expect("the gallery ansi file writes");
        let plain_path = folder.join(format!("{stem}.txt"));
        std::fs::write(&plain_path, body(&plain)).expect("the gallery text file writes");
    }
}

/// The value `1` makes the shown look draw a Nerd Font icon, a private-use code point, in some
/// state, so a picture taken that way shows the icons. An unset variable or any other value draws
/// none, so a plain run prints the frames it always did.
#[test]
fn shown_look_draws_the_icons_only_for_the_value_one() {
    let icon = |symbol: char| ('\u{e000}'..='\u{f8ff}').contains(&symbol) || symbol >= '\u{f0000}';
    let draws_an_icon = |value: Option<&str>| {
        let look = shown_look(value);
        all().iter().any(|entry| {
            draw_entry(entry, &look)
                .content
                .iter()
                .any(|cell| cell.symbol().chars().any(icon))
        })
    };
    assert!(
        draws_an_icon(Some("1")),
        "no gallery state draws a Nerd Font icon"
    );
    for value in [None, Some("0"), Some("true")] {
        assert!(
            !draws_an_icon(value),
            "the value {value:?} draws a Nerd Font icon"
        );
    }
}

// ───────────────────────────────────────────────────────────────────
// 7. COMPOSER SURROUNDINGS
// ───────────────────────────────────────────────────────────────────

/// The sizes the composer's neighbours are checked at: a desktop, a phone held flat, a shorter
/// terminal still, a phone held tall and a wide window with the bots sidebar.
const SURROUNDING_SIZES: [(u16, u16); 5] = [(80, 24), (92, 12), (80, 10), (46, 36), (141, 40)];

/// One drawn Chat frame: its rows, the cell the cursor stands on and the row of the composer's
/// prompt.
struct Surroundings {
    rows: Vec<String>,
    cursor: Option<(u16, u16)>,
    prompt: usize,
}

/// Draws the whole screen and finds the composer's prompt row, the last row holding the prompt
/// glyph followed by `text`.
fn surroundings(
    state: &bots_tui::state::State,
    cols: u16,
    rows: u16,
    text: &str,
    case: &str,
) -> Surroundings {
    let mut terminal =
        Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
    terminal
        .draw(|frame| bots_tui::screens::draw(frame, state, &bots_tui::Options::default()))
        .expect("the frame draws");
    let backend = terminal.backend();
    let buffer = backend.buffer();
    let drawn: Vec<String> = (0..rows)
        .map(|y| (0..cols).map(|x| buffer[(x, y)].symbol()).collect())
        .collect();
    let needle = format!("\u{276f} {text}");
    let Some(prompt) = drawn.iter().rposition(|row| row.contains(&needle)) else {
        panic!(
            "{case} at {cols}x{rows} drew no composer:\n{}",
            drawn.join("\n")
        );
    };
    let cursor = backend
        .cursor_visible()
        .then(|| backend.cursor_position())
        .map(|at| (at.x, at.y));
    Surroundings {
        rows: drawn,
        cursor,
        prompt,
    }
}

/// The Chat tab with the bot chosen, in one read state, with an open ask and a send out where
/// the case names them.
fn surrounding_state(case: &str, cols: u16, rows: u16) -> bots_tui::state::State {
    use bots_tui::ids::Surface;
    use bots_tui::state::{ChatSending, Payload};
    let mut state = chat_support::base(cols, rows);
    state.chat_view.bot = Some(chat_support::hello());
    match case {
        "loading" => {}
        "failed" => chat_support::fail_chat(&mut state, chat_support::UNREADABLE),
        "empty" => chat_support::land(
            &mut state,
            Surface::Chat,
            Payload::Chat(chat_support::transcript("chat-empty.json")),
        ),
        _ => chat_support::land_chat(&mut state, "chat-transcript.json"),
    }
    if case == "notice" || case == "queued" {
        state.last_error = Some(bots_tui::state::StatusLine {
            source: bots_tui::state::Source::ChatSend,
            text: "bots-ui: chat refused".to_string(),
        });
    }
    if case == "queued" {
        state.chat_view.queued = Some(bots_tui::state::ChatQueued {
            bot: chat_support::hello(),
            conversation: None,
            text: "and the tests?".to_string(),
            removed: 0,
        });
    }
    if case == "working" || case == "queued" {
        state.chat_view.sending = Some(ChatSending {
            bot: chat_support::hello(),
            text: "is it done?".to_string(),
            removed: 0,
            started_at: chat_support::now() - 3_000,
        });
    }
    state
}

/// The composer stands with every neighbour it has today: the caption, the welcome block, the
/// folded ask, the notice row and the queued line above it, the transcript and the working line
/// above them, the
/// status row and the footer below it,
/// and the fields panel, the command menu, help and the theme list docked under it. At four sizes
/// each neighbour keeps its order, none shares the composer's row, the prompt row is drawn and,
/// while typing, the cursor stands on it.
#[test]
fn composer_surroundings_keep_their_order_and_the_cursor_in_the_composer() {
    use bots_tui::keys::Key;
    use bots_tui::state::Msg;
    use bots_tui::update::update;
    for (cols, rows) in SURROUNDING_SIZES {
        let status_row = usize::from(rows) - 1;
        for case in [
            "loading",
            "failed",
            "empty",
            "rows",
            "working",
            "notice",
            "queued",
            "file list",
        ] {
            let mut state = surrounding_state(case, cols, rows);
            if case != "working" {
                update(&mut state, Msg::Key(Key::Enter));
                update(&mut state, Msg::Key(Key::Char('h')));
                update(&mut state, Msg::Key(Key::Char('i')));
            }
            if case == "file list" {
                update(&mut state, Msg::Key(Key::Char(' ')));
                update(&mut state, Msg::Key(Key::Char('@')));
                let id = state.file_list.as_ref().expect("the list opens").id;
                update(
                    &mut state,
                    Msg::FilesListed {
                        id,
                        files: vec!["src/lib.rs".to_string(), "src/app.rs".to_string()],
                    },
                );
            }
            let text = match case {
                "working" => "",
                "file list" => "hi @",
                _ => "hi",
            };
            let drawn = surroundings(&state, cols, rows, text, case);
            assert!(drawn.prompt < status_row, "{case} at {cols}x{rows}");
            if let Some(caption) = drawn
                .rows
                .iter()
                .position(|row| row.contains("hello \u{b7}"))
            {
                assert!(caption < drawn.prompt, "{case} at {cols}x{rows}: caption");
            }
            if let Some(ask) = drawn
                .rows
                .iter()
                .position(|row| row.contains("Ship the release?") && !row.contains('\u{258c}'))
            {
                assert!(ask < drawn.prompt, "{case} at {cols}x{rows}: ask");
            }
            // The welcome block of an empty, loading or failed conversation stands above the
            // composer and never on its row.
            if let Some(welcome) = drawn
                .rows
                .iter()
                .position(|row| row.contains("send to hello") || row.trim() == "? help")
            {
                assert!(welcome < drawn.prompt, "{case} at {cols}x{rows}: welcome");
            }
            // A chat failure stands on the notice row right above the composer's top rule, or on
            // the status row where the composer has no rules.
            // The file list's key row stands directly above the composer, its files above that.
            if case == "file list" {
                let framed = drawn.prompt >= 3
                    && drawn.rows[drawn.prompt - 1].contains(&"\u{2500}".repeat(20));
                let want = if framed {
                    drawn.prompt - 2
                } else {
                    drawn.prompt - 1
                };
                assert!(
                    drawn.rows[want].contains("Enter insert"),
                    "file list at {cols}x{rows}:\n{}",
                    drawn.rows.join("\n")
                );
                assert!(
                    drawn.rows[..want]
                        .iter()
                        .any(|row| row.contains("src/lib.rs")),
                    "file rows at {cols}x{rows}:\n{}",
                    drawn.rows.join("\n")
                );
            }
            // The queued line stands directly above the composer: on the row above its top rule,
            // or on the row above its bare prompt, and under the notice row.
            if case == "queued" {
                let framed = drawn.prompt >= 3
                    && drawn.rows[drawn.prompt - 1].contains(&"\u{2500}".repeat(20));
                let want = if framed {
                    drawn.prompt - 2
                } else {
                    drawn.prompt - 1
                };
                assert!(
                    drawn.rows[want].contains("and the tests?"),
                    "queued at {cols}x{rows}:\n{}",
                    drawn.rows.join("\n")
                );
                if framed {
                    assert!(
                        drawn.rows[want - 1].contains("bots-ui: chat"),
                        "notice above the queued line at {cols}x{rows}:\n{}",
                        drawn.rows.join("\n")
                    );
                }
            }
            if case == "notice" {
                let at = drawn
                    .rows
                    .iter()
                    .position(|row| row.contains("bots-ui: chat"))
                    .unwrap_or_else(|| {
                        panic!("no notice at {cols}x{rows}:\n{}", drawn.rows.join("\n"))
                    });
                let framed = drawn.prompt >= 3
                    && drawn.rows[drawn.prompt - 1].contains(&"\u{2500}".repeat(20));
                let want = if framed { drawn.prompt - 2 } else { status_row };
                assert_eq!(
                    at,
                    want,
                    "notice at {cols}x{rows}:\n{}",
                    drawn.rows.join("\n")
                );
            }
            if case != "working" {
                let (_, y) = drawn.cursor.expect("typing shows the cursor");
                assert_eq!(
                    usize::from(y),
                    drawn.prompt,
                    "{case} at {cols}x{rows} cursor"
                );
            }
        }
        for (panel, keys) in [
            ("fields", vec![Key::Char('d')]),
            ("command menu", vec![Key::Char('/')]),
            ("help", vec![Key::Char('?')]),
            ("theme list", vec![Key::Alt('t')]),
        ] {
            let mut state = surrounding_state("rows", cols, rows);
            for key in keys {
                update(&mut state, Msg::Key(key));
            }
            let mut terminal =
                Terminal::new(TestBackend::new(cols, rows)).expect("the test terminal opens");
            terminal
                .draw(|frame| bots_tui::screens::draw(frame, &state, &bots_tui::Options::default()))
                .expect("the frame draws");
            let buffer = terminal.backend().buffer();
            let frame_rows: Vec<String> = (0..rows)
                .map(|y| (0..cols).map(|x| buffer[(x, y)].symbol()).collect())
                .collect();
            // Nothing of the composer ever lands on the top bar.
            assert!(
                frame_rows[0].contains("Chat") && !frame_rows[0].contains('\u{276f}'),
                "the {panel} at {cols}x{rows} drew over the top bar:\n{}",
                frame_rows.join("\n")
            );
            // No panel covers the input: one that fits under it docks there, and one that would
            // fill the body docks above it and takes the rows left.
            let drawn = surroundings(&state, cols, rows, "Enter to type", panel);
            assert!(
                drawn.prompt < status_row,
                "the {panel} at {cols}x{rows} covered the input:\n{}",
                drawn.rows.join("\n")
            );
            // A rule is a run of rule glyphs as wide as a pane, so the sidebar's column beside it
            // does not hide it.
            let rule = |row: &String| {
                let run: String = "\u{2500}".repeat(20);
                let heavy: String = "\u{2501}".repeat(20);
                row.contains(&run) || row.contains(&heavy)
            };
            // A framed composer has its top rule inside the body, under the tab rule, and its
            // bottom rule right under the prompt, so the panel's rule is read below that.
            let framed = drawn.prompt >= 3 && rule(&drawn.rows[drawn.prompt - 1]);
            let from = if framed {
                drawn.prompt + 2
            } else {
                drawn.prompt + 1
            };
            let under = drawn.rows[from..status_row].iter().any(rule);
            let above = drawn.rows[1..drawn
                .prompt
                .saturating_sub(u16::from(framed) as usize)
                .max(1)]
                .iter()
                .any(|row| !row.trim().is_empty());
            assert!(
                under || above,
                "the {panel} at {cols}x{rows} is docked neither under nor above the input:\n{}",
                drawn.rows.join("\n")
            );
        }
    }
}
