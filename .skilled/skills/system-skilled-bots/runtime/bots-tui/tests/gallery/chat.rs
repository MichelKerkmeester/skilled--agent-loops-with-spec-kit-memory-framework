// ───────────────────────────────────────────────────────────────────
// MODULE: Chat Gallery Entries
// ───────────────────────────────────────────────────────────────────

//! The chat tab: `chat_status`, `composer`, `highlight`, `markdown`, `picker_row`, `scroll_marker`,
//! `turn` and `working_line`.
//! Every entry hands the component the area it draws in, so an entry at the size a part needs
//! reads the way the pane reads it.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use bots_tui::components::chat_status::status_line;
use bots_tui::components::composer::chat_composer_block;
use bots_tui::components::highlight::code_spans;
use bots_tui::components::markdown::md_spans;
use bots_tui::components::picker_row::{chat_picker_lines, chat_picker_row_title};
use bots_tui::components::scroll_marker::{below_line, earlier_line, newer_line};
use bots_tui::components::turn::{meta_line, text_line};
use bots_tui::components::welcome::{welcome_rows, Form};
use bots_tui::components::working_line;
use bots_tui::ids::{BotId, Surface};
use bots_tui::layout::chat::{chat_composer_framed, chat_turn_lines};
use bots_tui::model::{ConversationSummary, Message, Role, StatusPayload, StatusRow, Transcript};
use bots_tui::state::{ChatMode, ChatSending, Payload, State};
use bots_tui::style::look::Look;
use bots_tui::text::markdown::render;

use crate::chat_support::{self, hello, now};
use crate::Entry;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The rows of the frame state every part is built at, tall enough for a framed composer.
const STATE_ROWS: u16 = 24;

/// The rows of the short body state, where the composer draws one bare row and no rules.
const SHORT_ROWS: u16 = 10;

/// The fixture instant of a turn's message, a week before the clock every gallery state draws
/// against, so the facts line under it names a whole day age.
const WEEK_AGO: &str = "2026-11-18T21:14:04.000Z";

/// The columns a transcript line draws in, enough for a turn's text and its facts line whole.
const LINE_COLS: u16 = 70;

/// The columns the picker draws in, enough for a bot id and a conversation name whole.
const PICKER_COLS: u16 = 40;

/// The rows the picker takes: a bot row and the row under it.
const PICKER_ROWS: u16 = 2;

/// The columns the composer draws in at the width the mockups use.
const COMPOSER_COLS: u16 = 80;

/// The rows a framed composer takes: its frame's two edges, the one row a draft of one row needs
/// and the status line under the frame.
const COMPOSER_ROWS: u16 = 4;

/// The rows a framed composer takes when its draft needs more rows than the six it draws.
const COMPOSER_SCROLLED_ROWS: u16 = 9;

/// The columns the status line draws in beside the bots column at a 132-column terminal.
const STATUS_WIDE_COLS: u16 = 96;

/// The columns the status line draws in at an 80-column terminal.
const STATUS_NARROW_COLS: u16 = 74;

/// The columns a newer marker's full form needs.
const NEWER_FULL_COLS: u16 = 40;

/// The columns a newer marker's shortened form needs, and its full form does not.
const NEWER_SHORT_COLS: u16 = 20;

/// The columns a newer marker draws in when only its count fits.
const NEWER_BARE_COLS: u16 = 8;

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One gallery entry: the component it belongs to, the state it draws and the area it draws in.
fn entry(
    component: &'static str,
    state: &'static str,
    cols: u16,
    rows: u16,
    draw: impl Fn(&mut Frame, Rect, &Look) + 'static,
) -> Entry {
    Entry {
        component,
        state,
        cols,
        rows,
        draw: Box::new(draw),
    }
}

/// Draws the lines a component returns at the top of the area, cut to the area's own edges.
fn lines(frame: &mut Frame, area: Rect, rows: Vec<Line<'static>>) {
    frame.render_widget(Paragraph::new(rows), area);
}

