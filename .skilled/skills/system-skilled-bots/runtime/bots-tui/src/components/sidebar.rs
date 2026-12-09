// ───────────────────────────────────────────────────────────────────
// MODULE: Bots Sidebar
// ───────────────────────────────────────────────────────────────────

//! The bots column beside the panes: its title with how many bots there are, then the tile, the
//! name, the state mark and the newest line of each one, the shown bot on the selection band with
//! the one filled tile.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::activity_row::{reason, working_age};
use crate::components::clip_spans;
use crate::components::status_mark::{marker, state_color};
use crate::model::{calm_state_word, parse_utc, InboxItem, ItemState, RunState, StatusRow};
use crate::state::{bot_name, bots_by_attention, run_failed, unseen, working_row, State};
use crate::style::look::{Look, Surface};
use crate::text::age::age;
use crate::text::printable;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The columns the tile takes: one letter between two blanks, or between a bracket and the letter,
/// so a name starts in the same place with a band behind the letter and with no colour.
const TILE_COLUMNS: usize = 3;

/// The columns before a bot's name and before the words of its second line: the tile and the space
/// after it.
const TEXT_COLUMNS: usize = TILE_COLUMNS + 1;

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// What one bot's second line says, by the first rule that holds for it.
enum News {
    /// Items wait on an answer, with the words the line draws and the age of the newest item.
    NeedsYou {
        /// The question of the one item, or the count of the items beyond it.
        text: String,
        /// The age of the newest item, which the first line carries at its right edge.
        age: String,
    },
    /// A working row in a fresh Activity read, with how long its run has worked when its start
    /// parses.
    Working(Option<String>),
    /// A working row in a fresh Activity read that carries a reason: its run died and the run's
    /// child still holds the bot, so the work is no longer a live run's. It keeps the run's age
    /// when its start parses, the age its Activity row draws.
    NeedsLook(Option<String>),
    /// A status word the last run does not already explain.
    Word(String),
    /// No run has been recorded.
    NoRun,
    /// The last run failed, with the age of the run that failed.
    Failed(String),
    /// The last run ended, with the age of that run.
    Ended(String),
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Every bot row of the status payload in attention order, the order the column draws: the bots
/// that wait on an answer first, then a failed run not seen yet, then a run at work, then the rest,
/// each group newest change first.
fn bot_rows(state: &State) -> Vec<&StatusRow> {
    bots_by_attention(state)
}

/// The open items of one bot, in payload order.
fn open_items<'a>(state: &'a State, bot: &str) -> Vec<&'a InboxItem> {
    state
        .inbox
        .rows
        .iter()
        .filter(|item| item.state == ItemState::Open && item.bot_id == bot)
        .collect()
}

/// The status word of a bot row when it says something the last run does not, which is every word
/// but the healthy ones and the ones a run line already reads.
fn status_word(row: &StatusRow) -> Option<String> {
    let word = row.state.as_str();
    if calm_state_word(word) {
        return None;
    }
    Some(printable(word))
}

/// What one bot's second line says, by the first rule that holds: its open items, a working row in
/// a fresh Activity read, a status word of its own, and then what its last run did.
fn news(state: &State, row: &StatusRow) -> News {
    let open = open_items(state, &row.bot_id);
    if let Some(first) = open.first().copied() {
        let newest = open
            .iter()
            .copied()
            .max_by_key(|item| parse_utc(&item.at).unwrap_or(i64::MIN))
            .unwrap_or(first);
        let text = if open.len() == 1 {
            printable(&first.question)
        } else {
            format!("{} need you", open.len())
        };
        return News::NeedsYou {
            text,
            age: age(state.now, &newest.at),
        };
    }
    if let Some(working) = working_row(state, &row.bot_id) {
        let age = working_age(state.now, working);
        if reason(working).is_some() {
            return News::NeedsLook(age);
        }
        return News::Working(age);
    }
    if let Some(word) = status_word(row) {
        return News::Word(word);
    }
    let Some(run) = row.last_run.as_ref() else {
        return News::NoRun;
    };
    // A run the payload names no dispatch time for reads the question mark every instant the age
    // formatter cannot parse reads, so the line still says what the run did.
    let age = age(state.now, run.dispatched_at.as_deref().unwrap_or_default());
    if run_failed(run) {
        News::Failed(age)
    } else {
        News::Ended(age)
    }
}

/// The tile a bot is named by: its label on the tier's band, or the same label in brackets where
/// the tier holds no band, so the label stands apart with no colour to spend on it. A tile is three
/// cells wide, so a two-character label drops the brackets and leans on the row's weight alone.
fn tile(look: &Look, label: &str, marked: bool) -> Span<'static> {
    let text = if label.chars().count() > 1 {
        format!("{label:<3}")
    } else {
        format!(" {label} ")
    };
    // Every tile but the shown bot's reads as a quiet label, so the column is names and one
    // marked row rather than a stripe of filled blocks.
    if !marked {
        return Span::styled(text, look.role(|roles| roles.tile));
    }
    if look.filled(|roles| roles.tile_selected) {
        return Span::styled(text, look.role(|roles| roles.tile_selected));
    }
    // The bracket has no band to carry the label, so the row's ink takes the sheet's one weight
    // for text the screen points at, and the label reads apart without a colour.
    let weight = look.role(|roles| roles.row_selected);
    let text = if label.chars().count() > 1 {
        text
    } else {
        format!("[{label}]")
    };
    Span::styled(text, look.role(|roles| roles.row).patch(weight))
}

