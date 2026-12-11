// ───────────────────────────────────────────────────────────────────
// MODULE: Screen State
// ───────────────────────────────────────────────────────────────────

//! The screen state and the questions the screen asks of it.

/// What needs the operator next: waiting items, bots in attention order and runs not seen yet.
mod attention;
/// The chat's data and the questions the screen asks about it: picker rows, searches, held asks and notices.
mod chat;

/// The key contexts the screen is in, the conditions a key row reads and the exit hint.
mod context;

/// The health page's data and the rows it draws from the status read.
mod health;

/// The help panel's data, groups and lines.
mod help;

/// The names the screen draws for a bot and a conversation, and the rename prompt.
mod identity;

/// The messages the loop reduces, the effects it returns and the replies they carry.
mod messages;

/// The answer panel's data and the rows its list shows.
mod overlay;

/// The command palette's data and its entries.
mod palette;

/// The list keys, filters and selection lookups of the list panes.
mod rows;

/// The status line, the outcome marks, the toasts and the counts the tab strip, the status bar and the pane titles draw.
pub mod status;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::layout::Rect;

use crate::ids::{BotId, EpochMs, ItemId, Tab};
use crate::model::{ActivityGroup, InboxItem, Routine, StatusPayload, Transcript};
use crate::style::look::ThemeName;
use crate::style::metrics::{
    BODY_MARGIN, CHROME_ROWS, COMPACT_COLUMN_FROM, COMPACT_COLUMN_WIDTH, DETAIL_FROM, MIN_COLS,
    MIN_ROWS, SIDEBAR_FROM, SIDEBAR_WIDTH, WIDE,
};

pub use attention::{
    baseline_seen, bot_working, bots_by_attention, failed_draft, failed_runs, next_needs_you,
    note_seen, quiet_for, run_failed, shown_bot, step_bot, step_order, unseen, unseen_count,
    waiting_items, working_row, QUIET_MS,
};
pub use chat::{
    chat_bots, chat_held, chat_held_step_words, chat_queued_line, chat_unanswered,
    file_list_filter, file_list_matches, file_list_passes, history_matches, notice_key_label,
    picker_highlighted_row, picker_rows, print_text, refusal_of, refusal_words, ChatFailed,
    ChatMode, ChatQueued, ChatSending, ChatView, FileList, HistorySearch, NoticeKey, PickerRow,
    TranscriptSearch,
};

pub(crate) use attention::waiting;
pub(crate) use chat::history_preview;

pub use context::{
    chat_fields_open, cond, context_stack, exit_hint_text, read_branch, ExitHint, EXIT_HINT_MS,
};

use context::{cond_with, help_stack, stack_of};
pub(crate) use context::{detail_open, selected_row};

pub use health::{health_rows, Health, HealthRow, CALM_LINE};

pub use help::{help_groups, help_key_rows, help_lines, help_title, Help};

pub use identity::{
    bot_alias, bot_name, bot_name_with_id, conversation_title, rebuild_aliases, shown_title,
    trusted_aliases, RenamePrompt,
};

pub use messages::{
    AnswerError, AnswerOk, ChatError, ChatOk, Effect, FailKind, Msg, Payload, Read, ReadError,
    Scope, Verb,
};

pub use overlay::{
    grant_expiry, list_rows, row_label, ListRow, Overlay, OverlayView, Phase, GRANT_HOURS,
};

pub use palette::{
    initials_at, menu_bot, palette_armed, palette_listed, theme_choices, Command, MenuEntry,
    Palette, ThemeList,
};

pub(crate) use palette::palette_keys;

pub use rows::{
    activity_folding, activity_key, activity_row_lines, filtered_view, folds, group_open,
    tab_filter, ActivityKey,
};

pub(crate) use rows::{activity_keys, activity_row_keys, inbox_keys, routine_keys};

pub use status::{
    bot_count, finished_run, first_run, is_notice, open_count, read_failure_text, spinner_moving,
    working_count, Announced, AnsweredRow, Finished, Outcome, Source, StatusLine, Toast,
    FINISHED_MS, TOAST_MS,
};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// Whether the terminal has focus, as its focus reports last said.
///
/// Three states rather than a flag, because a terminal that never reports focus must keep the
/// screen's behaviour from before it asked: seen marks land and notices post, as they always did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    /// No report has arrived, so the screen does not know and acts as it did before it asked.
    #[default]
    Unknown,
    /// The last report said the terminal gained focus.
    Focused,
    /// The last report said the terminal lost focus.
    Unfocused,
}