/// A status payload listing one bot row per id, in the order given.
fn status_listing(bots: &[&str]) -> StatusPayload {
    StatusPayload {
        rows: bots
            .iter()
            .map(|bot_id| StatusRow {
                kind: "bot".to_string(),
                bot_id: (*bot_id).to_string(),
                ..StatusRow::default()
            })
            .collect(),
        ..StatusPayload::default()
    }
}

/// A chat state of the given size whose transcript holds the given messages, oldest first.
fn transcript_state(cols: u16, rows: u16, messages: Vec<Message>) -> State {
    let mut state = chat_support::base(cols, rows);
    chat_support::land(
        &mut state,
        Surface::Chat,
        Payload::Chat(Transcript {
            messages,
            ..Transcript::default()
        }),
    );
    state
}

/// The fixture transcript state a turn is drawn from.
fn turn_state(messages: Vec<Message>) -> State {
    transcript_state(LINE_COLS, STATE_ROWS, messages)
}

/// One message of the fixture transcript, written by ada to the hello bot a week before the
/// fixture instant, so a turn's facts line reads its age alone.
fn message(role: Role, text: &str) -> Message {
    Message {
        id: String::new(),
        bot_id: chat_support::HELLO.to_string(),
        role,
        text: text.to_string(),
        at: WEEK_AGO.to_string(),
        run_id: None,
        by: "ada".to_string(),
    }
}

/// The alpha bot, listed beside the hello bot the chat fixtures draw so the picker holds two rows.
fn alpha() -> BotId {
    BotId("alpha".to_string())
}

/// The picker open on the alpha bot with no conversation list read, so its rows are bots alone.
fn picker_bots() -> State {
    let mut state = chat_support::base(PICKER_COLS, STATE_ROWS);
    chat_support::land(
        &mut state,
        Surface::Status,
        Payload::Status(status_listing(&["alpha", chat_support::HELLO])),
    );
    state.chat_view.picker_selected = Some(alpha());
    state
}

/// The same picker with the standup conversation listed under the alpha bot's row.
fn picker_conversations() -> State {
    let mut state = picker_bots();
    state.chat_view.conversations_for = Some(alpha());
    state.chat_view.conversations = vec![ConversationSummary {
        conversation_id: "standup".to_string(),
        last_message_at: chat_support::NOW.to_string(),
        ..ConversationSummary::default()
    }];
    state
}

/// The same picker with the standup conversation row highlighted over the bot row it sits under.
fn picker_conversation_marked() -> State {
    let mut state = picker_conversations();
    state.chat_view.picker_conversation = Some("standup".to_string());
    state
}

/// One picker state, drawn as the rows a body of the area's height holds.
fn picker_entry(name: &'static str, state: State) -> Entry {
    entry(
        "picker_row",
        name,
        PICKER_COLS,
        PICKER_ROWS,
        move |frame, area, look| {
            let drawn = chat_picker_lines(
                &state,
                look,
                usize::from(area.width),
                usize::from(area.height),
            );
            lines(frame, area, drawn);
        },
    )
}

/// One picker state at the body height of a single row, which is the row Enter picks.
fn picker_row_entry(name: &'static str, state: State) -> Entry {
    entry(
        "picker_row",
        name,
        PICKER_COLS,
        1,
        move |frame, area, look| {
            let title = chat_picker_row_title(&state, look, usize::from(area.width));
            lines(frame, area, vec![title]);
        },
    )
}

/// The whole head of one turn: every line its message wraps to and the facts line under it, at
/// the area's own width.
fn turn_entry(name: &'static str, state: State, index: usize) -> Entry {
    let rows = chat_turn_lines(&state, index, usize::from(LINE_COLS)).len() + 1;
    entry(
        "turn",
        name,
        LINE_COLS,
        u16::try_from(rows).expect("a turn fits the gallery's area"),
        move |frame, area, look| {
            let width = usize::from(area.width);
            let mut drawn: Vec<Line<'static>> = chat_turn_lines(&state, index, width)
                .iter()
                .map(|text| text_line(&state, look, text, width))
                .collect();
            drawn.push(meta_line(&state, look, index, width));
            lines(frame, area, drawn);
        },
    )
}

