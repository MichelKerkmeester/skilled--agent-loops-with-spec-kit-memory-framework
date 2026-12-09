// ───────────────────────────────────────────────────────────────────
// MODULE: Detail Block
// ───────────────────────────────────────────────────────────────────

//! The detail column every pane draws for its selected row, in the form beside a wide list and in
//! the four-line form a phone docks under it.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

use crate::components::activity_row::{activity_time, state_word};
use crate::components::clip_spans;
use crate::components::group_heading;
use crate::components::inbox_row::{is_open, item_word};
use crate::components::routine_row::routine_start;
use crate::components::status_mark::{marker, state_color};
use crate::ids::BotId;
use crate::model::{parse_utc, ActivityRow, InboxItem, ItemState, Role, Routine, RunState};
use crate::state::{
    bot_name_with_id, chat_bots, chat_unanswered, shown_title, ChatMode, PaneState, State,
};
use crate::style::look::Look;
use crate::style::metrics::DOCK_LINES;
use crate::text::age::{age, clock, when};
use crate::text::wrap;
use crate::text::{clip, count, printable};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The weight a page's own name takes: the row's text with the selected row's weight added, so a
/// name reads as the heading of the page it opens.
fn strong(look: &Look) -> Style {
    look.role(|roles| roles.row)
        .patch(look.role(|roles| roles.row_selected))
}

/// The first line of a bot page: the bot's id in the weight a page's name takes and, after the
/// separator, what the bot or its item is doing now. A detail pane lifts the line onto its own top
/// rule as the pane's title, and a page or a dock draws it as its first line, so a page drawn over
/// the list still says the state the hidden row would have said.
fn header_line(bot: &str, now: Vec<Span<'static>>, width: usize, look: &Look) -> Line<'static> {
    let mut spans = vec![Span::styled(printable(bot), strong(look))];
    if !now.is_empty() {
        let separator = look.glyph(|glyphs| glyphs.separator);
        spans.push(Span::styled(
            format!(" {separator} "),
            look.role(|roles| roles.row_meta),
        ));
        spans.extend(now);
    }
    clip_spans(spans, width, look.glyph(|glyphs| glyphs.ellipsis))
}

/// What a bot does now, for the first line of its activity page: the count of its items waiting
/// on an answer, or that one of its runs is at work, each in its state's ink.
fn activity_now(state: &State, row: &ActivityRow, look: &Look) -> Vec<Span<'static>> {
    let open = state
        .inbox
        .rows
        .iter()
        .filter(|item| item.bot_id == row.bot_id && is_open(state, item))
        .count();
    let working = state
        .activity
        .rows
        .iter()
        .flat_map(|group| group.rows.iter())
        .any(|run| run.bot_id == row.bot_id && run.state == RunState::Working);
    if open > 0 {
        vec![Span::styled(
            count(open, "needs you", "need you"),
            state_color(look, &RunState::NeedsYou),
        )]
    } else if working {
        vec![Span::styled(
            "working".to_string(),
            state_color(look, &RunState::Working),
        )]
    } else {
        Vec::new()
    }
}

/// The words for the state an inbox item is in, for the first line of its page.
fn inbox_now(state: &State, item: &InboxItem, open: bool, look: &Look) -> Vec<Span<'static>> {
    let words = if open {
        ask_word(item).to_string()
    } else if item.state == ItemState::Expired {
        "Expired".to_string()
    } else {
        item_word(state, item)
    };
    if words.is_empty() {
        return Vec::new();
    }
    vec![Span::styled(words, look.role(|roles| roles.row_meta))]
}

/// The phrase a routine starts on, for the first line of its page. A routine with no start repeats
/// on nothing, and a start that names nothing draws no phrase, so the line says nothing then.
fn routine_now(routine: &Routine, look: &Look) -> Vec<Span<'static>> {
    let start = routine_start(routine);
    if routine.starts.is_empty() || start.trim().is_empty() {
        return Vec::new();
    }
    vec![Span::styled(start, look.role(|roles| roles.row_meta))]
}

/// The words an ask takes: a decision that offers no replies asks for a permission, and one that
/// offers replies or any other kind waits on an answer, so the reader knows what the item wants
/// before opening it.
fn ask_word(item: &InboxItem) -> &'static str {
    // The runtime writes a question with replies as a decision too, so the replies decide.
    match (item.kind.as_deref(), item.options.is_empty()) {
        (None | Some("decision"), true) => "Wants your approval",
        _ => "Waiting for your answer",
    }
}

/// The first open item of one bot, in payload order, which is the ask the page answers.
fn open_item<'a>(state: &'a State, bot: &str) -> Option<&'a InboxItem> {
    state
        .inbox
        .rows
        .iter()
        .find(|item| item.bot_id == bot && is_open(state, item))
}

/// One piece of prose wrapped to the column, so a question or a phrase keeps every word it holds.
fn prose(text: &str, width: usize, style: Style, look: &Look) -> Vec<Line<'static>> {
    let text = printable(text);
    if text.trim().is_empty() {
        return Vec::new();
    }
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    wrap(&text, width.max(1))
        .into_iter()
        .map(|line| Line::styled(clip(&line, width, ellipsis), style))
        .collect()
}

/// One fact line as the display lines it takes.
///
/// The parts of a fact share a line while they fit. A part that does not fit opens the next line
/// without the separator that would have joined it, because a separator at the break would end the
/// line with a word that belongs to the line under it. A part wider than the column wraps at a
/// word, so a long schedule loses nothing.
fn fact_lines(parts: &[String], width: usize, look: &Look) -> Vec<Line<'static>> {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let style = look.role(|roles| roles.row_meta);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let room = width.max(1);
    let mut rows: Vec<String> = Vec::new();
    let mut row = String::new();
    for part in parts
        .iter()
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
    {
        let joined = if row.is_empty() {
            part.to_string()
        } else {
            format!("{row} {separator} {part}")
        };
        if UnicodeWidthStr::width(joined.as_str()) <= room {
            row = joined;
            continue;
        }
        if !row.is_empty() {
            rows.push(std::mem::take(&mut row));
        }
        let mut wrapped = wrap(part, room);
        row = wrapped.pop().unwrap_or_default();
        rows.extend(wrapped);
    }
    if !row.is_empty() {
        rows.push(row);
    }
    rows.into_iter()
        .map(|row| Line::styled(clip(&row, width, ellipsis), style))
        .collect()
}