/// The five states a data pane draws, derived and never stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneState {
    /// No read has landed and none has failed.
    Loading,
    /// No read has landed and one has failed.
    Error,
    /// A read landed and a later one failed.
    Stale,
    /// A read landed and the payload holds no row.
    Empty,
    /// A read landed and the payload holds at least one row.
    Rows,
}

/// The payload of one surface, with the bookkeeping a pane needs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Remote<T> {
    /// The payload of the last successful read.
    pub rows: T,
    /// The state clock when the last successful read landed.
    pub last_ok_at: Option<EpochMs>,
    /// The composed failure line of the last failed read.
    pub error: Option<String>,
    /// A fetch for this surface is out and its reply has not landed.
    pub in_flight: bool,
    /// The generation of the newest fetch issued for this surface.
    pub generation: u64,
}

/// A terminal size in cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    /// The terminal's columns.
    pub cols: u16,
    /// The terminal's rows.
    pub rows: u16,
}

/// One pane's selection and scroll.
#[derive(Clone, Debug, PartialEq)]
pub struct PaneView<K> {
    /// The selected row's key, absent only while the list is empty.
    pub selected: Option<K>,
    /// The selected row's index after the last move or reconcile.
    pub anchor: usize,
    /// The first visible display line of the list.
    pub scroll: usize,
}

/// The tab a drill left and the row selected there, which Esc returns to.
#[derive(Clone, Debug, PartialEq)]
pub enum DrillOrigin {
    /// The Activity tab, with its selected row.
    Activity(Option<ActivityKey>),
    /// The Routines tab, with its selected routine.
    Routines(Option<BotId>),
}

impl DrillOrigin {
    /// The tab the drill left.
    pub fn tab(&self) -> Tab {
        match self {
            DrillOrigin::Activity(_) => Tab::Activity,
            DrillOrigin::Routines(_) => Tab::Routines,
        }
    }
}

/// The row filter of each list tab, empty when that list shows every row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowFilters {
    /// The Activity tab's row filter.
    pub activity: String,
    /// The Inbox tab's row filter.
    pub inbox: String,
    /// The Routines tab's row filter.
    pub routines: String,
}