/// One reply rendered from its markdown, every line it wraps to at the area's own width.
fn markdown_entry(name: &'static str, text: &'static str) -> Entry {
    let rows = render(text, usize::from(LINE_COLS)).len();
    entry(
        "markdown",
        name,
        LINE_COLS,
        u16::try_from(rows).expect("a reply fits the gallery's area"),
        move |frame, area, look| {
            let drawn: Vec<Line<'static>> = render(text, usize::from(area.width))
                .iter()
                .map(|line| Line::from(md_spans(look, line, false)))
                .collect();
            lines(frame, area, drawn);
        },
    )
}

/// One marker line naming the three messages hidden on its side of the window.
fn marker_entry(
    name: &'static str,
    cols: u16,
    line: impl Fn(usize, &Look) -> Line<'static> + 'static,
) -> Entry {
    entry("scroll_marker", name, cols, 1, move |frame, area, look| {
        let width = usize::from(area.width);
        lines(frame, area, vec![line(width, look)]);
    })
}

/// The transcript held after a line went to the hello bot three seconds ago.
fn working_state() -> State {
    let mut state = turn_state(vec![message(Role::Human, "is the release ready?")]);
    state.chat_view.sending = Some(ChatSending {
        bot: hello(),
        text: "is the release ready?".to_string(),
        removed: 0,
        started_at: now() - 3_000,
    });
    state
}

/// A draft of more rows than the composer draws, so the framed composer scrolls it.
fn long_draft() -> String {
    "the release notes are ready and the three merges are on main ".repeat(8)
}

/// A composer state of the given body height with the given mode and draft, caret at the end.
fn composer_state(rows: u16, mode: ChatMode, draft: &str) -> State {
    let mut state = transcript_state(COMPOSER_COLS, rows, Vec::new());
    state.chat_view.mode = mode;
    state.chat_view.draft = draft.to_string();
    state.chat_view.caret = draft.chars().count();
    state
}

/// The same empty draft with a send out, which takes the hint away from the prompt.
fn composer_sending() -> State {
    let mut state = composer_state(STATE_ROWS, ChatMode::Typing, "");
    state.chat_view.sending = Some(ChatSending {
        bot: hello(),
        text: "is the release ready?".to_string(),
        removed: 0,
        started_at: now(),
    });
    state
}

/// A composer state, drawn in its frame with the status line under it in a body tall enough to
/// hold them.
fn composer_entry(name: &'static str, state: State, rows: u16) -> Entry {
    entry(
        "composer",
        name,
        COMPOSER_COLS,
        rows,
        move |frame, area, look| {
            let framed = chat_composer_framed(&state);
            let block =
                chat_composer_block(&state, look, &hello(), usize::from(area.width), framed);
            let mut drawn: Vec<Line<'static>> = Vec::new();
            drawn.extend(block.top);
            drawn.extend(block.lines);
            drawn.extend(block.bottom);
            drawn.extend(block.status);
            lines(frame, area, drawn);
        },
    )
}

// ───────────────────────────────────────────────────────────────────
// 4. ENTRIES
// ───────────────────────────────────────────────────────────────────

/// Every state of the chat parts this file owns, one entry per state of each component.
pub fn entries() -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    entries.extend(picker_entries());
    entries.extend(turn_entries());
    entries.extend(markdown_entries());
    entries.extend(highlight_entries());
    entries.extend(marker_entries());
    entries.push(working_entry());
    entries.extend(welcome_entries());
    entries.extend(composer_entries());
    entries.extend(status_entries());
    entries
}

/// A chat on `main` at one terminal width, with the transcript and the inbox the frame fixtures
/// land, so the status line has a branch, a count and items that wait to name.
fn status_state(cols: u16, branch: Option<&str>) -> State {
    let mut state = chat_support::frame_state("Chat, loaded", cols, 30);
    state.branch = branch.map(str::to_string);
    state
}

