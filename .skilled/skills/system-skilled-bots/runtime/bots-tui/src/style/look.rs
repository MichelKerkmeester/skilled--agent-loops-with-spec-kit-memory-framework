// ───────────────────────────────────────────────────────────────────
// MODULE: Look
// ───────────────────────────────────────────────────────────────────

//! The sheet's types, their const builders and the resolver.
//!
//! A colour carries its three tiers so one value can draw differently per terminal, and a role
//! names an ink rather than a colour, so a palette is a change to the inks alone. Every builder
//! is `const fn`, so a bad hex or a missing field fails the build at the line that holds it.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Padding};

use super::metrics::PANEL_PADDING;

/// The ink names, so a sheet line reads `role(Text)` rather than `role(Ink::Text)`.
pub use self::Ink::*;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The terminal's own foreground, which keeps the reader's palette.
pub const DEFAULT: Colour = word(Color::Reset);

/// The terminal's black.
pub const BLACK: Colour = word(Color::Black);

/// The terminal's red.
pub const RED: Colour = word(Color::Red);

/// The terminal's green.
pub const GREEN: Colour = word(Color::Green);

/// The terminal's yellow.
pub const YELLOW: Colour = word(Color::Yellow);

/// The terminal's blue.
pub const BLUE: Colour = word(Color::Blue);

/// The terminal's magenta.
pub const MAGENTA: Colour = word(Color::Magenta);

/// The terminal's cyan.
pub const CYAN: Colour = word(Color::Cyan);

/// The terminal's grey, which most palettes draw close to the plain foreground.
pub const GRAY: Colour = word(Color::Gray);

/// The terminal's dark grey, the usual shade for secondary text.
pub const DARK_GRAY: Colour = word(Color::DarkGray);

/// The terminal's bright red.
pub const LIGHT_RED: Colour = word(Color::LightRed);

/// The terminal's bright green.
pub const LIGHT_GREEN: Colour = word(Color::LightGreen);

/// The terminal's bright yellow.
pub const LIGHT_YELLOW: Colour = word(Color::LightYellow);

/// The terminal's bright blue.
pub const LIGHT_BLUE: Colour = word(Color::LightBlue);

/// The terminal's bright magenta.
pub const LIGHT_MAGENTA: Colour = word(Color::LightMagenta);

/// The terminal's bright cyan.
pub const LIGHT_CYAN: Colour = word(Color::LightCyan);

/// The terminal's white.
pub const WHITE: Colour = word(Color::White);

/// The plain border, one unbroken line on each side.
pub const PLAIN: BorderKind = BorderKind::Plain;

/// How long one spinner frame stands before the next, in milliseconds.
pub const SPINNER_STEP_MS: i64 = 250;

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// A colour of three tiers, so one name can draw on a plain terminal and a rich one alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour {
    /// The 16-colour tier, the one a plain terminal takes.
    pub c16: Color,
    /// The 256-colour tier.
    pub c256: Color,
    /// The truecolor tier.
    pub rgb: Color,
}

/// A named colour a role draws in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// Ordinary text.
    Text,
    /// Secondary text, quieter than the foreground.
    Dim,
    /// The accented part of a line, such as the composer while a key is in it.
    Accent,
    /// A reading the shell could not refresh.
    Stale,
    /// Something that went wrong.
    Error,
    /// A run waiting for an answer from the operator.
    NeedsYou,
    /// A run in progress.
    Working,
    /// A run that has not started.
    Scheduled,
    /// A run that finished.
    Done,
    /// A run that was stopped.
    Stopped,
    /// A run that failed.
    Failed,
    /// A run that repeats on a schedule.
    Recurring,
    /// A state word this build does not know.
    Unknown,
    /// The letter on a bot's initial tile.
    TileInk,
    /// The band behind a bot's initial.
    TileBand,
    /// Code a reply quotes inline.
    Code,
    /// A word a highlighted language reserves.
    Keyword,
    /// A quoted literal in highlighted code.
    Literal,
    /// A line a highlighted diff adds.
    Added,
    /// The words of the active tab on its accent chip.
    TabInk,
    /// The accent chip behind the active tab.
    TabFill,
}

/// One colour per ink, so a role names a meaning and the palette decides the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inks {
    /// Ordinary text.
    pub text: Colour,
    /// Secondary text.
    pub dim: Colour,
    /// The accent the shell uses for focus.
    pub accent: Colour,
    /// The header's stale warning.
    pub stale: Colour,
    /// An error.
    pub error: Colour,
    /// A run waiting for an answer.
    pub needs_you: Colour,
    /// A run in progress.
    pub working: Colour,
    /// A run that has not started.
    pub scheduled: Colour,
    /// A run that finished.
    pub done: Colour,
    /// A run that was stopped.
    pub stopped: Colour,
    /// A run that failed.
    pub failed: Colour,
    /// A run that repeats on a schedule.
    pub recurring: Colour,
    /// A state word this build does not know.
    pub unknown: Colour,
    /// The letter on a bot's initial tile.
    pub tile_ink: Colour,
    /// The band behind a bot's initial, which the 16-colour tier leaves to the terminal's own
    /// background, so no band shows there.
    pub tile_band: Colour,
    /// Code a reply quotes inline.
    pub code: Colour,
    /// A word a highlighted language reserves.
    pub keyword: Colour,
    /// A quoted literal in highlighted code.
    pub literal: Colour,
    /// A line a highlighted diff adds.
    pub added: Colour,
    /// The words of the active tab on its chip, chosen against the chip's fill.
    pub tab_ink: Colour,
    /// The accent chip behind the active tab, which the 16-colour tier leaves to the terminal so
    /// the tab draws in reverse there.
    pub tab_fill: Colour,
}

/// Which side of mid grey the terminal's background sits on.
///
/// A surface lifts away from the page, so the fill that raises a panel on a dark terminal would
/// sink it on a light one. The polarity says which way a derived fill travels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Polarity {
    /// A background below mid grey.
    #[default]
    Dark,
    /// A background above mid grey.
    Light,
}

/// A plane a part draws on, from the frame's chrome to a raised panel.
///
/// A part names the plane rather than a colour, so the sheet decides how far each plane lifts off
/// the page and one derivation can move every plane when the terminal reports its background.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// The frame around the work: its rules and its dividers.
    Chrome,
    /// A panel or a prompt that sits above the page.
    Raised,
    /// A row or a run of cells the operator picked out.
    Selection,
    /// A question put to the operator, drawn through the chrome pair.
    Ask,
}

/// The colours one surface draws in: its fill and the inks that read on it.
///
/// A fill changes what every ink over it can hold, so the inks travel with the fill instead of
/// standing in the palette. A reader then meets a set chosen against the plane it sits on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pair {
    /// The colour behind the surface.
    pub fill: Colour,
    /// Ordinary text on the surface.
    pub text: Colour,
    /// Secondary text on the surface.
    pub muted: Colour,
    /// A question put to the operator on the surface.
    pub question: Colour,
    /// A run in progress on the surface.
    pub working: Colour,
    /// A run that failed on the surface.
    pub failed: Colour,
}

/// The pair each of the three fills draws in, so a plane is read as a set and never a colour at a
/// time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairSet {
    /// The frame's chrome.
    pub chrome: Pair,
    /// A panel or a prompt above the page.
    pub raised: Pair,
    /// A row or a run of cells the operator picked out.
    pub selection: Pair,
}

/// The pairs for a dark terminal and for a light one.
///
/// A terminal can report either background at start, so both sets ship with the sheet and the look
/// takes the one the terminal reported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Surfaces {
    /// The pairs for a background below mid grey.
    pub dark: PairSet,
    /// The pairs for a background above mid grey.
    pub light: PairSet,
}

/// What the terminal reported about its background at start.
///
/// A terminal that answers lets the look derive a fill from the page it actually draws on. A
/// terminal that stays silent leaves `page` empty, so the look keeps the fixed greys rather than
/// guess at a page it never saw.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ground {
    /// Which side of mid grey the background sits on.
    pub polarity: Polarity,
    /// The background as three channels, or none when the terminal did not answer.
    pub page: Option<(u8, u8, u8)>,
}

/// What part of the screen is drawn in: an ink, a background and the weights it adds.
///
/// A role with no ink patches the colours of what it lies on, which is how a selected row keeps
/// the ink of the row beneath it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Role {
    /// The ink the part draws in, or none when it only patches what it lies on.
    pub ink: Option<Ink>,
    /// The ink behind the part, or none to keep the background it lies on.
    pub on: Option<Ink>,
    /// The weights added at every tier.
    pub weights: Modifier,
    /// The weights added at the 16-colour tier, where a colour alone cannot carry a meaning.
    pub weights16: Modifier,
}