/// Everything the reducer reads and the view draws.
///
/// The instant a frame is built at and the zone it reads that instant in are both handed in, so a
/// test fixes them and nothing under a frame reaches the machine's own clock.
// The derived equality compares the two functions by address, which is all a test of a state ever
// wants and is never what tells one zone from another.
#[allow(unpredictable_function_pointer_comparisons)]
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    /// The time the last tick carried, the only clock the reducer reads.
    pub now: EpochMs,
    /// The offset from UTC in seconds of an instant in the operator's time zone. The clock and the
    /// zone are read through this field, so a test keeps both fixed and the screen is drawn at a
    /// known time.
    pub local_offset: fn(EpochMs) -> i64,
    /// The first tick at or after this time issues a refresh.
    pub next_poll_at: EpochMs,
    /// Whether the last poll found nothing new, so the next one waits longer.
    pub quiet: bool,
    /// The terminal's columns and rows from the last resize.
    pub size: Size,
    /// The tab the body draws.
    pub active_tab: Tab,
    /// The `status --json` payload, read by the header.
    pub status: Remote<StatusPayload>,
    /// The aliases the screen may draw, by bot id, worked out from the status rows each time a
    /// read leaves them final, so a drawn name is one lookup.
    pub aliases: std::collections::BTreeMap<String, String>,
    /// The `activity --json` payload, read by the activity pane.
    pub activity: Remote<Vec<ActivityGroup>>,
    /// The `inbox --json` payload, read by the inbox pane and the overlay.
    pub inbox: Remote<Vec<InboxItem>>,
    /// The `routines --json` payload, read by the routines pane.
    pub routines: Remote<Vec<Routine>>,
    /// The activity selection and scroll.
    pub activity_view: PaneView<ActivityKey>,
    /// The inbox selection and scroll.
    pub inbox_view: PaneView<ItemId>,
    /// The routines selection and scroll.
    pub routines_view: PaneView<BotId>,
    /// The chosen bot's conversation, read by the chat pane.
    pub chat: Remote<Transcript>,
    /// The chat pane's bot, mode, draft, history, scroll, send in flight and picker highlight.
    pub chat_view: ChatView,
    /// The decision or choice overlay, when open.
    pub overlay: Option<Overlay>,
    /// The prompt's cursor, reset each time a prompt opens or closes.
    pub overlay_view: OverlayView,
    /// The command menu, when open.
    pub palette: Option<Palette>,
    /// The help panel, absent while it is closed.
    pub help: Option<Help>,
    /// The health page, absent while it is closed.
    pub health: Option<Health>,
    /// Whether the terminal has focus, unknown until its first focus report.
    pub focus: Focus,
    /// Whether the selected list row's detail is open over the body.
    pub detail: bool,
    /// Whether the Chat tab's fields are open in the panel docked under the transcript.
    pub chat_detail: bool,
    /// The tab and row the last drill left, which Esc returns to, absent with no drill pending.
    pub drill_origin: Option<DrillOrigin>,
    /// The mouse is captured under `--mouse`, so help names the wheel and the click.
    pub mouse: bool,
    /// The editor command `Ctrl+G` runs, read from `VISUAL` or `EDITOR` at start, absent when
    /// neither names one.
    pub editor: Option<Vec<String>>,
    /// The at-sign file list, absent while it is closed.
    pub file_list: Option<FileList>,
    /// The Chat tab's rename prompt, absent while it is closed.
    pub rename: Option<RenamePrompt>,
    /// How many file lists have opened, so a listing that lands after its list closed is dropped.
    pub file_lists_opened: u64,
    /// The theme picked from the theme list, absent while the screen draws the one it opened with.
    pub theme: Option<ThemeName>,
    /// The theme `--theme` opened the screen in, which the theme list opens on until one is picked.
    pub launch_theme: ThemeName,
    /// Whether the colour scheme the terminal last reported while the screen runs is dark, absent
    /// until a report arrives, so the start-up reading stands until then.
    pub live_dark: Option<bool>,
    /// Colour is off whatever the theme, by `NO_COLOR`, `TERM=dumb`, a piped stdout or `--mono`,
    /// so the theme list offers Mono alone.
    pub colour_off: bool,
    /// The theme list, absent while it is closed.
    pub themes: Option<ThemeList>,
    /// The row filter of each list tab.
    pub filters: RowFilters,
    /// What the status row draws, the newest failure or warning.
    pub last_error: Option<StatusLine>,
    /// The run the newest Activity read saw finish, named on the status row for a few seconds.
    pub finished: Option<Finished>,
    /// The run a chat send named when it returned, so the Activity read that later sees that run
    /// finish does not name it a second time, however late that read lands.
    pub announced: Option<Announced>,
    /// The bots whose failed run stopped being news because the main pane showed them, which keep
    /// their place in the column until the walk or click sequence ends with any other key or click, so a walk through the column does
    /// not skip the bots that stood after them and a clicked line does not jump away.
    pub held_rank: Vec<String>,
    /// The typed answers a prompt held when the next-waiting key moved past it, by item, so its
    /// prompt opens on the same words when the walk comes back to it.
    pub answer_drafts: Vec<(ItemId, String)>,
    /// The exit hint, drawn while a second exit key would quit.
    pub exit_hint: Option<ExitHint>,
    /// Items with an answer out and no reply back yet.
    pub pending_answers: Vec<ItemId>,
    /// The operator verbs sent and not answered yet, oldest first.
    pub pending_verbs: Vec<(Verb, BotId)>,
    /// Outcome words drawn on answered rows until a later inbox read.
    pub answered: Vec<AnsweredRow>,
    /// The checkout passed as `--repo`, which names this screen's own identity.
    pub checkout: Option<String>,
    /// The branch the checkout has out, read once a read cycle on the read worker, absent outside
    /// a git checkout, on a detached head or when git could not be read.
    pub branch: Option<String>,
    /// The key the terminal takes to select text while the mouse is captured.
    pub select: crate::keys::SelectKey,
    /// The screen has just opened on the Chat tab, so the first status read chooses a bot and
    /// focuses the composer.
    pub start_on_chat: bool,
    /// The identity of the status bot row whose path is the checkout, once a status read names one.
    pub own_identity: Option<String>,
    /// The needs-you items the last status read lists under another identity.
    pub foreign_items: Vec<ItemId>,
    /// The open inbox items the last good inbox read counted, absent before the first one.
    pub open_count: Option<usize>,
    /// Each bot with the id of the last run the operator has seen for it, so a run that ended
    /// since reads as unseen until the bot is shown.
    pub seen_runs: Vec<(String, String)>,
    /// Whether a status read has set the seen runs yet, so only the first read's runs count as
    /// seen and a bot a later read adds brings its finished run in as news.
    pub seen_baselined: bool,
    /// The in-app text selection, absent while nothing is selected.
    pub selection: Option<Selection>,
    /// The full-screen transcript viewer's first drawn line, absent while the viewer is closed.
    pub viewer: Option<usize>,
    /// The reverse history search over the chat history, absent while it is closed.
    pub history_search: Option<HistorySearch>,
    /// The search over the Chat transcript, absent while it is closed.
    pub transcript_search: Option<TranscriptSearch>,
    /// The body cell the left button went down on, which a drag selects from.
    pub press: Option<(u16, u16)>,
    /// The short line a copy leaves on the status row, until its time runs out.
    pub toast: Option<Toast>,
    /// Whether the menu's `print` ran, so a clean exit writes the shown conversation to the shell.
    pub print_on_exit: bool,
}