/// The rows the activity read holds for this bot, split into what it already did and what it will
/// do. The selected row is left out, because the page above it already draws that row.
fn bot_runs<'a>(
    state: &'a State,
    selected: &ActivityRow,
) -> (Vec<&'a ActivityRow>, Vec<&'a ActivityRow>) {
    let mut done = Vec::new();
    let mut next = Vec::new();
    for row in state
        .activity
        .rows
        .iter()
        .flat_map(|group| group.rows.iter())
    {
        if row.bot_id != selected.bot_id || row == selected {
            continue;
        }
        match row.state {
            RunState::Working | RunState::Done | RunState::Stopped | RunState::Failed => {
                done.push(row);
            }
            RunState::Scheduled | RunState::Recurring => next.push(row),
            // A needs-you row is the ask above, and a state this build does not know says nothing
            // about what the bot did or will do.
            _ => {}
        }
    }
    (done, next)
}

/// A section of the page: its heading with the count of its rows, then the rows themselves.
fn section(
    title: &str,
    rows: &[&ActivityRow],
    state: &State,
    width: usize,
    look: &Look,
) -> Vec<Line<'static>> {
    let mut lines = vec![group_heading::line(title, rows.len(), width, look)];
    lines.extend(rows.iter().map(|row| section_row(state, row, width, look)));
    lines
}

/// One row of a section: the marker of its state two columns in, then the words that name it.
fn section_row(state: &State, row: &ActivityRow, width: usize, look: &Look) -> Line<'static> {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    // A repeating row is named by its start phrase, which is what the reader came for, and its own
    // instant is the next fire rather than something that has happened.
    let mut parts = match row.state {
        RunState::Recurring => row
            .schedule
            .as_deref()
            .map(printable)
            .filter(|schedule| !schedule.trim().is_empty())
            .map_or_else(|| vec![state_title(row)], |schedule| vec![schedule]),
        _ => vec![state_title(row)],
    };
    if row.state != RunState::Recurring {
        if let Some((age, _)) = when(state.now, &row.at, state.local_offset) {
            parts.push(age);
        }
    }
    let words = parts.join(&format!(" {separator} "));
    clip_spans(
        vec![
            Span::raw("  "),
            Span::styled(marker(&row.state, look), state_color(look, &row.state)),
            Span::styled(format!(" {words}"), look.role(|roles| roles.row)),
        ],
        width,
        ellipsis,
    )
}

/// The state word a dock reads: the payload's own word with the underscore opened out, because the
/// dock is a sentence under a rule rather than a field of the payload.
fn state_said(row: &ActivityRow) -> String {
    state_word(row).replace('_', " ")
}

/// The state word a section row capitalises, so a row under a heading reads as a sentence.
fn state_title(row: &ActivityRow) -> String {
    let word = state_word(row);
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// The words a lateness class reads, because the class names the code's own state rather than a
/// reader's words for it.
fn lateness_word(class: &str) -> String {
    match class {
        "on-time" => "on time".to_string(),
        "catch-up" => "caught up".to_string(),
        other => printable(other),
    }
}

/// The phrase a grant's rung reads: a rung is a word of the bot's own vocabulary, so the page says
/// what it means rather than naming it.
fn grant_phrase(rung: &str) -> String {
    match rung {
        "kind" => "asks because of its kind".to_string(),
        "rule" => "asks because of a rule".to_string(),
        "auto-review" => "asks after an auto-review".to_string(),
        "extra-vigilant" => "asks because it is extra vigilant".to_string(),
        "bot" => "asks because its bot always asks".to_string(),
        other => printable(other),
    }
}

/// The page lines: every block after one blank line, and a block holding nothing leaves no blank
/// line behind it.
fn page(blocks: Vec<Vec<Line<'static>>>) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = Vec::new();
    for block in blocks.into_iter().filter(|block| !block.is_empty()) {
        if !lines.is_empty() {
            lines.push(Line::default());
        }
        lines.extend(block);
    }
    lines
}

/// The detail column of the selected activity row: the bot's page.
pub fn activity_detail(
    state: &State,
    row: &ActivityRow,
    width: usize,
    look: &Look,
) -> Vec<Line<'static>> {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let arrow = look.glyph(|glyphs| glyphs.arrow_to);
    let mut blocks: Vec<Vec<Line<'static>>> = vec![vec![header_line(
        &bot_name_with_id(state, &row.bot_id),
        activity_now(state, row, look),
        width,
        look,
    )]];
    // The ask is what the page exists to answer, so it stands above the facts that explain it.
    // The open ask is the one block the eye lands on, so it stands on the ask surface in the
    // raised column, and a page or dock look draws it as before.
    if let Some(item) = open_item(state, &row.bot_id) {
        let asking = look.asking();
        let mut ask = prose(
            &item.question,
            width,
            asking.role(|roles| roles.row),
            &asking,
        );
        let words = format!(
            "{} {separator} {} {arrow} inbox",
            ask_word(item),
            crate::keys::inbox_key()
        );
        ask.extend(prose(
            &words,
            width,
            asking.role(|roles| roles.row_meta),
            &asking,
        ));
        blocks.push(ask);
    }
    let mut parts: Vec<String> = Vec::new();
    match row.state {
        // A run at work has no outcome yet, so the one fact about it is how long it has worked,
        // dated the way the row and the dock date it so the three never disagree.
        RunState::Working => {
            parts.push("working".to_string());
            parts.push(activity_time(state, row));
        }
        // An ask is dated from its own question, so the state word the ask already names is not
        // repeated in front of it.
        RunState::NeedsYou => {
            if let Some((age, date)) = when(state.now, &row.at, state.local_offset) {
                parts.push(format!("asked {age}"));
                parts.push(date);
            }
        }
        _ => {
            parts.push(state_word(row));
            if let Some((age, date)) = when(state.now, &row.at, state.local_offset) {
                parts.push(age);
                parts.push(date);
            }
            if let Some(schedule) = row
                .schedule
                .as_deref()
                .map(printable)
                .filter(|schedule| !schedule.trim().is_empty())
            {
                parts.push(schedule);
            }
        }
    }
    let mut facts = fact_lines(&parts, width, look);
    // The actor ran the work the facts describe, so it stands on the line under them.
    if let Some(actor) = row
        .actor
        .as_deref()
        .map(printable)
        .filter(|actor| !actor.trim().is_empty())
    {
        facts.extend(fact_lines(&[format!("by {actor}")], width, look));
    }
    blocks.push(facts);
    let (done, next) = bot_runs(state, row);
    if !done.is_empty() {
        blocks.push(section("Activity", &done, state, width, look));
    }
    if !next.is_empty() {
        blocks.push(section("Upcoming", &next, state, width, look));
    }
    page(blocks)
}