/// One role per part of the screen, so a component names a part and the sheet decides its look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Roles {
    /// The product name at the top of the frame.
    pub app_title: Role,
    /// The header's flag for a failed run.
    pub flag_failed: Role,
    /// The header's warning that the readings are stale.
    pub flag_stale: Role,
    /// A tab the frame is not showing.
    pub tab: Role,
    /// The tab the frame is showing.
    pub tab_active: Role,
    /// The active tab drawn as a solid accent chip on the tab strip.
    pub tab_chip: Role,
    /// The count of waiting items beside the Inbox tab.
    pub tab_count: Role,
    /// The thin rounded rule around a pane that does not hold the keys.
    pub pane_rule: Role,
    /// The rule around the pane that holds the keys.
    pub pane_rule_focus: Role,
    /// The title of the pane that holds the keys, drawn on its rule.
    pub pane_title_focus: Role,
    /// A key on the status bar, ahead of its quiet label.
    pub footer_key: Role,
    /// The initial tile of the bot the main pane shows, the one tile that keeps its fill.
    pub tile_selected: Role,
    /// The title of a pane.
    pub pane_title: Role,
    /// The column between two panes.
    pub divider: Role,
    /// A heading over a group of rows.
    pub group_heading: Role,
    /// A row of a list.
    pub row: Role,
    /// A row for a run that has ended.
    pub row_closed: Role,
    /// A row's age and the muted second lines under it.
    pub row_meta: Role,
    /// The initial tile a bot is named by, one letter on its band.
    pub tile: Role,
    /// The row the cursor is on, which patches the row it lies over.
    pub row_selected: Role,
    /// The selected row on its band: the selected weight, drawn through the selection surface, which
    /// carries the band's fill, so the parts that use the selected weight as plain bold stay
    /// unbanded.
    pub row_band: Role,
    /// The cells an in-app text selection covers, which patches the cells it lies over.
    pub selection: Role,
    /// A line of a detail column.
    pub detail: Role,
    /// The mark for a run waiting for an answer.
    pub mark_needs_you: Role,
    /// The mark for a run in progress.
    pub mark_working: Role,
    /// The mark for a run that has not started.
    pub mark_scheduled: Role,
    /// The mark for a run that finished.
    pub mark_done: Role,
    /// The mark for a run that finished and the operator has not looked at yet: the done ink with
    /// a weight, so a fresh result reads apart from last week's, and Mono keeps it.
    pub mark_done_unseen: Role,
    /// The mark for a run that was stopped.
    pub mark_stopped: Role,
    /// The mark for a run that failed.
    pub mark_failed: Role,
    /// The mark for a run that repeats on a schedule.
    pub mark_recurring: Role,
    /// The mark for a state word this build does not know.
    pub mark_unknown: Role,
    /// The words of a turn of the transcript.
    pub turn_text: Role,
    /// The reason a chat send failed, on its row above the input.
    pub turn_failed: Role,
    /// The rounded frame around the chat input.
    pub composer_frame: Role,
    /// The bar in front of each line the operator wrote.
    pub turn_bar: Role,
    /// The line the operator types on.
    pub composer: Role,
    /// The rule above the composer while it rests.
    pub composer_rule: Role,
    /// The rule above the composer while a key is in it.
    pub composer_rule_typing: Role,
    /// A hint under a list or a prompt.
    pub hint: Role,
    /// A note beside the shell.
    pub note: Role,
    /// The status line.
    pub status: Role,
    /// The status line when the last reading failed.
    pub status_failed: Role,
    /// The footer key line.
    pub footer: Role,
    /// A panel's body.
    pub panel: Role,
    /// The rule a docked panel draws across its top, which sets it apart from the pane above.
    pub panel_rule: Role,
    /// A panel while its line is on its way.
    pub panel_sending: Role,
    /// A panel whose line was refused.
    pub panel_refused: Role,
    /// A reply's bold run.
    pub md_bold: Role,
    /// A reply's italic run.
    pub md_italic: Role,
    /// A reply's inline code run.
    pub md_code: Role,
    /// A reply's heading line.
    pub md_heading: Role,
    /// The mark that opens an item of a reply's list.
    pub md_bullet: Role,
    /// A line of a fenced block in a reply.
    pub md_block: Role,
    /// A reserved word in a highlighted block.
    pub code_keyword: Role,
    /// A quoted literal in a highlighted block.
    pub code_string: Role,
    /// A comment in a highlighted block.
    pub code_comment: Role,
    /// A number in a highlighted block.
    pub code_number: Role,
    /// A line a highlighted diff adds.
    pub code_added: Role,
    /// A line a highlighted diff removes.
    pub code_removed: Role,
}

/// A glyph, the stand-in an ASCII terminal draws in its place and the Nerd Font icon a terminal
/// told it has the font draws instead of the glyph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    /// The glyph a Unicode terminal draws.
    pub glyph: &'static str,
    /// The ASCII stand-in a terminal draws where it cannot take the glyph.
    pub stand_in: &'static str,
    /// The Nerd Font icon drawn in the glyph's place under `--nerd-font`, absent for a glyph that
    /// has none. The font is never detected, so the icon is drawn only when the screen is told.
    pub icon: Option<&'static str>,
}

/// One glyph per mark, rule and bracket the screen draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyphs {
    /// A run waiting for an answer.
    pub needs_you: Glyph,
    /// A run in progress.
    pub working: Glyph,
    /// A run that has not started.
    pub scheduled: Glyph,
    /// A run that finished.
    pub done: Glyph,
    /// A run that was stopped.
    pub stopped: Glyph,
    /// A run that failed.
    pub failed: Glyph,
    /// A run that repeats on a schedule.
    pub recurring: Glyph,
    /// A state word this build does not know.
    pub unknown: Glyph,
    /// The mark in front of the focused row.
    pub focus_mark: Glyph,
    /// The mark in front of the chosen line of a panel list.
    pub overlay_mark: Glyph,
    /// The prompt in front of the composer.
    pub composer_prompt: Glyph,
    /// The mark that opens a bot's reply.
    pub reply: Glyph,
    /// A horizontal rule.
    pub rule: Glyph,
    /// The column between two panes.
    pub divider: Glyph,
    /// The dot between two pieces of one line.
    pub separator: Glyph,
    /// The mark that hangs a detail under the line it belongs to.
    pub nested: Glyph,
    /// An arrow pointing at a result.
    pub arrow_to: Glyph,
    /// An arrow pointing up.
    pub arrow_up: Glyph,
    /// An arrow pointing down.
    pub arrow_down: Glyph,
    /// The mark that stands for text cut short, which `clip` measures.
    pub ellipsis: Glyph,
    /// The mark that opens an item of a reply's list.
    pub list_bullet: Glyph,
    /// The bar a block quote's lines start with in a reply.
    pub quote_bar: Glyph,
    /// The mark after a bot that never ran, in the bots column.
    pub idle: Glyph,
    /// The mark before a folded group's heading.
    pub fold_closed: Glyph,
    /// The mark before a folded group's heading while the group is open.
    pub fold_open: Glyph,
    /// The top left corner of a pane's rounded rule.
    pub corner_top_left: Glyph,
    /// The top right corner of a pane's rounded rule.
    pub corner_top_right: Glyph,
    /// The bottom left corner of a pane's rounded rule.
    pub corner_bottom_left: Glyph,
    /// The bottom right corner of a pane's rounded rule.
    pub corner_bottom_right: Glyph,
    /// The mark in front of a bot's name in the empty chat and on the input frame. It is an icon
    /// alone, so without the Nerd Font it draws nothing.
    pub bot: Glyph,
    /// The mark in front of the checkout's branch on the chat's status line, an icon alone like
    /// the bot's.
    pub branch: Glyph,
}

/// The frames a moving mark steps through, with the ASCII frames drawn in their place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frames {
    /// The frames a Unicode terminal draws, in order.
    pub frames: &'static [&'static str],
    /// The ASCII frames a terminal draws where it cannot take the glyphs, in order.
    pub stand_ins: &'static [&'static str],
}

/// The border a panel draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderKind {
    /// One unbroken line on each side.
    Plain,
}

/// The border every panel draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Borders {
    /// The border of the panels the shell draws.
    pub panel: BorderKind,
}

/// The column widths the drawing code reads.
///
/// Sizes the key logic also reads stay in `metrics`, because a width the keys measure with has to
/// move with the key that reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spacing {
    /// The columns a chat detail's label takes.
    pub chat_detail_label: usize,
    /// The columns a palette entry's name takes.
    pub palette_name: usize,
}

/// Every value the screen draws with, one entry per line.
///
/// The structs inside are closed lists, so a role, a glyph or a width that the sheet does not
/// name does not compile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// The named colours every role draws in.
    pub colors: Inks,
    /// The ink and weights of every part that draws.
    pub roles: Roles,
    /// The marks, rules and brackets, each with its ASCII stand-in.
    pub glyphs: Glyphs,
    /// The frames the working mark steps through while a chat send is out.
    pub spinner: Frames,
    /// The border each panel draws.
    pub borders: Borders,
    /// The column widths the drawing code reads.
    pub spacing: Spacing,
    /// The pair each surface draws in, for a dark terminal and for a light one.
    pub surfaces: Surfaces,
}

/// The theme the screen draws in, picked by `--theme` or the theme list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeName {
    /// The sheet as written, for a terminal whose background the screen cannot know.
    #[default]
    System,
    /// The sheet with its quiet inks lifted for a dark background.
    Dark,
    /// The sheet with its quiet inks and its band made for a light background.
    Light,
    /// No colour at all, so every glyph and word carries its meaning alone.
    Mono,
}

impl ThemeName {
    /// Every theme, in the order the theme list draws them.
    pub const ALL: [ThemeName; 4] = [
        ThemeName::System,
        ThemeName::Dark,
        ThemeName::Light,
        ThemeName::Mono,
    ];