/// One selection: the cell the drag began on, the cell it reached, and the body it stays in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    /// The cell the selection began on, column then row.
    pub anchor: (u16, u16),
    /// The cell the selection reached, column then row.
    pub head: (u16, u16),
    /// The body the selection stays inside.
    pub region: Rect,
}

/// A state that has read no clock, holds nothing and reads UTC, which is where the binary starts
/// before the first tick and every caller starts in a test.
impl Default for State {
    fn default() -> State {
        State {
            now: 0,
            local_offset: utc,
            next_poll_at: 0,
            quiet: false,
            size: Default::default(),
            active_tab: Default::default(),
            status: Default::default(),
            aliases: Default::default(),
            activity: Default::default(),
            inbox: Default::default(),
            routines: Default::default(),
            activity_view: Default::default(),
            inbox_view: Default::default(),
            routines_view: Default::default(),
            chat: Default::default(),
            chat_view: Default::default(),
            overlay: Default::default(),
            overlay_view: Default::default(),
            palette: Default::default(),
            help: Default::default(),
            health: None,
            focus: Focus::Unknown,
            detail: false,
            chat_detail: false,
            drill_origin: None,
            mouse: false,
            editor: None,
            file_list: None,
            rename: None,
            file_lists_opened: 0,
            theme: None,
            launch_theme: ThemeName::System,
            live_dark: None,
            colour_off: false,
            themes: None,
            filters: Default::default(),
            last_error: Default::default(),
            finished: Default::default(),
            announced: None,
            held_rank: Vec::new(),
            answer_drafts: Vec::new(),
            exit_hint: Default::default(),
            pending_answers: Default::default(),
            pending_verbs: Default::default(),
            answered: Default::default(),
            checkout: Default::default(),
            branch: None,
            select: Default::default(),
            start_on_chat: Default::default(),
            own_identity: Default::default(),
            foreign_items: Default::default(),
            open_count: Default::default(),
            seen_runs: Vec::new(),
            seen_baselined: false,
            selection: None,
            viewer: None,
            history_search: None,
            transcript_search: None,
            press: None,
            toast: None,
            print_on_exit: false,
        }
    }
}

/// The zone a state reads until the caller installs the machine's own, which is UTC.
///
/// A zone that returns zero keeps a default state's times in the instant it was handed, so a test
/// reads the same cells on every host.
pub(crate) fn utc(_: EpochMs) -> i64 {
    0
}