/// The most cells a tile's label may take, so the label, its padding and the state glyph fit the
/// compact column's four inner cells.
const LABEL_CELLS: usize = 2;

/// A bot's first letter, upper case, the label the full column draws.
fn first_letter(bot: &str) -> String {
    printable(bot)
        .chars()
        .next()
        .and_then(|first| first.to_uppercase().next())
        .unwrap_or(' ')
        .to_string()
}

/// The two-character label of a bot: its first letter and the first letter of its second word,
/// or its first two letters where the name is one word.
fn two_letters(bot: &str) -> Option<String> {
    let name = printable(bot);
    let mut words = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty());
    let first = words.next()?;
    let second = match words.next() {
        Some(word) => word.chars().next(),
        None => first.chars().nth(1),
    }?;
    Some(first_letter(bot) + &second.to_uppercase().to_string())
}

/// Each listed bot's tile label: the shortest leading part of its name no other listed bot shares.
///
/// One letter names a bot whose first letter is its own. Two characters, the first letters of its
/// first two words or its first two letters, name a bot that shares the first letter only. A bot
/// that two cells cannot tell apart takes its first letter and the lowest digit no other tile
/// holds, and past nine of those its first letter alone, so the label never outgrows the column.
pub fn tile_labels(bots: &[&str]) -> Vec<String> {
    let firsts: Vec<String> = bots.iter().map(|bot| first_letter(bot)).collect();
    let twos: Vec<Option<String>> = bots.iter().map(|bot| two_letters(bot)).collect();
    // A key is a bot's own when no other listed bot holds the same one.
    let own = |keys: &[Option<String>], at: usize| {
        keys[at].is_some() && keys.iter().filter(|key| **key == keys[at]).count() == 1
    };
    let ones: Vec<Option<String>> = firsts.iter().cloned().map(Some).collect();
    let mut labels: Vec<Option<String>> = (0..bots.len())
        .map(|at| {
            if own(&ones, at) {
                ones[at].clone()
            } else if own(&twos, at) {
                twos[at].clone()
            } else {
                None
            }
        })
        .collect();
    for at in 0..bots.len() {
        // A bot with no printable first letter has nothing to tell apart, so its tile stays blank.
        if labels[at].is_some() || firsts[at] == " " {
            continue;
        }
        let taken: Vec<String> = labels.iter().flatten().cloned().collect();
        let numbered = (1..=9)
            .map(|digit| format!("{}{digit}", firsts[at]))
            .find(|label| !taken.contains(label));
        labels[at] = Some(numbered.unwrap_or_else(|| firsts[at].clone()));
    }
    labels
        .into_iter()
        .zip(firsts.iter())
        .map(|(label, first)| {
            let label = label.unwrap_or_else(|| first.clone());
            label.chars().take(LABEL_CELLS).collect()
        })
        .collect()
}

/// The column a bot's name starts in: past the mark, the tile and the space after it, or past the
/// mark and one space where the form draws no tile.
fn name_column(tiles: bool) -> usize {
    if tiles {
        TEXT_COLUMNS
    } else {
        1
    }
}

/// The state a bot's line marks after its name: a waiting item, a run at work or a failed run, so
/// the column says each bot's state in its hue the way the list does.
fn news_state(news: &News) -> Option<RunState> {
    match news {
        News::NeedsYou { .. } => Some(RunState::NeedsYou),
        News::Working(_) | News::NeedsLook(_) => Some(RunState::Working),
        News::Failed(_) => Some(RunState::Failed),
        _ => None,
    }
}

/// The mark a bot's line carries for what it asks: its state glyph in the state's own ink, or the
/// idle mark in the quiet ink for a bot that never ran, and nothing for a bot at rest.
fn news_mark(look: &Look, news: &News) -> Option<Span<'static>> {
    if let Some(state) = news_state(news) {
        return Some(Span::styled(
            marker(&state, look),
            state_color(look, &state),
        ));
    }
    matches!(news, News::NoRun).then(|| {
        Span::styled(
            look.glyph(|glyphs| glyphs.idle),
            look.role(|roles| roles.row_meta),
        )
    })
}

/// The column's title for its pane's top rule: how many bots it lists.
pub fn title(state: &State, look: &Look) -> Line<'static> {
    Line::styled(
        format!("Bots {}", bot_rows(state).len()),
        look.role(|roles| roles.pane_title),
    )
}