/// One dock line: the bot in the weight a page's name takes, then the rest of the line muted, so
/// the bot a docked row is about leads every line it heads.
fn dock_head(bot: &str, rest: &str, width: usize, look: &Look) -> Line<'static> {
    let mut spans = vec![Span::styled(printable(bot), strong(look))];
    if !rest.is_empty() {
        spans.push(Span::raw("  "));
        spans.push(Span::styled(
            rest.to_string(),
            look.role(|roles| roles.row_meta),
        ));
    }
    clip_spans(spans, width, look.glyph(|glyphs| glyphs.ellipsis))
}

/// One dock line drawn whole in one role, cut at the dock's width with the ellipsis.
fn dock_said(text: &str, style: Style, width: usize, look: &Look) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    Line::styled(clip(text, width, ellipsis), style)
}

/// A dock line a row may have nothing to say for, which stays blank rather than pulling the line
/// under it up into the place a reader looks for it.
fn or_blank(line: Option<Line<'static>>) -> Line<'static> {
    line.unwrap_or_default()
}

/// The four lines a dock holds: what the row has to say, then blank lines to the dock's own
/// height, so the status row under it never moves with the row a reader stands on.
fn docked(lines: Vec<Line<'static>>) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = lines.into_iter().take(usize::from(DOCK_LINES)).collect();
    lines.resize(usize::from(DOCK_LINES), Line::default());
    lines
}

/// The docked detail of the selected activity row: the bot with its state and age, the ask it
/// waits on, the words that name that ask and the actor with the date, in the four lines a phone
/// has under the list.
///
/// The four lines keep their places whether or not the row has something to say on each of them,
/// because a line that moves with the payload would put the same fact in a different row of the
/// dock as the reader walks the list.
pub fn activity_dock(
    state: &State,
    row: &ActivityRow,
    width: usize,
    look: &Look,
) -> Vec<Line<'static>> {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let arrow = look.glyph(|glyphs| glyphs.arrow_to);
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let meta = look.role(|roles| roles.row_meta);
    // The dock dates the row the way the row dates itself, so the two never disagree about when
    // the bot last did this.
    let head = format!(
        "{} {separator} {}",
        state_said(row),
        activity_time(state, row)
    );
    let item = open_item(state, &row.bot_id);
    let ask = item.map(|item| {
        clip_spans(
            vec![
                Span::styled(
                    format!("{} ", look.glyph(|glyphs| glyphs.needs_you)),
                    state_color(look, &RunState::NeedsYou),
                ),
                Span::styled(printable(&item.question), look.role(|roles| roles.row)),
            ],
            width,
            ellipsis,
        )
    });
    let words = item.map(|item| {
        dock_said(
            &format!(
                "{} {separator} {} {arrow} inbox",
                ask_word(item),
                crate::keys::inbox_key()
            ),
            meta,
            width,
            look,
        )
    });
    // The actor ran the work the row describes, so it stands with the date the row happened on
    // rather than with the date of the ask above it.
    let actor = row
        .actor
        .as_deref()
        .map(printable)
        .filter(|actor| !actor.trim().is_empty())
        .map(|actor| {
            let text = match when(state.now, &row.at, state.local_offset) {
                Some((_, date)) => format!("by {actor} {separator} {date}"),
                None => format!("by {actor}"),
            };
            dock_said(&text, meta, width, look)
        });
    docked(vec![
        dock_head(&bot_name_with_id(state, &row.bot_id), &head, width, look),
        or_blank(ask),
        or_blank(words),
        or_blank(actor),
    ])
}

/// The detail column of the selected inbox item: the bot's page with the ask it waits on.
pub fn inbox_detail(
    state: &State,
    item: &InboxItem,
    width: usize,
    look: &Look,
) -> Vec<Line<'static>> {
    let open = is_open(state, item);
    let mut blocks: Vec<Vec<Line<'static>>> = vec![vec![header_line(
        &bot_name_with_id(state, &item.bot_id),
        inbox_now(state, item, open, look),
        width,
        look,
    )]];
    // The open ask is the one block the eye lands on, so it stands on the ask surface in the
    // raised column, and a page or dock look draws it as before.
    let asking = if open { look.asking() } else { *look };
    let mut ask = prose(&item.question, width, strong(&asking), &asking);
    for (index, option) in item.options.iter().enumerate() {
        let line = format!("  {}. {}", index + 1, printable(option));
        ask.extend(prose(&line, width, asking.role(|roles| roles.row), &asking));
    }
    blocks.push(ask);
    let mut facts: Vec<Line<'static>> = Vec::new();
    if let Some((age, date)) = when(state.now, &item.at, state.local_offset) {
        facts.extend(fact_lines(&[format!("asked {age}"), date], width, look));
    }
    if let Some((age, date)) = when(state.now, &item.expires_at, state.local_offset) {
        // An item still waiting names the time it has left, and one past its expiry names how long
        // ago it stopped taking an answer. A closed item's own expiry decided nothing.
        if !age.starts_with("in ") {
            facts.extend(fact_lines(&[format!("expired {age}")], width, look));
        } else if open {
            facts.extend(fact_lines(&[format!("expires {age}"), date], width, look));
        }
    }
    // The first line already says an approval or a choice, so only a kind that says more earns a
    // line of its own.
    if let Some(kind) = item
        .kind
        .as_deref()
        .map(printable)
        .filter(|kind| !kind.trim().is_empty() && kind != "decision" && kind != "choice")
    {
        facts.extend(fact_lines(&[kind], width, look));
    }
    if let Some(grant) = item.grants.as_ref() {
        let kind = printable(&grant.kind);
        let mut parts: Vec<String> = Vec::new();
        if !kind.trim().is_empty() {
            parts.push(kind);
        }
        parts.push(grant_phrase(&printable(&grant.rung)));
        facts.extend(fact_lines(&parts, width, look));
    }
    blocks.push(facts);
    // The key that answers the item is worth naming only while the item still takes an answer.
    if open {
        blocks.push(prose(
            "Enter answers it.",
            width,
            look.role(|roles| roles.row),
            look,
        ));
    }
    page(blocks)
}