/// One status line state, drawn at the width the pane gives it.
fn status_entry(name: &'static str, state: State, cols: u16) -> Entry {
    entry("chat_status", name, cols, 1, move |frame, area, look| {
        lines(
            frame,
            area,
            vec![status_line(&state, look, usize::from(area.width))],
        );
    })
}

/// The status line's states: wide enough for the keys, too narrow for them, and outside a git
/// checkout, where the branch drops.
fn status_entries() -> Vec<Entry> {
    vec![
        status_entry("wide", status_state(132, Some("main")), STATUS_WIDE_COLS),
        status_entry("narrow", status_state(80, Some("main")), STATUS_NARROW_COLS),
        status_entry("no branch", status_state(80, None), STATUS_NARROW_COLS),
    ]
}

/// Lines of one block tagged `tag`, each drawn with its runs coloured by kind.
fn highlight_entry(name: &'static str, tag: &'static str, code: &'static [&'static str]) -> Entry {
    entry(
        "highlight",
        name,
        LINE_COLS,
        u16::try_from(code.len()).expect("a block fits the gallery's area"),
        move |frame, area, look| {
            let drawn: Vec<Line<'static>> = code
                .iter()
                .map(|text| Line::from(code_spans(look, tag, text)))
                .collect();
            lines(frame, area, drawn);
        },
    )
}

/// The two highlight states: a rust block with every kind of run, and a diff.
fn highlight_entries() -> Vec<Entry> {
    vec![
        highlight_entry(
            "rust",
            "rust",
            &[
                "fn main() {",
                "    let n = 42; // the answer",
                "    print(\"hi\");",
                "}",
            ],
        ),
        highlight_entry("diff", "diff", &["@@ -1 +1 @@", "-old line", "+new line"]),
    ]
}

/// The markdown states: the inline marks with a heading and a list, a fenced block, and the quote,
/// task items, table and rule a reply draws as structure.
fn markdown_entries() -> Vec<Entry> {
    vec![
        markdown_entry(
            "inline",
            "# Release\nShips **today** with *one* fix in `ci.yml`:\n- the cache bump",
        ),
        markdown_entry("block", "```rust\nfn main() {\n    let n = 1;\n}\n```"),
        markdown_entry(
            "quote, tasks, table and rule",
            "> Fewer handoffs.\n- [x] staged\n- [ ] canary\n| p | ms |\n| - | - |\n| p99 | 890 |\n---",
        ),
    ]
}

/// The four picker states: a bot row and a conversation row, each with its marked form.
fn picker_entries() -> Vec<Entry> {
    vec![
        // The picker marks the row it highlights, so a plain row only draws beside a marked one.
        picker_entry("bot", picker_bots()),
        picker_row_entry("bot marked", picker_bots()),
        picker_entry("conversation", picker_conversations()),
        picker_row_entry("conversation marked", picker_conversation_marked()),
    ]
}

/// The eight message states the mark and the facts line tell apart.
fn turn_entries() -> Vec<Entry> {
    let asked = "what changed on main since yesterday?";
    let replied = "Three merges: the lint fix, the changelog and the CI cache bump.";
    let wrapped = "what changed on main since yesterday?\nand did the cache warm up?";
    let listed = "Three merges landed on main:\n- the lint fix, which also removes the two unused imports\n- the changelog for the release notes\n- the CI cache bump";
    vec![
        turn_entry("human", turn_state(vec![message(Role::Human, asked)]), 0),
        turn_entry(
            "human wrapped",
            turn_state(vec![message(Role::Human, wrapped)]),
            0,
        ),
        turn_entry(
            "human unanswered",
            turn_state(vec![message(Role::Human, "did the cache warm up?")]),
            0,
        ),
        turn_entry(
            "bot done",
            turn_state(vec![
                message(Role::Human, asked),
                message(Role::Bot, replied),
            ]),
            1,
        ),
        turn_entry(
            "bot list",
            turn_state(vec![
                message(Role::Human, asked),
                message(Role::Bot, listed),
            ]),
            1,
        ),
        turn_entry(
            "bot needs you",
            turn_state(vec![
                message(Role::Human, asked),
                message(Role::Bot, "needs you: approve the release notes"),
            ]),
            1,
        ),
        turn_entry(
            "bot failed",
            turn_state(vec![
                message(Role::Human, asked),
                message(Role::Bot, "failed: executor exited 1"),
            ]),
            1,
        ),
        turn_entry(
            "unknown role",
            turn_state(vec![message(
                Role::Unknown("system".to_string()),
                "the transcript was rewritten",
            )]),
            0,
        ),
    ]
}