/// A bot's first line: the mark, the tile, the name and, while the newest line speaks about now,
/// the age of what it says at the column's right edge. The name is the one the screen draws for the
/// bot, its alias when it has one.
fn first_line(
    look: &Look,
    shown_name: &str,
    news: &News,
    marked: bool,
    width: usize,
    tiles: bool,
    fresh: bool,
) -> Line<'static> {
    let meta = look.role(|roles| roles.row_meta);
    let name = printable(shown_name);
    let mut spans = Vec::new();
    if tiles {
        spans.push(tile(look, &first_letter(shown_name), marked));
    }
    spans.push(Span::raw(" "));
    spans.push(Span::styled(name.clone(), look.role(|roles| roles.row)));
    let mut name_width = UnicodeWidthStr::width(name.as_str());
    if let Some(mark) = news_mark(look, news) {
        spans.push(Span::raw(" "));
        spans.push(mark);
        name_width += 2;
    }
    let age = match news {
        News::NeedsYou { age, .. } => Some(age.as_str()),
        // A working bot's age stands once: the second line's `Working 43m` carries it, so the
        // first line keeps its edge clear the way a finished run's does. A run that needs a look
        // says no age below, so the first line carries it, the way an open item's age stands
        // above its question.
        News::Working(_) => None,
        News::NeedsLook(age) => age.as_deref(),
        // A run that ended since the operator last showed this bot says so where an age would
        // stand, until the bot is shown.
        _ if fresh => Some("new"),
        _ => None,
    };
    if let Some(age) = age {
        // One blank is kept at least, so the age never runs into the name it belongs to and a cut
        // line shows a gap rather than one word made of two.
        let used = name_column(tiles) + name_width + UnicodeWidthStr::width(age);
        let gap = width.saturating_sub(used).max(1);
        spans.push(Span::styled(format!("{}{age}", " ".repeat(gap)), meta));
    }
    clip_spans(spans, width, look.glyph(|glyphs| glyphs.ellipsis))
}

/// A bot's second line: the mark, then the glyph of what the line says in its own state colour and
/// the words in the quiet ink, so a state reads with no colour as well as with it.
fn second_line(look: &Look, news: &News, width: usize) -> Line<'static> {
    let meta = look.role(|roles| roles.row_meta);
    let (state, text) = match news {
        News::NeedsYou { text, .. } => (Some(RunState::NeedsYou), text.clone()),
        News::Working(Some(age)) => (Some(RunState::Working), format!("Working {age}")),
        News::Working(None) => (Some(RunState::Working), "Working".to_string()),
        News::NeedsLook(_) => (Some(RunState::Working), "Needs a look".to_string()),
        News::Failed(age) => (Some(RunState::Failed), format!("Run failed {age}")),
        News::Word(word) => (None, word.clone()),
        News::NoRun => (None, "No run yet".to_string()),
        News::Ended(age) => (None, format!("Run ended {age}")),
    };
    let mut spans = vec![Span::raw(" ".repeat(TEXT_COLUMNS))];
    if let Some(state) = state {
        spans.push(Span::styled(
            marker(&state, look),
            state_color(look, &state),
        ));
        spans.push(Span::raw(" "));
    }
    // A run that needs a look is the column's one warning, so its words take the stale warning's
    // ink where every other line keeps the quiet one.
    let ink = if matches!(news, News::NeedsLook(_)) {
        look.role(|roles| roles.flag_stale)
    } else {
        meta
    };
    spans.push(Span::styled(text, ink));
    clip_spans(spans, width, look.glyph(|glyphs| glyphs.ellipsis))
}

/// The whole sidebar column: the count of bots, then each bot's two lines and a blank, each cut to
/// the width the column is given.
///
/// The shell's own column keeps every tile, which is the form the design gives it. A pane that
/// draws the column inside its own width asks for the form below instead.
pub fn sidebar_lines(
    state: &State,
    look: &Look,
    shown: Option<&str>,
    width: usize,
    rows: usize,
) -> Vec<Line<'static>> {
    sidebar_lines_with_tiles(state, look, shown, width, rows, true)
}