/// The docked detail of the selected inbox item: the bot with the words that name the wait, the
/// question, the expiry and the key that answers it, in the four lines a phone has under the list.
pub fn inbox_dock(
    state: &State,
    item: &InboxItem,
    width: usize,
    look: &Look,
) -> Vec<Line<'static>> {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let open = is_open(state, item);
    let meta = look.role(|roles| roles.row_meta);
    let word = look.role(|roles| roles.row);
    // The words are the ones the item's own page opens on, so the dock and the page never name
    // the same wait two ways.
    let words = if open {
        ask_word(item).to_string()
    } else if item.state == ItemState::Expired {
        "Expired".to_string()
    } else {
        item_word(state, item)
    };
    // An item still waiting names the time it has left and one past its expiry says how long ago
    // it stopped taking an answer, which is the pair its page draws.
    let expiry = when(state.now, &item.expires_at, state.local_offset).and_then(|(age, date)| {
        if !age.starts_with("in ") {
            Some(dock_said(&format!("expired {age}"), meta, width, look))
        } else if open {
            let text = format!("expires {age} {separator} {date}");
            Some(dock_said(&text, meta, width, look))
        } else {
            None
        }
    });
    docked(vec![
        dock_head(&bot_name_with_id(state, &item.bot_id), &words, width, look),
        dock_said(&printable(&item.question), word, width, look),
        or_blank(expiry),
        // The key that answers the item is worth naming only while the item still takes one.
        or_blank(open.then(|| dock_said("Enter answers it.", word, width, look))),
    ])
}

/// The detail column of the selected routine: the bot's page with what the routine does.
pub fn routines_detail(
    state: &State,
    routine: &Routine,
    width: usize,
    look: &Look,
) -> Vec<Line<'static>> {
    let mut blocks: Vec<Vec<Line<'static>>> = vec![vec![header_line(
        &bot_name_with_id(state, &routine.bot_id.0),
        routine_now(routine, look),
        width,
        look,
    )]];
    blocks.push(prose(
        &routine.what,
        width,
        look.role(|roles| roles.row),
        look,
    ));
    // The row a routine draws already names its switch and its next fire, so the page keeps only
    // what happened: the last run, the last fire and the met condition.
    let mut facts: Vec<Line<'static>> = Vec::new();
    if let Some(run) = routine.last_run.as_ref() {
        let outcome = printable(&run.outcome);
        let parts = match when(state.now, &run.at, state.local_offset) {
            Some((age, date)) => vec![format!("last run {outcome} {age}"), date],
            None => vec![format!("last run {outcome}")],
        };
        facts.extend(fact_lines(&parts, width, look));
    }
    if let Some(fire) = routine.last_fire.as_ref() {
        if let Some((_, date)) = when(state.now, &fire.fired_at, state.local_offset) {
            let mut parts = vec![format!("last fire {date}")];
            if let Some(class) = fire
                .lateness_class
                .as_deref()
                .map(printable)
                .filter(|class| !class.trim().is_empty())
            {
                parts.push(lateness_word(&class));
            }
            facts.extend(fact_lines(&parts, width, look));
        }
    }
    if let Some((age, date)) = routine
        .until_met_at
        .as_deref()
        .and_then(|at| when(state.now, at, state.local_offset))
    {
        facts.extend(fact_lines(&[format!("until met {age}"), date], width, look));
    }
    blocks.push(facts);
    page(blocks)
}

/// The docked detail of the selected routine: the bot with its start, what it does, its next fire
/// and its last run, in the four lines a phone has under the list.
pub fn routines_dock(
    state: &State,
    routine: &Routine,
    width: usize,
    look: &Look,
) -> Vec<Line<'static>> {
    let separator = look.glyph(|glyphs| glyphs.separator);
    let meta = look.role(|roles| roles.row_meta);
    let word = look.role(|roles| roles.row);
    // A routine with no start repeats on nothing, and a start that names nothing draws no phrase,
    // so the line says the bot alone rather than a dash.
    let start = routine_start(routine);
    let head = if routine.starts.is_empty() || start.trim().is_empty() {
        String::new()
    } else {
        start
    };
    // A fire still ahead reads as the wait left and one that has passed reads as due, so the two
    // never read alike and the dock says what the row above it says.
    let next = routine.next_fire_at.as_deref().map(|next| {
        let word = match parse_utc(next) {
            Some(at) if at > state.now => "next",
            _ => "due",
        };
        let text = match when(state.now, next, state.local_offset) {
            Some((wait, date)) => format!("{word} {wait} {separator} {date}"),
            None => format!("{word} {}", age(state.now, next)),
        };
        dock_said(&text, meta, width, look)
    });
    let run = routine.last_run.as_ref().map(|run| {
        let outcome = printable(&run.outcome);
        let text = match when(state.now, &run.at, state.local_offset) {
            Some((wait, _)) => format!("last run {outcome} {wait}"),
            None => format!("last run {outcome}"),
        };
        dock_said(&text, meta, width, look)
    });
    docked(vec![
        dock_head(
            &bot_name_with_id(state, &routine.bot_id.0),
            &head,
            width,
            look,
        ),
        dock_said(&printable(&routine.what), word, width, look),
        or_blank(next),
        or_blank(run),
    ])
}

/// One detail line: a fixed key padded to the label column, then the sanitized value.
fn field(key: &str, value: &str, label: usize) -> String {
    format!("{key:<label$} {}", printable(value))
}

/// One chat detail line, cut to the detail column's width.
fn chat_detail_line(key: &str, value: &str, width: usize, look: &Look) -> Line<'static> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let text = field(key, value, look.spacing().chat_detail_label);
    Line::from(clip(&text, width, ellipsis))
}

/// The conversation file a bot's messages are stored in.
fn chat_file(bot: &BotId) -> String {
    format!("conversations/{}.jsonl", bot.0)
}

/// The item id inside the first `(item ...)` of a parked message's text.
fn item_id(text: &str) -> Option<String> {
    let rest = text.split_once("(item ")?.1;
    Some(rest.split_once(')')?.0.to_string())
}

/// The secret's name inside the first `[redacted: ...]` of a message's text.
fn redacted_name(text: &str) -> Option<String> {
    let rest = text.split_once("[redacted: ")?.1;
    Some(rest.split_once(']')?.0.to_string())
}