/// The six marker states: the line above the window, the three forms of the line below it, and
/// the whole and bare forms of the line under a turn too tall for the window.
fn marker_entries() -> Vec<Entry> {
    vec![
        marker_entry("earlier", NEWER_FULL_COLS, |width, look| {
            earlier_line(3, width, look)
        }),
        marker_entry("newer whole", NEWER_FULL_COLS, |width, look| {
            newer_line(3, width, look)
        }),
        marker_entry("newer short", NEWER_SHORT_COLS, |width, look| {
            newer_line(3, width, look)
        }),
        marker_entry("newer bare", NEWER_BARE_COLS, |width, look| {
            newer_line(3, width, look)
        }),
        marker_entry("below whole", NEWER_FULL_COLS, |width, look| {
            below_line(26, width, look)
        }),
        marker_entry("below bare", NEWER_BARE_COLS, |width, look| {
            below_line(26, width, look)
        }),
    ]
}

/// The welcome block's five states: ready, loading, refused, no bot and folded to one line.
fn welcome_entries() -> Vec<Entry> {
    let ready = || Form::Ready("hello".to_string());
    let cases: [(&'static str, Form, u16); 5] = [
        ("ready", ready(), 10),
        ("loading", Form::Loading("hello".to_string()), 10),
        (
            "refused",
            Form::Refused(vec!["No messages yet. The last read failed.".to_string()]),
            10,
        ),
        ("no bot", Form::NoBots, 10),
        ("folded", ready(), 2),
    ];
    cases
        .into_iter()
        .map(|(name, form, rows)| {
            let mut state = turn_state(Vec::new());
            state.mouse = true;
            entry(
                "welcome",
                name,
                LINE_COLS,
                rows,
                move |frame, area, look| {
                    let rows = welcome_rows(
                        &state,
                        look,
                        &form,
                        usize::from(area.width),
                        usize::from(area.height),
                    );
                    lines(
                        frame,
                        area,
                        rows.into_iter().map(|(line, _)| line).collect(),
                    );
                },
            )
        })
        .collect()
}

/// The one working line, naming the bot the turn went to and the time since the send.
fn working_entry() -> Entry {
    let state = working_state();
    entry(
        "working_line",
        "one",
        LINE_COLS,
        1,
        move |frame, area, look| {
            let line = working_line::line(&state, look, &hello(), usize::from(area.width));
            lines(frame, area, vec![line]);
        },
    )
}

/// The seven composer states: its two modes, its draft's rows, its bare form and a send on its way.
fn composer_entries() -> Vec<Entry> {
    vec![
        composer_entry(
            "idle",
            composer_state(STATE_ROWS, ChatMode::Main, ""),
            COMPOSER_ROWS,
        ),
        composer_entry(
            "typing empty",
            composer_state(STATE_ROWS, ChatMode::Typing, ""),
            COMPOSER_ROWS,
        ),
        composer_entry(
            "typing",
            composer_state(STATE_ROWS, ChatMode::Typing, "is the release ready?"),
            COMPOSER_ROWS,
        ),
        composer_entry(
            "several rows",
            composer_state(STATE_ROWS, ChatMode::Typing, &long_draft()),
            COMPOSER_SCROLLED_ROWS,
        ),
        composer_entry(
            "bare",
            composer_state(SHORT_ROWS, ChatMode::Typing, "is the release ready?"),
            1,
        ),
        composer_entry(
            "bare wrapped",
            composer_state(SHORT_ROWS, ChatMode::Typing, &long_draft()),
            1,
        ),
        composer_entry("sending", composer_sending(), COMPOSER_ROWS),
    ]
}