/// The whole sidebar column, with the tiles of its one-line overflow form kept or dropped.
///
/// `shown` names the bot the main pane draws, which the mark in the first column marks. A region
/// tall enough holds two lines and a blank for every bot, a shorter one holds a line for each, and
/// one too short even for that holds a line for each bot that fits and then the count of the bots
/// it could not draw. `tiles_in_overflow` decides that last form alone: a column with less room
/// per bot than the shell's own drops the tile and starts each name two columns in, where the
/// shell's column starts it five in.
pub fn sidebar_lines_with_tiles(
    state: &State,
    look: &Look,
    shown: Option<&str>,
    width: usize,
    rows: usize,
    tiles_in_overflow: bool,
) -> Vec<Line<'static>> {
    let bots = bot_rows(state);
    if bots.is_empty() {
        return Vec::new();
    }
    let meta = look.role(|roles| roles.row_meta);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let mut lines: Vec<Line<'static>> = Vec::new();
    let news: Vec<News> = bots.iter().map(|row| news(state, row)).collect();
    // The blank under the last bot is a separation and not a line, so a region that is one row
    // short of the whole column keeps the two-line form and gives up only that blank.
    let whole = 3 * bots.len() - 1;
    // The shown bot is built on the selection surface, so its inks are chosen against the band,
    // and the column paints the band under it.
    let banded = look.on(Surface::Selection);
    if whole <= rows {
        for (row, news) in bots.iter().zip(news.iter()) {
            let marked = shown == Some(row.bot_id.as_str());
            let look = if marked { &banded } else { look };
            lines.push(first_line(
                look,
                &bot_name(state, &row.bot_id),
                news,
                marked,
                width,
                true,
                unseen(state, row),
            ));
            lines.push(second_line(look, news, width));
            lines.push(Line::default());
        }
    } else if bots.len() <= rows {
        for (row, news) in bots.iter().zip(news.iter()) {
            let marked = shown == Some(row.bot_id.as_str());
            let look = if marked { &banded } else { look };
            lines.push(first_line(
                look,
                &bot_name(state, &row.bot_id),
                news,
                marked,
                width,
                true,
                unseen(state, row),
            ));
        }
    } else {
        // The count of the bots the column hides takes a line of its own, so the bots drawn are the
        // ones the rows above it hold, and a region with no room for a single bot still says how
        // many it could not draw rather than showing the count alone.
        let drawn = bots.len().min(rows.saturating_sub(1));
        for (row, news) in bots.iter().zip(news.iter()).take(drawn) {
            let marked = shown == Some(row.bot_id.as_str());
            let look = if marked { &banded } else { look };
            lines.push(first_line(
                look,
                &bot_name(state, &row.bot_id),
                news,
                marked,
                width,
                tiles_in_overflow,
                unseen(state, row),
            ));
        }
        let more = bots.len() - drawn;
        lines.push(clip_spans(
            vec![Span::styled(
                format!("{}{more} more", " ".repeat(name_column(tiles_in_overflow))),
                meta,
            )],
            width,
            ellipsis,
        ));
    }
    lines.truncate(rows);
    lines
}

/// The compact column: one line per bot in attention order, its tile and its state glyph, and
/// where the bots outnumber the rows, the bots that fit and then the count of the rest.
///
/// The column has no room for a name, so the tile names the bot and the glyph says what it asks
/// for: a waiting item, a run at work, a failed run or a bot that never ran. The bot the main pane
/// draws stands on the selection band, as it does in the full column.
pub fn compact_lines(
    state: &State,
    look: &Look,
    shown: Option<&str>,
    rows: usize,
) -> Vec<Line<'static>> {
    let bots = bot_rows(state);
    let banded = look.on(Surface::Selection);
    let drawn = if bots.len() <= rows {
        bots.len()
    } else {
        rows.saturating_sub(1)
    };
    // The tile names the bot as the screen does, so an alias is told apart from the other shown
    // names and not from the ids it hides.
    let displayed: Vec<String> = bots
        .iter()
        .map(|row| bot_name(state, &row.bot_id))
        .collect();
    let names: Vec<&str> = displayed.iter().map(String::as_str).collect();
    let labels = tile_labels(&names);
    let mut lines: Vec<Line<'static>> = bots
        .iter()
        .zip(labels.iter())
        .take(drawn)
        .map(|(row, label)| {
            let marked = shown == Some(row.bot_id.as_str());
            let look = if marked { &banded } else { look };
            let news = news(state, row);
            let mut spans = vec![tile(look, label, marked)];
            match news_mark(look, &news) {
                Some(mark) => spans.push(mark),
                None => spans.push(Span::raw(" ")),
            }
            Line::from(spans)
        })
        .collect();
    if drawn < bots.len() {
        lines.push(Line::styled(
            format!("+{}", bots.len() - drawn),
            look.role(|roles| roles.row_meta),
        ));
    }
    lines.truncate(rows);
    lines
}

/// The bot whose line stands at one row of the compact column, absent on its count line.
pub fn compact_bot_at(state: &State, rows: usize, index: usize) -> Option<String> {
    let bots = bot_rows(state);
    let drawn = if bots.len() <= rows {
        bots.len()
    } else {
        rows.saturating_sub(1)
    };
    (index < drawn).then(|| bots[index].bot_id.clone())
}