/// The chat pane's detail column: the conversation, its newest reply and what it holds.
pub fn chat_detail(
    state: &State,
    bot: Option<&BotId>,
    pane: PaneState,
    width: usize,
    look: &Look,
) -> Vec<Line<'static>> {
    let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
    let separator = look.glyph(|glyphs| glyphs.separator);
    let messages = &state.chat.rows.messages;
    let mut lines = vec![Line::from(clip("Detail", width, ellipsis)), Line::from("")];
    if state.chat_view.mode == ChatMode::Picking {
        let bots = chat_bots(state);
        let selected = state
            .chat_view
            .picker_selected
            .as_ref()
            .filter(|selected| bots.contains(*selected));
        if let Some(selected) = selected {
            let name = bot_name_with_id(state, &selected.0);
            lines.push(chat_detail_line("bot", &name, width, look));
            lines.push(chat_detail_line("conversation", &selected.0, width, look));
            // The count belongs to the chosen conversation, so it is drawn only for that row.
            if Some(selected) == bot && state.chat.last_ok_at.is_some() {
                lines.push(chat_detail_line(
                    "messages",
                    &messages.len().to_string(),
                    width,
                    look,
                ));
            }
        }
        return lines;
    }
    let Some(bot) = bot else {
        return lines;
    };
    lines.push(chat_detail_line("conversation", &bot.0, width, look));
    // The title leads with what the conversation is about, and the bot keeps its id beside its
    // alias, so the fields always name the id the CLI takes.
    if let Some(title) = shown_title(state) {
        lines.push(chat_detail_line("title", &title, width, look));
    }
    let name = bot_name_with_id(state, &bot.0);
    lines.push(chat_detail_line("default bot", &name, width, look));
    // The raw line a failed read came with stays here, since the status row says it in words.
    if let Some(error) = state
        .chat
        .error
        .as_deref()
        .and_then(|line| line.lines().next())
    {
        lines.push(chat_detail_line("error", error, width, look));
    }
    if matches!(pane, PaneState::Loading | PaneState::Error) {
        return lines;
    }
    lines.push(chat_detail_line(
        "messages",
        &messages.len().to_string(),
        width,
        look,
    ));
    let file = chat_file(bot);
    if state.chat_view.sending_to_chosen().is_some() {
        let since = messages.iter().rfind(|message| message.role == Role::Human);
        let value = match since {
            Some(message) => format!("to {}, since {}", bot.0, clock(&message.at)),
            None => format!("to {}", bot.0),
        };
        lines.push(chat_detail_line("sending", &value, width, look));
        lines.push(chat_detail_line("file", &file, width, look));
        return lines;
    }
    if messages
        .last()
        .is_some_and(|message| message.role == Role::Human)
    {
        let unanswered: Vec<usize> = (0..messages.len())
            .filter(|index| chat_unanswered(state, *index))
            .collect();
        let newest = unanswered.last().and_then(|index| messages.get(*index));
        let value = match newest {
            Some(message) => format!(
                "{}, {} {separator} {}",
                unanswered.len(),
                message.by,
                clock(&message.at)
            ),
            None => unanswered.len().to_string(),
        };
        lines.push(chat_detail_line("unanswered", &value, width, look));
        lines.push(chat_detail_line("file", &file, width, look));
        return lines;
    }
    if let Some(reply) = messages
        .iter()
        .rev()
        .find(|message| message.role == Role::Bot)
    {
        let name = crate::state::bot_name(state, &reply.bot_id);
        let mut value = format!("{name} {separator} {}", clock(&reply.at));
        if reply.text.starts_with("needs you: ") {
            value.push_str(&format!(" {separator} needs you"));
        } else if reply.text.starts_with("failed: ") {
            value.push_str(&format!(" {separator} failed"));
        }
        lines.push(chat_detail_line("last reply", &value, width, look));
        if let Some(run_id) = reply.run_id.as_deref() {
            lines.push(chat_detail_line("run", run_id, width, look));
        }
        if reply.text.starts_with("needs you: ") {
            if let Some(item) = item_id(&reply.text) {
                lines.push(chat_detail_line("item", &item, width, look));
            }
            let answer = format!("Inbox, {}", crate::keys::inbox_key());
            lines.push(chat_detail_line("answer in", &answer, width, look));
        } else if let Some(reason) = reply.text.strip_prefix("failed: ") {
            let first = reason.lines().next().unwrap_or_default();
            lines.push(chat_detail_line("reason", first, width, look));
        } else if let Some(name) = redacted_name(&reply.text) {
            lines.push(chat_detail_line("redacted", &name, width, look));
        } else {
            lines.push(chat_detail_line("file", &file, width, look));
        }
        return lines;
    }
    lines.push(chat_detail_line("file", &file, width, look));
    lines
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::ids::EpochMs;
    use crate::model::{ActivityGroup, Grant, LastFire, LastRun, Start};
    use crate::state::Remote;
    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// The instant every case is written against, so a case reads a day it names.
    const NOW: EpochMs = 1_795_641_244_000;

    /// The 16-colour look, whose tier holds no band behind the tile.
    fn bare() -> Look {
        Look::new(&SHEET, Tier::C16, false, false)
    }

    /// The truecolor look, whose tier holds the tile's band.
    fn band() -> Look {
        Look::new(&SHEET, Tier::Rgb, false, false)
    }

    /// One activity row of one bot in one state, asked at the instant the cases share.
    fn row(bot: &str, state: RunState) -> ActivityRow {
        ActivityRow {
            bot_id: bot.to_string(),
            identity: format!("skilled-scratch/{bot}"),
            state,
            at: "2026-11-18T21:12:00.000Z".to_string(),
            ..ActivityRow::default()
        }
    }

    /// One open inbox item of one bot, with the kind and the expiry a case names.
    fn item(bot: &str, question: &str, kind: Option<&str>, expires: &str) -> InboxItem {
        InboxItem {
            bot_id: bot.to_string(),
            question: question.to_string(),
            kind: kind.map(str::to_string),
            state: ItemState::Open,
            at: "2026-11-18T21:05:00.000Z".to_string(),
            expires_at: expires.to_string(),
            options: Vec::new(),
            ..InboxItem::default()
        }
    }

    /// One activity group holding the rows a case names.
    fn group(title: &str, rows: Vec<ActivityRow>) -> ActivityGroup {
        ActivityGroup {
            id: title.to_lowercase().replace(' ', "_"),
            title: title.to_string(),
            rows,
        }
    }

    /// A state at the case clock, holding the reads a case draws.
    fn state(groups: Vec<ActivityGroup>, items: Vec<InboxItem>) -> State {
        State {
            now: NOW,
            activity: Remote {
                rows: groups,
                ..Remote::default()
            },
            inbox: Remote {
                rows: items,
                ..Remote::default()
            },
            ..State::default()
        }
    }

    /// One routine that ran, fired and met its condition on the instants a case names.
    fn digest_routine() -> Routine {
        Routine {
            bot_id: BotId("digest".to_string()),
            what: "the morning digest".to_string(),
            starts: vec![Start {
                kind: "cron".to_string(),
                summary: Some("every 6h".to_string()),
                ..Start::default()
            }],
            last_run: Some(LastRun {
                run_id: "20261125T181500Z-digest".to_string(),
                at: "2026-11-25T18:15:00.000Z".to_string(),
                outcome: "completed".to_string(),
                reason: None,
            }),
            last_fire: Some(LastFire {
                fired_at: "2026-11-25T18:15:04.000Z".to_string(),
                lateness_class: Some("on-time".to_string()),
                ..LastFire::default()
            }),
            until_met_at: Some("2026-11-25T19:00:00.000Z".to_string()),
            switch: "enabled".to_string(),
            ..Routine::default()
        }
    }

    /// The cells one line draws, with its spans read in order.
    fn said(line: &Line<'static>) -> String {
        line.spans
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    /// The cells of a whole page, one string per line.
    fn drawn(lines: &[Line<'static>]) -> Vec<String> {
        lines.iter().map(said).collect()
    }

    /// The first line is the bot's name and what it does now, which the pane draws as its title on
    /// the rule, with no tile on any tier.
    #[test]
    fn the_first_line_names_the_bot_and_what_it_does_now() {
        let look = bare();
        let mark = look.glyph(|glyphs| glyphs.needs_you);
        let asks = row("hello", RunState::NeedsYou);
        let state = state(
            vec![group("Needs you", vec![asks.clone()])],
            vec![item(
                "hello",
                "Ship the release?",
                None,
                "2026-11-26T17:44:04.000Z",
            )],
        );
        let bare_lines = drawn(&activity_detail(&state, &asks, 47, &look));
        assert_eq!(bare_lines[0], "hello \u{b7} 1 needs you");
        let filled = drawn(&activity_detail(&state, &asks, 47, &band()));
        assert_eq!(filled[0], "hello \u{b7} 1 needs you");
        // The state is said in words, so the line draws no mark the selected row already draws.
        assert!(!bare_lines[0].contains(mark));
    }

    /// The page is one block under another with a blank line between them, so the ask, the facts
    /// and the sections read apart from each other.
    #[test]
    fn the_page_is_the_header_the_ask_the_facts_and_the_sections() {
        let look = bare();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let arrow = look.glyph(|glyphs| glyphs.arrow_to);
        let asks = row("hello", RunState::NeedsYou);
        let done = row("hello", RunState::Done);
        let state = state(
            vec![group("Needs you", vec![asks.clone(), done])],
            vec![item(
                "hello",
                "Ship the release?",
                None,
                "2026-11-26T17:44:04.000Z",
            )],
        );
        let expected = [
            "hello \u{b7} 1 needs you".to_string(),
            String::new(),
            "Ship the release?".to_string(),
            format!(
                "Wants your approval {separator} {} {arrow} inbox",
                crate::keys::inbox_key()
            ),
            String::new(),
            format!("asked 7d ago {separator} 18 Nov 21:12"),
            String::new(),
            "Activity 1".to_string(),
            format!(
                "  {} Done {separator} 7d ago",
                look.glyph(|glyphs| glyphs.done)
            ),
        ];
        let lines = drawn(&activity_detail(&state, &asks, 47, &look));
        assert_eq!(lines[..], expected[..]);
    }

    /// An ask says it wants an approval for a decision that offers no replies, and an answer for a
    /// decision that offers replies and for every other kind.
    #[test]
    fn the_ask_word_follows_the_replies_and_the_kind() {
        let ask = |kind: Option<&str>, options: &[&str]| {
            let mut asks = item("digest", "Which channel?", kind, "2026-11-26T17:44:04.000Z");
            asks.options = options.iter().map(|option| option.to_string()).collect();
            ask_word(&asks)
        };
        assert_eq!(ask(None, &[]), "Wants your approval");
        assert_eq!(ask(Some("decision"), &[]), "Wants your approval");
        assert_eq!(ask(None, &["email", "chat"]), "Waiting for your answer");
        assert_eq!(ask(Some("decision"), &["email"]), "Waiting for your answer");
        assert_eq!(ask(Some("memory-proposal"), &[]), "Waiting for your answer");
    }

    /// A run at work says how long it has worked and carries the actor under it, because the work
    /// has no outcome the page could name yet, and the dock dates it the same way.
    #[test]
    fn a_working_row_says_how_long_it_has_worked() {
        let look = bare();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let at_work = ActivityRow {
            actor: Some("ada".to_string()),
            ..row("nightly-report", RunState::Working)
        };
        let state = state(vec![group("Working", vec![at_work.clone()])], Vec::new());
        let expected = [
            "nightly-report \u{b7} working".to_string(),
            String::new(),
            format!("working {separator} 7d"),
            "by ada".to_string(),
        ];
        let lines = drawn(&activity_detail(&state, &at_work, 47, &look));
        assert_eq!(lines[..], expected[..]);
        let dock = drawn(&activity_dock(&state, &at_work, 44, &look));
        assert!(
            dock[0].ends_with(&format!("working {separator} 7d")),
            "{dock:?}"
        );

        // A start that does not parse has no age, so the page says so with the mark every other
        // unreadable time draws.
        let odd = ActivityRow {
            at: "not a time".to_string(),
            ..at_work
        };
        let lines = drawn(&activity_detail(&state, &odd, 47, &look));
        assert_eq!(lines[2], format!("working {separator} ?"));
    }

    /// A fact too wide for the column breaks at its last separator, and the separator at the break
    /// is dropped so no line ends with a word that belongs to the line under it.
    #[test]
    fn a_fact_breaks_at_the_last_separator_that_fits() {
        let look = bare();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let parts = [
            "scheduled".to_string(),
            "6d ago".to_string(),
            "26 Nov 00:15".to_string(),
            "every 6h".to_string(),
        ];
        assert_eq!(
            drawn(&fact_lines(&parts, 24, &look)),
            vec![
                format!("scheduled {separator} 6d ago"),
                format!("26 Nov 00:15 {separator} every 6h"),
            ]
        );
    }

    /// A part wider than the column wraps at a word, so a long phrase loses nothing to the cut.
    #[test]
    fn a_part_wider_than_the_column_wraps() {
        let look = bare();
        let parts = ["every 6h while the repository is idle".to_string()];
        assert_eq!(
            drawn(&fact_lines(&parts, 16, &look)),
            vec![
                "every 6h while".to_string(),
                "the repository".to_string(),
                "is idle".to_string(),
            ]
        );
    }

    /// A section holds this bot's other runs and leaves out the selected row, another bot's rows
    /// and a state that says nothing about what the bot did or will do.
    #[test]
    fn the_sections_hold_the_bots_other_runs() {
        let look = bare();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let asks = row("hello", RunState::NeedsYou);
        let scheduled = ActivityRow {
            at: "2026-11-26T00:15:00.000Z".to_string(),
            ..row("hello", RunState::Scheduled)
        };
        let recurring = ActivityRow {
            schedule: Some("every 6h".to_string()),
            at: "2026-11-26T00:15:00.000Z".to_string(),
            ..row("hello", RunState::Recurring)
        };
        let state = state(
            vec![group(
                "All",
                vec![
                    asks.clone(),
                    row("hello", RunState::Done),
                    row("hello", RunState::Stopped),
                    row("hello", RunState::Failed),
                    scheduled,
                    recurring,
                    row("digest", RunState::Done),
                ],
            )],
            Vec::new(),
        );
        let tail = [
            "Activity 3".to_string(),
            format!(
                "  {} Done {separator} 7d ago",
                look.glyph(|glyphs| glyphs.done)
            ),
            format!(
                "  {} Stopped {separator} 7d ago",
                look.glyph(|glyphs| glyphs.stopped)
            ),
            format!(
                "  {} Failed {separator} 7d ago",
                look.glyph(|glyphs| glyphs.failed)
            ),
            String::new(),
            "Upcoming 2".to_string(),
            format!(
                "  {} Scheduled {separator} in 3h",
                look.glyph(|glyphs| glyphs.scheduled)
            ),
            format!("  {} every 6h", look.glyph(|glyphs| glyphs.recurring)),
        ];
        let lines = drawn(&activity_detail(&state, &asks, 47, &look));
        assert_eq!(lines[lines.len() - tail.len()..], tail[..]);
    }

    /// The inbox page names the wait, asks in the page's own weight, numbers the options and keeps
    /// the expiry only while the item still takes an answer.
    #[test]
    fn the_inbox_page_numbers_the_options_and_keeps_the_expiry() {
        let look = bare();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let mut asks = item("digest", "Which channel?", None, "2026-11-26T17:44:04.000Z");
        asks.options = vec!["email".to_string(), "chat".to_string()];
        let state = state(Vec::new(), vec![asks.clone()]);
        let expected = [
            "digest \u{b7} Waiting for your answer".to_string(),
            String::new(),
            "Which channel?".to_string(),
            "  1. email".to_string(),
            "  2. chat".to_string(),
            String::new(),
            format!("asked 7d ago {separator} 18 Nov 21:05"),
            format!("expires in 20h {separator} 26 Nov 17:44"),
            String::new(),
            "Enter answers it.".to_string(),
        ];
        let lines = inbox_detail(&state, &asks, 47, &look);
        assert_eq!(drawn(&lines)[..], expected[..]);
        assert_eq!(lines[2].style, strong(&look));
    }

    /// A grant names its kind and the phrase its rung reads, so a reader learns why the bot asks.
    #[test]
    fn a_grant_names_its_kind_and_the_phrase_of_its_rung() {
        let look = bare();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let mut granted = item(
            "hello",
            "Ship the release?",
            None,
            "2026-11-26T17:44:04.000Z",
        );
        granted.grants = Some(Grant {
            kind: "post".to_string(),
            rung: "kind".to_string(),
        });
        let state = state(Vec::new(), Vec::new());
        let lines = drawn(&inbox_detail(&state, &granted, 47, &look));
        assert!(lines.contains(&format!("post {separator} asks because of its kind")));
        assert_eq!(grant_phrase("rule"), "asks because of a rule");
        assert_eq!(grant_phrase("auto-review"), "asks after an auto-review");
        assert_eq!(
            grant_phrase("extra-vigilant"),
            "asks because it is extra vigilant"
        );
        assert_eq!(grant_phrase("bot"), "asks because its bot always asks");
        assert_eq!(grant_phrase("other"), "other");
    }

    /// A closed item drops the answer key and says how long ago it stopped taking an answer,
    /// while the kind line it carries stands whether or not the item still takes one.
    #[test]
    fn a_closed_item_offers_no_answer_key() {
        let look = bare();
        let mut gone = item(
            "archive",
            "Delete the old runs?",
            Some("permission"),
            "2026-11-19T20:14:04.000Z",
        );
        gone.state = ItemState::Expired;
        let state = state(Vec::new(), vec![gone.clone()]);
        let lines = drawn(&inbox_detail(&state, &gone, 47, &look));
        assert_eq!(lines[0], "archive \u{b7} Expired");
        assert!(!lines.iter().any(|line| line == "Enter answers it."));
        assert!(lines.iter().any(|line| line == "permission"));
        assert!(lines.iter().any(|line| line.starts_with("expired 6d ago")));
    }

    /// A page whose blocks hold nothing draws only the line that holds something, so no blank line
    /// stands over an empty section.
    #[test]
    fn a_block_with_nothing_in_it_leaves_no_blank_line() {
        let look = bare();
        let quiet = ActivityRow {
            at: String::new(),
            ..row("archive", RunState::NeedsYou)
        };
        let state = state(vec![group("Needs you", vec![quiet.clone()])], Vec::new());
        assert_eq!(
            drawn(&activity_detail(&state, &quiet, 47, &look)),
            vec!["archive".to_string()]
        );
    }

    /// A routine's page keeps what its row does not already show: the last run with its age and
    /// time, the last fire with its lateness word and the met condition.
    #[test]
    fn a_routine_page_holds_what_its_row_does_not() {
        let look = bare();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let routine = digest_routine();
        let state = state(Vec::new(), Vec::new());
        let expected = [
            format!("digest {separator} every 6h"),
            String::new(),
            "the morning digest".to_string(),
            String::new(),
            format!("last run completed 2h ago {separator} 18:15"),
            format!("last fire 18:15 {separator} on time"),
            format!("until met 2h ago {separator} 19:00"),
        ];
        let lines = drawn(&routines_detail(&state, &routine, 47, &look));
        assert_eq!(lines[..], expected[..]);
        assert!(!lines
            .iter()
            .any(|line| line.contains("next") || line.contains("enabled")));
    }

    /// The activity dock reads the bot with its state and age, the ask it waits on, the words that
    /// name that ask and the actor with the date, and it says nothing on a line the row has
    /// nothing for.
    #[test]
    fn the_activity_dock_reads_the_bot_the_ask_and_the_actor() {
        let look = bare();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let arrow = look.glyph(|glyphs| glyphs.arrow_to);
        let mark = look.glyph(|glyphs| glyphs.needs_you);
        let asks = ActivityRow {
            actor: Some("ada".to_string()),
            ..row("hello", RunState::NeedsYou)
        };
        let case = state(
            vec![group("Needs you", vec![asks.clone()])],
            vec![item(
                "hello",
                "Ship the release?",
                None,
                "2026-11-26T17:44:04.000Z",
            )],
        );
        let lines = activity_dock(&case, &asks, 44, &look);
        let said: Vec<String> = drawn(&lines);
        assert_eq!(
            said[..],
            [
                format!("hello  needs you {separator} 7d ago"),
                format!("{mark} Ship the release?"),
                format!(
                    "Wants your approval {separator} {} {arrow} inbox",
                    crate::keys::inbox_key()
                ),
                format!("by ada {separator} 18 Nov 21:12"),
            ][..]
        );
        assert_eq!(
            lines[0].spans[0].style,
            strong(&look),
            "the bot's own weight"
        );
        assert_eq!(lines[0].spans[1].content.as_ref(), "  ", "the gap under it");
        assert_eq!(
            lines[0].spans[2].style,
            look.role(|roles| roles.row_meta),
            "the state and age beside it"
        );
        assert_eq!(
            lines[1].spans[0].style,
            look.role(|roles| roles.mark_needs_you),
            "the mark of the ask"
        );

        // A row whose bot waits on nothing keeps the two ask lines blank, so the actor stays on
        // the dock's last line and no fact moves up under the bot.
        let quiet = ActivityRow {
            actor: Some("ada".to_string()),
            ..row("archive", RunState::Done)
        };
        let case = state(Vec::new(), Vec::new());
        let said = drawn(&activity_dock(&case, &quiet, 44, &look));
        assert_eq!(said[1], "");
        assert_eq!(said[2], "");
        assert_eq!(said[3], format!("by ada {separator} 18 Nov 21:12"));
    }

    /// The inbox dock names the wait, the question, the expiry and the key that answers it, and a
    /// closed item says how long ago it stopped taking an answer and offers no key.
    #[test]
    fn the_inbox_dock_names_the_wait_the_expiry_and_the_key() {
        let look = bare();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let mut asks = item("digest", "Which channel?", None, "2026-11-26T17:44:04.000Z");
        asks.options = vec!["email".to_string(), "chat".to_string()];
        let case = state(Vec::new(), vec![asks.clone()]);
        assert_eq!(
            drawn(&inbox_dock(&case, &asks, 44, &look))[..],
            [
                "digest  Waiting for your answer".to_string(),
                "Which channel?".to_string(),
                format!("expires in 20h {separator} 26 Nov 17:44"),
                "Enter answers it.".to_string(),
            ][..]
        );

        let mut gone = item(
            "archive",
            "Delete the old runs?",
            Some("permission"),
            "2026-11-19T20:14:04.000Z",
        );
        gone.state = ItemState::Expired;
        let case = state(Vec::new(), vec![gone.clone()]);
        assert_eq!(
            drawn(&inbox_dock(&case, &gone, 44, &look))[..],
            [
                "archive  Expired".to_string(),
                "Delete the old runs?".to_string(),
                "expired 6d ago".to_string(),
                String::new(),
            ][..]
        );
    }

    /// The routines dock names the bot with its start, what it does, its next fire and its last
    /// run, and a routine with none of the last three keeps the dock's four lines.
    #[test]
    fn the_routines_dock_names_the_start_the_next_fire_and_the_last_run() {
        let look = bare();
        let separator = look.glyph(|glyphs| glyphs.separator);
        let mut routine = digest_routine();
        routine.next_fire_at = Some("2026-11-26T00:15:00.000Z".to_string());
        let case = state(Vec::new(), Vec::new());
        assert_eq!(
            drawn(&routines_dock(&case, &routine, 44, &look))[..],
            [
                "digest  every 6h".to_string(),
                "the morning digest".to_string(),
                format!("next in 3h {separator} 26 Nov 00:15"),
                "last run completed 2h ago".to_string(),
            ][..]
        );

        let quiet = Routine {
            bot_id: BotId("archive".to_string()),
            ..Routine::default()
        };
        let said = drawn(&routines_dock(&case, &quiet, 44, &look));
        assert_eq!(said[0], "archive");
        assert_eq!(said[1], "");
        assert_eq!(said[2], "");
        assert_eq!(said[3], "");
    }

    /// A dock line too wide for the width it draws in is cut at the ellipsis, so it never runs
    /// under the pane's edge or over the last cell of the rule the dock draws above it.
    #[test]
    fn a_dock_line_is_cut_at_the_width_it_draws_in() {
        let look = bare();
        let ellipsis = look.glyph(|glyphs| glyphs.ellipsis);
        let asks = ActivityRow {
            actor: Some("ada".to_string()),
            ..row("hello", RunState::NeedsYou)
        };
        let case = state(
            vec![group("Needs you", vec![asks.clone()])],
            vec![item(
                "hello",
                "Ship the release?",
                None,
                "2026-11-26T17:44:04.000Z",
            )],
        );
        let said = drawn(&activity_dock(&case, &asks, 12, &look));
        assert_eq!(said.len(), 4);
        for line in &said {
            assert!(
                UnicodeWidthStr::width(line.as_str()) <= 12,
                "{line:?} is wider than the dock"
            );
        }
        assert!(
            said.iter().any(|line| line.ends_with(ellipsis)),
            "no line names the cut: {said:?}"
        );
    }
}