/// How many rows a payload holds, so a pane state can tell empty from full.
pub trait RowCount {
    /// The number of rows the payload holds.
    fn row_count(&self) -> usize;
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl<K> Default for PaneView<K> {
    fn default() -> Self {
        PaneView {
            selected: None,
            anchor: 0,
            scroll: 0,
        }
    }
}

impl<T> RowCount for Vec<T> {
    fn row_count(&self) -> usize {
        self.len()
    }
}

impl RowCount for StatusPayload {
    fn row_count(&self) -> usize {
        self.rows.len()
    }
}

impl RowCount for Transcript {
    fn row_count(&self) -> usize {
        self.messages.len()
    }
}

impl<T: RowCount> Remote<T> {
    /// Derives the pane state from the last read, the last failure and the rows.
    pub fn pane_state(&self) -> PaneState {
        match (self.last_ok_at, self.error.is_some()) {
            (None, false) => PaneState::Loading,
            (None, true) => PaneState::Error,
            (Some(_), true) => PaneState::Stale,
            (Some(_), false) => {
                if self.rows.row_count() == 0 {
                    PaneState::Empty
                } else {
                    PaneState::Rows
                }
            }
        }
    }
}

impl State {
    /// Whether the screen names a checkout and no status read has landed yet, so no other read can
    /// be filtered to its own rows.
    pub fn identity_pending(&self) -> bool {
        self.checkout.is_some() && self.status.last_ok_at.is_none()
    }

    /// Whether the terminal is too small to draw the screen.
    pub fn too_small(&self) -> bool {
        self.size.cols < MIN_COLS || self.size.rows < MIN_ROWS
    }

    /// The text rows a pane holds once the bands and the pane's own rules are taken.
    pub fn body_rows(&self) -> usize {
        // The pane's own rules take a row above and below its text.
        usize::from(self.size.rows)
            .saturating_sub(usize::from(CHROME_ROWS))
            .saturating_sub(2)
    }

    /// The list rows a pane can draw, at least one.
    pub fn page_rows(&self) -> usize {
        self.body_rows().max(1)
    }

    /// Whether a list body draws the detail column beside its rows, beside the sidebar or from
    /// the width the column needs.
    pub fn detail_column(&self) -> bool {
        // The pane split reads the main region, which is the terminal less the body's margins, so
        // the key logic reads the same width rather than the terminal's.
        let column = match self.column_width() {
            0 => 0,
            width => width + 1,
        };
        self.sidebar()
            || self
                .size
                .cols
                .saturating_sub(BODY_MARGIN * 2)
                .saturating_sub(column)
                >= DETAIL_FROM
    }

    /// Whether the terminal is wide enough for the detail column.
    pub fn wide(&self) -> bool {
        self.size.cols >= WIDE
    }

    /// Whether the frame draws the bots sidebar, which takes the body's left columns from
    /// `SIDEBAR_FROM` once a status read names a bot to draw in it.
    pub fn sidebar(&self) -> bool {
        self.size.cols >= SIDEBAR_FROM && self.has_bots()
    }

    /// Whether the frame draws the bots column in its one-line compact form, from
    /// `COMPACT_COLUMN_FROM` up to the full column's width, once a status read names a bot.
    pub fn compact_column(&self) -> bool {
        (COMPACT_COLUMN_FROM..SIDEBAR_FROM).contains(&self.size.cols) && self.has_bots()
    }

    /// The columns the bots column takes at the body's left edge, its rule included, and 0 where
    /// the frame draws no column.
    pub fn column_width(&self) -> u16 {
        if self.sidebar() {
            SIDEBAR_WIDTH
        } else if self.compact_column() {
            COMPACT_COLUMN_WIDTH
        } else {
            0
        }
    }

    /// Whether a status read names a bot for the column to list.
    fn has_bots(&self) -> bool {
        self.status.rows.rows.iter().any(|row| row.kind == "bot")
    }
}

/// The state the screen opens in: the Chat tab, waiting for the first status read to choose a bot
/// and focus the composer.
pub fn start_state(checkout: Option<String>) -> State {
    State {
        checkout,
        active_tab: Tab::Chat,
        start_on_chat: true,
        ..State::default()
    }
}