/// The bot whose line stands at one row of a column `rows` tall, read with the forms the column
/// draws in, absent on the count, a blank or the overflow line.
pub fn bot_at(state: &State, rows: usize, index: usize) -> Option<String> {
    let bots = bot_rows(state);
    let at = index;
    let whole = 3 * bots.len().max(1) - 1;
    let slot = if whole <= rows {
        (at % 3 < 2).then_some(at / 3)?
    } else if bots.len() <= rows {
        at
    } else {
        // The overflow form draws the bots that fit above the count of the others.
        let drawn = bots.len().min(rows.saturating_sub(1));
        (at < drawn).then_some(at)?
    };
    bots.get(slot).map(|row| row.bot_id.clone())
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use unicode_width::UnicodeWidthStr;

    use crate::ids::EpochMs;
    use crate::model::{
        ActivityGroup, ActivityPayload, ActivityRow, InboxPayload, StatusLastRun, StatusPayload,
    };
    use crate::state::Remote;
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The glyph of an item waiting on an answer.
    const NEEDS_YOU: &str = "\u{25cf}";

    /// The glyph of a bot at work.
    const WORKING: &str = "\u{25d1}";

    /// The instant the mockups are drawn at, so a case reads the age the design shows.
    fn mockup_now() -> EpochMs {
        parse_utc("2026-12-02T21:20:00.000Z").expect("the case writes a parseable instant")
    }

    /// A look over the sheet at one tier, in the drawing mode the case reads.
    fn look_at(tier: Tier, ascii: bool) -> Look {
        Look::new(&SHEET, tier, false, ascii)
    }

    /// A status payload from the fixtures the mockups were drawn from.
    fn status_fixture() -> StatusPayload {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/payloads/status.json"
        )))
        .expect("the status fixture parses")
    }

    /// An inbox payload from the fixtures the mockups were drawn from.
    fn inbox_fixture() -> InboxPayload {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/payloads/inbox.json"
        )))
        .expect("the inbox fixture parses")
    }

    /// An activity payload from the fixtures the mockups were drawn from.
    fn activity_fixture() -> ActivityPayload {
        serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/payloads/activity.json"
        )))
        .expect("the activity fixture parses")
    }

    /// The state the mockups were drawn from: the three payload fixtures at the mockups' clock, with
    /// an Activity read that landed then.
    fn mockup_state() -> State {
        let now = mockup_now();
        State {
            now,
            status: Remote {
                rows: status_fixture(),
                last_ok_at: Some(now),
                ..Remote::default()
            },
            inbox: Remote {
                rows: inbox_fixture().items,
                last_ok_at: Some(now),
                ..Remote::default()
            },
            activity: Remote {
                rows: activity_fixture().groups,
                last_ok_at: Some(now),
                ..Remote::default()
            },
            ..State::default()
        }
    }

    /// The lines as the cells the column fills, padded to its width so a right-aligned age lands
    /// where the frame draws it.
    fn drawn(lines: &[Line<'static>], width: usize) -> Vec<String> {
        lines
            .iter()
            .map(|line| {
                let text: String = line
                    .spans
                    .iter()
                    .map(|span| span.content.as_ref())
                    .collect();
                let pad = width.saturating_sub(UnicodeWidthStr::width(text.as_str()));
                format!("{text}{}", " ".repeat(pad))
            })
            .collect()
    }

    /// The two lines one bot draws, with the trailing blanks dropped. The count is the pane's
    /// title, so the first bot starts the column.
    fn bot_lines(state: &State, look: &Look) -> (String, String) {
        let column = drawn(&sidebar_lines(state, look, None, 29, 40), 29);
        (
            column[0].trim_end().to_string(),
            column[1].trim_end().to_string(),
        )
    }

    /// One bot row with a state word and the last run a case gives it.
    fn bot(id: &str, state: &str, last_run: Option<StatusLastRun>) -> StatusRow {
        StatusRow {
            kind: "bot".to_string(),
            bot_id: id.to_string(),
            state: state.to_string(),
            last_run,
            ..StatusRow::default()
        }
    }

    /// A last run dispatched seven days before the mockups' clock, with the exit a case names.
    fn run(exit_class: Option<&str>, exit_reason: Option<&str>) -> StatusLastRun {
        StatusLastRun {
            dispatched_at: Some("2026-11-25T20:14:04.000Z".to_string()),
            exit_reason: exit_reason.map(str::to_string),
            exit_class: exit_class.map(str::to_string),
            ..StatusLastRun::default()
        }
    }

    /// An open item of one bot, asked at one instant.
    fn item(bot: &str, question: &str, at: &str) -> InboxItem {
        InboxItem {
            bot_id: bot.to_string(),
            question: question.to_string(),
            state: ItemState::Open,
            at: at.to_string(),
            ..InboxItem::default()
        }
    }

    /// A state whose status read lists these rows, with an inbox holding nothing and no Activity
    /// read yet.
    fn state_of(rows: Vec<StatusRow>) -> State {
        let now = mockup_now();
        State {
            now,
            status: Remote {
                rows: StatusPayload {
                    rows,
                    ..StatusPayload::default()
                },
                last_ok_at: Some(now),
                ..Remote::default()
            },
            ..State::default()
        }
    }

    /// The same state with its inbox holding these items.
    fn with_open(mut state: State, items: Vec<InboxItem>) -> State {
        state.inbox = Remote {
            rows: items,
            last_ok_at: Some(state.now),
            ..Remote::default()
        };
        state
    }

    /// The same state with an Activity read that landed this long ago, naming these bots working.
    fn with_working(mut state: State, age_ms: EpochMs, working: Vec<&str>) -> State {
        let at = state.now - age_ms;
        let rows: Vec<ActivityRow> = working
            .into_iter()
            .map(|bot| ActivityRow {
                bot_id: bot.to_string(),
                state: RunState::Working,
                ..ActivityRow::default()
            })
            .collect();
        state.activity = Remote {
            rows: vec![ActivityGroup {
                id: "working".to_string(),
                title: "Working".to_string(),
                rows,
            }],
            last_ok_at: Some(at),
            ..Remote::default()
        };
        state
    }

    /// The four bots of the mockups, read in the two-line form at the width and the height the
    /// design draws them, are the design's own rows.
    #[test]
    fn the_column_holds_the_four_bots_of_the_mockup() {
        let state = mockup_state();
        let colours = look_at(Tier::C256, false);
        let column = drawn(&sidebar_lines(&state, &colours, Some("hello"), 29, 12), 29);
        assert_eq!(
            column,
            vec![
                format!(" H  hello {NEEDS_YOU}            7d ago"),
                format!("    {NEEDS_YOU} Ship the release?      "),
                "                             ".to_string(),
                format!(" D  digest {NEEDS_YOU}           7d ago"),
                format!("    {NEEDS_YOU} Which channel?         "),
                "                             ".to_string(),
                format!(" N  nightly-report {WORKING}         "),
                format!("    {WORKING} Working 7d             "),
                "                             ".to_string(),
                " A  archive                  ".to_string(),
                "    Run ended 7d ago         ".to_string(),
                "                             ".to_string(),
            ]
        );

        let plain = look_at(Tier::C16, true);
        let column = drawn(&sidebar_lines(&state, &plain, Some("hello"), 29, 12), 29);
        assert_eq!(
            column,
            vec![
                "[H] hello !            7d ago".to_string(),
                "    ! Ship the release?      ".to_string(),
                "                             ".to_string(),
                " D  digest !           7d ago".to_string(),
                "    ! Which channel?         ".to_string(),
                "                             ".to_string(),
                " N  nightly-report *         ".to_string(),
                "    * Working 7d             ".to_string(),
                "                             ".to_string(),
                " A  archive                  ".to_string(),
                "    Run ended 7d ago         ".to_string(),
                "                             ".to_string(),
            ]
        );
    }

    /// The shown bot's tile is the one filled tile in the column, and every other tile is a quiet
    /// letter, so the column reads as names with one marked row.
    #[test]
    fn the_mark_names_the_bot_the_pane_draws() {
        let state = mockup_state();
        let look = look_at(Tier::C256, false);
        let banded = look.on(Surface::Selection);
        let lines = sidebar_lines(&state, &look, Some("hello"), 29, 12);
        assert_eq!(lines[0].spans[0].content.as_ref(), " H ");
        assert_eq!(
            lines[0].spans[0].style,
            banded.role(|roles| roles.tile_selected)
        );
        assert_eq!(lines[6].spans[0].style, look.role(|roles| roles.tile));
        // The shown bot's lines stand on the selection band, so its marks keep their hue on it.
        assert_eq!(
            lines[1].spans[1].style,
            banded.role(|roles| roles.mark_needs_you)
        );

        let unmarked = sidebar_lines(&state, &look, None, 29, 12);
        assert!(unmarked.iter().all(|line| {
            line.spans
                .first()
                .is_none_or(|span| span.style != banded.role(|roles| roles.tile_selected))
        }));
    }

    /// The first rule: an open item draws its question, more than one draws their count, and the
    /// first line carries the age of the newest of them.
    #[test]
    fn an_open_item_takes_the_second_line() {
        let look = look_at(Tier::C16, true);
        let one = with_open(
            state_of(vec![bot("hello", "ok", Some(run(None, None)))]),
            vec![item(
                "hello",
                "Ship the release?",
                "2026-11-25T21:12:04.000Z",
            )],
        );
        let (first, second) = bot_lines(&one, &look);
        assert_eq!(first, " H  hello !            7d ago");
        assert_eq!(second, "    ! Ship the release?");

        let two = with_open(
            state_of(vec![bot("hello", "ok", Some(run(None, None)))]),
            vec![
                item("hello", "Ship the release?", "2026-11-25T21:12:04.000Z"),
                item("hello", "Which branch?", "2026-11-26T21:20:00.000Z"),
            ],
        );
        let (first, second) = bot_lines(&two, &look);
        assert_eq!(first, " H  hello !            6d ago");
        assert_eq!(second, "    ! 2 need you");

        // The item outranks a working row, because an answer is the reader's move and the read is
        // only news.
        let both = with_working(two, 0, vec!["hello"]);
        let (_, second) = bot_lines(&both, &look);
        assert_eq!(second, "    ! 2 need you");
    }

    /// The second rule: a working row draws its glyph while the Activity read is under half a
    /// minute old, and the first line leaves its age to the second.
    #[test]
    fn a_working_row_counts_only_a_fresh_read() {
        let look = look_at(Tier::C16, true);
        let fresh = with_working(
            state_of(vec![bot("hello", "ok", Some(run(None, None)))]),
            29_000,
            vec!["hello"],
        );
        let (first, second) = bot_lines(&fresh, &look);
        assert_eq!(first, " H  hello *");
        assert_eq!(second, "    * Working");

        let stale = with_working(
            state_of(vec![bot("hello", "ok", Some(run(None, None)))]),
            31_000,
            vec!["hello"],
        );
        let (first, second) = bot_lines(&stale, &look);
        assert_eq!(first, " H  hello");
        assert_eq!(second, "    Run ended 7d ago");
        assert!(!second.contains('*'), "the stale read marks no bot at work");
        assert!(!second.contains("Working"), "the stale read names no work");

        // A working row of another bot says nothing about this one.
        let other = with_working(
            state_of(vec![bot("hello", "ok", Some(run(None, None)))]),
            0,
            vec!["digest"],
        );
        let (_, second) = bot_lines(&other, &look);
        assert_eq!(second, "    Run ended 7d ago");
    }

    /// The same state with the first working row's start and its reason set, as a case names them.
    fn working_since(mut state: State, at: &str, why: Option<&str>) -> State {
        let row = &mut state.activity.rows[0].rows[0];
        row.at = at.to_string();
        row.reason = why.map(str::to_string);
        state
    }

    /// A working bot's second line says how long its run has worked, the age its Activity row
    /// draws, and the first line states no age of its own above it.
    #[test]
    fn a_working_line_names_how_long_the_run_has_worked() {
        let look = look_at(Tier::C16, true);
        let state = with_working(
            state_of(vec![bot("hello", "ok", Some(run(None, None)))]),
            0,
            vec!["hello"],
        );
        let state = working_since(state, "2026-12-02T20:37:00.000Z", None);
        let (first, second) = bot_lines(&state, &look);
        assert_eq!(first, " H  hello *");
        assert_eq!(second, "    * Working 43m");
    }

    /// A working row whose run died while its child holds the bot asks for a look in the warn ink
    /// instead of reading as work, with the run's age on the first line, and with none there when
    /// the run's start does not parse.
    #[test]
    fn a_dead_run_that_holds_its_bot_needs_a_look() {
        let look = look_at(Tier::C16, true);
        let state = with_working(
            state_of(vec![bot("hello", "ok", Some(run(None, None)))]),
            0,
            vec!["hello"],
        );
        let state = working_since(state, "2026-12-02T20:37:00.000Z", Some("leftover-child"));
        let (first, second) = bot_lines(&state, &look);
        assert_eq!(first, " H  hello *               43m");
        assert_eq!(second, "    * Needs a look");
        let lines = sidebar_lines(&state, &look, None, 29, 40);
        let words = lines[1]
            .spans
            .last()
            .expect("the second line holds its words");
        assert_eq!(words.style, look.role(|roles| roles.flag_stale));

        let odd = working_since(state, "not a time", Some("leftover-child"));
        let (first, second) = bot_lines(&odd, &look);
        assert_eq!(first, " H  hello *");
        assert_eq!(second, "    * Needs a look");
    }

    /// The third rule: a status word of its own, which no run line already reads, is drawn alone and
    /// leaves the first line without an age.
    #[test]
    fn a_status_word_of_its_own_takes_the_second_line() {
        let look = look_at(Tier::C16, true);
        for word in ["missing", "blocked", "reinstall-required"] {
            let state = state_of(vec![bot("hello", word, Some(run(None, None)))]);
            let (first, second) = bot_lines(&state, &look);
            assert_eq!(first, " H  hello", "the first line for {word}");
            assert_eq!(second, format!("    {word}"));
        }

        // The four words that say nothing beyond the last run leave the line to the run.
        for word in ["ok", "held", "never-run", "completed"] {
            let state = state_of(vec![bot("hello", word, Some(run(None, None)))]);
            let (_, second) = bot_lines(&state, &look);
            assert_eq!(second, "    Run ended 7d ago", "the second line for {word}");
        }
    }

    /// The fourth rule: a bot that has recorded no run says so, and its first line carries the
    /// idle mark, `.` under ASCII.
    #[test]
    fn a_bot_with_no_run_says_so() {
        let look = look_at(Tier::C16, true);
        let state = state_of(vec![bot("hello", "ok", None)]);
        let (first, second) = bot_lines(&state, &look);
        assert_eq!(first, " H  hello .");
        assert_eq!(second, "    No run yet");
    }

    /// The fifth rule: a failed run names its age, for each class that fails without being asked and
    /// for an operator exit that is not a parked run.
    #[test]
    fn a_failed_run_names_its_age() {
        let look = look_at(Tier::C16, true);
        for (class, reason) in [
            (Some("author"), Some("denied")),
            (Some("environment"), Some("error")),
            (Some("hub"), None),
            (Some("budget"), None),
            (Some("operator"), Some("declined")),
            (Some("operator"), None),
        ] {
            let state = state_of(vec![bot("hello", "ok", Some(run(class, reason)))]);
            let (first, second) = bot_lines(&state, &look);
            assert_eq!(first, " H  hello x", "the first line for {class:?}");
            assert_eq!(
                second, "    x Run failed 7d ago",
                "the second line for {class:?} and {reason:?}"
            );
        }

        let state = state_of(vec![bot("hello", "ok", Some(run(Some("author"), None)))]);
        let lines = sidebar_lines(&state, &look, None, 29, 40);
        assert_eq!(
            lines[1].spans[1].style,
            look.role(|roles| roles.mark_failed)
        );
        assert_eq!(lines[1].spans[3].style, look.role(|roles| roles.row_meta));
    }

    /// The sixth rule: a run that ended reads in the past with its age, for a parked run whose ask
    /// was answered and for a run the payload gives no class.
    #[test]
    fn a_run_that_ended_names_its_age() {
        let look = look_at(Tier::C16, true);
        for (class, reason) in [
            (Some("operator"), Some("awaiting-decision")),
            (None, Some("disabled")),
            (None, None),
        ] {
            let state = state_of(vec![bot("hello", "ok", Some(run(class, reason)))]);
            let (first, second) = bot_lines(&state, &look);
            assert_eq!(first, " H  hello", "the first line for {class:?}");
            assert_eq!(second, "    Run ended 7d ago");
        }
    }

    /// A region too short for two lines a bot keeps every bot, on its first line alone and with no
    /// blank between them.
    #[test]
    fn a_crowded_column_draws_one_line_per_bot() {
        let look = look_at(Tier::C16, true);
        let state = state_of(vec![
            bot("archive", "ok", Some(run(None, Some("disabled")))),
            bot("digest", "ok", Some(run(None, Some("disabled")))),
            bot("hello", "ok", Some(run(None, Some("disabled")))),
            bot("nightly-report", "ok", Some(run(None, Some("disabled")))),
        ]);
        // Four bots in two lines need twelve rows, and ten hold one line for each.
        let column = drawn(&sidebar_lines(&state, &look, None, 29, 10), 29);
        assert_eq!(
            column,
            vec![
                " A  archive                  ".to_string(),
                " D  digest                   ".to_string(),
                " H  hello                    ".to_string(),
                " N  nightly-report           ".to_string(),
            ]
        );
    }

    /// A region too short even for one line a bot draws the bots that fit and counts the rest.
    #[test]
    fn a_column_that_still_overflows_counts_the_bots_it_hides() {
        let look = look_at(Tier::C16, true);
        let state = state_of(vec![
            bot("archive", "ok", Some(run(None, Some("disabled")))),
            bot("digest", "ok", Some(run(None, Some("disabled")))),
            bot("hello", "ok", Some(run(None, Some("disabled")))),
            bot("nightly-report", "ok", Some(run(None, Some("disabled")))),
        ]);
        // Three rows hold two bots and the count of the hidden ones.
        let column = drawn(&sidebar_lines(&state, &look, None, 29, 3), 29);
        assert_eq!(column.len(), 3);
        assert_eq!(column[1], " D  digest                   ");
        assert_eq!(column[2], "    2 more                   ");
    }

    /// A column asked for without tiles drops them in the one-line overflow form alone, so each
    /// hidden bot's name starts one column in and the count of the hidden ones lines up with it,
    /// while the two-line form keeps the tiles that say which bot is which.
    #[test]
    fn a_one_line_overflow_drops_its_tiles_where_the_caller_asks() {
        let look = look_at(Tier::C16, true);
        let state = state_of(vec![
            bot("archive", "ok", Some(run(None, Some("disabled")))),
            bot("digest", "ok", Some(run(None, Some("disabled")))),
            bot("hello", "ok", Some(run(None, Some("disabled")))),
            bot("nightly-report", "ok", Some(run(None, Some("disabled")))),
        ]);
        let with_tiles = drawn(
            &sidebar_lines_with_tiles(&state, &look, None, 29, 3, true),
            29,
        );
        assert_eq!(with_tiles[0], " A  archive                  ");
        assert_eq!(with_tiles[2], "    2 more                   ");

        let without = drawn(
            &sidebar_lines_with_tiles(&state, &look, None, 29, 3, false),
            29,
        );
        assert_eq!(without[0], " archive                     ");
        assert_eq!(without[1], " digest                      ");
        assert_eq!(without[2], " 2 more                      ");

        // The two-line form keeps the tile, because a bot named twice needs the tile more than it
        // needs the column the tile costs.
        let whole = drawn(
            &sidebar_lines_with_tiles(&state, &look, None, 29, 40, false),
            29,
        );
        assert_eq!(whole[0], " A  archive                  ");
    }

    /// A status read that names no bot draws no column at all, so the frame keeps the rows.
    #[test]
    fn no_bots_draw_no_lines() {
        let look = look_at(Tier::C16, true);
        let state = state_of(Vec::new());
        assert!(sidebar_lines(&state, &look, None, 29, 40).is_empty());
    }
}