    /// The theme a `--theme` value names, or None for a value no theme answers to.
    pub fn parse(value: &str) -> Option<ThemeName> {
        match value {
            "system" => Some(ThemeName::System),
            "dark" => Some(ThemeName::Dark),
            "light" => Some(ThemeName::Light),
            "mono" => Some(ThemeName::Mono),
            _ => None,
        }
    }

    /// The word the theme list draws for the theme.
    pub fn label(self) -> &'static str {
        match self {
            ThemeName::System => "System",
            ThemeName::Dark => "Dark",
            ThemeName::Light => "Light",
            ThemeName::Mono => "Mono",
        }
    }
}

/// The colour tier a terminal can take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tier {
    /// The 16 terminal words.
    #[default]
    C16,
    /// The 256-colour table.
    C256,
    /// 24-bit colour.
    Rgb,
}

/// What one frame draws with: a sheet, a tier and the two drawing flags.
///
/// A component takes a look and never a value, so every colour, glyph and width it draws comes
/// from the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// The sheet every value comes from.
    sheet: &'static Sheet,
    /// The colour tier the terminal takes.
    tier: Tier,
    /// Draw without colour.
    mono: bool,
    /// Draw with the ASCII stand-ins.
    ascii: bool,
    /// Which side of mid grey the terminal's background sits on.
    polarity: Polarity,
    /// The truecolor fills derived from the reported page, in chrome, raised and selection order.
    fills: Option<[(u8, u8, u8); 3]>,
    /// Whether the guard let every surface through, false when it turned them all off.
    guarded: bool,
    /// The surface this look is scoped to, or none for the page itself.
    surface: Option<Surface>,
    /// Whether the selection draws no band, as when a panel holds the keys and the list's mark is
    /// hidden.
    held: bool,
    /// Whether the terminal is known to read an OSC 8 hyperlink pair, which a mono or an ASCII
    /// frame never writes.
    links: bool,
    /// Whether the working mark stands still, so the spinner returns the working glyph.
    still: bool,
    /// Whether the terminal was told it has a Nerd Font, so a glyph with an icon draws the icon.
    nerd_font: bool,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// A colour whose three tiers are the same terminal word.
const fn word(color: Color) -> Colour {
    Colour {
        c16: color,
        c256: color,
        rgb: color,
    }
}

/// A colour from the 256-colour table, drawn at that index at every tier.
pub const fn idx(n: u8) -> Colour {
    word(Color::Indexed(n))
}

/// A colour from `#rrggbb`, read at compile time so a bad hex fails the build at its line.
///
/// # Panics
///
/// Panics when the text is not a `#` and six hex digits.
pub const fn hex(text: &str) -> Colour {
    let bytes = text.as_bytes();
    if bytes.len() != 7 || bytes[0] != b'#' {
        panic!("a colour is #RRGGBB, with hex digits only");
    }
    let mut channels = [0u8; 3];
    let mut at = 0;
    while at < 3 {
        let high = hex_digit(bytes[1 + at * 2]);
        let low = hex_digit(bytes[2 + at * 2]);
        channels[at] = (high << 4) | low;
        at += 1;
    }
    word(Color::Rgb(channels[0], channels[1], channels[2]))
}

/// One hex digit's value, refusing anything a colour may not hold.
const fn hex_digit(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        b'A'..=b'F' => byte - b'A' + 10,
        _ => panic!("a colour is #RRGGBB, with hex digits only"),
    }
}

/// A colour with each tier taken from its argument, for a value that draws differently per tier.
pub const fn tiers(c16: Colour, c256: Colour, rgb: Colour) -> Colour {
    Colour {
        c16: c16.c16,
        c256: c256.c256,
        rgb: rgb.rgb,
    }
}

/// One surface's fill and its five inks, in the order the pair holds them.
pub const fn pair(
    fill: Colour,
    text: Colour,
    muted: Colour,
    question: Colour,
    working: Colour,
    failed: Colour,
) -> Pair {
    Pair {
        fill,
        text,
        muted,
        question,
        working,
        failed,
    }
}

/// A role drawn in one ink, with no weights and no background.
pub const fn role(ink: Ink) -> Role {
    Role {
        ink: Some(ink),
        on: None,
        weights: Modifier::empty(),
        weights16: Modifier::empty(),
    }
}

/// A role with no ink of its own, which patches the colours of what it lies on.
pub const fn on_top() -> Role {
    Role {
        ink: None,
        on: None,
        weights: Modifier::empty(),
        weights16: Modifier::empty(),
    }
}

/// A glyph and the ASCII stand-in that draws where a terminal cannot take the glyph.
pub const fn glyph(glyph: &'static str, stand_in: &'static str) -> Glyph {
    Glyph {
        glyph,
        stand_in,
        icon: None,
    }
}

/// A mark that exists only as a Nerd Font icon: no glyph and no stand-in, so a terminal that was
/// not told it has the font, and every ASCII frame, draw nothing in its place.
pub const fn icon(icon: &'static str) -> Glyph {
    Glyph {
        glyph: "",
        stand_in: "",
        icon: Some(icon),
    }
}

/// The slot a surface's derived fill takes, in chrome, raised and selection order.
const fn slot(surface: Surface) -> usize {
    match surface {
        Surface::Chrome | Surface::Ask => 0,
        Surface::Raised => 1,
        Surface::Selection => 2,
    }
}

/// The three channels of a colour's truecolor tier.
///
/// Every fill and ink the sheet writes for a surface is a `#rrggbb` value, so this reads the triple
/// it holds. A colour with no triple has nothing to measure, so it reads as black, and a pair whose
/// fill and text are both black holds a contrast of one, which the guard refuses.
const fn channels(colour: Color) -> (u8, u8, u8) {
    match colour {
        Color::Rgb(red, green, blue) => (red, green, blue),
        _ => (0, 0, 0),
    }
}

/// One channel's share of a relative luminance, the linear form WCAG measures contrast in.
fn linear(channel: u8) -> f64 {
    let value = f64::from(channel) / 255.0;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// The relative luminance of a colour, which is the quantity a contrast ratio compares.
fn luminance(colour: (u8, u8, u8)) -> f64 {
    0.2126 * linear(colour.0) + 0.7152 * linear(colour.1) + 0.0722 * linear(colour.2)
}

/// The polarity a page holds, read from the luminance the contrast ratio measures.
///
/// A page at 0.18 is about where black text and white text hold the same contrast on it, so from
/// there up the dark inks of the light pairs read better and below it the light inks of the dark
/// pairs do.
pub fn polarity_of(page: (u8, u8, u8)) -> Polarity {
    if luminance(page) >= 0.18 {
        Polarity::Light
    } else {
        Polarity::Dark
    }
}

/// The WCAG contrast ratio between two colours, from one to twenty one.
fn contrast(one: (u8, u8, u8), other: (u8, u8, u8)) -> f64 {
    let (one, other) = (luminance(one), luminance(other));
    let (light, dark) = if one >= other {
        (one, other)
    } else {
        (other, one)
    };
    (light + 0.05) / (dark + 0.05)
}

/// The contrast a surface's fill aims at when it is derived from the page.
///
/// The targets rise with the plane, so a panel reads above the page and a picked row reads above
/// the panel. Ask draws through chrome, so it takes the chrome target.
fn target(polarity: Polarity, surface: Surface) -> f64 {
    match surface {
        Surface::Chrome | Surface::Ask => match polarity {
            Polarity::Dark => 1.26,
            Polarity::Light => 1.33,
        },
        Surface::Raised => match polarity {
            Polarity::Dark => 1.10,
            Polarity::Light => 1.21,
        },
        Surface::Selection => match polarity {
            Polarity::Dark => 1.46,
            Polarity::Light => 1.47,
        },
    }
}

/// The fill a surface takes when the page is known: the first mix of the page toward the far end of
/// the range that clears the surface's target.
///
/// The mix walks in thousandths, so a fill is measured against the page rather than picked by hand
/// for one background, and a page at either extreme still lands on a fill. A page no mix can lift
/// off takes the far end, which is the most contrast the mix can offer.
fn derive(page: (u8, u8, u8), polarity: Polarity, target: f64) -> (u8, u8, u8) {
    let end = match polarity {
        Polarity::Dark => 255.0,
        Polarity::Light => 0.0,
    };
    let mut mix = page;
    for step in 0..=1000 {
        let t = f64::from(step) / 1000.0;
        mix = (
            (f64::from(page.0) + t * (end - f64::from(page.0))).round() as u8,
            (f64::from(page.1) + t * (end - f64::from(page.1))).round() as u8,
            (f64::from(page.2) + t * (end - f64::from(page.2))).round() as u8,
        );
        if contrast(page, mix) >= target {
            break;
        }
    }
    mix
}

/// Whether one pair holds up on its fill, which is what a surface must do to draw at all.
///
/// The fill has to move away from the page, because a fill that sinks into it is not a surface at
/// all. The text then has to clear the reading contrast and the four state inks a softer one, so a
/// graded plane never costs a reader a word.
fn pair_passes(page: (u8, u8, u8), polarity: Polarity, fill: (u8, u8, u8), pair: &Pair) -> bool {
    let lifts = match polarity {
        Polarity::Dark => luminance(fill) > luminance(page),
        Polarity::Light => luminance(fill) < luminance(page),
    };
    let soft = [pair.muted, pair.question, pair.working, pair.failed];
    lifts
        && contrast(fill, page) >= 1.05
        && contrast(channels(pair.text.rgb), fill) >= 4.5
        && soft
            .iter()
            .all(|ink| contrast(channels(ink.rgb), fill) >= 3.0)
}

/// Whether all three pairs hold up on their fills.
///
/// All or none, so a frame never grades one plane and leaves another at the page, which a reader
/// would take for a drawing fault rather than a surface.
fn pairs_pass(
    page: (u8, u8, u8),
    polarity: Polarity,
    fills: [(u8, u8, u8); 3],
    set: &PairSet,
) -> bool {
    let pairs = [set.chrome, set.raised, set.selection];
    pairs
        .iter()
        .zip(fills)
        .all(|(pair, fill)| pair_passes(page, polarity, fill, pair))
}

/// The ink a role draws in on a surface, given the pair that surface holds.
///
/// The inks that carry a state read from the pair, so a state keeps its contrast on any fill. The
/// rest keep their sheet ink, because they are the sheet's own art: a tile's letter, a quoted word,
/// an added line. The match names every ink with no catch-all, so a new ink cannot reach a surface
/// without a slot of its own.
fn surface_ink(pair: Pair, inks: &Inks, ink: Ink) -> Colour {
    match ink {
        Ink::Text | Ink::Unknown => pair.text,
        Ink::Dim | Ink::Scheduled | Ink::Done | Ink::Stopped | Ink::Recurring => pair.muted,
        Ink::Stale | Ink::Working => pair.working,
        Ink::NeedsYou => pair.question,
        Ink::Error | Ink::Failed => pair.failed,
        Ink::TileInk
        | Ink::TileBand
        | Ink::Code
        | Ink::Keyword
        | Ink::Literal
        | Ink::Added
        | Ink::Accent
        | Ink::TabInk
        | Ink::TabFill => inks.get(ink),
    }
}

impl Inks {
    /// The colour for an ink, so a caller can reach every ink without naming each field.
    pub const fn get(&self, ink: Ink) -> Colour {
        match ink {
            Ink::Text => self.text,
            Ink::Dim => self.dim,
            Ink::Accent => self.accent,
            Ink::Stale => self.stale,
            Ink::Error => self.error,
            Ink::NeedsYou => self.needs_you,
            Ink::Working => self.working,
            Ink::Scheduled => self.scheduled,
            Ink::Done => self.done,
            Ink::Stopped => self.stopped,
            Ink::Failed => self.failed,
            Ink::Recurring => self.recurring,
            Ink::Unknown => self.unknown,
            Ink::TileInk => self.tile_ink,
            Ink::TileBand => self.tile_band,
            Ink::Code => self.code,
            Ink::Keyword => self.keyword,
            Ink::Literal => self.literal,
            Ink::Added => self.added,
            Ink::TabInk => self.tab_ink,
            Ink::TabFill => self.tab_fill,
        }
    }
}

impl Tier {
    /// The value this tier takes out of a colour.
    const fn of(self, colour: Colour) -> Color {
        match self {
            Tier::C16 => colour.c16,
            Tier::C256 => colour.c256,
            Tier::Rgb => colour.rgb,
        }
    }
}

impl Role {
    /// This role with one more weight at every tier.
    const fn weigh(self, weight: Modifier) -> Role {
        Role {
            ink: self.ink,
            on: self.on,
            weights: self.weights.union(weight),
            weights16: self.weights16,
        }
    }

    /// This role with one more weight at the 16-colour tier only.
    const fn narrow(self, weight: Modifier) -> Role {
        Role {
            ink: self.ink,
            on: self.on,
            weights: self.weights,
            weights16: self.weights16.union(weight),
        }
    }

    /// Adds bold at every tier.
    pub const fn bold(self) -> Role {
        self.weigh(Modifier::BOLD)
    }

    /// Adds dim at every tier.
    pub const fn dim(self) -> Role {
        self.weigh(Modifier::DIM)
    }

    /// Adds italic at every tier.
    pub const fn italic(self) -> Role {
        self.weigh(Modifier::ITALIC)
    }

    /// Adds an underline at every tier.
    pub const fn underlined(self) -> Role {
        self.weigh(Modifier::UNDERLINED)
    }

    /// Adds reverse video at every tier.
    pub const fn reversed(self) -> Role {
        self.weigh(Modifier::REVERSED)
    }

    /// Adds bold at the 16-colour tier only, where a colour alone cannot carry the meaning.
    pub const fn bold16(self) -> Role {
        self.narrow(Modifier::BOLD)
    }

    /// Adds dim at the 16-colour tier only.
    pub const fn dim16(self) -> Role {
        self.narrow(Modifier::DIM)
    }

    /// Adds italic at the 16-colour tier only.
    pub const fn italic16(self) -> Role {
        self.narrow(Modifier::ITALIC)
    }

    /// Adds an underline at the 16-colour tier only.
    pub const fn underlined16(self) -> Role {
        self.narrow(Modifier::UNDERLINED)
    }

    /// Adds reverse video at the 16-colour tier only.
    pub const fn reversed16(self) -> Role {
        self.narrow(Modifier::REVERSED)
    }

    /// Draws the role on one background ink.
    pub const fn on(self, ink: Ink) -> Role {
        Role {
            ink: self.ink,
            on: Some(ink),
            weights: self.weights,
            weights16: self.weights16,
        }
    }
}

impl Look {
    /// A look over one sheet, at one tier, with the two drawing flags.
    pub const fn new(sheet: &'static Sheet, tier: Tier, mono: bool, ascii: bool) -> Look {
        Look {
            sheet,
            tier,
            mono,
            ascii,
            polarity: Polarity::Dark,
            fills: None,
            guarded: true,
            surface: None,
            held: false,
            links: false,
            still: false,
            nerd_font: false,
        }
    }

    /// This look attached to what the terminal reported about its background.
    ///
    /// A terminal that answers lets the fills be derived from the page it draws on, so a panel
    /// lifts off that page instead of off a grey the sheet guessed. A terminal that stays silent
    /// keeps the fixed greys, which nothing measured, so they stand and the surfaces draw.
    pub fn grounded(mut self, ground: Ground) -> Look {
        self.polarity = ground.polarity;
        let Some(page) = ground.page else {
            self.fills = None;
            self.guarded = true;
            return self;
        };
        let set = *self.pair_set();
        // Chrome, raised, then selection, which is the order the fills are drawn in and the guard
        // reads them in.
        let derived = [
            derive(page, self.polarity, target(self.polarity, Surface::Chrome)),
            derive(page, self.polarity, target(self.polarity, Surface::Raised)),
            derive(
                page,
                self.polarity,
                target(self.polarity, Surface::Selection),
            ),
        ];
        // The two table tiers draw a fixed grey, so the guard measures the grey they draw, while
        // truecolor measures the fill the derivation chose.
        let drawn = match self.tier {
            Tier::Rgb => derived,
            Tier::C256 | Tier::C16 => [
                channels(set.chrome.fill.rgb),
                channels(set.raised.fill.rgb),
                channels(set.selection.fill.rgb),
            ],
        };
        self.fills = match self.tier {
            Tier::Rgb => Some(derived),
            Tier::C256 | Tier::C16 => None,
        };
        self.guarded = pairs_pass(page, self.polarity, drawn, &set);
        self
    }

    /// This look scoped to one surface, so the parts drawn under it take that plane's colours.
    ///
    /// A later `on` replaces the earlier one, because a part drawn inside a panel is drawn on the
    /// innermost plane, and the plane around it is only what the part lies over.
    pub const fn on(self, surface: Surface) -> Look {
        Look {
            sheet: self.sheet,
            tier: self.tier,
            mono: self.mono,
            ascii: self.ascii,
            polarity: self.polarity,
            fills: self.fills,
            guarded: self.guarded,
            surface: Some(surface),
            held: self.held,
            links: self.links,
            still: self.still,
            nerd_font: self.nerd_font,
        }
    }

    /// The look an open ask draws with: the ask surface where this look stands on the page or on a
    /// raised sheet, so the ask reads as the one filled block of a detail pane, and this look
    /// unchanged on any other plane.
    pub const fn asking(self) -> Look {
        match self.surface {
            None | Some(Surface::Raised) => self.on(Surface::Ask),
            _ => self,
        }
    }

    /// The look a list behind an open panel draws with, where the selection surface draws no band,
    /// so the selected row keeps its weight and its page inks and no fill marks it.
    pub const fn held(self) -> Look {
        Look {
            sheet: self.sheet,
            tier: self.tier,
            mono: self.mono,
            ascii: self.ascii,
            polarity: self.polarity,
            fills: self.fills,
            guarded: self.guarded,
            surface: self.surface,
            held: true,
            links: self.links,
            still: self.still,
            nerd_font: self.nerd_font,
        }
    }

    /// This look with the working mark held still when `on`, so the spinner returns the working
    /// glyph rather than a frame.
    pub const fn stilled(self, on: bool) -> Look {
        Look { still: on, ..self }
    }

    /// This look with the Nerd Font icons drawn when `on`, so a glyph that carries an icon draws
    /// the icon in its place. An ASCII frame still draws the stand-in.
    pub const fn with_nerd_font(self, on: bool) -> Look {
        Look {
            nerd_font: on,
            ..self
        }
    }

    /// This look with the terminal's link support set to `on`.
    ///
    /// The bit records only what the environment learned about the terminal, so `links` still
    /// answers false under a mono or an ASCII frame, where a link is never written.
    pub const fn linked(self, on: bool) -> Look {
        Look {
            sheet: self.sheet,
            tier: self.tier,
            mono: self.mono,
            ascii: self.ascii,
            polarity: self.polarity,
            fills: self.fills,
            guarded: self.guarded,
            surface: self.surface,
            held: self.held,
            links: on,
            still: self.still,
            nerd_font: self.nerd_font,
        }
    }

    /// Whether this look may wrap a web link in an OSC 8 hyperlink pair.
    ///
    /// A mono frame draws every meaning in its words and glyphs alone, and an ASCII frame keeps
    /// every byte below 0x80, so neither one writes a link.
    pub fn links(&self) -> bool {
        self.links && !self.mono && !self.ascii
    }

    /// Whether the surfaces draw at this look: a set the guard let through, at a tier that can hold
    /// a background, with neither colour nor glyphs dropped.
    ///
    /// A 16-colour terminal has no grey to lift with, and mono and an ASCII frame hold no
    /// background at all, so in each the page draws alone and every component keeps the style it
    /// had.
    pub fn surfaces(&self) -> bool {
        self.guarded && !self.mono && !self.ascii && self.tier != Tier::C16
    }

    /// The colour behind a surface, or none where the surfaces draw nothing.
    ///
    /// The derived fill is the one measured against the page, so it is drawn at truecolor alone.
    /// The two table tiers hold no page to measure, so they take the sheet's fixed grey for the
    /// surface.
    pub fn fill(&self, surface: Surface) -> Option<Color> {
        // A held look draws a list behind an open panel, where the focus mark is hidden, so the
        // band under it goes too and the row keeps its selected weight alone.
        if self.held && surface == Surface::Selection {
            return None;
        }
        if !self.surfaces() {
            return None;
        }
        if let (Tier::Rgb, Some(fills)) = (self.tier, self.fills) {
            let (red, green, blue) = fills[slot(surface)];
            return Some(Color::Rgb(red, green, blue));
        }
        Some(self.tier.of(self.pair(surface).fill))
    }

    /// Whether a line stands on a surface's fill: its own style carries it, as a line styled whole
    /// does, or one of its spans does. Where the surface draws no fill no line stands on it.
    pub fn stands_on(&self, line: &ratatui::text::Line<'_>, surface: Surface) -> bool {
        let Some(fill) = self.fill(surface) else {
            return false;
        };
        line.style.bg == Some(fill) || line.spans.iter().any(|span| span.style.bg == Some(fill))
    }

    /// The style a surface's whole rectangle is painted with: its fill, or none where the surfaces
    /// draw nothing. A part paints the blanks between its runs with it, so no component names a
    /// colour of its own.
    pub fn surface_style(&self, surface: Surface) -> Style {
        match self.fill(surface) {
            Some(fill) => Style::new().bg(fill),
            None => Style::new(),
        }
    }

    /// The style for one role.
    ///
    /// The picker names the field, `|roles| roles.tab_active`, so no lookup by string exists and a
    /// role the sheet does not hold does not compile.
    pub fn role(&self, pick: impl Fn(&Roles) -> Role) -> Style {
        let role = pick(&self.sheet.roles);
        let mut style = Style::new();
        if let Some(ink) = role.ink {
            style = style.fg(self.tier.of(self.sheet.colors.get(ink)));
        }
        if let Some(ink) = role.on {
            style = style.bg(self.tier.of(self.sheet.colors.get(ink)));
        }
        style = style.add_modifier(role.weights);
        if self.tier == Tier::C16 {
            style = style.add_modifier(role.weights16);
        }
        // A role that names its own background patches the cells it lies over, so the surface
        // reaches only a part drawn straight on it and a selected row keeps the ink beneath it.
        if let Some(surface) = self.surface.filter(|_| role.on.is_none()) {
            if let Some(fill) = self.fill(surface) {
                // The sheet's ink was chosen against the page, so on a surface it is swapped for
                // the pair ink that was chosen against that fill.
                style = style.bg(fill);
                if let Some(ink) = role.ink {
                    let pair = self.pair(surface);
                    style = style.fg(self.tier.of(surface_ink(pair, &self.sheet.colors, ink)));
                }
            }
        }
        if self.mono {
            // Mono drops every colour after the sheet is resolved, so no value can put one back,
            // and it keeps both weight sets, so a meaning colour carried still shows.
            style = Style::new()
                .add_modifier(role.weights)
                .add_modifier(role.weights16);
        }
        style
    }

    /// Whether a role draws a background at this look's tier.
    ///
    /// A part that needs a background to read, such as the initial tile, draws a bracketed
    /// stand-in where the tier has none, because mono drops every background and a tier can leave
    /// a band to the terminal's own.
    pub fn filled(&self, pick: impl Fn(&Roles) -> Role) -> bool {
        let role = pick(&self.sheet.roles);
        !self.mono
            && role
                .on
                .is_some_and(|ink| self.tier.of(self.sheet.colors.get(ink)) != Color::Reset)
    }

    /// Whether the band a role names draws at this look.
    ///
    /// A band is a background, so it shows only where the look keeps one: never under mono, never
    /// at the 16-colour tier whose pair falls back to the terminal's own background and never in
    /// an ASCII frame, where the mark in front of the turn carries it alone.
    pub fn banded(&self, pick: impl Fn(&Roles) -> Role) -> bool {
        !self.ascii && self.filled(pick)
    }

    /// The glyph for one sheet entry: its ASCII stand-in under `ascii`, its Nerd Font icon on a look
    /// told the font is there, and the glyph itself otherwise.
    pub fn glyph(&self, pick: impl Fn(&Glyphs) -> Glyph) -> &'static str {
        let glyph = pick(&self.sheet.glyphs);
        if self.ascii {
            glyph.stand_in
        } else if self.nerd_font {
            glyph.icon.unwrap_or(glyph.glyph)
        } else {
            glyph.glyph
        }
    }

    /// The spinner frame for an instant in milliseconds, one step per quarter second, wrapping.
    ///
    /// The frame is read from the instant rather than counted, so the same instant always draws
    /// the same frame and a test can name it.
    pub fn spinner(&self, at_ms: i64) -> &'static str {
        if self.still {
            return self.glyph(|glyphs| glyphs.working);
        }
        let frames = if self.ascii {
            self.sheet.spinner.stand_ins
        } else {
            self.sheet.spinner.frames
        };
        let step = at_ms
            .div_euclid(SPINNER_STEP_MS)
            .rem_euclid(frames.len() as i64) as usize;
        frames[step]
    }

    /// The column widths the drawing code reads.
    pub fn spacing(&self) -> &'static Spacing {
        &self.sheet.spacing
    }

    /// The bordered box a panel draws its rows inside.
    ///
    /// The match names every border kind the sheet holds, so a new kind cannot reach a panel
    /// without a shape of its own. The padding is the one the palette measures its inner rows
    /// with, so the box and the arithmetic that stands in for it cannot drift apart.
    pub fn panel_box(&self) -> Block<'static> {
        match self.sheet.borders.panel {
            BorderKind::Plain => Block::bordered().padding(Padding::horizontal(PANEL_PADDING)),
        }
    }

    /// The pairs this look's polarity draws in.
    fn pair_set(&self) -> &'static PairSet {
        match self.polarity {
            Polarity::Dark => &self.sheet.surfaces.dark,
            Polarity::Light => &self.sheet.surfaces.light,
        }
    }

    /// The pair one surface draws in.
    ///
    /// Ask draws through chrome, so a question keeps the frame's own colours rather than inventing
    /// a fourth plane.
    fn pair(&self, surface: Surface) -> Pair {
        let set = self.pair_set();
        match surface {
            Surface::Chrome | Surface::Ask => set.chrome,
            Surface::Raised => set.raised,
            Surface::Selection => set.selection,
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::style::sheet::SHEET;

    /// Every ink, so a sweep can try each one without naming a role.
    const INKS: [Ink; 21] = [
        Ink::Text,
        Ink::Dim,
        Ink::Accent,
        Ink::Stale,
        Ink::Error,
        Ink::NeedsYou,
        Ink::Working,
        Ink::Scheduled,
        Ink::Done,
        Ink::Stopped,
        Ink::Failed,
        Ink::Recurring,
        Ink::Unknown,
        Ink::TileInk,
        Ink::TileBand,
        Ink::Code,
        Ink::Keyword,
        Ink::Literal,
        Ink::Added,
        Ink::TabInk,
        Ink::TabFill,
    ];

    /// Every surface, so a sweep can try each one.
    const SURFACES: [Surface; 4] = [
        Surface::Chrome,
        Surface::Raised,
        Surface::Selection,
        Surface::Ask,
    ];

    /// A hex reads six digits of either case into one colour at all three tiers, so a palette line
    /// cannot depend on which tier the terminal takes.
    #[test]
    fn hex_reads_six_digits() {
        let grey = hex("#808080");
        assert_eq!(
            Tier::C16.of(grey),
            Color::Rgb(128, 128, 128),
            "the grey at the 16-colour tier"
        );
        assert_eq!(
            Tier::C256.of(grey),
            Color::Rgb(128, 128, 128),
            "the grey at the 256-colour tier"
        );
        assert_eq!(
            Tier::Rgb.of(grey),
            Color::Rgb(128, 128, 128),
            "the grey at the truecolor tier"
        );
        assert_eq!(
            Tier::Rgb.of(hex("#0A0b0C")),
            Color::Rgb(10, 11, 12),
            "upper and lower case digits read alike"
        );
    }

    /// A colour of the wrong length panics at the line that holds it, so a truncated value cannot
    /// reach a frame as a colour of its own.
    #[test]
    #[should_panic(expected = "a colour is #RRGGBB")]
    fn hex_refuses_a_short_value() {
        let _ = hex("#80808");
    }

    /// A digit outside the hex set panics at the line that holds it, so a typo cannot reach a frame
    /// as a colour of its own.
    #[test]
    #[should_panic(expected = "a colour is #RRGGBB")]
    fn hex_refuses_a_bad_digit() {
        let _ = hex("#80808g");
    }

    /// Each tier takes its own argument, so one value can draw as a terminal word, a table index
    /// or a channel triple, which is the whole reason the three arguments exist.
    #[test]
    fn tiers_reads_one_value_per_tier() {
        let colour = tiers(RED, idx(244), hex("#808080"));
        assert_eq!(
            Tier::C16.of(colour),
            Color::Red,
            "the 16-colour tier takes the terminal word"
        );
        assert_eq!(
            Tier::C256.of(colour),
            Color::Indexed(244),
            "the 256-colour tier takes the table index"
        );
        assert_eq!(
            Tier::Rgb.of(colour),
            Color::Rgb(128, 128, 128),
            "the truecolor tier takes the channel triple"
        );
    }

    /// A role resolves its colours at the look's own tier, so a sheet line that names three values
    /// draws the one each terminal can show and never the 16-colour word everywhere.
    #[test]
    fn role_resolves_each_tier() {
        let mut copy = SHEET;
        copy.colors.dim = tiers(RED, idx(244), hex("#808080"));
        let sheet: &'static Sheet = Box::leak(Box::new(copy));
        for (tier, want) in [
            (Tier::C16, Color::Red),
            (Tier::C256, Color::Indexed(244)),
            (Tier::Rgb, Color::Rgb(128, 128, 128)),
        ] {
            let look = Look::new(sheet, tier, false, false);
            assert_eq!(
                look.role(|_| role(Ink::Dim)).fg,
                Some(want),
                "the foreground at {tier:?}"
            );
            assert_eq!(
                look.role(|_| role(Ink::Text).on(Ink::Dim)).bg,
                Some(want),
                "the background at {tier:?}"
            );
        }
    }

    /// A weight the 16-colour tier holds alone carries a meaning its colour cannot, while the
    /// richer tiers leave it off so a weight and an ink never say the same thing twice.
    #[test]
    fn sixteen_colour_weights_hold_only_at_sixteen() {
        let dim = role(Ink::Dim).dim16();
        let sixteen = Look::new(&SHEET, Tier::C16, false, false).role(|_| dim);
        let table = Look::new(&SHEET, Tier::C256, false, false).role(|_| dim);
        let truecolor = Look::new(&SHEET, Tier::Rgb, false, false).role(|_| dim);
        assert!(
            sixteen.add_modifier.contains(Modifier::DIM),
            "the 16-colour tier drops the weight its colour cannot carry"
        );
        assert_eq!(
            table.fg,
            Some(SHEET.colors.dim.c256),
            "the dim ink does not reach the 256-colour tier"
        );
        assert!(
            !table.add_modifier.contains(Modifier::DIM),
            "the 256-colour tier takes a weight its colour already carries"
        );
        assert!(
            !truecolor.add_modifier.contains(Modifier::DIM),
            "the truecolor tier takes a weight its colour already carries"
        );
    }

    /// A background a role names reaches the style, so a part can patch the colours of what it
    /// lies on.
    #[test]
    fn on_sets_the_background() {
        let style =
            Look::new(&SHEET, Tier::C256, false, false).role(|_| role(Ink::Text).on(Ink::Dim));
        assert_eq!(
            style.bg,
            Some(SHEET.colors.dim.c256),
            "the dim ink drawn behind text"
        );
    }

    /// A part that needs a band behind it reads the tier's own background, so the shown bot's tile
    /// draws its bracketed stand-in where the tier holds none: past the sixteen words, and never
    /// under mono.
    #[test]
    fn filled_reads_the_band_a_tier_holds() {
        let tile_band = |look: &Look| look.filled(|roles| roles.tile_selected);
        assert!(
            !tile_band(&Look::new(&SHEET, Tier::C16, false, false)),
            "the 16-colour tier holds no band for the tile"
        );
        assert!(
            tile_band(&Look::new(&SHEET, Tier::C256, false, false)),
            "the 256-colour tier holds the band"
        );
        assert!(
            tile_band(&Look::new(&SHEET, Tier::Rgb, false, false)),
            "the truecolor tier holds the band"
        );
        for tier in [Tier::C16, Tier::C256, Tier::Rgb] {
            assert!(
                !tile_band(&Look::new(&SHEET, tier, true, false)),
                "mono drops the band at {tier:?}"
            );
        }
        // A role with no background at all asks for the stand-in at every tier.
        assert!(
            !Look::new(&SHEET, Tier::Rgb, false, false).filled(|roles| roles.row),
            "a role on no background fills no band"
        );
    }

    /// Mono drops both colours at every tier and keeps the 16-colour weights, so a meaning never
    /// rides on a colour that a mono terminal cannot draw.
    #[test]
    fn mono_drops_colour_at_every_tier() {
        for tier in [Tier::C16, Tier::C256, Tier::Rgb] {
            let style =
                Look::new(&SHEET, tier, true, false).role(|_| role(Ink::Dim).on(Ink::Text).dim16());
            assert_eq!(style.fg, None, "a foreground survives mono at {tier:?}");
            assert_eq!(style.bg, None, "a background survives mono at {tier:?}");
            assert!(
                style.add_modifier.contains(Modifier::DIM),
                "the 16-colour weight is lost under mono at {tier:?}"
            );
        }
    }

    /// The exact foreground and weights each designed role resolves to at every tier, so a palette
    /// line that drifts from the design, or a weight that reaches a tier it does not belong to,
    /// fails here rather than in a frame a reader has to eyeball.
    #[test]
    fn vr_01_theme_roles_hold_the_designed_values() {
        // Muted: one inactive grey, the terminal's own foreground dimmed where a colour cannot carry it.
        for (tier, fg, dim) in [
            (Tier::C16, Some(Color::Reset), true),
            (Tier::C256, Some(Color::Indexed(246)), false),
            (Tier::Rgb, Some(Color::Rgb(0x99, 0x99, 0x99)), false),
        ] {
            let style = Look::new(&SHEET, tier, false, false).role(|r| r.pane_rule);
            assert_eq!(style.fg, fg, "muted at {tier:?}");
            assert_eq!(style.add_modifier.contains(Modifier::DIM), dim);
            assert!(!style.add_modifier.contains(Modifier::BOLD));
        }
        let muted = Look::new(&SHEET, Tier::C256, true, false).role(|r| r.pane_rule);
        assert_eq!(muted.fg, None, "muted keeps a colour under mono");
        assert!(
            muted.add_modifier.contains(Modifier::DIM),
            "muted loses its dim under mono"
        );

        // Attention: Claude orange, bold only where the sixteen words hold no orange.
        for (tier, fg, bold) in [
            (Tier::C16, Some(Color::Yellow), true),
            (Tier::C256, Some(Color::Indexed(173)), false),
            (Tier::Rgb, Some(Color::Rgb(0xd7, 0x77, 0x57)), false),
        ] {
            let style = Look::new(&SHEET, tier, false, false).role(|r| r.mark_needs_you);
            assert_eq!(style.fg, fg, "attention at {tier:?}");
            assert_eq!(style.add_modifier.contains(Modifier::BOLD), bold);
            assert!(!style.add_modifier.contains(Modifier::DIM));
        }
        let attention = Look::new(&SHEET, Tier::C256, true, false).role(|r| r.mark_needs_you);
        assert_eq!(attention.fg, None, "attention keeps a colour under mono");
        assert!(
            attention.add_modifier.contains(Modifier::BOLD),
            "attention loses its bold under mono"
        );

        // Working: the accent's blue-violet and no weight, so a mono frame reads it by its glyph
        // alone.
        for (tier, fg) in [
            (Tier::C16, Some(Color::LightBlue)),
            (Tier::C256, Some(Color::Indexed(147))),
            (Tier::Rgb, Some(Color::Rgb(0xb1, 0xb9, 0xf9))),
        ] {
            let style = Look::new(&SHEET, tier, false, false).role(|r| r.mark_working);
            assert_eq!(style.fg, fg, "working at {tier:?}");
            assert!(!style.add_modifier.contains(Modifier::BOLD));
            assert!(!style.add_modifier.contains(Modifier::DIM));
        }
        let working = Look::new(&SHEET, Tier::C256, true, false).role(|r| r.mark_working);
        assert_eq!(working.fg, None, "working keeps a colour under mono");
        assert!(!working.add_modifier.contains(Modifier::BOLD));
        assert!(!working.add_modifier.contains(Modifier::DIM));

        // Done: the muted values again, so a run that finished reads as quiet as the rule above it.
        for (tier, fg, dim) in [
            (Tier::C16, Some(Color::Reset), true),
            (Tier::C256, Some(Color::Indexed(246)), false),
            (Tier::Rgb, Some(Color::Rgb(0x99, 0x99, 0x99)), false),
        ] {
            let style = Look::new(&SHEET, tier, false, false).role(|r| r.mark_done);
            assert_eq!(style.fg, fg, "done at {tier:?}");
            assert_eq!(style.add_modifier.contains(Modifier::DIM), dim);
            assert!(!style.add_modifier.contains(Modifier::BOLD));
        }

        // Error: the error pink and no weight, so the glyph and the word carry it without colour.
        for (tier, fg) in [
            (Tier::C16, Some(Color::Red)),
            (Tier::C256, Some(Color::Indexed(204))),
            (Tier::Rgb, Some(Color::Rgb(0xff, 0x6b, 0x80))),
        ] {
            let style = Look::new(&SHEET, tier, false, false).role(|r| r.mark_failed);
            assert_eq!(style.fg, fg, "error at {tier:?}");
            assert!(!style.add_modifier.contains(Modifier::BOLD));
            assert!(!style.add_modifier.contains(Modifier::DIM));
        }

        // Text: the terminal's own foreground at every tier, so the reader's palette wins. Accent:
        // one blue-violet that marks focus alone, the terminal's own light blue at sixteen colours.
        for (tier, blue) in [
            (Tier::C16, Color::LightBlue),
            (Tier::C256, Color::Indexed(147)),
            (Tier::Rgb, Color::Rgb(0xb1, 0xb9, 0xf9)),
        ] {
            let text = Look::new(&SHEET, tier, false, false).role(|r| r.row);
            assert_eq!(text.fg, Some(Color::Reset), "text at {tier:?}");
            let accent = Look::new(&SHEET, tier, false, false).role(|r| r.composer_rule_typing);
            assert_eq!(accent.fg, Some(blue), "accent at {tier:?}");
            assert!(
                accent.add_modifier.contains(Modifier::BOLD),
                "accent loses its bold at {tier:?}"
            );
        }

        // Glyphs: the Unicode mark a reader sees, then the ASCII one that stands in for it.
        for (ascii, glyphs) in [
            (false, ["●", "◑", "◌", "⊘", "❯", "❯"]),
            (true, ["!", "*", "o", "-", ">", ">"]),
        ] {
            let look = Look::new(&SHEET, Tier::C16, false, ascii);
            assert_eq!(look.glyph(|g| g.needs_you), glyphs[0], "needs_you {ascii}");
            assert_eq!(look.glyph(|g| g.working), glyphs[1], "working {ascii}");
            assert_eq!(look.glyph(|g| g.scheduled), glyphs[2], "scheduled {ascii}");
            assert_eq!(look.glyph(|g| g.stopped), glyphs[3], "stopped {ascii}");
            assert_eq!(
                look.glyph(|g| g.focus_mark),
                glyphs[4],
                "focus_mark {ascii}"
            );
            assert_eq!(
                look.glyph(|g| g.composer_prompt),
                glyphs[5],
                "composer {ascii}"
            );
        }
    }

    /// A frame is read from the instant rather than counted, so one instant draws one frame, a
    /// step holds a quarter second and the last frame wraps back to the first.
    #[test]
    fn tx_07_spinner_steps_every_quarter_second() {
        let unicode = Look::new(&SHEET, Tier::C16, false, false);
        assert_eq!(unicode.spinner(0), "⠋", "the first frame");
        assert_eq!(unicode.spinner(249), "⠋", "a step holds to the last ms");
        assert_eq!(unicode.spinner(250), "⠙", "the second frame");
        assert_eq!(unicode.spinner(500), "⠹", "the third frame");
        assert_eq!(unicode.spinner(2_500), "⠋", "ten frames wrap");
        let ascii = Look::new(&SHEET, Tier::C16, false, true);
        assert_eq!(ascii.spinner(0), "|", "the first ASCII frame");
        assert_eq!(ascii.spinner(250), "/", "the second ASCII frame");
        assert_eq!(ascii.spinner(500), "-", "the third ASCII frame");
        assert_eq!(ascii.spinner(750), "\\", "a backslash draws fourth");
        assert_eq!(ascii.spinner(1_000), "|", "four frames wrap");
    }

    /// A glyph that carries a Nerd Font icon draws the icon only on a look told the font is there,
    /// its own mark without the font and its stand-in in an ASCII frame whatever the font, so a
    /// terminal without the font never shows a missing-glyph box.
    #[test]
    fn an_icon_draws_only_under_the_nerd_font() {
        let plain = Look::new(&SHEET, Tier::C16, false, false);
        let font = plain.with_nerd_font(true);
        let ascii = Look::new(&SHEET, Tier::C16, false, true).with_nerd_font(true);
        assert_eq!(font.glyph(|glyphs| glyphs.bot), "\u{f06a9}", "the bot icon");
        assert_eq!(
            font.glyph(|glyphs| glyphs.branch),
            "\u{e0a0}",
            "the branch icon"
        );
        // The bot and the branch carry no mark of their own, so without the font they draw none.
        assert_eq!(plain.glyph(|glyphs| glyphs.bot), "");
        assert_eq!(plain.glyph(|glyphs| glyphs.branch), "");
        assert_eq!(ascii.glyph(|glyphs| glyphs.bot), "");
        // A glyph with no icon draws its own mark under the font.
        assert_eq!(font.glyph(|glyphs| glyphs.needs_you), "●");
        assert_eq!(ascii.glyph(|glyphs| glyphs.needs_you), "!");
    }

    /// A still look draws the working glyph at every instant, its ASCII stand-in under ASCII, so
    /// the mark never steps.
    #[test]
    fn a_still_look_draws_the_working_glyph() {
        let still = Look::new(&SHEET, Tier::C16, false, false).stilled(true);
        let working = still.glyph(|glyphs| glyphs.working);
        for at in [0, 250, 500, 2_500] {
            assert_eq!(still.spinner(at), working, "at {at}");
        }
        let ascii = Look::new(&SHEET, Tier::C16, false, true).stilled(true);
        assert_eq!(ascii.spinner(250), ascii.glyph(|glyphs| glyphs.working));
    }

    /// A role with no background of its own takes the surface fill, and every ink drawn over a
    /// surface is a colour that surface holds, so no cell on a surface falls back to the terminal's
    /// own palette.
    #[test]
    fn dl_01_no_role_on_a_surface_resolves_to_reset() {
        for tier in [Tier::C256, Tier::Rgb] {
            for polarity in [Polarity::Dark, Polarity::Light] {
                let look = Look::new(&SHEET, tier, false, false).grounded(Ground {
                    polarity,
                    page: None,
                });
                for surface in SURFACES {
                    let fill = look.fill(surface);
                    assert!(
                        fill.is_some(),
                        "{surface:?} has no fill at {tier:?} {polarity:?}"
                    );
                    for ink in INKS {
                        let style = look.on(surface).role(|_| role(ink));
                        assert_ne!(
                            style.fg,
                            Some(Color::Reset),
                            "{ink:?} on {surface:?} draws the terminal's foreground at {tier:?} {polarity:?}"
                        );
                        assert_eq!(
                            style.bg, fill,
                            "{ink:?} on {surface:?} misses the fill at {tier:?} {polarity:?}"
                        );
                    }
                }
            }
        }
    }

    /// A surface draws nothing where the look holds no background, so 16 colours, mono and an
    /// ASCII frame keep exactly the style they had and leave the fill empty.
    #[test]
    fn dl_01_surfaces_draw_nothing_at_16_colours_mono_or_ascii() {
        for (tier, mono, ascii) in [
            (Tier::C16, false, false),
            (Tier::Rgb, true, false),
            (Tier::Rgb, false, true),
        ] {
            let look = Look::new(&SHEET, tier, mono, ascii);
            for surface in SURFACES {
                assert_eq!(
                    look.on(surface).fill(surface),
                    None,
                    "{surface:?} draws a fill at {tier:?} with mono {mono} and ascii {ascii}"
                );
                for ink in INKS {
                    assert_eq!(
                        look.on(surface).role(|_| role(ink)),
                        look.role(|_| role(ink)),
                        "{ink:?} moves on {surface:?} at {tier:?} with mono {mono} and ascii {ascii}"
                    );
                }
            }
        }
    }

    /// A derived fill that clears the guard draws, and a page the fixed inks cannot hold up on
    /// turns every surface off, so a graded frame never lands illegible.
    #[test]
    fn dl_01_derived_fills_pass_the_guard_or_draw_nothing() {
        let graded = Look::new(&SHEET, Tier::Rgb, false, false).grounded(Ground {
            polarity: Polarity::Dark,
            page: Some((0x28, 0x28, 0x28)),
        });
        assert!(graded.surfaces(), "a page the derived fills lift off draws");
        assert_eq!(
            graded.fill(Surface::Raised),
            Some(Color::Rgb(0x2f, 0x2f, 0x2f)),
            "the derived raised fill"
        );
        let washed = Look::new(&SHEET, Tier::Rgb, false, false).grounded(Ground {
            polarity: Polarity::Dark,
            page: Some((0x77, 0x77, 0x77)),
        });
        assert!(
            !washed.surfaces(),
            "a page the fixed inks cannot hold up on draws nothing"
        );
    }

    /// A role that names its own background keeps it, so the shown bot's tile and the active tab's
    /// chip are never repainted by the surface they happen to sit on.
    #[test]
    fn dl_01_a_role_with_its_own_fill_keeps_it() {
        let look = Look::new(&SHEET, Tier::Rgb, false, false);
        for surface in SURFACES {
            assert_eq!(
                look.on(surface).role(|roles| roles.tile_selected),
                look.role(|roles| roles.tile_selected),
                "the tile moves on {surface:?}"
            );
            assert_eq!(
                look.on(surface).role(|roles| roles.tab_chip),
                look.role(|roles| roles.tab_chip),
                "the tab chip moves on {surface:?}"
            );
        }
    }

    /// A later surface replaces the earlier one, so the innermost plane a part is drawn on decides
    /// the fill under it.
    #[test]
    fn dl_01_the_innermost_surface_wins() {
        let look = Look::new(&SHEET, Tier::Rgb, false, false);
        let selection = look.fill(Surface::Selection);
        assert!(selection.is_some(), "the selection draws a fill at Rgb");
        let style = look
            .on(Surface::Raised)
            .on(Surface::Selection)
            .role(|_| role(Ink::Text));
        assert_eq!(
            style.bg, selection,
            "the innermost surface decides the fill under the text"
        );
    }

    /// The derived fill is the first mix of the page toward the far end that clears its target, so
    /// the backgrounds a terminal reports grade the way the design table says.
    #[test]
    fn dl_01_the_derivation_matches_the_table() {
        for (polarity, page, want) in [
            (
                Polarity::Dark,
                (0x28, 0x28, 0x28),
                [(0x2f, 0x2f, 0x2f), (0x39, 0x39, 0x39), (0x42, 0x42, 0x42)],
            ),
            (
                Polarity::Dark,
                (0x28, 0x2a, 0x36),
                [(0x2f, 0x31, 0x3c), (0x38, 0x3a, 0x45), (0x42, 0x44, 0x4e)],
            ),
            (
                Polarity::Dark,
                (0x28, 0x2c, 0x34),
                [(0x2f, 0x33, 0x3a), (0x38, 0x3c, 0x43), (0x42, 0x46, 0x4d)],
            ),
            (
                Polarity::Dark,
                (0x00, 0x2b, 0x36),
                [(0x09, 0x33, 0x3d), (0x14, 0x3c, 0x46), (0x20, 0x46, 0x4f)],
            ),
            (
                Polarity::Dark,
                (0x1e, 0x1e, 0x1e),
                [(0x26, 0x26, 0x26), (0x30, 0x30, 0x30), (0x3a, 0x3a, 0x3a)],
            ),
            (
                Polarity::Light,
                (0xfa, 0xfa, 0xfa),
                [(0xe4, 0xe4, 0xe4), (0xda, 0xda, 0xda), (0xd0, 0xd0, 0xd0)],
            ),
            (
                Polarity::Light,
                (0xfd, 0xf6, 0xe3),
                [(0xe7, 0xe1, 0xd0), (0xdd, 0xd7, 0xc7), (0xd3, 0xcd, 0xbd)],
            ),
        ] {
            let got = [
                derive(page, polarity, target(polarity, Surface::Raised)),
                derive(page, polarity, target(polarity, Surface::Chrome)),
                derive(page, polarity, target(polarity, Surface::Selection)),
            ];
            assert_eq!(
                got, want,
                "the raised, chrome and selection fills for {page:?} at {polarity:?}"
            );
        }
    }

    /// At 256 colours the fixed greys stand or nothing draws, so a page the greys cannot lift off
    /// turns every surface off rather than mismatch the fills truecolor would derive.
    #[test]
    fn dl_01_at_256_the_fixed_greys_stand_or_nothing_draws() {
        let sunk = Look::new(&SHEET, Tier::C256, false, false).grounded(Ground {
            polarity: Polarity::Dark,
            page: Some((0x28, 0x28, 0x28)),
        });
        assert!(
            !sunk.surfaces(),
            "a page the fixed greys cannot lift off draws nothing"
        );
        let lifted = Look::new(&SHEET, Tier::C256, false, false).grounded(Ground {
            polarity: Polarity::Dark,
            page: Some((0x1e, 0x1e, 0x1e)),
        });
        assert!(
            lifted.surfaces(),
            "a page the fixed greys lift off draws a surface"
        );
        assert_eq!(
            lifted.fill(Surface::Raised),
            Some(Color::Indexed(235)),
            "the fixed grey the raised surface draws"
        );
    }

    /// A look that never heard from the terminal keeps the fixed dark pairs, so the frame draws the
    /// designed greys rather than nothing.
    #[test]
    fn dl_01_no_reply_takes_the_fixed_dark_pairs_unchecked() {
        let look = Look::new(&SHEET, Tier::Rgb, false, false);
        assert_eq!(
            look.fill(Surface::Raised),
            Some(Color::Rgb(0x26, 0x26, 0x26)),
            "the fixed raised grey"
        );
        assert_eq!(
            look.fill(Surface::Chrome),
            Some(Color::Rgb(0x30, 0x30, 0x30)),
            "the fixed chrome grey"
        );
        assert_eq!(
            look.fill(Surface::Selection),
            Some(Color::Rgb(0x37, 0x37, 0x37)),
            "the fixed selection grey"
        );
    }

    /// The guard passes all three surfaces or none, so one pair the page cannot hold up takes the
    /// whole set down and a frame never grades one plane while leaving another at the page.
    #[test]
    fn dl_01_the_guard_is_all_or_none() {
        let page = (0x1e, 0x1e, 0x1e);
        let fills = [(0x30, 0x30, 0x30), (0x26, 0x26, 0x26), (0x3a, 0x3a, 0x3a)];
        let mut set = SHEET.surfaces.dark;
        assert!(
            pairs_pass(page, Polarity::Dark, fills, &set),
            "the designed set holds up"
        );
        set.selection.text = set.selection.fill;
        assert!(
            !pairs_pass(page, Polarity::Dark, fills, &set),
            "one pair under its contrast takes the whole set down"
        );
    }

    /// The page a terminal reports lands on the light side from the luminance where black text and
    /// white text draw equal contrast, and on the dark side below it.
    #[test]
    fn dl_02_reply_parses_to_a_polarity() {
        for (page, want) in [
            ((255, 255, 255), Polarity::Light),
            ((128, 128, 128), Polarity::Light),
            ((0x77, 0x77, 0x77), Polarity::Light),
            ((30, 30, 30), Polarity::Dark),
            ((0x28, 0x28, 0x28), Polarity::Dark),
            ((0x70, 0x70, 0x70), Polarity::Dark),
        ] {
            assert_eq!(polarity_of(page), want, "the polarity of {page:?}");
        }
    }

    /// A list behind an open panel keeps the weight and the page inks of its selected row while
    /// the band goes, because the mark that would have named the band is hidden with it.
    #[test]
    fn held_selection_draws_no_band() {
        let look = Look::new(&SHEET, Tier::Rgb, false, false);
        let held = look.held();
        assert!(
            look.fill(Surface::Selection).is_some(),
            "the selection draws a fill at Rgb"
        );
        assert_eq!(
            held.fill(Surface::Selection),
            None,
            "the held selection draws no band"
        );
        assert_eq!(
            held.fill(Surface::Raised),
            look.fill(Surface::Raised),
            "a held look keeps the other surfaces"
        );
        assert_eq!(
            held.on(Surface::Selection).role(|roles| roles.row),
            look.role(|roles| roles.row),
            "the selected row keeps its weight and its page inks"
        );
    }

    /// An ask reads as the one filled block of the detail pane, on the page or on a raised sheet,
    /// and keeps its own look on a selection.
    #[test]
    fn asking_fills_an_ask_on_the_page_or_a_raised_sheet() {
        let look = Look::new(&SHEET, Tier::Rgb, false, false);
        let ask = look.fill(Surface::Ask);
        assert!(ask.is_some(), "the ask draws a fill at Rgb");
        let raised = look.on(Surface::Raised).asking();
        assert_eq!(
            raised.fill(Surface::Ask),
            ask,
            "the raised ask keeps the ask fill"
        );
        assert_eq!(
            raised.role(|roles| roles.row).bg,
            ask,
            "the row on the raised ask sits on the ask fill"
        );
        assert_eq!(
            look.asking().role(|roles| roles.row).bg,
            ask,
            "the row on a page's ask sits on the ask fill"
        );
        assert_eq!(
            look.on(Surface::Selection).asking().role(|roles| roles.row),
            look.on(Surface::Selection).role(|roles| roles.row),
            "a selection keeps the row it had"
        );
    }

    /// A link needs the terminal's bit and a frame that can carry it, so a mono or an ASCII frame
    /// writes none while a surface keeps the bit.
    #[test]
    fn links_need_the_bit_and_a_coloured_glyph_frame() {
        let plain = Look::new(&SHEET, Tier::Rgb, false, false);
        assert!(!plain.links(), "a look starts without the terminal's bit");
        assert!(plain.linked(true).links(), "the bit turns a link on");
        for (mono, ascii) in [(true, false), (false, true)] {
            assert!(
                !Look::new(&SHEET, Tier::Rgb, mono, ascii)
                    .linked(true)
                    .links(),
                "a frame with mono {mono} and ascii {ascii} writes no link"
            );
        }
        assert!(
            plain.linked(true).on(Surface::Raised).links(),
            "a surface keeps the bit"
        );
    }
}
