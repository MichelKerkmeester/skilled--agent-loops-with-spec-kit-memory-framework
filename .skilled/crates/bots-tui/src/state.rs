// ───────────────────────────────────────────────────────────────────
// MODULE: Screen State
// ───────────────────────────────────────────────────────────────────

//! The screen state and the key dispatch.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::keys::{self, Action, Cond, Context, ExitKey, FooterLine, Key, KeyMatch};
use crate::layout::overlay::ListLayout;
use crate::model::{
    ActivityGroup, ActivityRow, ConversationSummary, InboxItem, ItemState, Role, Routine, RunState,
    StatusPayload, Transcript,
};
use crate::style::look::ThemeName;
use crate::style::metrics::{
    CHAT_ASK_ROWS, CHROME_ROWS, COMPOSER_FRAMED_ROWS, COMPOSER_MAX_ROWS, DETAIL_FROM, HELP_CELL,
    HELP_DESCRIPTION_MIN, MIN_COLS, MIN_ROWS, PANEL_MARGIN, PANEL_MAX_COLS, PANEL_PADDING,
    SIDEBAR_FROM, WIDE,
};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// Milliseconds since the Unix epoch, UTC.
pub type EpochMs = i64;

/// How many hours a standing grant the prompt offers lasts. The runtime refuses a grant longer
/// than 24 hours, and the prompt asks for the shortest one, so a grant outlives the operator's
/// intent by as little as it can.
pub const GRANT_HOURS: u32 = 1;

/// How long the status row names a run that just finished.
pub const FINISHED_MS: EpochMs = 5_000;

/// How long the exit hint stands, counted from the tick before the press, so the hint stands one to
/// two seconds whatever the tick interval.
pub const EXIT_HINT_MS: EpochMs = 2_000;

/// An inbox item's id, the selection key and the only target an answer carries.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Deserialize)]
#[serde(transparent)]
pub struct ItemId(pub String);

/// A routine's bot id, the selection key inside one checkout.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Deserialize)]
#[serde(transparent)]
pub struct BotId(pub String);

/// The activity selection key, built from one row.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ActivityKey {
    /// A row that carries a run id, so the key follows the run as it moves.
    Run {
        /// The bot's identity.
        identity: String,
        /// The bot's id.
        bot_id: String,
        /// The run's id.
        run_id: String,
    },
    /// A row with no run id, keyed by its group and its own timestamp.
    Slot {
        /// The bot's identity.
        identity: String,
        /// The bot's id.
        bot_id: String,
        /// The group the row sits in.
        group: String,
        /// The row's own timestamp.
        at: String,
    },
}

/// The four tabs in Alt+1..4 order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tab {
    /// The activity tab, the one the screen opens on.
    #[default]
    Activity,
    /// The inbox tab.
    Inbox,
    /// The routines tab.
    Routines,
    /// The chat tab, which reads the chosen bot's conversation.
    Chat,
}

/// One per read verb, the unit a fetch and its generation belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Surface {
    /// The `status --json` read.
    Status,
    /// The `activity --json` read.
    Activity,
    /// The `inbox --json` read.
    Inbox,
    /// The `routines --json` read.
    Routines,
    /// The `chat --transcript --json` read of the chosen bot's conversation.
    Chat,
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

/// The decision or choice overlay, when one is open.
#[derive(Clone, Debug, PartialEq)]
pub struct Overlay {
    /// The item id captured on open, the only id an answer from here carries.
    pub item_id: ItemId,
    /// The options captured on open, empty for the decision shape.
    pub options: Vec<String>,
    /// The item as it stood on open.
    pub item: InboxItem,
    /// Where the overlay is in the answer flow.
    pub phase: Phase,
    /// The typed line, kept through a refusal so a retry does not retype it.
    pub buffer: String,
    /// The caret, a character index into the typed line from 0 to its length.
    pub caret: usize,
    /// The command that re-runs the write, kept when the failure left the outcome unknown.
    pub rerun: Option<String>,
}

/// Where the prompt's cursor rests, kept beside the overlay so the overlay's own fields stay as they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OverlayView {
    /// The list row under the cursor, none when the cursor rests on no row.
    pub cursor: Option<usize>,
    /// The first content line the prompt's view shows.
    pub top: usize,
    /// Whether the grant row's confirm line is open, so `Enter` sends the standing approval it
    /// names and `Esc` goes back to the list.
    pub confirm: bool,
    /// The text the last word or line delete took from the typed answer, which the put back
    /// inserts.
    pub killed: String,
}

/// Where the overlay is in the answer flow.
#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    /// The overlay is open and its shortcuts are live.
    Idle,
    /// Every printable key is text.
    Typing,
    /// An answer is out and every answer key is a no-op.
    Sending,
    /// The refusal's first stderr line, and the answer keys are live again.
    Refused(String),
    /// The item is gone and every answer key is disabled.
    Gone,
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

/// The command menu's filter, selection and scroll.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Palette {
    /// The typed filter, matched against each entry's label.
    pub filter: String,
    /// The index into the filtered entries.
    pub selected: usize,
    /// The first visible entry.
    pub scroll: usize,
    /// The verb and bot the confirm line names, absent while the list holds the keys.
    pub confirm: Option<(Verb, BotId)>,
    /// An arrow armed the first row while no entry matched at a word start.
    pub armed_by_move: bool,
}

/// The theme list while it is open: the row the cursor is on and the theme to restore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeList {
    /// The row of the list the cursor is on, which is the theme the screen previews.
    pub selected: usize,
    /// The theme the screen drew when the list opened, which `Esc` puts back.
    pub opened_with: Option<ThemeName>,
}

/// The themes the list offers: all four, or Mono alone while colour is off whatever the theme.
pub fn theme_choices(state: &State) -> &'static [ThemeName] {
    if state.colour_off {
        &ThemeName::ALL[3..]
    } else {
        &ThemeName::ALL
    }
}

/// The help panel's scroll, the first text row it draws.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Help {
    /// The first text row the panel draws.
    pub scroll: usize,
}

/// The send in flight: the bot it was addressed to, the text it carries, the hidden characters it
/// removed and when it started.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatSending {
    /// The bot the send went to, which is the conversation it belongs to.
    pub bot: BotId,
    /// The text the send carries.
    pub text: String,
    /// The hidden characters the send removed from the draft, 0 when it removed none.
    pub removed: usize,
    /// The tick time the send started at, which the elapsed label counts from.
    pub started_at: EpochMs,
}

/// A line typed while a send was out, held until that send returns and then sent as typed to the
/// bot and conversation it was written for.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatQueued {
    /// The bot the line goes to.
    pub bot: BotId,
    /// The named conversation the line goes to, absent for the bot's own conversation.
    pub conversation: Option<String>,
    /// The text the line carries, its chips already expanded and its hidden characters removed.
    pub text: String,
    /// The hidden characters the line removed from the draft, 0 when it removed none.
    pub removed: usize,
}

/// The at-sign file list: where its `@` stands in the draft, the files it was given and the
/// highlighted row among the ones that match.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileList {
    /// The open that asked for the files, matched against the listing that answers it.
    pub id: u64,
    /// The character index of the `@` in the draft; the text after it up to the caret narrows.
    pub at: usize,
    /// The files listed, relative to the start folder, absent until the listing lands.
    pub files: Option<Vec<String>>,
    /// The highlighted row among the matching files.
    pub selected: usize,
}

/// The chat pane's own state, kept across tab switches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatView {
    /// The chosen bot, which is also the conversation id.
    pub bot: Option<BotId>,
    /// The named conversation of the chosen bot, absent for the bot's own conversation.
    pub conversation: Option<String>,
    /// Where the pane is.
    pub mode: ChatMode,
    /// The line being written, kept across Esc and tab switches.
    pub draft: String,
    /// The caret, a character index into the draft from 0 to its length.
    pub caret: usize,
    /// The draft kept aside while a sent line is recalled, put back after the newest.
    pub saved_draft: String,
    /// The text the last word or line delete took from the draft, which the put back inserts.
    pub killed: String,
    /// A draft set aside with Ctrl+S, empty while nothing is set aside.
    pub stash: String,
    /// The long pastes the draft holds as chips, each as its chip text and the full text it sends.
    pub pastes: Vec<(String, String)>,
    /// The lines sent from this pane in this session, newest last.
    pub history: Vec<String>,
    /// The recalled line, absent while the draft is being edited.
    pub history_index: Option<usize>,
    /// The bot whose conversation last set the history.
    pub history_bot: Option<BotId>,
    /// How many display lines the transcript window sits above its bottom, 0 at the bottom.
    pub scroll_from_bottom: usize,
    /// The send in flight, absent when none is out.
    pub sending: Option<ChatSending>,
    /// The line queued behind the send in flight, absent when none is held.
    pub queued: Option<ChatQueued>,
    /// The highlighted bot, by id, absent when no bot is listed.
    pub picker_selected: Option<BotId>,
    /// The highlighted conversation row, absent while a bot row is highlighted.
    pub picker_conversation: Option<String>,
    /// The conversations of the bot named in `conversations_for`, newest first, from its last good list read.
    pub conversations: Vec<ConversationSummary>,
    /// The bot the conversation list belongs to, absent before the first good list read.
    pub conversations_for: Option<BotId>,
    /// A conversation list read is out.
    pub listing: bool,
    /// The operator turned code highlighting off, so a fenced block draws in one colour.
    pub highlight_off: bool,
}

impl ChatView {
    /// The send in flight to the chosen bot, absent when the send out belongs to another conversation.
    pub fn sending_to_chosen(&self) -> Option<&ChatSending> {
        self.sending
            .as_ref()
            .filter(|sending| self.bot.as_ref() == Some(&sending.bot))
    }
}

/// Where the chat pane is: the main context, or one of the chat context's two modes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatMode {
    /// The main context, with the transcript in view and no text entry.
    #[default]
    Main,
    /// Every printable key is text for the draft.
    Typing,
    /// The bot picker is open.
    Picking,
}

/// One row of the bot picker: a bot's own conversation, or one named conversation of the bot whose
/// row it follows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PickerRow {
    /// A bot's own conversation, the row the picker chooses the bot on.
    Bot(BotId),
    /// One named conversation of the bot whose row sits above it.
    Conversation(BotId, String),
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

/// The exit hint: the key that drew it and the tick time it was drawn at.
#[derive(Clone, Debug, PartialEq)]
pub struct ExitHint {
    /// The key that drew the hint.
    pub key: ExitKey,
    /// The tick time the press landed at, the clock the hint ages by.
    pub at: EpochMs,
}

/// A run the newest Activity read saw finish, which the status row names until `until`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finished {
    /// The bot whose run finished.
    pub bot: String,
    /// Done or failed.
    pub state: RunState,
    /// How many other runs finished in the same read, which the row counts after the name.
    pub more: usize,
    /// The instant the status row stops naming it.
    pub until: EpochMs,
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
    /// How many file lists have opened, so a listing that lands after its list closed is dropped.
    pub file_lists_opened: u64,
    /// The theme picked from the theme list, absent while the screen draws the one it opened with.
    pub theme: Option<ThemeName>,
    /// The theme `--theme` opened the screen in, which the theme list opens on until one is picked.
    pub launch_theme: ThemeName,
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
    /// The in-app text selection, absent while nothing is selected.
    pub selection: Option<crate::selection::Selection>,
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

/// A short status-row line: its words, whether it reports a failure, and when it goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    /// The words drawn.
    pub text: String,
    /// The line reports a failure, so it draws with the failed mark.
    pub failed: bool,
    /// The time the line stops being drawn.
    pub until: EpochMs,
}

/// How long a toast stays on the status row.
pub const TOAST_MS: EpochMs = 3_000;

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
            detail: false,
            chat_detail: false,
            drill_origin: None,
            mouse: false,
            editor: None,
            file_list: None,
            file_lists_opened: 0,
            theme: None,
            launch_theme: ThemeName::System,
            colour_off: false,
            themes: None,
            filters: Default::default(),
            last_error: Default::default(),
            finished: Default::default(),
            exit_hint: Default::default(),
            pending_answers: Default::default(),
            pending_verbs: Default::default(),
            answered: Default::default(),
            checkout: Default::default(),
            select: Default::default(),
            start_on_chat: Default::default(),
            own_identity: Default::default(),
            foreign_items: Default::default(),
            open_count: Default::default(),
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
fn utc(_: EpochMs) -> i64 {
    0
}

/// One status row message and the call it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusLine {
    /// Which call wrote the line.
    pub source: Source,
    /// The line itself.
    pub text: String,
}

/// Which call wrote a status line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A read of one surface.
    Read(Surface),
    /// The one write.
    Answer,
    /// An operator verb the command menu sent.
    Verb,
    /// The chat pane's send.
    ChatSend,
    /// The loop's own message.
    Shell,
}

/// The word drawn on an answered row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The answer approved the item.
    Approved,
    /// The answer denied the item.
    Denied,
    /// The answer carried a typed line.
    Answered,
}

/// One mark on an answered row, and the inbox generation it was set at.
#[derive(Clone, Debug, PartialEq)]
pub struct AnsweredRow {
    /// The answered item.
    pub id: ItemId,
    /// The word the row draws.
    pub outcome: Outcome,
    /// The inbox generation when the mark was set.
    pub inbox_generation: u64,
}

/// One message the loop reduces.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// One key press, mapped from crossterm.
    Key(Key),
    /// One wheel step under `--mouse`, up or down.
    Wheel {
        /// The wheel turned up, away from the operator.
        up: bool,
    },
    /// A left click under `--mouse`, at a cell of the frame.
    Click {
        /// The cell's column.
        column: u16,
        /// The cell's row.
        row: u16,
    },
    /// The pointer moved with the left button held under `--mouse`, to a cell of the frame.
    Drag {
        /// The cell's column.
        column: u16,
        /// The cell's row.
        row: u16,
    },
    /// The left button came up under `--mouse`.
    Release,
    /// The files the at-sign list asked for, relative to the start folder.
    FilesListed {
        /// The open the listing answers.
        id: u64,
        /// The files, empty when the listing failed or found none.
        files: Vec<String>,
    },
    /// The second or third click on one cell in quick succession: a word, then a line.
    MultiClick {
        /// The cell's column.
        column: u16,
        /// The cell's row.
        row: u16,
        /// Two for a double-click, three for a triple-click.
        count: u8,
    },
    /// A Cmd-click or Ctrl-click under `--mouse`, which opens the web link under it.
    OpenAt {
        /// The cell's column.
        column: u16,
        /// The cell's row.
        row: u16,
    },
    /// A short line for the status row, such as a link that did not open.
    Toast {
        /// The words drawn.
        text: String,
        /// The line reports a failure.
        failed: bool,
    },
    /// What a copy did, back from the clipboard tools.
    Copied(crate::clipboard::Copied),
    /// One bracketed paste, the whole pasted text.
    Paste(String),
    /// The terminal's size.
    Resize {
        /// The terminal's columns.
        cols: u16,
        /// The terminal's rows.
        rows: u16,
    },
    /// The time.
    Tick {
        /// Milliseconds since the Unix epoch.
        now: EpochMs,
    },
    /// Stdin closed or the terminal went away.
    InputClosed,
    /// A termination signal seen by the handler flag.
    Terminate {
        /// The signal number.
        signal: i32,
    },
    /// One read's reply.
    Fetched {
        /// The surface that was read.
        surface: Surface,
        /// The generation the read was issued at.
        generation: u64,
        /// The payload or the composed failure.
        outcome: Result<Read, ReadError>,
    },
    /// The write's reply.
    Answered {
        /// The answered item.
        id: ItemId,
        /// The text the answer carried.
        text: String,
        /// The scope the answer carried.
        scope: Scope,
        /// The reply or the composed failure.
        outcome: Result<AnswerOk, AnswerError>,
    },
    /// An operator verb's reply.
    VerbSent {
        /// The verb that was sent.
        verb: Verb,
        /// The bot it acted on.
        bot: BotId,
        /// The reply or the composed failure.
        outcome: Result<AnswerOk, AnswerError>,
    },
    /// The chat send's reply.
    ChatSent {
        /// The bot the send was addressed to.
        bot: BotId,
        /// The text the send carried.
        text: String,
        /// The exit the send ended with, or the reason nothing was appended.
        outcome: Result<ChatOk, ChatError>,
    },
    /// The conversation list read's reply.
    ConversationsListed {
        /// The bot the list belongs to.
        bot: BotId,
        /// The payload or the composed failure.
        outcome: Result<Read, ReadError>,
    },
    /// The input or worker thread died.
    ThreadLost {
        /// The thread's name.
        thread: &'static str,
    },
}

/// A read that exited 0, with its first stderr line when it wrote one.
#[derive(Clone, Debug, PartialEq)]
pub struct Read {
    /// The parsed payload.
    pub payload: Payload,
    /// The first stderr line, when the read wrote one.
    pub warning: Option<String>,
}

/// The payload one read verb prints.
#[derive(Clone, Debug, PartialEq)]
pub enum Payload {
    /// The `status --json` payload.
    Status(StatusPayload),
    /// The `activity --json` payload.
    Activity(Vec<ActivityGroup>),
    /// The `inbox --json` payload.
    Inbox(Vec<InboxItem>),
    /// The `routines --json` payload.
    Routines(Vec<Routine>),
    /// The `chat --transcript --json` payload.
    Chat(Transcript),
    /// The `chat --list --json` payload: one bot's conversations, newest first.
    Conversations(Vec<ConversationSummary>),
}

/// A write that exited 0.
#[derive(Clone, Debug, PartialEq)]
pub struct AnswerOk {
    /// The first stderr line, when the write wrote one.
    pub warning: Option<String>,
}

/// A read that did not produce a payload.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadError {
    /// Why the call failed.
    pub kind: FailKind,
    /// The composed failure line.
    pub line: String,
}

/// A write that did not land.
#[derive(Clone, Debug, PartialEq)]
pub struct AnswerError {
    /// Why the call failed.
    pub kind: FailKind,
    /// The refusal name, when stderr named one.
    pub refusal: Option<String>,
    /// The command that re-runs the write, when the failure left the outcome unknown.
    pub rerun: Option<String>,
    /// The composed failure line.
    pub line: String,
}

/// A chat send that exited 0, 1 or 5, so a message was appended and the transcript is read again.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatOk {
    /// The send's exit code.
    pub code: i32,
    /// The line the status row draws, when the send wrote one.
    pub warning: Option<String>,
}

/// A chat send that appended nothing: exit 2 or 4, or a child that did not start.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatError {
    /// Why the send failed.
    pub kind: FailKind,
    /// The line the status row draws.
    pub line: String,
}

/// Why a call failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailKind {
    /// The call ran and exited with this code.
    Exit(i32),
    /// The call could not be started.
    Spawn,
    /// The call ran past its timeout.
    Timeout,
    /// The screen quit while the call ran.
    Cancelled,
    /// The call exited 0 and its output did not parse.
    Parse,
}

/// One thing the loop asks the worker to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// One read of one surface.
    Fetch {
        /// The surface to read.
        surface: Surface,
        /// The chosen bot, present only for the chat surface.
        bot: Option<BotId>,
        /// The generation the read is issued at.
        generation: u64,
    },
    /// One call that reads several surfaces, each with the generation it was issued at.
    FetchRefresh {
        /// The surfaces to read, in the order the call names them.
        reads: Vec<(Surface, u64)>,
    },
    /// One read of a named conversation of the chosen bot.
    FetchConversation {
        /// The bot the conversation belongs to.
        bot: BotId,
        /// The named conversation to read.
        conversation: String,
        /// The generation the read is issued at.
        generation: u64,
    },
    /// The one write.
    Answer {
        /// The answered item.
        id: ItemId,
        /// The text the answer carries.
        text: String,
        /// The scope the answer carries.
        scope: Scope,
    },
    /// One operator verb on one bot, run on the write worker.
    Verb {
        /// The verb to send.
        verb: Verb,
        /// The bot it acts on.
        bot: BotId,
    },
    /// One chat send, run on the chat worker.
    ChatSend {
        /// The bot the send is addressed to.
        bot: BotId,
        /// The trimmed draft.
        text: String,
    },
    /// One chat send to a named conversation, run on the chat worker.
    ChatSendTo {
        /// The bot the conversation belongs to.
        bot: BotId,
        /// The named conversation the send goes to.
        conversation: String,
        /// The trimmed draft.
        text: String,
    },
    /// One read of the chosen bot's conversation list, run on the read worker.
    ListConversations {
        /// The bot the list belongs to.
        bot: BotId,
    },
    /// Leave the loop with this exit code.
    Quit {
        /// The exit code.
        code: i32,
    },
    /// Open this `http` or `https` link in the browser.
    OpenUrl {
        /// The link.
        url: String,
    },
    /// Put this text on the clipboard.
    Copy {
        /// The selected text.
        text: String,
    },
    /// Clear the terminal so the next frame is drawn whole.
    Redraw,
    /// Suspend to the shell, then draw whole and read again on return.
    Suspend,
    /// List the files the at-sign list offers, once per open, off the loop thread.
    ListFiles {
        /// The open the listing answers.
        id: u64,
    },
    /// Hand the terminal to the editor command on a file holding the draft, then put the file
    /// back as the draft and draw whole.
    OpenEditor {
        /// The editor command, its program first.
        command: Vec<String>,
        /// The draft the file starts with, its chips holding their whole pastes.
        draft: String,
    },
}

/// The three scopes the screen writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// `--scope once`.
    Once,
    /// `--scope deny`.
    Deny,
    /// `--scope always --expires <hours>`, the standing grant the prompt's grant row sends.
    Always(u32),
}

/// The five operator verbs the command menu sends through the write worker, each on one bot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    /// Run the bot now.
    Run,
    /// Hold the bot's runs after the lease.
    Pause,
    /// Lift a pause.
    Resume,
    /// Lift a disable.
    Enable,
    /// Stop every run of the bot.
    Disable,
}

/// One command the menu lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// An operator verb on the bot the opening tab names, sent after a confirm line.
    Verb(Verb),
    /// A key of the context the menu was opened from, named by its label, run as the key runs.
    Key(&'static str),
    /// Choose the named bot and show it on the Chat tab.
    Bot,
    /// Keep the opening list's rows whose bot id contains the argument.
    Filter,
    /// Write the shown conversation to the shell as plain text once the screen exits.
    Print,
}

/// One entry the menu draws: its command and the line beside the command's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    /// The command Enter runs.
    pub command: Command,
    /// What the command does, written out.
    pub detail: String,
}

/// How many rows a payload holds, so a pane state can tell empty from full.
pub trait RowCount {
    /// The number of rows the payload holds.
    fn row_count(&self) -> usize;
}

/// One line of a message's text, with the message it belongs to and its place in the turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextLine {
    /// The index of the message in the transcript.
    pub index: usize,
    /// One line of the message's text, wrapped to the text column and keeping its own indent.
    pub line: String,
    /// Whether this line opens the turn, which draws the turn's mark in front of the text.
    pub first: bool,
    /// The line as a reply's markdown renders it, absent for the operator's own turn, whose text
    /// draws as it was typed.
    pub md: Option<crate::text::markdown::MdLine>,
    /// How the line joins the one above it in the message's text, so a copy can undo the wrap.
    pub join: crate::text::markdown::Join,
}

/// The reverse history search: the text typed, how many older matches it has stepped past, and
/// the draft and caret it set aside, which `Esc` puts back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HistorySearch {
    /// The text typed into the search line.
    pub query: String,
    /// The matches stepped past, newest first.
    pub skip: usize,
    /// The draft as it stood when the search opened.
    pub draft: String,
    /// The caret as it stood when the search opened.
    pub caret: usize,
}

/// The search over the Chat transcript: the text typed, whether the line still takes typing, the
/// match it stands on in reading order, and the scroll it opened at, which `Esc` puts back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TranscriptSearch {
    /// The text typed into the search line.
    pub query: String,
    /// Whether the line still takes typing, before `Enter`.
    pub typing: bool,
    /// The match the search stands on, as an index into the matches in reading order.
    pub at: usize,
    /// The transcript scroll the search opened at.
    pub scroll: usize,
}

/// One display line of the chat transcript, before the view styles it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatLine {
    /// The marker for the messages above the window, holding how many there are.
    Earlier(usize),
    /// The marker for the messages below the window, holding how many there are.
    Newer(usize),
    /// One line of a message's text.
    Text(TextLine),
    /// The muted facts line under the message at this index.
    Meta(usize),
    /// The line under the newest human message while its send is in flight.
    Working,
    /// The note a stale transcript draws under its messages.
    StaleNote,
    /// An empty line.
    Blank,
}

/// One row of the caret walk: the characters the wrap keeps for it, with their indexes.
struct DraftRow {
    /// The index of the row's first kept character, or where its line begins when it keeps none.
    start: usize,
    /// Every kept character with its index in the draft.
    kept: Vec<(usize, char)>,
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

impl Tab {
    /// The surface this tab draws.
    pub fn surface(self) -> Option<Surface> {
        match self {
            Tab::Activity => Some(Surface::Activity),
            Tab::Inbox => Some(Surface::Inbox),
            Tab::Routines => Some(Surface::Routines),
            Tab::Chat => Some(Surface::Chat),
        }
    }

    /// The tab one step to the right, wrapping.
    pub fn next(self) -> Tab {
        match self {
            Tab::Activity => Tab::Inbox,
            Tab::Inbox => Tab::Routines,
            Tab::Routines => Tab::Chat,
            Tab::Chat => Tab::Activity,
        }
    }

    /// The tab one step to the left, wrapping.
    pub fn prev(self) -> Tab {
        match self {
            Tab::Activity => Tab::Chat,
            Tab::Inbox => Tab::Activity,
            Tab::Routines => Tab::Inbox,
            Tab::Chat => Tab::Routines,
        }
    }
}

impl Verb {
    /// The bots CLI verb word.
    pub fn word(self) -> &'static str {
        match self {
            Verb::Run => "run",
            Verb::Pause => "pause",
            Verb::Resume => "resume",
            Verb::Enable => "enable",
            Verb::Disable => "disable",
        }
    }
}

impl Command {
    /// The name the menu draws and the filter matches.
    pub fn name(self) -> &'static str {
        match self {
            Command::Verb(verb) => verb.word(),
            Command::Key(label) => label,
            Command::Bot => "bot",
            Command::Filter => "filter",
            Command::Print => "print",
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

    /// The rows left for the body once the bands are taken.
    pub fn body_rows(&self) -> usize {
        usize::from(self.size.rows).saturating_sub(usize::from(CHROME_ROWS))
    }

    /// The list rows a pane can draw, at least one.
    pub fn page_rows(&self) -> usize {
        self.body_rows().saturating_sub(2).max(1)
    }

    /// Whether a list body draws the detail column beside its rows, beside the sidebar or from
    /// the width the column needs.
    pub fn detail_column(&self) -> bool {
        self.sidebar() || self.size.cols >= DETAIL_FROM
    }

    /// Whether the terminal is wide enough for the detail column.
    pub fn wide(&self) -> bool {
        self.size.cols >= WIDE
    }

    /// Whether the frame draws the bots sidebar, which takes the body's left columns from
    /// `SIDEBAR_FROM` once a status read names a bot to draw in it.
    pub fn sidebar(&self) -> bool {
        self.size.cols >= SIDEBAR_FROM && self.status.rows.rows.iter().any(|row| row.kind == "bot")
    }
}

/// Reduces one message and returns the effects it asks for.
pub fn update(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        // The copy key copies the selection, and with nothing selected it does nothing, so it never
        // falls through to the exit key it shares a letter with.
        Msg::Key(Key::CopySelection) => {
            mark_touched(state);
            copy_selection(state)
        }
        Msg::Key(key) => {
            mark_touched(state);
            // Moving, confirming or typing leaves the selection behind, as a terminal's does.
            if matches!(
                key,
                Key::Up | Key::Down | Key::Left | Key::Right | Key::Enter | Key::Char(_)
            ) {
                state.selection = None;
            }
            // The file list takes the keys it names while it is open, so Enter never sends.
            if state.file_list.is_some() {
                if let Some(effects) = file_list_key(state, key) {
                    return effects;
                }
            }
            // The transcript search line takes the keys it names while it is open.
            if state.transcript_search.is_some() {
                if let Some(effects) = transcript_search_key(state, key) {
                    return effects;
                }
            }
            // The history search line takes the keys it names while it is open.
            if state.history_search.is_some() {
                if let Some(effects) = history_search_key(state, key) {
                    return effects;
                }
            }
            // The viewer is read-only and full screen, so it takes every key but the exit keys.
            if state.viewer.is_some() {
                if let Some(effects) = viewer_key(state, key) {
                    return effects;
                }
            }
            // Before the first status read chooses a bot the composer does not exist yet, so a
            // typed character waits in the draft, which the composer shows once the read focuses it.
            if early_draft(state) {
                match key {
                    // On an empty draft `?` and `/` keep opening help and the menu, as `?` does
                    // in a focused composer, so the first key can still reach them.
                    Key::Char('?' | '/') if state.chat_view.draft.is_empty() => {}
                    Key::Char(c) => {
                        let at = byte_at(&state.chat_view.draft, state.chat_view.caret);
                        state.chat_view.draft.insert(at, c);
                        state.chat_view.caret += 1;
                        return Vec::new();
                    }
                    Key::Backspace if state.chat_view.caret > 0 => {
                        state.chat_view.caret -= 1;
                        let at = byte_at(&state.chat_view.draft, state.chat_view.caret);
                        state.chat_view.draft.remove(at);
                        return Vec::new();
                    }
                    _ => {}
                }
            }
            let tab = state.active_tab;
            let effects = on_key(state, key);
            if state.active_tab != tab {
                state.selection = None;
            }
            effects
        }
        Msg::Wheel { up } => {
            mark_touched(state);
            // The selection holds cells, so text scrolled under it is not what was selected.
            state.selection = None;
            if state.viewer.is_some() {
                let key = if up { Key::Up } else { Key::Down };
                return viewer_key(state, key).unwrap_or_default();
            }
            on_wheel(state, up)
        }
        Msg::Click { column, row } => {
            mark_touched(state);
            state.selection = None;
            state.press = press_cell(state, column, row);
            on_click(state, column, row)
        }
        Msg::Drag { column, row } => {
            on_drag(state, column, row);
            Vec::new()
        }
        // A release ends the drag and copies what it selected, as Claude Code copies on release.
        Msg::FilesListed { id, files } => {
            if let Some(list) = state.file_list.as_mut().filter(|list| list.id == id) {
                list.files = Some(files);
                list.selected = 0;
            }
            Vec::new()
        }
        Msg::Release => {
            let dragged = state.press.take().is_some();
            if dragged {
                copy_selection(state)
            } else {
                Vec::new()
            }
        }
        Msg::OpenAt { column, row } => {
            mark_touched(state);
            open_at(state, column, row)
        }
        Msg::Toast { text, failed } => {
            state.toast = Some(Toast {
                text,
                failed,
                until: state.now.saturating_add(TOAST_MS),
            });
            Vec::new()
        }
        Msg::Copied(copied) => {
            let (text, failed) = crate::clipboard::toast_text(&copied);
            state.toast = Some(Toast {
                text,
                failed,
                until: state.now.saturating_add(TOAST_MS),
            });
            Vec::new()
        }
        Msg::MultiClick { column, row, count } => {
            on_multi_click(state, column, row, count);
            Vec::new()
        }
        // A paste is one message and never a key, so it can only add text to a typed line.
        Msg::Paste(text) => {
            mark_touched(state);
            if let Some(search) = state.history_search.as_mut() {
                // A paste types its first line into the search text, never into the draft.
                search
                    .query
                    .push_str(text.lines().next().unwrap_or_default());
                search.skip = 0;
                history_preview(state);
                return Vec::new();
            }
            if let Some(search) = state
                .transcript_search
                .as_mut()
                .filter(|search| search.typing)
            {
                // The transcript search takes the paste's first line as it takes typed text.
                search
                    .query
                    .push_str(text.lines().next().unwrap_or_default());
                search.at = 0;
                return Vec::new();
            }
            overlay_on_paste(state, &text);
            palette_on_paste(state, &text);
            chat_on_paste(state, &text);
            Vec::new()
        }
        Msg::Resize { cols, rows } => {
            state.selection = None;
            state.press = None;
            on_resize(state, cols, rows);
            Vec::new()
        }
        Msg::Tick { now } => on_tick(state, now),
        Msg::InputClosed => vec![Effect::Quit { code: 0 }],
        Msg::Terminate { signal } => vec![Effect::Quit { code: 128 + signal }],
        Msg::Fetched {
            surface,
            generation,
            outcome,
        } => {
            let pending = state.identity_pending();
            on_fetched(state, surface, generation, outcome);
            let mut effects = Vec::new();
            // The first status read names the bots, so the chat pane can choose one and read it.
            if surface == Surface::Status && chat_first_choice(state) {
                effects.extend(issue_chat_fetch(state));
            }
            // A status read that ends the pending state is the first one that can filter the other
            // reads, so the panes' own reads are issued now instead of at the next poll.
            if surface == Surface::Status && pending && !state.identity_pending() {
                effects.extend(issue_fetch(&mut state.inbox, Surface::Inbox, None));
                match state.active_tab {
                    Tab::Activity => {
                        effects.extend(issue_fetch(&mut state.activity, Surface::Activity, None));
                    }
                    Tab::Routines => {
                        effects.extend(issue_fetch(&mut state.routines, Surface::Routines, None));
                    }
                    Tab::Chat => {
                        effects.extend(issue_chat_fetch(state));
                    }
                    Tab::Inbox => {}
                }
            }
            effects
        }
        // A landed write is news, so the next poll waits five seconds.
        Msg::Answered {
            id,
            text,
            scope,
            outcome,
        } => {
            mark_touched(state);
            on_answered(state, id, text, scope, outcome);
            Vec::new()
        }
        Msg::VerbSent { verb, bot, outcome } => {
            mark_touched(state);
            on_verb_sent(state, verb, bot, outcome)
        }
        Msg::ChatSent { bot, text, outcome } => {
            mark_touched(state);
            on_chat_sent(state, bot, text, outcome)
        }
        Msg::ConversationsListed { bot, outcome } => on_conversations_listed(state, bot, outcome),
        Msg::ThreadLost { .. } => vec![Effect::Quit { code: 1 }],
    }
}

/// Ends the quiet wait on a key, a paste or a landed write, and pulls the next poll in to five seconds from now.
fn mark_touched(state: &mut State) {
    state.quiet = false;
    state.next_poll_at = state.next_poll_at.min(state.now + 5_000);
}

/// Sets the clock and refreshes when the poll is due.
pub fn on_tick(state: &mut State, now: EpochMs) -> Vec<Effect> {
    tick_exit_hint(state, now);
    state.now = now;
    if now >= state.next_poll_at {
        refresh(state)
    } else {
        Vec::new()
    }
}

/// Clears the exit hint once two seconds have passed since the tick before the press, so a press
/// the operator walked away from stops offering to quit, and the hint stands as long while a send
/// ticks fast as on the idle tick.
fn tick_exit_hint(state: &mut State, now: EpochMs) {
    let Some(hint) = state.exit_hint.as_ref() else {
        return;
    };
    if now.saturating_sub(hint.at) >= EXIT_HINT_MS {
        state.exit_hint = None;
    }
}

/// Issues a fetch for every surface that is due and not already in flight, the status read alone
/// until one names the own identity.
///
/// The inbox read and the surfaces beside it are answered by one child, so the fetches a refresh
/// issues together become one `FetchRefresh`. A chat read names one bot, so it keeps its own call,
/// and a surface that is the only one due keeps its plain fetch.
pub fn refresh(state: &mut State) -> Vec<Effect> {
    let mut effects = Vec::new();
    // A status read is the only one that names the own identity, so every other read would draw
    // another checkout's rows until one lands.
    if state.identity_pending() {
        if let Some(effect) = issue_fetch(&mut state.status, Surface::Status, None) {
            effects.push(effect);
        }
    } else {
        if let Some(effect) = issue_fetch(&mut state.inbox, Surface::Inbox, None) {
            effects.push(effect);
        }
        match state.active_tab {
            Tab::Activity => {
                if let Some(effect) = issue_fetch(&mut state.activity, Surface::Activity, None) {
                    effects.push(effect);
                }
            }
            Tab::Routines => {
                if let Some(effect) = issue_fetch(&mut state.routines, Surface::Routines, None) {
                    effects.push(effect);
                }
            }
            Tab::Chat => {
                if let Some(effect) = issue_chat_fetch(state) {
                    effects.push(effect);
                }
            }
            Tab::Inbox => {}
        }
        if let Some(effect) = issue_fetch(&mut state.status, Surface::Status, None) {
            effects.push(effect);
        }
        effects = merge_refresh(effects);
    }
    state.next_poll_at = state.now + if state.quiet { 10_000 } else { 5_000 };
    state.quiet = true;
    effects
}

/// Merges the plain fetches one refresh issued into the one call that answers them together.
///
/// The inbox read is the call's own verb, so a merge needs it, and a surface that is the only one
/// due keeps its plain fetch. A chat read names one bot, so it never joins the call and keeps its
/// own effect where it was.
fn merge_refresh(effects: Vec<Effect>) -> Vec<Effect> {
    let reads: Vec<(Surface, u64)> = effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Fetch {
                surface,
                generation,
                ..
            } => match surface {
                Surface::Inbox | Surface::Activity | Surface::Routines | Surface::Status => {
                    Some((*surface, *generation))
                }
                Surface::Chat => None,
            },
            _ => None,
        })
        .collect();
    let inbox = reads.iter().any(|(surface, _)| *surface == Surface::Inbox);
    if !inbox || reads.len() < 2 {
        return effects;
    }
    let mut kept = Vec::new();
    let mut at = None;
    for effect in effects {
        match effect {
            Effect::Fetch {
                surface: Surface::Inbox | Surface::Activity | Surface::Routines | Surface::Status,
                ..
            } => {
                at.get_or_insert(kept.len());
            }
            other => kept.push(other),
        }
    }
    let at = at.expect("a merge needs a fetch to replace");
    kept.insert(at, Effect::FetchRefresh { reads });
    kept
}

/// Stores the new terminal size and re-clamps the scroll.
pub fn on_resize(state: &mut State, cols: u16, rows: u16) {
    state.size = Size { cols, rows };
    clamp_scroll(state);
}

/// Stores one read's reply and reconciles the selection and the overlay.
pub fn on_fetched(
    state: &mut State,
    surface: Surface,
    generation: u64,
    outcome: Result<Read, ReadError>,
) {
    // A reply to a fetch that a newer fetch has replaced says nothing about the surface now.
    if generation_of(state, surface) != generation {
        return;
    }
    set_in_flight(state, surface, false);
    // A selection holds cells, so the text under it is read before and after the read: a read that
    // moves other text under it clears it, and the release then copies nothing.
    let selected = state
        .selection
        .map(|selection| selection.text(&crate::selection::frame(state)));
    on_read(state, surface, generation, outcome);
    if let (Some(before), Some(selection)) = (selected, state.selection) {
        if selection.text(&crate::selection::frame(state)) != before {
            state.selection = None;
            state.press = None;
        }
    }
}

/// Stores one read's reply, once `on_fetched` has matched its generation.
fn on_read(state: &mut State, surface: Surface, generation: u64, outcome: Result<Read, ReadError>) {
    // A transcript read that lands while the window is scrolled keeps the window where it was, so
    // the lines the read added above it do not move it.
    let before =
        if surface == Surface::Chat && outcome.is_ok() && state.chat_view.scroll_from_bottom > 0 {
            Some(chat_lines(state, chat_width(state)).len())
        } else {
            None
        };
    match outcome {
        Ok(read) => {
            let snapshot = rows_snapshot(state, surface);
            // The rows as they stood, so an answered item a read no longer lists stays drawn.
            let previous = if surface == Surface::Inbox {
                std::mem::take(&mut state.inbox.rows)
            } else {
                Vec::new()
            };
            store_read(state, surface, read.payload);
            // The first read of a conversation sets the history from its own human lines, so Up
            // recalls what was said rather than only what this session sent.
            if surface == Surface::Chat {
                seed_history(state);
            }
            match read.warning {
                Some(text) => {
                    state.last_error = Some(StatusLine {
                        source: Source::Read(surface),
                        text,
                    });
                }
                None => {
                    if matches!(&state.last_error, Some(line) if line.source == Source::Read(surface))
                    {
                        state.last_error = None;
                    }
                }
            }
            if surface == Surface::Inbox {
                keep_answered_rows(state, generation, previous);
            }
            // A status read is the only one that names the own identity, so it filters every pane.
            if surface == Surface::Status {
                learn_identity(state);
            }
            keep_own_rows(state);
            // A read that finds rows the surface did not hold is news, so the next poll waits five
            // seconds. The comparison runs after the own-rows filter, so another checkout's rows do
            // not count as news.
            if rows_changed(state, &snapshot) {
                state.quiet = false;
            }
            // The banner, the bell and the title count the same rows, so the count is taken once
            // the read's rows are final.
            if surface == Surface::Inbox {
                state.open_count = Some(open_count(state));
            }
        }
        Err(error) => {
            // A failed read is not a quiet poll, so the next one comes sooner.
            state.quiet = false;
            mark_read_failed(state, surface, error.line.clone());
            // The surface keeps the raw line for its fields, and the status row says it in words.
            state.last_error = Some(StatusLine {
                source: Source::Read(surface),
                text: read_failure_text(&error.line),
            });
        }
    }
    if let Some(before) = before {
        let after = chat_lines(state, chat_width(state)).len();
        state.chat_view.scroll_from_bottom = (state.chat_view.scroll_from_bottom
            + after.saturating_sub(before))
        .min(chat_max_scroll(state));
    }
    reconcile_selection(state, surface);
    if surface == Surface::Inbox {
        reconcile_overlay(state);
    }
    // A status read can drop a row the selection or an open overlay still names, so both move now.
    if surface == Surface::Status {
        reconcile_selection(state, Surface::Activity);
        reconcile_selection(state, Surface::Inbox);
        reconcile_overlay(state);
        // The picker's rows come from the same read, so its highlight follows the bot it names.
        reconcile_picker(state);
    }
}

/// The rows one surface held before a read landed, so the read's own rows can be compared to them.
enum RowsSnapshot {
    /// The `status --json` rows.
    Status(StatusPayload),
    /// The `activity --json` groups.
    Activity(Vec<ActivityGroup>),
    /// The `inbox --json` items.
    Inbox(Vec<InboxItem>),
    /// The `routines --json` rows.
    Routines(Vec<Routine>),
    /// The `chat --transcript --json` messages.
    Chat(Transcript),
}

/// The rows the surface holds now, cloned so a landed read can be compared to them.
fn rows_snapshot(state: &State, surface: Surface) -> RowsSnapshot {
    match surface {
        Surface::Status => RowsSnapshot::Status(state.status.rows.clone()),
        Surface::Activity => RowsSnapshot::Activity(state.activity.rows.clone()),
        Surface::Inbox => RowsSnapshot::Inbox(state.inbox.rows.clone()),
        Surface::Routines => RowsSnapshot::Routines(state.routines.rows.clone()),
        Surface::Chat => RowsSnapshot::Chat(state.chat.rows.clone()),
    }
}

/// Whether the surface's rows differ from the snapshot taken before the read landed.
fn rows_changed(state: &State, snapshot: &RowsSnapshot) -> bool {
    match snapshot {
        RowsSnapshot::Status(rows) => state.status.rows != *rows,
        RowsSnapshot::Activity(rows) => state.activity.rows != *rows,
        RowsSnapshot::Inbox(rows) => state.inbox.rows != *rows,
        RowsSnapshot::Routines(rows) => state.routines.rows != *rows,
        RowsSnapshot::Chat(rows) => state.chat.rows != *rows,
    }
}

/// Sets the history from the conversation's own human lines the first time a bot's read lands.
///
/// A line equal to the one before it is stored once, so a repeated line does not fill the history.
/// A later read of the same bot leaves the history alone, so the lines sent since stay in it.
fn seed_history(state: &mut State) {
    let bot = state.chat_view.bot.clone();
    if state.chat_view.history_bot == bot {
        return;
    }
    let mut history: Vec<String> = Vec::new();
    for message in &state.chat.rows.messages {
        if message.role != Role::Human {
            continue;
        }
        if history.last() == Some(&message.text) {
            continue;
        }
        history.push(message.text.clone());
    }
    state.chat_view.history = history;
    state.chat_view.history_bot = bot;
    state.chat_view.history_index = None;
}

/// When a standing grant given now would end, `GRANT_HOURS` from the tick time.
pub fn grant_expiry(now: EpochMs) -> EpochMs {
    now.saturating_add(i64::from(GRANT_HOURS).saturating_mul(3_600_000))
}

/// Stores one write's reply and marks the answered row.
pub fn on_answered(
    state: &mut State,
    id: ItemId,
    text: String,
    scope: Scope,
    outcome: Result<AnswerOk, AnswerError>,
) {
    state.pending_answers.retain(|pending| pending != &id);
    match &outcome {
        Ok(ok) => {
            match &ok.warning {
                Some(warning) => {
                    state.last_error = Some(StatusLine {
                        source: Source::Answer,
                        text: warning.clone(),
                    });
                }
                None => {
                    if matches!(&state.last_error, Some(line) if line.source == Source::Answer) {
                        state.last_error = None;
                    }
                }
            }
            let word = match scope {
                Scope::Deny => Outcome::Denied,
                Scope::Always(_) => Outcome::Approved,
                Scope::Once if text == "approve" => Outcome::Approved,
                Scope::Once => Outcome::Answered,
            };
            state.answered.push(AnsweredRow {
                id: id.clone(),
                outcome: word,
                inbox_generation: state.inbox.generation,
            });
        }
        Err(error) => {
            state.last_error = Some(StatusLine {
                source: Source::Answer,
                text: error.line.clone(),
            });
        }
    }
    overlay_on_answered(state, &id, &outcome);
}

/// Sends one operator verb on one bot and marks it pending, so its reply can be matched to it.
pub fn send_verb(state: &mut State, verb: Verb, bot: BotId) -> Vec<Effect> {
    state.pending_verbs.push((verb, bot.clone()));
    vec![Effect::Verb { verb, bot }]
}

/// Takes one operator verb's reply: a refusal takes the status row and a landed verb reads again.
pub fn on_verb_sent(
    state: &mut State,
    verb: Verb,
    bot: BotId,
    outcome: Result<AnswerOk, AnswerError>,
) -> Vec<Effect> {
    // One reply takes one pending entry, so two verbs on the same bot keep their own places.
    if let Some(index) = state
        .pending_verbs
        .iter()
        .position(|pending| pending.0 == verb && pending.1 == bot)
    {
        state.pending_verbs.remove(index);
    }
    match outcome {
        Err(error) => {
            state.last_error = Some(StatusLine {
                source: Source::Verb,
                text: error.line,
            });
            Vec::new()
        }
        Ok(ok) => {
            if matches!(&state.last_error, Some(line) if line.source == Source::Verb) {
                state.last_error = None;
            }
            if let Some(warning) = ok.warning {
                state.last_error = Some(StatusLine {
                    source: Source::Verb,
                    text: warning,
                });
            }
            refresh(state)
        }
    }
}

/// Turns one key press into the action it binds and applies it.
///
/// Any key but an exit key clears the hint first, because only a second exit press may quit.
pub fn on_key(state: &mut State, key: Key) -> Vec<Effect> {
    let stack = context_stack(state);
    let facts = cond(state);
    // A modified Enter binds only while typing a chat draft, so everywhere else it is the Enter a
    // terminal without the modifier would have sent.
    let action = keys::resolve(&stack, &key, &facts).or_else(|| match key {
        Key::ShiftEnter | Key::AltEnter => keys::resolve(&stack, &Key::Enter, &facts),
        _ => None,
    });
    if !matches!(action, Some(Action::Exit(_))) {
        state.exit_hint = None;
    }
    match action {
        Some(action) => apply(state, action),
        None => Vec::new(),
    }
}

/// One wheel step: it scrolls the open panel, or else the body's list or transcript, one step.
///
/// The help panel, the menu and the prompt each hold the keys while open, so the wheel moves what
/// the operator is reading there. The open detail has nothing to scroll. Without `--mouse` the
/// wheel is unbound, so a report from a terminal another program left in mouse mode moves nothing.
fn on_wheel(state: &mut State, up: bool) -> Vec<Effect> {
    // The theme list is exclusive, so the wheel moves nothing under it.
    if !state.mouse || state.too_small() || detail_open(state) || state.themes.is_some() {
        return Vec::new();
    }
    let step = if up { Action::MoveUp } else { Action::MoveDown };
    if state.help.is_some() {
        scroll_help(state, up, 1);
        return Vec::new();
    }
    if let Some(palette) = state.palette.as_ref() {
        // The confirm line holds the menu still, so a wheel step never moves past the verb it names.
        if palette.confirm.is_some() {
            return Vec::new();
        }
        let move_row = if up {
            Action::PaletteUp
        } else {
            Action::PaletteDown
        };
        return on_shell_action(state, move_row);
    }
    if state.overlay.is_some() {
        return on_overlay_action(state, step);
    }
    match state.active_tab {
        // The picker is a list, so the wheel walks it. Otherwise the wheel scrolls the transcript,
        // also while a draft is typed, where the arrows walk the draft and the history instead.
        Tab::Chat if state.chat_view.mode == ChatMode::Picking => on_chat_action(state, step),
        Tab::Chat => {
            let most = chat_max_scroll(state);
            let view = &mut state.chat_view;
            view.scroll_from_bottom = if up {
                (view.scroll_from_bottom + 1).min(most)
            } else {
                view.scroll_from_bottom.saturating_sub(1)
            };
            Vec::new()
        }
        Tab::Activity | Tab::Inbox | Tab::Routines => on_list_action(state, step),
    }
}

/// A left click: on a footer key hint it runs that key, on the tab bar it selects the tab under the
/// pointer, as its Alt key does, and on a list row it selects that row, as the arrow keys would.
///
/// A click counts only where the tab keys bind, so an open panel, prompt or detail keeps the keys,
/// and only under `--mouse`, as the wheel.
fn on_click(state: &mut State, column: u16, row: u16) -> Vec<Effect> {
    if !state.mouse {
        return Vec::new();
    }
    // A key hint on the footer runs its key in whatever context the footer draws, so a click on
    // `Esc close` closes the open panel as `Esc` would.
    if !state.too_small() {
        if let Some(key) = crate::components::footer_keys::key_at(state, column, row) {
            return update(state, Msg::Key(key));
        }
    }
    // The viewer covers the Chat pane, so a click on it never reaches the rows hidden under it.
    // A press there still starts a selection, and the tab bar still takes its click.
    if state.viewer.is_some() && row != 0 {
        return Vec::new();
    }
    if let Some(effects) = click_panel(state, column, row) {
        return effects;
    }
    // An ask's list row takes a click as the arrows and `Enter` would take it, so a choice that
    // opens a confirm line opens it and a click never answers past one.
    if state.overlay.is_some() && !state.overlay_view.confirm {
        if let Some(index) = crate::layout::overlay::list_row_at(state, column, row) {
            state.overlay_view.cursor = Some(index);
            return on_overlay_action(state, Action::PickRow);
        }
    }
    // The Chat pane's own rows take a click while no panel, prompt or fields panel is open, also
    // while the picker or a draft holds the keys.
    let bare = state.palette.is_none()
        && state.help.is_none()
        && state.themes.is_none()
        && state.overlay.is_none()
        && !state.chat_detail;
    if bare && row != 0 && !state.too_small() {
        if let Some(effects) = click_chat(state, column, row) {
            return effects;
        }
    }
    let stack = context_stack(state);
    // A focused composer keeps its draft across a tab change, as its `Alt` keys show, so the tab
    // bar takes a click there too.
    let typing = stack.first() == Some(&Context::Chat) && state.chat_view.mode == ChatMode::Typing;
    if typing && row == 0 {
        return match crate::components::tab_bar::tab_at(state, state.size.cols, column) {
            Some(tab) => on_shell_action(state, Action::SelectTab(tab)),
            None => Vec::new(),
        };
    }
    if !matches!(stack.first(), Some(Context::Main | Context::Inbox)) {
        return Vec::new();
    }
    if row != 0 {
        click_row(state, column, row);
        return Vec::new();
    }
    match crate::components::tab_bar::tab_at(state, state.size.cols, column) {
        Some(tab) => on_shell_action(state, Action::SelectTab(tab)),
        None => Vec::new(),
    }
}

/// The region a selection is made in: the viewer's whole body while it is open, which runs under
/// the bots sidebar's column too, and the pane the body draws otherwise.
fn select_region(state: &State) -> ratatui::layout::Rect {
    if state.viewer.is_some() {
        let area = ratatui::layout::Rect::new(0, 0, state.size.cols, state.size.rows);
        return crate::layout::frame::bands(area).body;
    }
    crate::layout::frame::body_rect(state)
}

/// The body cell a press lands on, where a drag may start a selection, absent off the body, too
/// small a screen, or without capture.
fn press_cell(state: &State, column: u16, row: u16) -> Option<(u16, u16)> {
    let region = select_region(state);
    let inside = region.contains(ratatui::layout::Position::new(column, row));
    (state.mouse && !state.too_small() && inside).then_some((column, row))
}

/// The effect that opens the web link under a Cmd-click or Ctrl-click in the body. Only `http`
/// and `https` links open, and a modified click on anything else does nothing.
fn open_at(state: &State, column: u16, row: u16) -> Vec<Effect> {
    if press_cell(state, column, row).is_none() {
        return Vec::new();
    }
    let region = select_region(state);
    let frame = crate::selection::frame(state);
    let rows = select_rows(state);
    let row_of = |y: u16| {
        rows.iter()
            .find(|(at, _)| *at == y)
            .map_or(crate::selection::Row::Drawn, |(_, kind)| *kind)
    };
    match crate::selection::url_at(&frame, region, column, row, &row_of) {
        Some(url) => vec![Effect::OpenUrl { url }],
        None => Vec::new(),
    }
}

/// What each drawn row of the body holds for a copy or a link: the transcript's rows on the Chat
/// tab, and nothing elsewhere, where every row copies as it is drawn.
fn select_rows(state: &State) -> Vec<(u16, crate::selection::Row)> {
    if state.active_tab != Tab::Chat || state.viewer.is_some() {
        return Vec::new();
    }
    let area = select_region(state);
    crate::screens::chat::transcript_rows(state, &plain_look(), area)
        .into_iter()
        .map(|(y, kind)| {
            let kind = match kind {
                Some((from, join)) => crate::selection::Row::Text { from, join },
                None => crate::selection::Row::Skip,
            };
            (y, kind)
        })
        .collect()
}

/// The effect that copies the selection's text, none while nothing or only blanks are selected.
fn copy_selection(state: &State) -> Vec<Effect> {
    let Some(selection) = state.selection else {
        return Vec::new();
    };
    let rows = select_rows(state);
    let row_of = |y: u16| {
        rows.iter()
            .find(|(at, _)| *at == y)
            .map_or(crate::selection::Row::Drawn, |(_, kind)| *kind)
    };
    let text = selection.text_in(&crate::selection::frame(state), &row_of);
    if text.trim().is_empty() {
        return Vec::new();
    }
    vec![Effect::Copy { text }]
}

/// A drag from a body press selects every cell from the press to the pointer in reading order,
/// held inside the body.
fn on_drag(state: &mut State, column: u16, row: u16) {
    let Some(anchor) = state.press else {
        return;
    };
    let region = select_region(state);
    let head = (
        column.clamp(region.x, region.right().saturating_sub(1)),
        row.clamp(region.y, region.bottom().saturating_sub(1)),
    );
    state.selection = (head != anchor).then_some(crate::selection::Selection {
        anchor,
        head,
        region,
    });
}

/// A double-click selects the word, file path or URL under the pointer, a triple-click its row.
fn on_multi_click(state: &mut State, column: u16, row: u16, count: u8) {
    if press_cell(state, column, row).is_none() {
        return;
    }
    let region = select_region(state);
    let frame = crate::selection::frame(state);
    state.selection = if count >= 3 {
        crate::selection::line_at(&frame, region, row)
    } else {
        crate::selection::word_at(&frame, region, column, row)
    };
    // The press stays, so the release that follows copies the word or the line.
}

/// A click on an open panel's own row: a command menu entry runs as `Enter` on it would, through
/// its confirm line where the entry has one, and a theme list row is kept as `Enter` keeps it.
///
/// Absent when no such row is under the pointer, so the caller's guards decide the rest. The
/// menu waits on its confirm line, so while that line is drawn an entry click does nothing.
fn click_panel(state: &mut State, column: u16, row: u16) -> Option<Vec<Effect>> {
    if state.help.is_some() {
        return None;
    }
    if state.themes.is_some() {
        let at = crate::layout::palette::theme_row_at(state, column, row)?;
        let steps = at as isize - state.themes.as_ref().map_or(0, |list| list.selected) as isize;
        // The arrows preview each theme they pass, so the click walks there the same way.
        let key = if steps < 0 { Key::Up } else { Key::Down };
        for _ in 0..steps.unsigned_abs() {
            update(state, Msg::Key(key));
        }
        return Some(update(state, Msg::Key(Key::Enter)));
    }
    if state
        .palette
        .as_ref()
        .is_some_and(|palette| palette.confirm.is_none())
    {
        let at = crate::layout::palette::menu_entry_at(state, column, row)?;
        if let Some(palette) = state.palette.as_mut() {
            palette.selected = at;
            palette.armed_by_move = true;
        }
        return Some(update(state, Msg::Key(Key::Enter)));
    }
    None
}

/// A click on the Chat tab's own rows: a picker row picks that bot or conversation as `Enter`
/// does, a welcome key line runs its key's action, and a transcript marker jumps to the end it
/// names.
fn click_chat(state: &mut State, column: u16, row: u16) -> Option<Vec<Effect>> {
    if state.active_tab != Tab::Chat {
        return None;
    }
    let area = crate::layout::frame::body_rect(state);
    let look = plain_look();
    if let Some(picked) = crate::screens::chat::picker_row_at(state, &look, area, column, row) {
        let (bot, conversation) = match picked {
            PickerRow::Bot(bot) => (bot, None),
            PickerRow::Conversation(bot, conversation) => (bot, Some(conversation)),
        };
        state.chat_view.picker_selected = Some(bot);
        state.chat_view.picker_conversation = conversation;
        return Some(update(state, Msg::Key(Key::Enter)));
    }
    if let Some(target) = crate::screens::chat::welcome_at(state, &look, area, column, row) {
        use crate::components::welcome::Target;
        return Some(match target {
            // The composer takes the keys as `Enter` at rest gives them, and a focused one stays.
            Target::Focus if state.chat_view.mode != ChatMode::Typing => {
                update(state, Msg::Key(Key::Enter))
            }
            Target::Focus => Vec::new(),
            Target::Tab(tab) => on_shell_action(state, Action::SelectTab(tab)),
            Target::Help => on_shell_action(state, Action::OpenHelp),
            Target::Menu => on_shell_action(state, Action::OpenPalette),
        });
    }
    // A queued line is sent as typed and no key edits it, so a click on it focuses the composer
    // under it, as `Enter` at rest does, and leaves the line as it is.
    if crate::screens::chat::queued_at(state, &look, area, column, row) {
        if state.chat_view.mode != ChatMode::Typing {
            return Some(update(state, Msg::Key(Key::Enter)));
        }
        return Some(Vec::new());
    }
    // A click in the composer focuses it, as `Enter` at rest does, and in a focused composer puts
    // the caret on the clicked cell, so a wide character or a wrapped row is reached the way the
    // arrows reach it.
    if let Some(index) = crate::screens::chat::composer_index_at(state, &look, area, column, row) {
        // At rest the composer shows no draft, so the click focuses it and keeps the caret; a
        // focused composer draws the draft, so the click puts the caret on the clicked cell.
        if state.chat_view.mode != ChatMode::Typing {
            return Some(update(state, Msg::Key(Key::Enter)));
        }
        // The file list narrows on the text between its `@` and the caret, so a caret moved by a
        // click would splice its path into the wrong place: the list closes instead.
        state.file_list = None;
        state.chat_view.caret = index.min(state.chat_view.draft.chars().count());
        return Some(Vec::new());
    }
    if let Some(key) = crate::screens::chat::notice_at(state, &look, area, column, row) {
        return Some(match key {
            NoticeKey::Resend => update(state, Msg::Key(Key::Enter)),
            NoticeKey::Retry => apply(state, Action::Refresh),
        });
    }
    let earlier = crate::screens::chat::marker_at(state, &look, area, column, row)?;
    state.chat_view.scroll_from_bottom = if earlier { chat_max_scroll(state) } else { 0 };
    Some(Vec::new())
}

/// Selects the list row drawn under a click, and nothing when the cell draws no row.
///
/// The row comes from the keys each list screen builds beside the lines it draws, so the caption,
/// a group's heading, the blank rows between groups and the rows under the last one select
/// nothing. Where a row stands depends on the state and the body's size alone, never on colour or
/// glyphs, so any look reads it.
fn click_row(state: &mut State, column: u16, row: u16) {
    if first_run(state) {
        return;
    }
    let shown = filtered_view(state);
    let area = crate::layout::frame::body_rect(state);
    let look = plain_look();
    match state.active_tab {
        Tab::Activity => {
            let Some(key) =
                crate::screens::activity::activity_row_at(&shown, &look, area, column, row)
            else {
                return;
            };
            let Some(index) = activity_keys(state).iter().position(|one| one == &key) else {
                return;
            };
            state.activity_view.selected = Some(key);
            state.activity_view.anchor = index;
        }
        Tab::Inbox => {
            let Some(id) = crate::screens::inbox::inbox_row_at(&shown, &look, area, column, row)
            else {
                return;
            };
            let Some(index) = inbox_keys(state).iter().position(|one| one == &id) else {
                return;
            };
            state.inbox_view.selected = Some(id);
            state.inbox_view.anchor = index;
        }
        Tab::Routines => {
            let Some(bot) =
                crate::screens::routines::routine_row_at(&shown, &look, area, column, row)
            else {
                return;
            };
            let Some(index) = routine_keys(state).iter().position(|one| one == &bot) else {
                return;
            };
            state.routines_view.selected = Some(bot);
            state.routines_view.anchor = index;
        }
        Tab::Chat => return,
    }
    clamp_scroll(state);
}

/// The exit hint at a row width, naming an unsent chat draft.
///
/// A draft set aside with Ctrl+S is lost on exit as the composer's is, so it counts as unsent too.
pub fn exit_hint_text(state: &State, width: usize) -> Option<String> {
    let hint = state.exit_hint.as_ref()?;
    let key = hint.key.name();
    // A queued line waits on a send the quit abandons, so the hint says it goes nowhere.
    if state.chat_view.queued.is_some() {
        let long = format!("Second {key} quits · the queued line is not sent");
        if UnicodeWidthStr::width(long.as_str()) <= width {
            return Some(long);
        }
        return Some(format!("{key} again drops queued"));
    }
    let unsent =
        !state.chat_view.draft.trim().is_empty() || !state.chat_view.stash.trim().is_empty();
    match &state.chat_view.bot {
        Some(bot) if unsent => {
            let long = format!("Second {key} quits and drops the unsent draft to {}", bot.0);
            if UnicodeWidthStr::width(long.as_str()) <= width {
                Some(long)
            } else {
                Some(format!("{key} again drops draft"))
            }
        }
        _ => Some(format!("Second {key} quits")),
    }
}

/// The context stack the key map resolves against.
pub fn context_stack(state: &State) -> Vec<Context> {
    stack_with(state, state.palette.is_some())
}

/// The context stack, counting the palette and the help panel as open or closed.
fn stack_of(state: &State, palette_open: bool, help_open: bool) -> Vec<Context> {
    if state.too_small() {
        return vec![Context::TooSmall];
    }
    if state.overlay.is_some() {
        return vec![Context::Overlay];
    }
    if palette_open {
        return vec![Context::Palette];
    }
    if help_open {
        return vec![Context::Help];
    }
    if state.themes.is_some() {
        return vec![Context::Themes];
    }
    if detail_open(state) {
        return vec![Context::Detail];
    }
    match state.active_tab {
        Tab::Inbox => vec![Context::Inbox, Context::List],
        Tab::Activity | Tab::Routines => vec![Context::Main, Context::List],
        Tab::Chat => match state.chat_view.mode {
            ChatMode::Main => vec![Context::Main],
            ChatMode::Typing | ChatMode::Picking => vec![Context::Chat],
        },
    }
}

/// The context stack, counting the palette as open or closed.
fn stack_with(state: &State, palette_open: bool) -> Vec<Context> {
    stack_of(state, palette_open, state.help.is_some())
}

/// The context stack the help panel lists, the one it was opened from, with its own context left out.
fn help_stack(state: &State) -> Vec<Context> {
    stack_of(state, false, false)
}

/// The facts a row's conditions read.
pub fn cond(state: &State) -> Cond {
    cond_with(state, state.palette.is_some())
}

/// The facts a row's conditions read, counting the palette as open or closed.
fn cond_with(state: &State, palette_open: bool) -> Cond {
    let overlay = state.overlay.as_ref();
    // The chat pane's own modes count only while no overlay and no palette hold the keys.
    let chat = state.overlay.is_none() && !palette_open && state.active_tab == Tab::Chat;
    Cond {
        inbox_tab: state.active_tab == Tab::Inbox,
        has_options: overlay.is_some_and(|open| !open.options.is_empty()),
        typing: overlay.is_some_and(|open| open.phase == Phase::Typing)
            || (chat && state.chat_view.mode == ChatMode::Typing),
        gone: overlay.is_some_and(|open| open.phase == Phase::Gone),
        sending: overlay.is_some_and(|open| open.phase == Phase::Sending)
            || (chat && state.chat_view.sending.is_some()),
        chat_tab: state.active_tab == Tab::Chat,
        picking: chat && state.chat_view.mode == ChatMode::Picking,
        detail_column: state.detail_column(),
        drill_pending: state.drill_origin.is_some(),
        empty_draft: state.chat_view.draft.is_empty(),
        held: state.active_tab == Tab::Chat && chat_held(state).is_some(),
        queued: state.chat_view.queued.is_some(),
        word_start: chat
            && state.chat_view.mode == ChatMode::Typing
            && (state.chat_view.caret == 0
                || state
                    .chat_view
                    .draft
                    .chars()
                    .nth(state.chat_view.caret - 1)
                    .is_some_and(char::is_whitespace)),
        after_backslash: chat
            && state.chat_view.mode == ChatMode::Typing
            && state.chat_view.caret > 0
            && state.chat_view.draft.chars().nth(state.chat_view.caret - 1) == Some('\\'),
        // The menu and the prompt never hold the keys at once, so one fact serves both confirm lines.
        confirming: (palette_open
            && state
                .palette
                .as_ref()
                .is_some_and(|palette| palette.confirm.is_some()))
            || (state.overlay_view.confirm
                && overlay
                    .is_some_and(|open| matches!(open.phase, Phase::Idle | Phase::Refused(_)))),
    }
}

/// The bot the opening tab names: its selected row on Activity, Inbox and Routines and the chosen bot on Chat.
pub fn menu_bot(state: &State) -> Option<BotId> {
    let bot = match state.active_tab {
        Tab::Activity => state.activity.rows.iter().find_map(|group| {
            group
                .rows
                .iter()
                .find(|row| {
                    state.activity_view.selected.as_ref() == Some(&activity_key(group, row))
                })
                .map(|row| BotId(row.bot_id.clone()))
        }),
        Tab::Inbox => state
            .inbox
            .rows
            .iter()
            .find(|item| state.inbox_view.selected.as_ref() == Some(&item.id))
            .map(|item| BotId(item.bot_id.clone())),
        Tab::Routines => state
            .routines
            .rows
            .iter()
            .find(|routine| state.routines_view.selected.as_ref() == Some(&routine.bot_id))
            .map(|routine| routine.bot_id.clone()),
        Tab::Chat => state.chat_view.bot.clone(),
    };
    // An empty id names no bot, so no command can act on it.
    bot.filter(|bot| !bot.0.is_empty())
}

/// The commands the menu lists where it was opened: the word-start matches in table order, then the matches
/// inside a word in table order.
pub fn palette_listed(state: &State) -> Vec<MenuEntry> {
    let bot = menu_bot(state);
    let mut entries: Vec<MenuEntry> = Vec::new();
    if let Some(bot) = &bot {
        for verb in [
            Verb::Run,
            Verb::Pause,
            Verb::Resume,
            Verb::Enable,
            Verb::Disable,
        ] {
            entries.push(MenuEntry {
                command: Command::Verb(verb),
                detail: format!("bots {} -- {}", verb.word(), bot.0),
            });
        }
        // The Chat tab shows one conversation, so the command that prints it follows the verbs.
        if state.active_tab == Tab::Chat {
            entries.push(MenuEntry {
                command: Command::Print,
                detail: "write this conversation to the shell on exit".to_string(),
            });
        }
    }
    if let Some(bot) = &bot {
        if chat_bots(state).contains(bot) {
            entries.push(MenuEntry {
                command: Command::Bot,
                detail: format!("go to {} on the Chat tab", bot.0),
            });
        }
    }
    // A list tab narrows its own rows, so the command is offered wherever a list draws.
    if matches!(state.active_tab, Tab::Activity | Tab::Inbox | Tab::Routines) {
        entries.push(MenuEntry {
            command: Command::Filter,
            detail: "rows whose bot id contains <text>".to_string(),
        });
    }
    // The keys of the opening context follow the commands, each described as the help panel
    // describes it.
    let (stack, facts) = (help_stack(state), cond_with(state, false));
    for (label, _) in palette_keys(state) {
        entries.push(MenuEntry {
            command: Command::Key(label),
            detail: keys::description_in(label, &stack, &facts).to_string(),
        });
    }
    let needle = palette_needle(state);
    // A word-start match names the command the operator is typing, so those rows rank above a near match.
    let (at_start, elsewhere): (Vec<MenuEntry>, Vec<MenuEntry>) = entries
        .into_iter()
        .partition(|entry| entry_at_word_start(entry, &needle));
    at_start
        .into_iter()
        .chain(
            elsewhere
                .into_iter()
                .filter(|entry| entry_inside_word(entry, &needle)),
        )
        .collect()
}

/// The shown conversation as plain text, once the menu's `print` ran: each operator turn after
/// `> `, each reply as it was written, one blank line between two turns. Every control character
/// is made printable, so the text can carry no escape sequence into the shell. An empty
/// conversation gives an empty text.
pub fn print_text(state: &State) -> Option<String> {
    if !state.print_on_exit {
        return None;
    }
    let mut text = String::new();
    for (index, message) in state.chat.rows.messages.iter().enumerate() {
        if index > 0 {
            text.push('\n');
        }
        let human = matches!(message.role, Role::Human);
        for line in message.text.split('\n') {
            let line = line.strip_suffix('\r').unwrap_or(line);
            if human {
                text.push_str("> ");
            }
            // A tab is kept, so indented code reads as it was sent; every other control
            // character is masked as the screen masks it.
            let masked: Vec<String> = line.split('\t').map(crate::text::printable).collect();
            text.push_str(&masked.join("\t"));
            text.push('\n');
        }
    }
    Some(text)
}

/// The keys the menu lists where it was opened, each label with the action its key runs there.
///
/// Only the main, inbox and list rows count, so a prompt row such as approve or deny is never one.
/// A label that names several keys with different actions is left out, because one Enter cannot
/// press them all, and so are the keys that open the menu itself.
fn palette_keys(state: &State) -> Vec<(&'static str, Action)> {
    let stack: Vec<Context> = stack_of(state, false, false)
        .into_iter()
        .filter(|context| matches!(context, Context::Main | Context::Inbox | Context::List))
        .collect();
    let facts = cond_with(state, false);
    let mut found: Vec<(&'static str, Option<Action>)> = Vec::new();
    for row in keys::rows() {
        if !stack.contains(&row.context) || !keys::row_holds(row, &facts) {
            continue;
        }
        let KeyMatch::Exact(key) = row.key else {
            continue;
        };
        // The action is the one the key resolves to, so an entry runs what pressing it would.
        let Some(action) = keys::resolve(&stack, &key, &facts) else {
            continue;
        };
        // The menu's own key is no entry. Nor is an exit: it quits on a second press of the same
        // key, and a run from the menu closes the menu, so the entry would arm the hint and stop.
        if matches!(action, Action::OpenPalette | Action::Exit(_)) {
            continue;
        }
        match found.iter_mut().find(|(label, _)| *label == row.label) {
            Some(entry) if entry.1 != Some(action) => entry.1 = None,
            Some(_) => {}
            None => found.push((row.label, Some(action))),
        }
    }
    found
        .into_iter()
        .filter_map(|(label, action)| action.map(|action| (label, action)))
        .collect()
}

/// Whether a row of the open menu is armed, so Enter runs it.
///
/// A filtered list arms no row while every match lands inside a word, so Enter sends nothing until an arrow
/// arms one.
pub fn palette_armed(state: &State) -> bool {
    let Some(palette) = state.palette.as_ref() else {
        return false;
    };
    if palette.armed_by_move {
        return true;
    }
    let needle = palette_needle(state);
    // An empty filter names nothing to narrow, so the top row is the one Enter runs.
    if needle.is_empty() {
        return true;
    }
    palette_listed(state)
        .iter()
        .any(|entry| entry_at_word_start(entry, &needle))
}

/// The entry rows the palette panel draws at the state's size: the body less the two borders, the filter line and the blank row under it.
pub fn palette_visible(state: &State) -> usize {
    state.body_rows().saturating_sub(4)
}

/// The palette's filter up to its first space, lowercased, which is the command name the operator is typing.
fn palette_needle(state: &State) -> String {
    state
        .palette
        .as_ref()
        .map_or("", |palette| palette.filter.as_str())
        .split(' ')
        .next()
        .unwrap_or("")
        .to_lowercase()
}

/// Whether one word of the entry's name, or one word of its detail, opens with the needle.
///
/// A key's detail is its help description, prose that would match almost any needle, so a key
/// entry matches on its label alone.
fn entry_at_word_start(entry: &MenuEntry, needle: &str) -> bool {
    let named = entry
        .command
        .name()
        .split_whitespace()
        .any(|word| word.to_lowercase().starts_with(needle));
    named
        || (!matches!(entry.command, Command::Key(_))
            && entry
                .detail
                .split_whitespace()
                .any(|word| word.to_lowercase().starts_with(needle)))
}

/// Whether the entry holds the needle inside its name or its detail, the near match that ranks after every
/// word-start match. A key entry matches on its label alone.
fn entry_inside_word(entry: &MenuEntry, needle: &str) -> bool {
    entry.command.name().to_lowercase().contains(needle)
        || (!matches!(entry.command, Command::Key(_))
            && entry.detail.to_lowercase().contains(needle))
}

/// Arms the first row of the open menu when an arrow is pressed with no row armed, so the move lands on a row
/// Enter runs.
fn arm_first_row(state: &mut State) {
    if palette_listed(state).is_empty() {
        return;
    }
    if let Some(palette) = state.palette.as_mut() {
        palette.armed_by_move = true;
        palette.selected = 0;
    }
}

/// The labels one help group lists: the rows a stack and a set of facts bind, one footer line at a time, each label once.
fn help_labels(stack: &[Context], facts: &[Cond]) -> Vec<&'static str> {
    let mut labels: Vec<&'static str> = Vec::new();
    for line in [FooterLine::One, FooterLine::Two, FooterLine::Help] {
        for cond in facts {
            for row in keys::rows() {
                if row.line != line || !stack.contains(&row.context) || !keys::row_holds(row, cond)
                {
                    continue;
                }
                if labels.contains(&row.label) {
                    continue;
                }
                labels.push(row.label);
            }
        }
    }
    labels
}

/// The groups the help panel lists, the context it was opened from first and then the modes that context draws beside it.
pub fn help_groups(state: &State) -> Vec<(String, Vec<&'static str>)> {
    let stack = help_stack(state);
    let facts = cond_with(state, false);
    let mut groups: Vec<(String, Vec<&'static str>)> =
        vec![(String::new(), help_labels(&stack, &[facts]))];
    // The ways out of the screen are named once, in the first group, so the groups below leave them out.
    let exits = ["Ctrl+D exit", "Ctrl+L redraw", "Ctrl+Z suspend"];
    // A mode group is drawn only where its keys bind, so the panel names no key the tab cannot reach.
    if state.active_tab == Tab::Chat {
        // The backslash before Enter is one way to type a line feed, so the group names it
        // wherever the caret stands.
        let typing = Cond {
            chat_tab: true,
            typing: true,
            after_backslash: true,
            ..Cond::default()
        };
        let picking = Cond {
            chat_tab: true,
            picking: true,
            ..Cond::default()
        };
        for (heading, facts) in [("Typing a message", typing), ("Choosing a bot", picking)] {
            let labels = help_labels(&[Context::Chat], &[facts])
                .into_iter()
                .filter(|label| !exits.contains(label))
                .collect();
            groups.push((heading.to_string(), labels));
        }
    }
    if state.active_tab == Tab::Inbox {
        let list = Cond::default();
        let options = Cond {
            has_options: true,
            ..Cond::default()
        };
        let typing = Cond {
            typing: true,
            ..Cond::default()
        };
        let granting = Cond {
            confirming: true,
            ..Cond::default()
        };
        let labels = help_labels(&[Context::Overlay], &[list, options, typing, granting])
            .into_iter()
            .filter(|label| !exits.contains(label))
            .collect();
        groups.push(("Answering a prompt".to_string(), labels));
    }
    // The wheel and the click bind only while the mouse is captured, so help names them only
    // then, with the key that still selects text past the capture.
    if state.mouse {
        let mut labels = keys::MOUSE_LABELS.to_vec();
        labels.push(keys::OPEN_LINK_LABEL);
        labels.push(state.select.label());
        groups.push(("Mouse".to_string(), labels));
    }
    let closed = Cond::default();
    let confirming = Cond {
        confirming: true,
        ..Cond::default()
    };
    let labels = help_labels(&[Context::Palette], &[closed, confirming])
        .into_iter()
        .filter(|label| !exits.contains(label))
        .collect();
    groups.push(("Command menu".to_string(), labels));
    groups
}

/// The help panel's title, the tab whose keys it lists.
pub fn help_title(state: &State) -> String {
    let tab = match state.active_tab {
        Tab::Activity => "Activity",
        Tab::Inbox => "Inbox",
        Tab::Routines => "Routines",
        Tab::Chat => "Chat",
    };
    format!("Keys \u{b7} {tab} tab")
}

/// The help panel's text rows at its inner width, a heading row before the keys each group lists and
/// one row or more per key with its description.
pub fn help_lines(state: &State) -> Vec<String> {
    // The panel is the command menu's rectangle, less its two borders and its one padding column on each side.
    let width = usize::from(state.size.cols)
        .saturating_sub(usize::from(PANEL_MARGIN))
        .min(usize::from(PANEL_MAX_COLS))
        .saturating_sub(2 + 2 * usize::from(PANEL_PADDING));
    let mut rows: Vec<String> = Vec::new();
    for (heading, labels) in help_groups(state) {
        if !heading.is_empty() {
            rows.push(heading);
        }
        for label in labels {
            rows.extend(
                help_key_rows(state, label, width.saturating_sub(2))
                    .into_iter()
                    .map(|row| format!("  {row}")),
            );
        }
    }
    rows
}

/// One key's help rows at a width: the key in a cell of `HELP_CELL` columns, then its description,
/// which wraps under the description's own column. A width too narrow to hold the cell and some
/// words beside it puts the description on the rows under the key instead, so no word is cut.
pub fn help_key_rows(state: &State, label: &str, width: usize) -> Vec<String> {
    let description = keys::description_in(label, &help_stack(state), &cond_with(state, false));
    let room = width.saturating_sub(HELP_CELL);
    if description.is_empty() {
        return vec![label.to_string()];
    }
    if room < HELP_DESCRIPTION_MIN {
        let mut rows = vec![label.to_string()];
        for line in wrap(description, width.saturating_sub(2).max(1)) {
            rows.push(format!("  {line}"));
        }
        return rows;
    }
    let pad = " ".repeat(HELP_CELL.saturating_sub(UnicodeWidthStr::width(label)));
    wrap(description, room)
        .into_iter()
        .enumerate()
        .map(|(at, line)| {
            if at == 0 {
                format!("{label}{pad}{line}")
            } else {
                format!("{}{line}", " ".repeat(HELP_CELL))
            }
        })
        .collect()
}

/// The text rows the help panel draws at the state's size, the body less its two borders.
pub fn help_visible(state: &State) -> usize {
    state.body_rows().saturating_sub(2)
}

/// Routes one action to the arm that owns it.
pub fn apply(state: &mut State, action: Action) -> Vec<Effect> {
    let chat = state.active_tab == Tab::Chat && state.overlay.is_none() && state.palette.is_none();
    match action {
        Action::Quit => vec![Effect::Quit { code: 0 }],
        Action::TranscriptSearch => {
            if chat && state.chat_view.bot.is_some() {
                state.transcript_search = Some(TranscriptSearch {
                    query: String::new(),
                    typing: true,
                    at: 0,
                    scroll: state.chat_view.scroll_from_bottom,
                });
            }
            Vec::new()
        }
        Action::HistorySearch => {
            if state.chat_view.mode == ChatMode::Typing {
                state.history_search = Some(HistorySearch {
                    query: String::new(),
                    skip: 0,
                    draft: state.chat_view.draft.clone(),
                    caret: state.chat_view.caret,
                });
            }
            Vec::new()
        }
        Action::OpenViewer => {
            if chat && state.chat_view.bot.is_some() {
                state.selection = None;
                state.viewer = Some(viewer_max(state));
            }
            Vec::new()
        }
        // The loop clears the terminal on this effect, so no field of the state moves.
        Action::Redraw => vec![Effect::Redraw],
        Action::ToggleHighlight => {
            state.chat_view.highlight_off = !state.chat_view.highlight_off;
            Vec::new()
        }
        Action::OpenThemes => {
            // The cursor opens on the theme the screen draws, so the first frame previews nothing new.
            let choices = theme_choices(state);
            let shown = state.theme.unwrap_or(state.launch_theme);
            let selected = choices.iter().position(|name| *name == shown).unwrap_or(0);
            state.themes = Some(ThemeList {
                selected,
                opened_with: state.theme,
            });
            Vec::new()
        }
        Action::ThemeUp | Action::ThemeDown => {
            let choices = theme_choices(state);
            if let Some(list) = state.themes.as_mut() {
                list.selected = if action == Action::ThemeUp {
                    list.selected.saturating_sub(1)
                } else {
                    (list.selected + 1).min(choices.len() - 1)
                };
                // Each move previews the theme under the cursor on the whole screen.
                state.theme = choices.get(list.selected).copied();
            }
            Vec::new()
        }
        Action::ThemeKeep => {
            state.themes = None;
            Vec::new()
        }
        Action::ThemeRestore => {
            if let Some(list) = state.themes.take() {
                state.theme = list.opened_with;
            }
            Vec::new()
        }
        // The loop stops the process and reads again on return, so no field of the state moves.
        Action::Suspend => vec![Effect::Suspend],
        Action::Exit(key) => match state.exit_hint {
            // A second exit press while the hint is drawn is the one that leaves the screen.
            Some(_) => vec![Effect::Quit { code: 0 }],
            None => {
                state.exit_hint = Some(ExitHint { key, at: state.now });
                Vec::new()
            }
        },
        Action::SelectTab(_)
        | Action::PrevTab
        | Action::NextTab
        | Action::OpenPalette
        | Action::OpenHelp
        | Action::HelpUp
        | Action::HelpDown
        | Action::HelpPageUp
        | Action::HelpPageDown
        | Action::PaletteUp
        | Action::PaletteDown
        | Action::PaletteType(_)
        | Action::PaletteDelete
        | Action::PaletteRun
        | Action::PaletteConfirm
        | Action::PaletteBack => on_shell_action(state, action),
        Action::Close => {
            // The panel draws over the palette, so the panel is the one a key closes first.
            if state.help.is_some() || state.palette.is_some() {
                on_shell_action(state, action)
            } else if state.overlay.is_some() {
                on_overlay_action(state, action)
            } else if chat {
                on_chat_action(state, action)
            } else {
                Vec::new()
            }
        }
        Action::MoveUp | Action::MoveDown | Action::PageUp | Action::PageDown => {
            if state.overlay.is_some() {
                on_overlay_action(state, action)
            } else if chat {
                on_chat_action(state, action)
            } else {
                on_list_action(state, action)
            }
        }
        Action::EnterText
        | Action::TypeChar(_)
        | Action::DeleteChar
        | Action::SendText
        | Action::QueueText
        | Action::BackslashNewLine => {
            if chat {
                on_chat_action(state, action)
            } else {
                on_overlay_action(state, action)
            }
        }
        // The prompt's typed line and the chat draft each hold a caret, so the open panel takes
        // the key first and the chat pane takes it on every tab without one.
        Action::CaretLeft
        | Action::CaretRight
        | Action::CaretHome
        | Action::CaretEnd
        | Action::JumpToBottom
        | Action::JumpToTop
        | Action::WordLeft
        | Action::WordRight
        | Action::DeleteWordBefore
        | Action::DeleteWordAfter
        | Action::DeleteToEnd
        | Action::PutBack => {
            if state.overlay.is_some() {
                on_overlay_action(state, action)
            } else if chat {
                on_chat_action(state, action)
            } else {
                Vec::new()
            }
        }
        Action::OpenItem
        | Action::Deny
        | Action::ApproveOnce
        | Action::Pick(_)
        | Action::PickRow
        | Action::GrantConfirm
        | Action::GrantBack => on_overlay_action(state, action),
        Action::Refresh | Action::Drill | Action::DrillBack => on_drill_action(state, action),
        Action::OpenDetail => {
            // The Chat tab's fields describe the chosen bot's conversation, so with no bot chosen
            // they open nothing, as a list with no selected row has no detail to show.
            if state.active_tab == Tab::Chat {
                state.chat_detail = state.chat_view.bot.is_some();
            } else if selected_row(state) {
                state.detail = true;
            }
            Vec::new()
        }
        Action::CloseDetail => {
            state.detail = false;
            state.chat_detail = false;
            Vec::new()
        }
        Action::ChatPick
        | Action::ChatChoose
        | Action::ChatHistoryUp
        | Action::ChatHistoryDown
        | Action::ChatClear
        | Action::ChatStash
        | Action::OpenEditor
        | Action::OpenFileList => on_chat_action(state, action),
    }
}

/// Closes the Chat tab's own lines before a tab change: the transcript search, the history search
/// with its draft put back, and the viewer with any selection made in it. Each is drawn only on
/// the Chat tab yet takes the keys on every tab, so one left open would swallow the new tab's keys.
fn close_chat_lines(state: &mut State) {
    state.transcript_search = None;
    state.file_list = None;
    if let Some(search) = state.history_search.take() {
        state.chat_view.draft = search.draft;
        state.chat_view.caret = search.caret;
    }
    if state.viewer.take().is_some() {
        state.selection = None;
        state.press = None;
    }
}

/// Whether the detail page is what draws: it was opened and its row is still selected. A read
/// that leaves no row brings the list or its empty state back, so the keys follow that. On the
/// Chat tab the docked fields count as the open detail, so the same keys close them.
fn detail_open(state: &State) -> bool {
    (state.detail && selected_row(state)) || chat_fields_open(state)
}

/// Whether the Chat tab's fields are open in their docked panel.
pub fn chat_fields_open(state: &State) -> bool {
    state.active_tab == Tab::Chat && state.chat_detail
}

/// Whether the active list tab has a selected row.
fn selected_row(state: &State) -> bool {
    match state.active_tab {
        Tab::Activity => state.activity_view.selected.is_some(),
        Tab::Inbox => state.inbox_view.selected.is_some(),
        Tab::Routines => state.routines_view.selected.is_some(),
        Tab::Chat => false,
    }
}

/// The generation the newest fetch for this surface was issued at.
fn generation_of(state: &State, surface: Surface) -> u64 {
    match surface {
        Surface::Status => state.status.generation,
        Surface::Activity => state.activity.generation,
        Surface::Inbox => state.inbox.generation,
        Surface::Routines => state.routines.generation,
        Surface::Chat => state.chat.generation,
    }
}

/// Marks whether a fetch for this surface is still out.
fn set_in_flight(state: &mut State, surface: Surface, in_flight: bool) {
    match surface {
        Surface::Status => state.status.in_flight = in_flight,
        Surface::Activity => state.activity.in_flight = in_flight,
        Surface::Inbox => state.inbox.in_flight = in_flight,
        Surface::Routines => state.routines.in_flight = in_flight,
        Surface::Chat => state.chat.in_flight = in_flight,
    }
}

/// Stores a successful read's payload when it belongs to this surface.
fn store_read(state: &mut State, surface: Surface, payload: Payload) {
    let now = state.now;
    match surface {
        Surface::Status => {
            if let Payload::Status(rows) = payload {
                state.status.rows = rows;
            }
            state.status.last_ok_at = Some(now);
            state.status.error = None;
        }
        Surface::Activity => {
            if let Payload::Activity(rows) = payload {
                // A run that finished between two reads is news the rows alone would not say.
                if let Some(fresh) = finished_run(&state.activity.rows, &rows, now) {
                    state.finished = Some(match state.finished.take() {
                        // A failure still in its window holds the line against runs that only
                        // finished well, which join its count. A newer failure replaces it.
                        Some(held)
                            if held.state == RunState::Failed
                                && now < held.until
                                && fresh.state != RunState::Failed =>
                        {
                            Finished {
                                more: held.more + fresh.more + 1,
                                ..held
                            }
                        }
                        _ => fresh,
                    });
                }
                state.activity.rows = rows;
            }
            state.activity.last_ok_at = Some(now);
            state.activity.error = None;
        }
        Surface::Inbox => {
            if let Payload::Inbox(rows) = payload {
                state.inbox.rows = rows;
            }
            state.inbox.last_ok_at = Some(now);
            state.inbox.error = None;
        }
        Surface::Routines => {
            if let Payload::Routines(rows) = payload {
                state.routines.rows = rows;
            }
            state.routines.last_ok_at = Some(now);
            state.routines.error = None;
        }
        Surface::Chat => {
            if let Payload::Chat(rows) = payload {
                state.chat.rows = rows;
            }
            state.chat.last_ok_at = Some(now);
            state.chat.error = None;
        }
    }
}

/// Records one failed read's composed line on its surface.
fn mark_read_failed(state: &mut State, surface: Surface, line: String) {
    match surface {
        Surface::Status => state.status.error = Some(line),
        Surface::Activity => state.activity.error = Some(line),
        Surface::Inbox => state.inbox.error = Some(line),
        Surface::Routines => state.routines.error = Some(line),
        Surface::Chat => state.chat.error = Some(line),
    }
}

/// Issues one fetch for a surface that is not already in flight.
fn issue_fetch<T>(remote: &mut Remote<T>, surface: Surface, bot: Option<BotId>) -> Option<Effect> {
    if remote.in_flight {
        return None;
    }
    remote.generation += 1;
    remote.in_flight = true;
    Some(Effect::Fetch {
        surface,
        bot,
        generation: remote.generation,
    })
}

/// Issues the chat read of the chosen conversation: the named one when the picker chose one, the
/// bot's own otherwise.
fn issue_chat_fetch(state: &mut State) -> Option<Effect> {
    let bot = state.chat_view.bot.clone()?;
    let conversation = match state.chat_view.conversation.clone() {
        Some(conversation) => conversation,
        None => return issue_fetch(&mut state.chat, Surface::Chat, Some(bot)),
    };
    if state.chat.in_flight {
        return None;
    }
    state.chat.generation += 1;
    state.chat.in_flight = true;
    Some(Effect::FetchConversation {
        bot,
        conversation,
        generation: state.chat.generation,
    })
}

/// Keeps the answered marks a read issued after the answer can clear, and the rows they mark.
fn keep_answered_rows(state: &mut State, generation: u64, previous: Vec<InboxItem>) {
    state
        .answered
        .retain(|mark| mark.inbox_generation >= generation);
    let mut carried = Vec::new();
    for mark in &state.answered {
        if state.inbox.rows.iter().any(|item| item.id == mark.id) {
            continue;
        }
        if let Some(item) = previous.iter().find(|item| item.id == mark.id) {
            carried.push(item.clone());
        }
    }
    state.inbox.rows.extend(carried);
}

/// A path with one trailing slash removed, so two spellings of one checkout compare equal.
fn trim_slash(path: &str) -> &str {
    path.strip_suffix('/').unwrap_or(path)
}

/// The identity of the status bot row whose path is the checkout, absent when no row names it.
pub fn own_identity(status: &StatusPayload, checkout: &str) -> Option<String> {
    let wanted = trim_slash(checkout);
    status
        .rows
        .iter()
        .filter(|row| row.kind == "bot" && !row.identity.is_empty())
        .find(|row| {
            row.path
                .as_deref()
                .is_some_and(|path| trim_slash(path) == wanted)
        })
        .map(|row| row.identity.clone())
}

/// Whether the last status read named the checkout it was made from, so every row of another
/// identity is dropped even while the checkout has no identity of its own.
fn scoped(state: &State) -> bool {
    state.status.rows.checkout.is_some()
}

/// Reads the own identity and the foreign items out of the status rows the last read stored.
///
/// A payload that names the checkout gives the identity outright. An older payload leaves it to the
/// bot row whose path is the checkout.
fn learn_identity(state: &mut State) {
    let own = match &state.status.rows.checkout {
        Some(scope) => scope.identity.clone(),
        None => state
            .checkout
            .as_deref()
            .and_then(|checkout| own_identity(&state.status.rows, checkout)),
    };
    state.foreign_items = if own.is_some() || scoped(state) {
        state
            .status
            .rows
            .rows
            .iter()
            .filter(|row| row.kind == "needs-you" && own.as_deref() != Some(row.identity.as_str()))
            .filter_map(|row| row.item_id.clone().map(ItemId))
            .collect()
    } else {
        Vec::new()
    };
    state.own_identity = own;
}

/// Drops every row the last status read places under another identity, so no pane names one.
fn keep_own_rows(state: &mut State) {
    if state.own_identity.is_none() && !scoped(state) {
        return;
    }
    let own = state.own_identity.clone();
    let mine = |identity: &str| own.as_deref() == Some(identity);
    state.status.rows.rows.retain(|row| mine(&row.identity));
    for group in &mut state.activity.rows {
        group.rows.retain(|row| mine(&row.identity));
    }
    state.activity.rows.retain(|group| !group.rows.is_empty());
    let foreign = &state.foreign_items;
    state.inbox.rows.retain(|item| !foreign.contains(&item.id));
}

/// The bots the picker lists: the bots the checkout defines when the last status read names them,
/// else every bot row of that read, sorted and without repeats.
pub fn chat_bots(state: &State) -> Vec<BotId> {
    if let Some(scope) = &state.status.rows.checkout {
        let mut bots: Vec<BotId> = scope
            .bots
            .iter()
            .filter(|bot| !bot.is_empty())
            .map(|bot| BotId(bot.clone()))
            .collect();
        bots.sort();
        bots.dedup();
        return bots;
    }
    let mut bots: Vec<BotId> = state
        .status
        .rows
        .rows
        .iter()
        .filter(|row| row.kind == "bot" && !row.bot_id.is_empty())
        .map(|row| BotId(row.bot_id.clone()))
        .collect();
    bots.sort();
    bots.dedup();
    bots
}

/// The picker's rows: every listed bot in order, each followed by the named conversations of the
/// bot whose list the last good read carried.
///
/// The conversations sit under the bot they belong to, so Enter on a bot row still chooses that
/// bot while Enter on a conversation row chooses one of its named conversations.
pub fn picker_rows(state: &State) -> Vec<PickerRow> {
    let conversations_for = state.chat_view.conversations_for.as_ref();
    let mut rows: Vec<PickerRow> = Vec::new();
    for bot in chat_bots(state) {
        rows.push(PickerRow::Bot(bot.clone()));
        if conversations_for != Some(&bot) {
            continue;
        }
        for summary in &state.chat_view.conversations {
            // The bot's own conversation is the row above, so only the named ones are listed here.
            if summary.conversation_id == bot.0 {
                continue;
            }
            rows.push(PickerRow::Conversation(
                bot.clone(),
                summary.conversation_id.clone(),
            ));
        }
    }
    rows
}

/// The picker's highlighted row: the named conversation when one is highlighted over its bot,
/// else the bot's own row, absent when no bot is listed.
pub fn picker_highlighted_row(state: &State) -> Option<PickerRow> {
    let selected = state.chat_view.picker_selected.clone()?;
    match &state.chat_view.picker_conversation {
        Some(conversation) => Some(PickerRow::Conversation(selected, conversation.clone())),
        None => Some(PickerRow::Bot(selected)),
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

/// The history lines holding the search text, newest first, each once. An empty search text holds
/// no match, so the draft stays as it was until something is typed.
pub fn history_matches(state: &State) -> Vec<String> {
    let Some(search) = &state.history_search else {
        return Vec::new();
    };
    if search.query.is_empty() {
        return Vec::new();
    }
    let needle = search.query.to_lowercase();
    let mut found: Vec<String> = Vec::new();
    for line in state.chat_view.history.iter().rev() {
        if line.to_lowercase().contains(&needle) && !found.contains(line) {
            found.push(line.clone());
        }
    }
    found
}

/// Shows the search's current match in the draft, or the draft it set aside when nothing matches.
fn history_preview(state: &mut State) {
    let Some(search) = &state.history_search else {
        return;
    };
    let shown = history_matches(state)
        .get(search.skip)
        .cloned()
        .unwrap_or_else(|| search.draft.clone());
    state.chat_view.caret = shown.chars().count();
    state.chat_view.draft = shown;
}

/// A key while the history search is open: a character and Backspace edit the search text, `Ctrl+R`
/// steps to the next older match, `Enter` keeps the match in the draft and `Esc` puts the draft
/// back. The exit keys fall through to the shell; every other key does nothing.
fn history_search_key(state: &mut State, key: Key) -> Option<Vec<Effect>> {
    let search = state.history_search.as_mut()?;
    match key {
        Key::Ctrl('c') | Key::Ctrl('d') | Key::Ctrl('z') | Key::Ctrl('l') => return None,
        Key::Char(c) => {
            search.query.push(c);
            search.skip = 0;
        }
        Key::Backspace => {
            search.query.pop();
            search.skip = 0;
        }
        Key::Ctrl('r') => {
            let next = search.skip + 1;
            if next < history_matches(state).len() {
                if let Some(search) = state.history_search.as_mut() {
                    search.skip = next;
                }
            }
        }
        Key::Enter => {
            history_preview(state);
            state.history_search = None;
            state.chat_view.history_index = None;
            return Some(Vec::new());
        }
        Key::Esc => {
            if let Some(search) = state.history_search.take() {
                state.chat_view.draft = search.draft;
                state.chat_view.caret = search.caret;
            }
            return Some(Vec::new());
        }
        _ => return Some(Vec::new()),
    }
    history_preview(state);
    Some(Vec::new())
}

/// The transcript's display lines holding the search text, as indexes into `chat_lines`, oldest
/// first, so a reply that lands at the end keeps every earlier match at its index. An empty search
/// text holds no match.
pub fn transcript_matches(state: &State) -> Vec<usize> {
    let Some(search) = &state.transcript_search else {
        return Vec::new();
    };
    if search.query.is_empty() {
        return Vec::new();
    }
    let needle = search.query.to_lowercase();
    chat_lines(state, chat_width(state))
        .iter()
        .enumerate()
        .filter(|(_, line)| {
            matches!(line, ChatLine::Text(text) if text.line.to_lowercase().contains(&needle))
        })
        .map(|(at, _)| at)
        .collect()
}

/// Scrolls the transcript so the match the search stands on is in view, a line above the window's
/// end so the turn's facts line shows under it.
fn transcript_search_jump(state: &mut State) {
    let Some(at) = state.transcript_search.as_ref().map(|search| search.at) else {
        return;
    };
    let Some(line) = transcript_matches(state).get(at).copied() else {
        return;
    };
    let len = chat_lines(state, chat_width(state)).len();
    state.chat_view.scroll_from_bottom = len
        .saturating_sub(line + 1)
        .saturating_sub(1)
        .min(chat_max_scroll(state));
}

/// A key while the transcript search is open. While it takes typing, a character and Backspace
/// edit the search text and `Enter` jumps to the newest match; after that `n` and `N` step to the
/// next older and newer match and `Ctrl+F` takes typing again. `Esc` closes it with the scroll put
/// back. The scroll keys and the exit keys fall through; every other key does nothing.
fn transcript_search_key(state: &mut State, key: Key) -> Option<Vec<Effect>> {
    state.transcript_search.as_ref()?;
    // From the focused input the table would give the scroll keys to the caret and the history,
    // so they run as the transcript's own scroll keys at rest do, and the draft stays as it is.
    if state.chat_view.mode == ChatMode::Typing && state.active_tab == Tab::Chat {
        let scroll = match key {
            Key::Up => Some(Action::MoveUp),
            Key::Down => Some(Action::MoveDown),
            Key::PageUp => Some(Action::PageUp),
            Key::PageDown => Some(Action::PageDown),
            Key::Home => Some(Action::JumpToTop),
            Key::End => Some(Action::JumpToBottom),
            _ => None,
        };
        if let Some(action) = scroll {
            state.chat_view.mode = ChatMode::Main;
            let effects = apply(state, action);
            state.chat_view.mode = ChatMode::Typing;
            return Some(effects);
        }
    }
    let search = state.transcript_search.as_mut()?;
    match key {
        Key::Ctrl('c')
        | Key::Ctrl('d')
        | Key::Ctrl('z')
        | Key::Ctrl('l')
        | Key::Up
        | Key::Down
        | Key::PageUp
        | Key::PageDown
        | Key::Home
        | Key::End => return None,
        Key::Esc => {
            let scroll = search.scroll;
            state.transcript_search = None;
            state.chat_view.scroll_from_bottom = scroll.min(chat_max_scroll(state));
        }
        Key::Char(c) if search.typing => {
            search.query.push(c);
            search.at = 0;
        }
        Key::Backspace if search.typing => {
            search.query.pop();
            search.at = 0;
        }
        Key::Enter if search.typing => {
            // The search starts on the newest match, the last one in reading order.
            let last = transcript_matches(state).len().saturating_sub(1);
            if let Some(search) = state.transcript_search.as_mut() {
                search.typing = false;
                search.at = last;
            }
            transcript_search_jump(state);
        }
        Key::Char('n') => {
            search.at = search.at.saturating_sub(1);
            transcript_search_jump(state);
        }
        Key::Char('N') => {
            let last = transcript_matches(state).len().saturating_sub(1);
            if let Some(search) = state.transcript_search.as_mut() {
                search.at = (search.at + 1).min(last);
            }
            transcript_search_jump(state);
        }
        Key::Ctrl('f') => search.typing = true,
        _ => {}
    }
    Some(Vec::new())
}

/// The search line drawn above the composer while a search is open: the transcript search's text,
/// its place among the matches and its keys, or the history search's text and keys.
pub fn chat_search_line(state: &State) -> Option<String> {
    if let Some(search) = &state.transcript_search {
        let found = transcript_matches(state).len();
        let query = crate::text::printable(&search.query);
        let place = match (search.query.is_empty(), found) {
            (true, _) => String::new(),
            (false, 0) => " (no match)".to_string(),
            (false, n) if search.typing => {
                format!(" · {}", crate::text::count(n, "match", "matches"))
            }
            // The place is counted from the newest match, the one the search starts on.
            (false, n) => format!(" · {} of {n}", n.saturating_sub(search.at)),
        };
        let keys = if search.typing {
            "Enter jump · Esc close"
        } else {
            "n N match · Esc end search"
        };
        return Some(format!("search: {query}{place} · {keys}"));
    }
    let search = state.history_search.as_ref()?;
    let found = if search.query.is_empty() || !history_matches(state).is_empty() {
        ""
    } else {
        " (no match)"
    };
    Some(format!(
        "history: {}{found} · Ctrl+R older · Enter use · Esc cancel",
        crate::text::printable(&search.query)
    ))
}

/// The display lines the transcript viewer reads, the whole transcript at the body's width.
pub fn viewer_lines(state: &State) -> Vec<ChatLine> {
    chat_lines(state, viewer_width(state))
}

/// The columns the viewer's lines wrap to: the whole body less the one-column margin each side.
pub fn viewer_width(state: &State) -> usize {
    usize::from(state.size.cols).saturating_sub(2).max(1)
}

/// The rows the viewer draws lines in: the whole body, since its keys take the footer.
pub fn viewer_rows(state: &State) -> usize {
    state.body_rows().max(1)
}

/// The viewer's largest first line, the one that puts the newest line on its last row.
pub fn viewer_max(state: &State) -> usize {
    viewer_lines(state).len().saturating_sub(viewer_rows(state))
}

/// A key while the viewer is open: the arrows and the page keys scroll it, `Home` and `End` jump
/// to either end, and `Esc` or `Ctrl+O` close it, leaving the Chat window where it was. The exit
/// keys fall through to the shell; every other key does nothing.
fn viewer_key(state: &mut State, key: Key) -> Option<Vec<Effect>> {
    if matches!(
        key,
        Key::Ctrl('c') | Key::Ctrl('d') | Key::Ctrl('z') | Key::Ctrl('l')
    ) {
        return None;
    }
    let max = viewer_max(state);
    let page = viewer_rows(state);
    let top = state.viewer.unwrap_or(max).min(max);
    let next = match key {
        Key::Esc | Key::Ctrl('o') => {
            // A selection made in the viewer marks its cells, which mean nothing on the pane.
            state.viewer = None;
            state.selection = None;
            state.press = None;
            return Some(Vec::new());
        }
        Key::Up => top.saturating_sub(1),
        Key::Down => (top + 1).min(max),
        Key::PageUp => top.saturating_sub(page),
        Key::PageDown => (top + page).min(max),
        Key::Home => 0,
        Key::End => max,
        _ => top,
    };
    state.viewer = Some(next);
    Some(Vec::new())
}

/// Whether the screen is still waiting at start-up for the read that chooses a bot and focuses the
/// composer, on the Chat tab with no panel open, so a typed key belongs to the draft to come.
///
/// The window ends when the first status read lands, whatever it returns: a read that lists no
/// bot or fails focuses no composer, so its keys must keep their bindings.
fn early_draft(state: &State) -> bool {
    state.start_on_chat
        && state.status.last_ok_at.is_none()
        && state.status.error.is_none()
        && state.active_tab == Tab::Chat
        && state.chat_view.bot.is_none()
        && state.chat_view.mode == ChatMode::Main
        && state.help.is_none()
        && state.palette.is_none()
}

/// The byte index of a character index in a string, its end past the last character.
fn byte_at(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(at, _)| at)
}

/// Picks the pane's first bot when none is chosen: one listed bot is chosen, more open the picker.
///
/// At start-up a bot is chosen whatever the count, the last one chatted with first, and the
/// composer takes the keys, so typing and Enter talk to a bot at once.
fn chat_first_choice(state: &mut State) -> bool {
    if state.active_tab != Tab::Chat
        || state.chat_view.bot.is_some()
        || state.chat_view.mode != ChatMode::Main
    {
        return false;
    }
    let bots = chat_bots(state);
    if state.start_on_chat && !bots.is_empty() {
        state.start_on_chat = false;
        state.chat_view.bot = start_bot(state, &bots);
        if chat_held(state).is_none() {
            state.chat_view.mode = ChatMode::Typing;
        }
        return true;
    }
    match bots.len() {
        0 => false,
        1 => {
            state.chat_view.bot = bots.first().cloned();
            true
        }
        _ => {
            state.chat_view.mode = ChatMode::Picking;
            state.chat_view.picker_selected = bots.first().cloned();
            false
        }
    }
}

/// The bot the screen opens a chat with: the one last chatted with while the checkout still
/// defines it, else the only bot, else the first in the picker's order.
fn start_bot(state: &State, bots: &[BotId]) -> Option<BotId> {
    let last = state
        .status
        .rows
        .checkout
        .as_ref()
        .and_then(|scope| scope.last_bot.as_ref())
        .map(|bot| BotId(bot.clone()));
    match last {
        Some(bot) if bots.contains(&bot) => Some(bot),
        _ => bots.first().cloned(),
    }
}

/// The highlighted row's place in the picker's list, absent when the list no longer holds it.
fn picker_position(state: &State, rows: &[PickerRow]) -> Option<usize> {
    let highlighted = picker_highlighted_row(state)?;
    rows.iter().position(|row| row == &highlighted)
}

/// Puts the picker's highlight on one row of its list, and on no row when the list holds none.
fn picker_select(state: &mut State, row: Option<&PickerRow>) {
    match row {
        Some(PickerRow::Bot(bot)) => {
            state.chat_view.picker_selected = Some(bot.clone());
            state.chat_view.picker_conversation = None;
        }
        Some(PickerRow::Conversation(bot, conversation)) => {
            state.chat_view.picker_selected = Some(bot.clone());
            state.chat_view.picker_conversation = Some(conversation.clone());
        }
        None => {
            state.chat_view.picker_selected = None;
            state.chat_view.picker_conversation = None;
        }
    }
}

/// Keeps the picker's highlight on a listed bot, falling to the first listed one when it is gone.
fn reconcile_picker(state: &mut State) {
    if state.chat_view.mode != ChatMode::Picking {
        return;
    }
    let bots = chat_bots(state);
    let listed = state
        .chat_view
        .picker_selected
        .as_ref()
        .is_some_and(|selected| bots.contains(selected));
    if !listed {
        state.chat_view.picker_selected = bots.first().cloned();
        // The old name belonged to the bot that left the list, so the highlight drops it with it.
        state.chat_view.picker_conversation = None;
    }
}

/// Moves the help panel's first row by one row or one page, kept between the first row and the last page.
fn scroll_help(state: &mut State, up: bool, by: usize) {
    // The rows are the ones the panel draws, read before the panel is borrowed, so the last page
    // starts where a whole page of them still fits.
    let body = crate::layout::frame::body_rect(state);
    let placed =
        crate::layout::palette::help(state, crate::layout::palette::panels_main(state, body));
    let last = placed.rows.len().saturating_sub(placed.room);
    if let Some(help) = state.help.as_mut() {
        help.scroll = if up {
            help.scroll.saturating_sub(by)
        } else {
            help.scroll.saturating_add(by).min(last)
        };
    }
}

/// The shell's own actions: the tabs, the palette, the help panel and the quit a palette entry can run.
pub fn on_shell_action(state: &mut State, action: Action) -> Vec<Effect> {
    match action {
        Action::SelectTab(tab) => {
            // A tab the operator picks ends the way back, so a later Esc never jumps elsewhere.
            state.drill_origin = None;
            close_chat_lines(state);
            state.active_tab = tab;
            chat_first_choice(state);
            refresh(state)
        }
        Action::PrevTab => {
            state.drill_origin = None;
            close_chat_lines(state);
            state.active_tab = state.active_tab.prev();
            chat_first_choice(state);
            refresh(state)
        }
        Action::NextTab => {
            state.drill_origin = None;
            close_chat_lines(state);
            state.active_tab = state.active_tab.next();
            chat_first_choice(state);
            refresh(state)
        }
        Action::OpenPalette => {
            state.palette = Some(Palette::default());
            Vec::new()
        }
        Action::OpenHelp => {
            state.help = Some(Help::default());
            Vec::new()
        }
        Action::HelpUp => {
            scroll_help(state, true, 1);
            Vec::new()
        }
        Action::HelpDown => {
            scroll_help(state, false, 1);
            Vec::new()
        }
        Action::HelpPageUp => {
            scroll_help(state, true, help_visible(state));
            Vec::new()
        }
        Action::HelpPageDown => {
            scroll_help(state, false, help_visible(state));
            Vec::new()
        }
        Action::PaletteUp => {
            // A row no match armed is armed by the first move, so the arrow never walks a list Enter ignores.
            if !palette_armed(state) {
                arm_first_row(state);
                return Vec::new();
            }
            if let Some(palette) = state.palette.as_mut() {
                palette.selected = palette.selected.saturating_sub(1);
                if palette.selected < palette.scroll {
                    palette.scroll = palette.selected;
                }
            }
            Vec::new()
        }
        Action::PaletteDown => {
            // A row no match armed is armed by the first move, so the arrow never walks a list Enter ignores.
            if !palette_armed(state) {
                arm_first_row(state);
                return Vec::new();
            }
            let count = palette_listed(state).len();
            let visible = palette_visible(state);
            if let Some(palette) = state.palette.as_mut() {
                if palette.selected + 1 < count {
                    palette.selected += 1;
                }
                if palette.selected >= palette.scroll + visible {
                    palette.scroll = palette.selected + 1 - visible;
                }
            }
            Vec::new()
        }
        Action::PaletteType(c) => {
            if let Some(palette) = state.palette.as_mut() {
                palette.filter.push(c);
                palette.selected = 0;
                palette.scroll = 0;
                // The typed filter decides again which row Enter runs, so a move that armed the old list no longer holds.
                palette.armed_by_move = false;
            }
            Vec::new()
        }
        Action::PaletteDelete => {
            if let Some(palette) = state.palette.as_mut() {
                palette.filter.pop();
                palette.selected = 0;
                palette.scroll = 0;
                // The shortened filter decides again which row Enter runs, so a move that armed the old list no longer holds.
                palette.armed_by_move = false;
            }
            Vec::new()
        }
        Action::PaletteRun => {
            // A filtered list that armed no row runs nothing on Enter, so a near match never sends a command.
            if !palette_armed(state) {
                return Vec::new();
            }
            let entries = palette_listed(state);
            let Some(selected) = state.palette.as_ref().map(|palette| palette.selected) else {
                return Vec::new();
            };
            let Some(entry) = entries.get(selected) else {
                return Vec::new();
            };
            match entry.command {
                // A verb waits on the confirm line, so one stray Enter never acts on a bot.
                Command::Verb(verb) => {
                    let confirm = menu_bot(state).map(|bot| (verb, bot));
                    if let Some(palette) = state.palette.as_mut() {
                        palette.confirm = confirm;
                    }
                    Vec::new()
                }
                Command::Key(label) => {
                    let action = palette_keys(state)
                        .into_iter()
                        .find(|(listed, _)| *listed == label)
                        .map(|(_, action)| action);
                    state.palette = None;
                    match action {
                        Some(action) => apply(state, action),
                        None => Vec::new(),
                    }
                }
                Command::Bot => {
                    let Some(bot) = menu_bot(state) else {
                        return Vec::new();
                    };
                    state.palette = None;
                    state.drill_origin = None;
                    // The bot is chosen before the tab changes, so the tab opens on it and not on the picker.
                    let effects = choose_chat_bot(state, bot);
                    state.active_tab = Tab::Chat;
                    effects
                }
                Command::Filter => {
                    // The argument is everything after the command word, so a bare `filter` clears the tab.
                    let argument = state
                        .palette
                        .as_ref()
                        .and_then(|palette| palette.filter.split_once(' '))
                        .map_or("", |(_, rest)| rest.trim())
                        .to_string();
                    state.palette = None;
                    match state.active_tab {
                        Tab::Activity => state.filters.activity = argument,
                        Tab::Inbox => state.filters.inbox = argument,
                        Tab::Routines => state.filters.routines = argument,
                        Tab::Chat => {}
                    }
                    if let Some(surface) = state.active_tab.surface() {
                        reconcile_selection(state, surface);
                    }
                    clamp_scroll(state);
                    Vec::new()
                }
                Command::Print => {
                    // The text is taken at exit, so a reply that lands after the command is printed too.
                    state.palette = None;
                    state.print_on_exit = true;
                    state.toast = Some(Toast {
                        text: "The conversation prints on exit".to_string(),
                        failed: false,
                        until: state.now.saturating_add(TOAST_MS),
                    });
                    Vec::new()
                }
            }
        }
        Action::PaletteConfirm => {
            let Some((verb, bot)) = state
                .palette
                .as_ref()
                .and_then(|palette| palette.confirm.clone())
            else {
                return Vec::new();
            };
            // A line the operator cannot read whole must not send.
            if !crate::layout::palette::palette_confirm_shown(state) {
                return Vec::new();
            }
            state.palette = None;
            send_verb(state, verb, bot)
        }
        Action::PaletteBack => {
            if let Some(palette) = state.palette.as_mut() {
                palette.confirm = None;
            }
            Vec::new()
        }
        Action::Close => {
            state.palette = None;
            state.help = None;
            Vec::new()
        }
        Action::Quit => vec![Effect::Quit { code: 0 }],
        _ => Vec::new(),
    }
}

/// The list's move actions on the active tab's pane view.
pub fn on_list_action(state: &mut State, action: Action) -> Vec<Effect> {
    let page = state.page_rows();
    match state.active_tab {
        Tab::Activity => {
            let keys = activity_keys(state);
            if keys.is_empty() {
                return Vec::new();
            }
            let position = keys
                .iter()
                .position(|key| state.activity_view.selected.as_ref() == Some(key));
            let current = match position {
                Some(index) => index,
                None => state.activity_view.anchor.min(keys.len() - 1),
            };
            let next = match action {
                Action::MoveUp => current.saturating_sub(1),
                Action::MoveDown => (current + 1).min(keys.len() - 1),
                Action::PageUp => current.saturating_sub(page),
                Action::PageDown => (current + page).min(keys.len() - 1),
                _ => current,
            };
            state.activity_view.selected = Some(keys[next].clone());
            state.activity_view.anchor = next;
        }
        Tab::Inbox => {
            let keys = inbox_keys(state);
            if keys.is_empty() {
                return Vec::new();
            }
            let position = keys
                .iter()
                .position(|key| state.inbox_view.selected.as_ref() == Some(key));
            let current = match position {
                Some(index) => index,
                None => state.inbox_view.anchor.min(keys.len() - 1),
            };
            let next = match action {
                Action::MoveUp => current.saturating_sub(1),
                Action::MoveDown => (current + 1).min(keys.len() - 1),
                Action::PageUp => current.saturating_sub(page),
                Action::PageDown => (current + page).min(keys.len() - 1),
                _ => current,
            };
            state.inbox_view.selected = Some(keys[next].clone());
            state.inbox_view.anchor = next;
        }
        Tab::Routines => {
            let keys = routine_keys(state);
            if keys.is_empty() {
                return Vec::new();
            }
            let position = keys
                .iter()
                .position(|key| state.routines_view.selected.as_ref() == Some(key));
            let current = match position {
                Some(index) => index,
                None => state.routines_view.anchor.min(keys.len() - 1),
            };
            let next = match action {
                Action::MoveUp => current.saturating_sub(1),
                Action::MoveDown => (current + 1).min(keys.len() - 1),
                Action::PageUp => current.saturating_sub(page),
                Action::PageDown => (current + page).min(keys.len() - 1),
                _ => current,
            };
            state.routines_view.selected = Some(keys[next].clone());
            state.routines_view.anchor = next;
        }
        Tab::Chat => return Vec::new(),
    }
    clamp_scroll(state);
    Vec::new()
}

/// The two list keys of the main and inbox contexts: read again now and drill into a row.
pub fn on_drill_action(state: &mut State, action: Action) -> Vec<Effect> {
    match action {
        Action::Refresh => {
            // The poll due time moves back to now, so the next read runs at once rather than at the
            // end of the wait the last refresh set.
            state.next_poll_at = state.now;
            refresh(state)
        }
        Action::Drill => match state.active_tab {
            Tab::Activity => {
                // The row the selection names carries the bot whose prompt the drill opens, so the
                // row is read out before the inbox is touched.
                let bot = state
                    .activity
                    .rows
                    .iter()
                    .flat_map(|group| group.rows.iter().map(move |row| (group, row)))
                    .find(|(group, row)| {
                        state.activity_view.selected.as_ref() == Some(&activity_key(group, row))
                    })
                    .filter(|(_, row)| row.state == RunState::NeedsYou)
                    .map(|(_, row)| row.bot_id.clone());
                let Some(bot) = bot else {
                    return Vec::new();
                };
                // The oldest open item of that bot is the one the answer waits on, so it is the one
                // the drill opens.
                let item = state
                    .inbox
                    .rows
                    .iter()
                    .filter(|item| item.bot_id == bot && item.state == ItemState::Open)
                    .min_by(|left, right| left.at.cmp(&right.at))
                    .map(|item| item.id.clone());
                let Some(item) = item else {
                    return Vec::new();
                };
                // A row filter could hide the item the drill names. Clearing it first keeps the
                // selection on that item instead of moving to another bot's item and opening its
                // prompt.
                state.filters.inbox.clear();
                state.drill_origin =
                    Some(DrillOrigin::Activity(state.activity_view.selected.clone()));
                state.active_tab = Tab::Inbox;
                state.inbox_view.selected = Some(item);
                reconcile_selection(state, Surface::Inbox);
                clamp_scroll(state);
                on_overlay_action(state, Action::OpenItem)
            }
            Tab::Routines => {
                // A routine with no last run names no row on the list, so there is nothing to show.
                let run = state
                    .routines
                    .rows
                    .iter()
                    .find(|routine| state.routines_view.selected.as_ref() == Some(&routine.bot_id))
                    .and_then(|routine| routine.last_run.as_ref())
                    .map(|run| run.run_id.clone());
                let Some(run) = run else {
                    return Vec::new();
                };
                // A row filter could hide the run row the drill names, so it is cleared before the
                // selection looks for that row.
                state.filters.activity.clear();
                state.drill_origin =
                    Some(DrillOrigin::Routines(state.routines_view.selected.clone()));
                state.active_tab = Tab::Activity;
                // The first row carrying the run id is the row the run moved to, so the selection
                // follows the run rather than the slot the routine fired from.
                let key = state.activity.rows.iter().find_map(|group| {
                    group
                        .rows
                        .iter()
                        .find(|row| row.run_id.as_deref() == Some(run.as_str()))
                        .map(|row| activity_key(group, row))
                });
                if let Some(key) = key {
                    state.activity_view.selected = Some(key);
                    reconcile_selection(state, Surface::Activity);
                    clamp_scroll(state);
                }
                refresh(state)
            }
            Tab::Inbox | Tab::Chat => Vec::new(),
        },
        Action::DrillBack => {
            let Some(origin) = state.drill_origin.take() else {
                return Vec::new();
            };
            // The row the drill left is selected again where it still stands, and the reconcile
            // moves to its neighbour when a read since has dropped it.
            match origin {
                DrillOrigin::Activity(selected) => {
                    state.active_tab = Tab::Activity;
                    state.activity_view.selected = selected;
                    reconcile_selection(state, Surface::Activity);
                }
                DrillOrigin::Routines(selected) => {
                    state.active_tab = Tab::Routines;
                    state.routines_view.selected = selected;
                    reconcile_selection(state, Surface::Routines);
                }
            }
            clamp_scroll(state);
            refresh(state)
        }
        _ => Vec::new(),
    }
}

/// Clears the transcript, as a change of bot or of conversation does, so the lines of the
/// conversation left behind are not drawn under the newest one.
fn clear_transcript(state: &mut State) {
    // The generation is kept, so a reply for the conversation left behind is dropped.
    state.chat.rows = Transcript::default();
    state.chat.last_ok_at = None;
    state.chat.error = None;
    state.chat.in_flight = false;
    state.chat_view.scroll_from_bottom = 0;
}

/// Chooses one bot for the Chat tab and reads its conversation, as the picker's Enter does.
fn choose_chat_bot(state: &mut State, bot: BotId) -> Vec<Effect> {
    if state.chat_view.bot.as_ref() != Some(&bot) {
        state.chat_view.bot = Some(bot);
        // A named conversation belongs to the bot it was chosen on, so another bot starts on its own.
        state.chat_view.conversation = None;
        clear_transcript(state);
        if matches!(&state.last_error, Some(line) if line.source == Source::Read(Surface::Chat)) {
            state.last_error = None;
        }
    }
    state.chat_view.mode = ChatMode::Main;
    issue_chat_fetch(state).into_iter().collect()
}

/// The chat pane's own actions: the transcript window, the draft and its history, the send and the bot picker.
///
/// A chip is one unit while a draft is typed, so a typed action never leaves part of one behind.
pub fn on_chat_action(state: &mut State, action: Action) -> Vec<Effect> {
    if state.chat_view.mode != ChatMode::Typing {
        return chat_action(state, action);
    }
    let before = state.chat_view.draft.clone();
    let effects = chat_action(state, action);
    keep_chips_whole(&mut state.chat_view, &before, action);
    effects
}

/// The chat pane's actions before the chip rule is applied.
fn chat_action(state: &mut State, action: Action) -> Vec<Effect> {
    match state.chat_view.mode {
        ChatMode::Main => match action {
            Action::MoveUp => {
                state.chat_view.scroll_from_bottom =
                    (state.chat_view.scroll_from_bottom + 1).min(chat_max_scroll(state));
                Vec::new()
            }
            Action::MoveDown => {
                state.chat_view.scroll_from_bottom =
                    state.chat_view.scroll_from_bottom.saturating_sub(1);
                Vec::new()
            }
            Action::PageUp => {
                state.chat_view.scroll_from_bottom = (state.chat_view.scroll_from_bottom
                    + chat_window_rows(state))
                .min(chat_max_scroll(state));
                Vec::new()
            }
            Action::PageDown => {
                state.chat_view.scroll_from_bottom = state
                    .chat_view
                    .scroll_from_bottom
                    .saturating_sub(chat_window_rows(state));
                Vec::new()
            }
            Action::JumpToBottom => {
                state.chat_view.scroll_from_bottom = 0;
                Vec::new()
            }
            Action::JumpToTop => {
                state.chat_view.scroll_from_bottom = chat_max_scroll(state);
                Vec::new()
            }
            Action::EnterText => {
                // The key table binds this key only once a bot is chosen, so no bot leaves nothing to type to.
                // A held composer takes no typing, since no line typed there could be sent.
                if state.chat_view.bot.is_some() && chat_held(state).is_none() {
                    state.chat_view.mode = ChatMode::Typing;
                    state.chat_view.history_index = None;
                }
                Vec::new()
            }
            Action::ChatPick => {
                let bots = chat_bots(state);
                state.chat_view.mode = ChatMode::Picking;
                let selected = state
                    .chat_view
                    .bot
                    .clone()
                    .filter(|bot| bots.contains(bot))
                    .or_else(|| bots.first().cloned());
                // A chosen conversation is highlighted over its bot, so the row Enter keeps is the
                // row the operator sees. With no conversation the bot's own row is highlighted.
                state.chat_view.picker_conversation =
                    selected.as_ref().and(state.chat_view.conversation.clone());
                state.chat_view.picker_selected = selected;
                // The list is read each time the picker opens, so a new conversation is listed.
                list_conversations(state)
            }
            _ => Vec::new(),
        },
        ChatMode::Typing => match action {
            Action::TypeChar(c) => {
                let at = draft_byte(&state.chat_view.draft, state.chat_view.caret);
                state.chat_view.draft.insert(at, c);
                state.chat_view.caret += 1;
                state.chat_view.history_index = None;
                state.chat_view.saved_draft.clear();
                Vec::new()
            }
            Action::DeleteChar => {
                // A chip just before the caret goes whole, so a long paste is never left half cut.
                let view = &mut state.chat_view;
                let end = draft_byte(&view.draft, view.caret);
                let chip = view
                    .pastes
                    .iter()
                    .position(|(chip, _)| view.draft[..end].ends_with(chip.as_str()));
                if let Some(index) = chip {
                    let chip = view.pastes[index].0.clone();
                    view.draft.replace_range(end - chip.len()..end, "");
                    view.caret -= chip.chars().count();
                    view.history_index = None;
                    view.saved_draft.clear();
                    return Vec::new();
                }
                // A caret at the start of the draft has nothing before it, so the key leaves the
                // draft and the caret alone.
                if state.chat_view.caret > 0 {
                    let from = draft_byte(&state.chat_view.draft, state.chat_view.caret - 1);
                    let to = draft_byte(&state.chat_view.draft, state.chat_view.caret);
                    state.chat_view.draft.replace_range(from..to, "");
                    state.chat_view.caret -= 1;
                }
                state.chat_view.history_index = None;
                state.chat_view.saved_draft.clear();
                Vec::new()
            }
            Action::CaretLeft => {
                state.chat_view.caret = state.chat_view.caret.saturating_sub(1);
                Vec::new()
            }
            Action::CaretRight => {
                let len = state.chat_view.draft.chars().count();
                state.chat_view.caret = state.chat_view.caret.saturating_add(1).min(len);
                Vec::new()
            }
            Action::CaretHome => {
                let caret = state.chat_view.caret;
                state.chat_view.caret = line_start(&state.chat_view.draft, caret);
                Vec::new()
            }
            Action::CaretEnd => {
                let caret = state.chat_view.caret;
                // At the draft's very end there is no line left to end, so End jumps the
                // transcript to its newest line, as it does with the composer at rest.
                if caret >= state.chat_view.draft.chars().count() {
                    state.chat_view.scroll_from_bottom = 0;
                }
                state.chat_view.caret = line_end(&state.chat_view.draft, caret);
                Vec::new()
            }
            Action::ChatStash => {
                // With nothing set aside the draft goes aside, with an empty draft the stash comes
                // back, and with both the two change places. An empty draft with nothing aside
                // stays as it is.
                let view = &mut state.chat_view;
                if view.stash.is_empty() && view.draft.is_empty() {
                    return Vec::new();
                }
                std::mem::swap(&mut view.draft, &mut view.stash);
                view.caret = view.draft.chars().count();
                view.history_index = None;
                view.saved_draft.clear();
                Vec::new()
            }
            Action::BackslashNewLine => {
                // The backslash only marked the Enter, so it leaves the draft and the line feed
                // takes its place at the caret.
                let view = &mut state.chat_view;
                if view.caret > 0 {
                    let from = draft_byte(&view.draft, view.caret - 1);
                    let to = draft_byte(&view.draft, view.caret);
                    view.draft.replace_range(from..to, "\n");
                }
                view.history_index = None;
                view.saved_draft.clear();
                Vec::new()
            }
            Action::WordLeft
            | Action::WordRight
            | Action::DeleteWordBefore
            | Action::DeleteWordAfter
            | Action::DeleteToEnd
            | Action::PutBack => {
                let view = &mut state.chat_view;
                let changed =
                    readline_edit(&mut view.draft, &mut view.caret, &mut view.killed, &action);
                // An edit makes the draft a new line, so a recalled line stops being the history's.
                if changed {
                    view.history_index = None;
                    view.saved_draft.clear();
                }
                Vec::new()
            }
            Action::ChatHistoryUp => {
                let width = chat_draft_width(state);
                let caret = state.chat_view.caret;
                let (row, column) = draft_caret(&state.chat_view.draft, width, caret);
                // A draft of more than one row takes the caret up a row and leaves the text as it
                // is, so only the first row recalls a sent line.
                if row > 0 {
                    let above = draft_index_at(&state.chat_view.draft, width, row - 1, column);
                    state.chat_view.caret = above;
                    return Vec::new();
                }
                let len = state.chat_view.history.len();
                if len == 0 {
                    return Vec::new();
                }
                let index = match state.chat_view.history_index {
                    Some(index) => index.saturating_sub(1),
                    None => {
                        // The draft is kept aside, so the newest line's Down puts it back.
                        state.chat_view.saved_draft = state.chat_view.draft.clone();
                        len - 1
                    }
                };
                state.chat_view.history_index = Some(index);
                state.chat_view.draft = state.chat_view.history[index].clone();
                state.chat_view.caret = state.chat_view.draft.chars().count();
                Vec::new()
            }
            Action::ChatHistoryDown => {
                let width = chat_draft_width(state);
                let caret = state.chat_view.caret;
                let (row, column) = draft_caret(&state.chat_view.draft, width, caret);
                // A draft of more than one row takes the caret down a row and leaves the text as it
                // is, so only the last row steps to the next sent line.
                if row + 1 < wrap_draft(&state.chat_view.draft, width).len() {
                    let below = draft_index_at(&state.chat_view.draft, width, row + 1, column);
                    state.chat_view.caret = below;
                    return Vec::new();
                }
                let Some(index) = state.chat_view.history_index else {
                    return Vec::new();
                };
                if index + 1 < state.chat_view.history.len() {
                    let next = index + 1;
                    state.chat_view.history_index = Some(next);
                    state.chat_view.draft = state.chat_view.history[next].clone();
                } else {
                    state.chat_view.history_index = None;
                    state.chat_view.draft = std::mem::take(&mut state.chat_view.saved_draft);
                }
                state.chat_view.caret = state.chat_view.draft.chars().count();
                Vec::new()
            }
            Action::ChatClear => {
                // A non-blank draft is kept as the newest line, so Up brings it back. Its chips are
                // kept as the pastes they stand for, as a send keeps them, so the recalled line
                // still holds the paste once its chip has left the store.
                let draft = expand_pastes(&state.chat_view.draft, &state.chat_view.pastes);
                if !draft.trim().is_empty() && state.chat_view.history.last() != Some(&draft) {
                    state.chat_view.history.push(draft);
                }
                state.chat_view.draft.clear();
                state.chat_view.caret = 0;
                state.chat_view.history_index = None;
                state.chat_view.saved_draft.clear();
                Vec::new()
            }
            Action::SendText => {
                let (text, removed) = draft_for_send(state);
                let Some(bot) = state.chat_view.bot.clone() else {
                    return Vec::new();
                };
                if text.is_empty() || state.chat_view.sending.is_some() {
                    return Vec::new();
                }
                take_sent_draft(state, &text);
                let conversation = state.chat_view.conversation.clone();
                start_chat_send(state, bot, conversation, text, removed)
            }
            Action::OpenFileList => {
                // The `@` is typed as text first, so closing the list keeps it in the draft.
                let at = state.chat_view.caret;
                let _ = on_chat_action(state, Action::TypeChar('@'));
                state.file_lists_opened += 1;
                let id = state.file_lists_opened;
                state.file_list = Some(FileList {
                    id,
                    at,
                    files: None,
                    selected: 0,
                });
                vec![Effect::ListFiles { id }]
            }
            Action::OpenEditor => {
                let Some(command) = state.editor.clone() else {
                    state.last_error = Some(StatusLine {
                        source: Source::Shell,
                        text: EDITOR_UNSET.to_string(),
                    });
                    return Vec::new();
                };
                let draft = expand_pastes(&state.chat_view.draft, &state.chat_view.pastes);
                vec![Effect::OpenEditor { command, draft }]
            }
            Action::QueueText => {
                // One line waits at a time, and it goes to the conversation it was typed in even
                // when the operator reads another one before the send returns.
                let (text, removed) = draft_for_send(state);
                let Some(bot) = state.chat_view.bot.clone() else {
                    return Vec::new();
                };
                if text.is_empty()
                    || state.chat_view.sending.is_none()
                    || state.chat_view.queued.is_some()
                {
                    return Vec::new();
                }
                take_sent_draft(state, &text);
                state.chat_view.queued = Some(ChatQueued {
                    bot,
                    conversation: state.chat_view.conversation.clone(),
                    text,
                    removed,
                });
                Vec::new()
            }
            Action::Close => {
                // The draft is kept, so a half-written message survives a look at another tab.
                state.chat_view.mode = ChatMode::Main;
                Vec::new()
            }
            _ => Vec::new(),
        },
        ChatMode::Picking => {
            let rows = picker_rows(state);
            match action {
                Action::MoveUp => {
                    let previous = match picker_position(state, &rows) {
                        Some(index) => index.saturating_sub(1),
                        None => 0,
                    };
                    picker_select(state, rows.get(previous));
                    Vec::new()
                }
                Action::MoveDown => {
                    let next = match picker_position(state, &rows) {
                        Some(index) => (index + 1).min(rows.len().saturating_sub(1)),
                        None => 0,
                    };
                    picker_select(state, rows.get(next));
                    Vec::new()
                }
                Action::ChatChoose => {
                    let highlighted =
                        picker_position(state, &rows).and_then(|index| rows.get(index).cloned());
                    let Some(highlighted) = highlighted else {
                        return Vec::new();
                    };
                    match highlighted {
                        PickerRow::Bot(bot) => {
                            // A bot row always lands on the bot's own conversation, so a name kept
                            // over that same bot is dropped with its transcript before the read.
                            if state.chat_view.bot.as_ref() == Some(&bot)
                                && state.chat_view.conversation.is_some()
                            {
                                state.chat_view.conversation = None;
                                clear_transcript(state);
                            }
                            choose_chat_bot(state, bot)
                        }
                        PickerRow::Conversation(bot, conversation) => {
                            // The bot's own read is replaced by the named conversation's read below.
                            let own_read = choose_chat_bot(state, bot);
                            if state.chat_view.conversation.as_ref() == Some(&conversation) {
                                return own_read;
                            }
                            state.chat_view.conversation = Some(conversation);
                            clear_transcript(state);
                            issue_chat_fetch(state).into_iter().collect()
                        }
                    }
                }
                Action::Close => {
                    // The bot chosen before is kept, so Esc leaves the picker without changing the conversation.
                    state.chat_view.mode = ChatMode::Main;
                    Vec::new()
                }
                _ => Vec::new(),
            }
        }
    }
}

/// The row filter of one tab, empty on Chat.
pub fn tab_filter(state: &State, tab: Tab) -> &str {
    match tab {
        Tab::Activity => &state.filters.activity,
        Tab::Inbox => &state.filters.inbox,
        Tab::Routines => &state.filters.routines,
        Tab::Chat => "",
    }
}

/// A copy whose three list payloads hold only the rows whose bot id contains their tab's filter, so
/// the panes and the list keys read one list.
pub fn filtered_view(state: &State) -> State {
    let filters = &state.filters;
    let mut shown = state.clone();
    // An empty filter is contained in every bot id, so it keeps every row.
    shown.activity.rows.retain_mut(|group| {
        group
            .rows
            .retain(|row| row.bot_id.contains(&filters.activity));
        !group.rows.is_empty()
    });
    shown
        .inbox
        .rows
        .retain(|item| item.bot_id.contains(&filters.inbox));
    shown
        .routines
        .rows
        .retain(|routine| routine.bot_id.0.contains(&filters.routines));
    shown
}

/// Keeps the selection when it survives a read, else falls to the nearest row.
pub fn reconcile_selection(state: &mut State, surface: Surface) {
    match surface {
        Surface::Status | Surface::Chat => return,
        Surface::Activity => {
            let keys = activity_keys(state);
            if keys.is_empty() {
                state.activity_view.selected = None;
                state.activity_view.anchor = 0;
                state.activity_view.scroll = 0;
            } else {
                let position = keys
                    .iter()
                    .position(|key| state.activity_view.selected.as_ref() == Some(key));
                match position {
                    Some(index) => state.activity_view.anchor = index,
                    None => {
                        let index = state.activity_view.anchor.min(keys.len() - 1);
                        state.activity_view.selected = Some(keys[index].clone());
                        state.activity_view.anchor = index;
                    }
                }
            }
        }
        Surface::Inbox => {
            let keys = inbox_keys(state);
            if keys.is_empty() {
                state.inbox_view.selected = None;
                state.inbox_view.anchor = 0;
                state.inbox_view.scroll = 0;
            } else {
                let position = keys
                    .iter()
                    .position(|key| state.inbox_view.selected.as_ref() == Some(key));
                match position {
                    Some(index) => state.inbox_view.anchor = index,
                    None => {
                        let index = state.inbox_view.anchor.min(keys.len() - 1);
                        state.inbox_view.selected = Some(keys[index].clone());
                        state.inbox_view.anchor = index;
                    }
                }
            }
        }
        Surface::Routines => {
            let keys = routine_keys(state);
            if keys.is_empty() {
                state.routines_view.selected = None;
                state.routines_view.anchor = 0;
                state.routines_view.scroll = 0;
            } else {
                let position = keys
                    .iter()
                    .position(|key| state.routines_view.selected.as_ref() == Some(key));
                match position {
                    Some(index) => state.routines_view.anchor = index,
                    None => {
                        let index = state.routines_view.anchor.min(keys.len() - 1);
                        state.routines_view.selected = Some(keys[index].clone());
                        state.routines_view.anchor = index;
                    }
                }
            }
        }
    }
    // A detail page with no row left under it closes for good, so a later selection on this tab
    // or another one never reopens a page the operator did not ask for there.
    if !selected_row(state) {
        state.detail = false;
    }
    clamp_scroll(state);
}

/// Moves each scroll so its selected row stays visible.
pub fn clamp_scroll(state: &mut State) {
    // Each list pane decides its own window from the one the state kept, so the number stored here
    // is the first line the pane draws and a later click or key reads the same window.
    let shown = filtered_view(state);
    let area = crate::layout::frame::body_rect(state);
    let look = plain_look();
    state.activity_view.scroll = match state.activity_view.selected {
        None => 0,
        Some(_) => crate::screens::activity::activity_window_start(&shown, &look, area),
    };
    state.inbox_view.scroll = match state.inbox_view.selected {
        None => 0,
        Some(_) => crate::screens::inbox::inbox_window_start(&shown, &look, area),
    };
    state.routines_view.scroll = match state.routines_view.selected {
        None => 0,
        Some(_) => crate::screens::routines::routines_window_start(&shown, &look, area),
    };
}

/// The look a list is laid out in to find where its rows stand. Where a row stands depends on the
/// state and the body's size alone, never on colour or glyphs, so any look reads it.
fn plain_look() -> crate::style::look::Look {
    crate::style::look::Look::new(
        &crate::style::sheet::SHEET,
        crate::style::look::Tier::C16,
        false,
        false,
    )
}

/// The selection key of one activity row, so the selection follows a run as it moves between groups.
pub fn activity_key(group: &ActivityGroup, row: &ActivityRow) -> ActivityKey {
    match &row.run_id {
        Some(run_id) => ActivityKey::Run {
            identity: row.identity.clone(),
            bot_id: row.bot_id.clone(),
            run_id: run_id.clone(),
        },
        None => ActivityKey::Slot {
            identity: row.identity.clone(),
            bot_id: row.bot_id.clone(),
            group: group.id.clone(),
            at: row.at.clone(),
        },
    }
}

/// The selection keys of the activity pane, in the order the pane draws its rows.
fn activity_keys(state: &State) -> Vec<ActivityKey> {
    let shown = filtered_view(state);
    let mut keys = Vec::new();
    for group in shown
        .activity
        .rows
        .iter()
        .filter(|group| !group.rows.is_empty())
    {
        for row in &group.rows {
            keys.push(activity_key(group, row));
        }
    }
    keys
}

/// The selection keys of the inbox pane, in the order the pane draws its rows.
fn inbox_keys(state: &State) -> Vec<ItemId> {
    let shown = filtered_view(state);
    shown
        .inbox
        .rows
        .iter()
        .map(|item| item.id.clone())
        .collect()
}

/// The selection keys of the routines pane, in the order the pane draws its rows.
fn routine_keys(state: &State) -> Vec<BotId> {
    let shown = filtered_view(state);
    shown
        .routines
        .rows
        .iter()
        .map(|routine| routine.bot_id.clone())
        .collect()
}

/// One row of the prompt's numbered list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListRow {
    /// Approve the decision once.
    Approve,
    /// Approve the decision and stop asking for its kind from its bot until the grant ends.
    Grant,
    /// The option at this index of the captured options.
    Choice(usize),
    /// Deny the item.
    Deny,
    /// Open the typed line.
    Type,
}

/// The prompt's rows in the order the list draws them.
pub fn list_rows(overlay: &Overlay) -> Vec<ListRow> {
    if overlay.options.is_empty() {
        // The grant row is offered only on a decision item that carries a grant, and never beside
        // a typed answer, because a typed line always sends once. An item the runtime raised
        // itself carries a kind, and no grant answers one. The fallback kind other covers every
        // question the word lists cannot place, so no grant names it.
        if overlay.item.kind.is_none()
            && overlay
                .item
                .grants
                .as_ref()
                .is_some_and(|grant| grant.kind != "other")
            && overlay.phase != Phase::Typing
        {
            return vec![
                ListRow::Approve,
                ListRow::Grant,
                ListRow::Deny,
                ListRow::Type,
            ];
        }
        return vec![ListRow::Approve, ListRow::Deny, ListRow::Type];
    }
    let mut rows: Vec<ListRow> = (0..overlay.options.len()).map(ListRow::Choice).collect();
    rows.push(ListRow::Deny);
    rows.push(ListRow::Type);
    rows
}

/// The text one row draws. The grant row names the end of the grant it would give, from the tick
/// time, in the zone the state reads, so the operator meets the hour their own clock will show.
pub fn row_label(
    overlay: &Overlay,
    row: ListRow,
    now: EpochMs,
    offset: fn(EpochMs) -> i64,
) -> String {
    match row {
        ListRow::Approve => "Approve once".to_string(),
        ListRow::Grant => {
            let kind = overlay
                .item
                .grants
                .as_ref()
                .map_or("", |grant| grant.kind.as_str());
            format!(
                "Approve and stop asking for {} from {} until {}",
                crate::text::printable(kind),
                crate::text::printable(&overlay.item.bot_id),
                crate::text::age::short_date(now, grant_expiry(now), offset)
            )
        }
        ListRow::Choice(index) => crate::text::printable(&overlay.options[index]),
        ListRow::Deny => "Deny".to_string(),
        ListRow::Type => "Type an answer\u{2026}".to_string(),
    }
}

/// The overlay's own actions, the answer flow.
pub fn on_overlay_action(state: &mut State, action: Action) -> Vec<Effect> {
    match action {
        Action::OpenItem => {
            if state.overlay.is_some() {
                return Vec::new();
            }
            let Some(selected) = state.inbox_view.selected.clone() else {
                return Vec::new();
            };
            let Some(item) = state
                .inbox
                .rows
                .iter()
                .find(|item| item.id == selected)
                .cloned()
            else {
                return Vec::new();
            };
            // The captured id decides the `Phase`, so a refresh that reorders rows cannot retarget the answer.
            let phase = if state.pending_answers.contains(&item.id) {
                Phase::Sending
            } else if item.state != ItemState::Open
                || state.answered.iter().any(|mark| mark.id == item.id)
            {
                Phase::Gone
            } else {
                Phase::Idle
            };
            state.overlay_view = OverlayView::default();
            state.overlay = Some(Overlay {
                item_id: item.id.clone(),
                options: item.options.clone(),
                item,
                phase,
                buffer: String::new(),
                caret: 0,
                rerun: None,
            });
            Vec::new()
        }
        Action::Close => {
            // The answer in flight still lands, so the pending list is left alone.
            state.overlay = None;
            state.overlay_view = OverlayView::default();
            Vec::new()
        }
        _ => {
            let Some(mut overlay) = state.overlay.take() else {
                return Vec::new();
            };
            let id = overlay.item_id.clone();
            let answerable = matches!(overlay.phase, Phase::Idle | Phase::Refused(_))
                && !state.pending_answers.contains(&id);
            // While the confirm line is open the list keys rest, so only Enter and Esc act.
            let listing = answerable && !state.overlay_view.confirm;
            let typing_before = overlay.phase == Phase::Typing;
            let mut answer: Option<(String, Scope)> = None;
            match action {
                Action::Deny if listing => answer = Some(("deny".to_string(), Scope::Deny)),
                Action::ApproveOnce if listing && overlay.options.is_empty() => {
                    // An approval given to a question the operator could not see is not an approval,
                    // so the key sends only while the view holds the last line of the ask.
                    if crate::layout::overlay::ask_shown(state, &overlay) {
                        answer = Some(("approve".to_string(), Scope::Once));
                    }
                }
                Action::Pick(k) if listing => {
                    if let Some(index) = usize::from(k).checked_sub(1) {
                        let layout = crate::layout::overlay::layout(state, &overlay);
                        if row_shown(&layout, index, state.overlay_view.top) {
                            if list_rows(&overlay).get(index) == Some(&ListRow::Grant) {
                                open_grant_confirm(state, &overlay, index);
                            } else {
                                answer = pick_row(&mut overlay, index);
                            }
                        } else if index < layout.rows.len() {
                            // A digit on a row out of view moves the cursor there and sends nothing.
                            state.overlay_view.cursor = Some(index);
                            reveal_row(state, &layout, index);
                        }
                    }
                }
                Action::PickRow if listing => {
                    if let Some(index) = state.overlay_view.cursor {
                        let layout = crate::layout::overlay::layout(state, &overlay);
                        if row_shown(&layout, index, state.overlay_view.top) {
                            if list_rows(&overlay).get(index) == Some(&ListRow::Grant) {
                                open_grant_confirm(state, &overlay, index);
                            } else {
                                answer = pick_row(&mut overlay, index);
                            }
                        } else {
                            // Enter on a row out of view pages toward it and sends nothing.
                            move_toward_shown(state, &layout, index);
                        }
                    }
                }
                Action::GrantConfirm if answerable && state.overlay_view.confirm => {
                    let layout = crate::layout::overlay::layout(state, &overlay);
                    if let Some(range) = layout.confirm {
                        if range_shown(&layout, range, state.overlay_view.top) {
                            state.overlay_view.confirm = false;
                            answer = Some(("approve".to_string(), Scope::Always(GRANT_HOURS)));
                        } else {
                            // Enter on a confirm line out of view pages toward it and sends nothing.
                            move_range_toward_shown(state, &layout, range);
                        }
                    }
                }
                Action::GrantBack if state.overlay_view.confirm => {
                    // Going back writes nothing and leaves the cursor on the row that opened the line.
                    state.overlay_view.confirm = false;
                    if let Some(index) = list_rows(&overlay)
                        .iter()
                        .position(|row| *row == ListRow::Grant)
                    {
                        state.overlay_view.cursor = Some(index);
                        let layout = crate::layout::overlay::layout(state, &overlay);
                        reveal_row(state, &layout, index);
                    }
                }
                Action::MoveDown if listing => {
                    let last = list_rows(&overlay).len().saturating_sub(1);
                    state.overlay_view.cursor = Some(match state.overlay_view.cursor {
                        None => 0,
                        Some(index) => (index + 1).min(last),
                    });
                    let layout = crate::layout::overlay::layout(state, &overlay);
                    if let Some(index) = state.overlay_view.cursor {
                        reveal_row(state, &layout, index);
                    }
                }
                Action::MoveUp if listing => {
                    let last = list_rows(&overlay).len().saturating_sub(1);
                    state.overlay_view.cursor = Some(match state.overlay_view.cursor {
                        None => last,
                        Some(index) => index.saturating_sub(1),
                    });
                    let layout = crate::layout::overlay::layout(state, &overlay);
                    if let Some(index) = state.overlay_view.cursor {
                        reveal_row(state, &layout, index);
                    }
                }
                Action::PageDown => {
                    let layout = crate::layout::overlay::layout(state, &overlay);
                    page_view(state, &layout, true);
                }
                Action::PageUp => {
                    let layout = crate::layout::overlay::layout(state, &overlay);
                    page_view(state, &layout, false);
                }
                Action::EnterText
                    if matches!(overlay.phase, Phase::Idle | Phase::Refused(_))
                        && !state.overlay_view.confirm =>
                {
                    // The buffer is kept, so a refused line comes back to be edited.
                    overlay.phase = Phase::Typing;
                }
                Action::TypeChar(c) if overlay.phase == Phase::Typing => {
                    // The character lands at the caret, so typing into the middle of a line keeps
                    // the tail that follows it.
                    let at = draft_byte(&overlay.buffer, overlay.caret);
                    overlay.buffer.insert(at, c);
                    overlay.caret += 1;
                }
                Action::DeleteChar if overlay.phase == Phase::Typing => {
                    // A caret at the start of the line has nothing before it, so the key leaves the
                    // line and the caret alone.
                    if overlay.caret > 0 {
                        let from = draft_byte(&overlay.buffer, overlay.caret - 1);
                        let to = draft_byte(&overlay.buffer, overlay.caret);
                        overlay.buffer.replace_range(from..to, "");
                        overlay.caret -= 1;
                    }
                }
                Action::CaretLeft if overlay.phase == Phase::Typing => {
                    overlay.caret = overlay.caret.saturating_sub(1);
                }
                Action::CaretRight if overlay.phase == Phase::Typing => {
                    let len = overlay.buffer.chars().count();
                    overlay.caret = overlay.caret.saturating_add(1).min(len);
                }
                Action::CaretHome if overlay.phase == Phase::Typing => overlay.caret = 0,
                Action::CaretEnd if overlay.phase == Phase::Typing => {
                    overlay.caret = overlay.buffer.chars().count();
                }
                Action::WordLeft
                | Action::WordRight
                | Action::DeleteWordBefore
                | Action::DeleteWordAfter
                | Action::DeleteToEnd
                | Action::PutBack
                    if overlay.phase == Phase::Typing =>
                {
                    let killed = &mut state.overlay_view.killed;
                    readline_edit(&mut overlay.buffer, &mut overlay.caret, killed, &action);
                }
                Action::SendText if overlay.phase == Phase::Typing => {
                    if !overlay.buffer.trim().is_empty() && !state.pending_answers.contains(&id) {
                        answer = Some((overlay.buffer.clone(), Scope::Once));
                    }
                }
                _ => {}
            }
            // The typed line is the last content line, so entering text mode brings it into view.
            if overlay.phase == Phase::Typing && !typing_before {
                let layout = crate::layout::overlay::layout(state, &overlay);
                state.overlay_view.top = state
                    .overlay_view
                    .top
                    .max(layout.lines.len().saturating_sub(layout.room));
            }
            let effects = match answer {
                Some((text, scope)) => {
                    overlay.phase = Phase::Sending;
                    state.pending_answers.push(id.clone());
                    vec![Effect::Answer { id, text, scope }]
                }
                None => Vec::new(),
            };
            state.overlay = Some(overlay);
            effects
        }
    }
}

/// Picks one row of the prompt's list: the answer it sends, or the typed line it opens.
fn pick_row(overlay: &mut Overlay, index: usize) -> Option<(String, Scope)> {
    let row = *list_rows(overlay).get(index)?;
    match row {
        ListRow::Approve => Some(("approve".to_string(), Scope::Once)),
        // The grant row opens its confirm line in the caller, so a pick here sends nothing.
        ListRow::Grant => None,
        ListRow::Choice(at) => overlay
            .options
            .get(at)
            .cloned()
            .map(|text| (text, Scope::Once)),
        ListRow::Deny => Some(("deny".to_string(), Scope::Deny)),
        ListRow::Type => {
            if matches!(overlay.phase, Phase::Idle | Phase::Refused(_)) {
                // The buffer is kept, so a refused line comes back to be edited.
                overlay.phase = Phase::Typing;
            }
            None
        }
    }
}

/// The last content line the prompt's view can start on and still fill itself.
fn max_top(layout: &ListLayout) -> usize {
    layout.lines.len().saturating_sub(layout.room)
}

/// Whether the whole of one list row is in the view.
///
/// A row taller than the view counts as shown once its last line is the view's last line.
fn row_shown(layout: &ListLayout, index: usize, top: usize) -> bool {
    layout
        .rows
        .get(index)
        .is_some_and(|&range| range_shown(layout, range, top))
}

/// Whether the whole of one line range is in the view.
///
/// A range taller than the view counts as shown once its last line is the view's last line.
fn range_shown(layout: &ListLayout, range: (usize, usize), top: usize) -> bool {
    let (start, end) = range;
    let top = top.min(max_top(layout));
    let room = layout.room;
    if end.saturating_sub(start) > room {
        end == top.saturating_add(room)
    } else {
        start >= top && end <= top.saturating_add(room)
    }
}

/// Moves the view the least it takes to show the whole of one list row.
fn reveal_row(state: &mut State, layout: &ListLayout, index: usize) {
    let Some(&(start, end)) = layout.rows.get(index) else {
        return;
    };
    let room = layout.room;
    let top = state.overlay_view.top.min(max_top(layout));
    let next = if end.saturating_sub(start) > room || start < top {
        start
    } else if end > top.saturating_add(room) {
        end.saturating_sub(room)
    } else {
        top
    };
    state.overlay_view.top = next.min(max_top(layout));
}

/// Opens the grant row's confirm line and moves the view the least it takes to show the row and
/// the whole line. Where both do not fit, the confirm line comes into view from its first line.
fn open_grant_confirm(state: &mut State, overlay: &Overlay, index: usize) {
    state.overlay_view.confirm = true;
    state.overlay_view.cursor = Some(index);
    let layout = crate::layout::overlay::layout(state, overlay);
    let (Some(&(row_start, _)), Some((start, end))) = (layout.rows.get(index), layout.confirm)
    else {
        return;
    };
    let room = layout.room;
    let top = state.overlay_view.top.min(max_top(&layout));
    let next = if end.saturating_sub(row_start) <= room {
        if row_start < top {
            row_start
        } else if end > top.saturating_add(room) {
            end.saturating_sub(room)
        } else {
            top
        }
    } else {
        start
    };
    state.overlay_view.top = next.min(max_top(&layout));
}

/// Moves the view toward the place where one list row is shown, by no more than a screen.
fn move_toward_shown(state: &mut State, layout: &ListLayout, index: usize) {
    if let Some(&range) = layout.rows.get(index) {
        move_range_toward_shown(state, layout, range);
    }
}

/// Moves the view toward the place where one line range is shown, by no more than a screen.
fn move_range_toward_shown(state: &mut State, layout: &ListLayout, range: (usize, usize)) {
    let (start, end) = range;
    let room = layout.room;
    let top = state.overlay_view.top.min(max_top(layout));
    let target = if end.saturating_sub(start) > room || start >= top {
        end.saturating_sub(room)
    } else {
        start
    };
    let next = if target > top {
        top.saturating_add(room).min(target)
    } else {
        top.saturating_sub(room).max(target)
    };
    state.overlay_view.top = next.min(max_top(layout));
}

/// Pages the view by one screen, and drops a cursor whose row the page left behind.
fn page_view(state: &mut State, layout: &ListLayout, down: bool) {
    let limit = max_top(layout);
    let top = state.overlay_view.top.min(limit);
    state.overlay_view.top = if down {
        top.saturating_add(layout.room).min(limit)
    } else {
        top.saturating_sub(layout.room)
    };
    let top = state.overlay_view.top;
    let end = top.saturating_add(layout.room);
    if let Some(index) = state.overlay_view.cursor {
        if let Some(&(start, stop)) = layout.rows.get(index) {
            if stop <= top || start >= end {
                state.overlay_view.cursor = None;
            }
        }
    }
}

/// Moves an open overlay to gone when its item is no longer listed.
pub fn reconcile_overlay(state: &mut State) {
    let Some(mut overlay) = state.overlay.take() else {
        return;
    };
    if matches!(
        overlay.phase,
        Phase::Idle | Phase::Typing | Phase::Refused(_)
    ) {
        let listed = state
            .inbox
            .rows
            .iter()
            .any(|item| item.id == overlay.item_id && item.state == ItemState::Open);
        if !listed {
            // The item is kept as it stood, because the gone panel draws it.
            overlay.phase = Phase::Gone;
            state.overlay_view.confirm = false;
        }
    }
    state.overlay = Some(overlay);
}

/// Moves a sending overlay on the reply it was waiting for.
pub fn overlay_on_answered(
    state: &mut State,
    id: &ItemId,
    outcome: &Result<AnswerOk, AnswerError>,
) {
    let Some(mut overlay) = state.overlay.take() else {
        return;
    };
    if &overlay.item_id != id || overlay.phase != Phase::Sending {
        state.overlay = Some(overlay);
        return;
    }
    match outcome {
        Ok(_) => {
            // A landed answer closes the overlay, so the row draws the outcome word instead.
            return;
        }
        Err(error) => {
            // The command outlives the phase, because a write that may have landed is worth
            // re-running even once the item it answered has left the list.
            overlay.rerun = error.rerun.clone();
            let gone_class = matches!(
                error.refusal.as_deref(),
                Some("item-unknown") | Some("item-expired") | Some("item-answered-differently")
            );
            if gone_class {
                overlay.phase = Phase::Gone;
            } else {
                let listed = state
                    .inbox
                    .rows
                    .iter()
                    .any(|item| item.id == overlay.item_id && item.state == ItemState::Open);
                overlay.phase = if listed {
                    Phase::Refused(error.line.clone())
                } else {
                    Phase::Gone
                };
            }
        }
    }
    state.overlay = Some(overlay);
}

/// Inserts a pasted text at the typed line's caret, and does nothing anywhere else.
fn overlay_on_paste(state: &mut State, text: &str) {
    let Some(overlay) = state.overlay.as_mut() else {
        return;
    };
    if overlay.phase != Phase::Typing {
        return;
    }
    // The paste lands where the caret is, and each line break becomes one space.
    let pasted: String = text
        .chars()
        .map(|c| match c {
            '\r' | '\n' => ' ',
            other => other,
        })
        .collect();
    let at = draft_byte(&overlay.buffer, overlay.caret);
    overlay.buffer.insert_str(at, &pasted);
    overlay.caret += pasted.chars().count();
}

/// Types the first line of a paste into the menu's filter, each character as a typed key would,
/// so keys that reach the loop together land there in order. The confirm line takes no paste,
/// so a run never confirms a verb.
fn palette_on_paste(state: &mut State, text: &str) {
    if state.overlay.is_some() {
        return;
    }
    let Some(palette) = state.palette.as_ref() else {
        return;
    };
    if palette.confirm.is_some() {
        return;
    }
    let first_line = text.split(['\r', '\n']).next().unwrap_or_default();
    for c in first_line.chars().filter(|c| !c.is_control()) {
        on_shell_action(state, Action::PaletteType(c));
    }
}

/// The status line a send draws when it removed hidden characters from the draft.
fn removed_notice(count: usize) -> String {
    if count == 1 {
        "Removed 1 hidden character before sending.".to_string()
    } else {
        format!("Removed {count} hidden characters before sending.")
    }
}

/// Whether a status line is the notice a send draws when it removed hidden characters.
///
/// The line carries no severity of its own, so the shape of the text is what marks it as a notice
/// rather than a failure.
pub fn is_notice(line: &StatusLine) -> bool {
    line.source == Source::ChatSend
        && line.text.starts_with("Removed ")
        && line.text.ends_with(" before sending.")
}

/// Ends the send in flight: a send that appended re-reads the transcript, a refused one puts its draft back.
///
/// The notice a send drew for the hidden characters it removed outlives that send's own reply, so
/// the count stays readable. The next send that removes nothing clears it.
pub fn on_chat_sent(
    state: &mut State,
    bot: BotId,
    text: String,
    outcome: Result<ChatOk, ChatError>,
) -> Vec<Effect> {
    // The count is read before the send in flight is cleared, so the reply of the send that drew
    // the notice does not clear it.
    let removed = match &state.chat_view.sending {
        Some(sending) => sending.removed,
        None => 0,
    };
    state.chat_view.sending = None;
    match outcome {
        Ok(ok) => {
            // A run that failed after the message was appended puts the line back, so the
            // notice's resend key sends it again, as a refused send's line is put back below.
            let note = if matches!(ok.code, 0 | 5) {
                None
            } else {
                let note = restore_queued_text(state);
                restore_failed_text(state, &bot, text);
                note
            };
            match ok.warning {
                Some(warning) => {
                    state.last_error = Some(StatusLine {
                        source: Source::ChatSend,
                        text: warning,
                    });
                }
                None => {
                    let kept =
                        removed > 0 && matches!(&state.last_error, Some(line) if is_notice(line));
                    if !kept
                        && matches!(&state.last_error, Some(line) if line.source == Source::ChatSend)
                    {
                        state.last_error = None;
                    }
                }
            }
            if let Some(note) = note {
                add_send_note(state, note);
            }
            let mut effects: Vec<Effect> = if state.chat_view.bot.as_ref() == Some(&bot) {
                issue_chat_fetch(state).into_iter().collect()
            } else {
                Vec::new()
            };
            // The line queued behind this send goes out now that the send has returned.
            if let Some(queued) = state.chat_view.queued.take() {
                effects.extend(start_chat_send(
                    state,
                    queued.bot,
                    queued.conversation,
                    queued.text,
                    queued.removed,
                ));
            }
            effects
        }
        Err(error) => {
            // Nothing was appended, so the text goes back to be edited and sent again, but only
            // into the conversation it was written for. A line queued behind it is not sent out
            // of order: it goes back too, after the failed one.
            let note = restore_queued_text(state);
            restore_failed_text(state, &bot, text);
            state.last_error = Some(StatusLine {
                source: Source::ChatSend,
                text: error.line,
            });
            if let Some(note) = note {
                add_send_note(state, note);
            }
            Vec::new()
        }
    }
}

/// The draft as a send carries it, with the count of hidden characters it removed.
///
/// The hidden characters leave the draft first, so the line that goes out and the line the
/// history keeps are the one the reader can see, and a chip carries the whole paste it stands for,
/// cleaned the same way. A removal draws its notice.
fn draft_for_send(state: &mut State) -> (String, usize) {
    let (cleaned, mut removed) = crate::text::strip_hidden(&state.chat_view.draft);
    state.chat_view.draft = cleaned;
    state.chat_view.caret = state.chat_view.draft.chars().count();
    let (full, hidden) = crate::text::strip_hidden(&expand_pastes(
        &state.chat_view.draft,
        &state.chat_view.pastes,
    ));
    removed += hidden;
    if removed > 0 {
        state.last_error = Some(StatusLine {
            source: Source::ChatSend,
            text: removed_notice(removed),
        });
    }
    (full.trim().to_string(), removed)
}

/// Empties the draft a line was sent or queued from and keeps the line as the newest history
/// line, once, so a retry does not fill the history.
fn take_sent_draft(state: &mut State, text: &str) {
    if state.chat_view.history.last().map(String::as_str) != Some(text) {
        state.chat_view.history.push(text.to_string());
    }
    state.chat_view.history_index = None;
    state.chat_view.saved_draft.clear();
    state.chat_view.draft.clear();
    state.chat_view.caret = 0;
}

/// Marks a send as out and gives the effect that runs it.
fn start_chat_send(
    state: &mut State,
    bot: BotId,
    conversation: Option<String>,
    text: String,
    removed: usize,
) -> Vec<Effect> {
    state.chat_view.sending = Some(ChatSending {
        bot: bot.clone(),
        text: text.clone(),
        removed,
        started_at: state.now,
    });
    match conversation {
        Some(conversation) => vec![Effect::ChatSendTo {
            bot,
            conversation,
            text,
        }],
        None => vec![Effect::ChatSend { bot, text }],
    }
}

/// The queued line the Chat pane draws above its composer: the one written for the conversation
/// on screen.
pub fn chat_queued_line(state: &State) -> Option<&ChatQueued> {
    state.chat_view.queued.as_ref().filter(|queued| {
        state.chat_view.bot.as_ref() == Some(&queued.bot)
            && state.chat_view.conversation == queued.conversation
    })
}

/// Puts a failed send's text back in front of the draft, so `Enter` sends it again, but only into
/// the conversation it was written for.
fn restore_failed_text(state: &mut State, bot: &BotId, text: String) {
    if state.chat_view.bot.as_ref() == Some(bot) {
        // The text goes in front of the draft, so an open file list's `@` index no longer
        // stands on its `@`.
        state.file_list = None;
        if state.chat_view.draft.trim().is_empty() {
            state.chat_view.draft = text;
        } else {
            state.chat_view.draft = format!("{text} {}", state.chat_view.draft);
        }
        state.chat_view.caret = state.chat_view.draft.chars().count();
    }
    state.chat_view.history_index = None;
}

/// The text typed after the file list's `@`, up to the caret.
pub fn file_list_filter(state: &State) -> String {
    let Some(list) = &state.file_list else {
        return String::new();
    };
    state
        .chat_view
        .draft
        .chars()
        .skip(list.at + 1)
        .take(state.chat_view.caret.saturating_sub(list.at + 1))
        .collect()
}

/// The listed files that hold the text typed after the `@`, case aside, in list order; empty
/// while the listing has not landed.
pub fn file_list_matches(state: &State) -> Vec<String> {
    let Some(files) = state
        .file_list
        .as_ref()
        .and_then(|list| list.files.as_ref())
    else {
        return Vec::new();
    };
    let needle = file_list_filter(state).to_lowercase();
    files
        .iter()
        .filter(|path| path.to_lowercase().contains(&needle))
        // The listing holds every path, so the cap falls on what the list shows.
        .take(crate::data::FILE_LIST_MAX)
        .cloned()
        .collect()
}

/// A key while the file list is open. A printable key and `Backspace` edit the text after the
/// `@` and narrow the list, and a space, or a `Backspace` that removes the `@`, closes it. The
/// arrows move the highlight, `Enter` replaces the `@` and its text with the highlighted path, or
/// with no match closes the list and keeps the text, and `Esc` closes it and keeps the text. The
/// exit, redraw and suspend keys pass through; every other key does nothing.
fn file_list_key(state: &mut State, key: Key) -> Option<Vec<Effect>> {
    let list = state.file_list.as_ref()?;
    let at = list.at;
    if file_list_passes(key) {
        return None;
    }
    match key {
        Key::Char(' ') => {
            state.file_list = None;
            return Some(on_chat_action(state, Action::TypeChar(' ')));
        }
        Key::Char(c) if !c.is_control() => {
            let effects = on_chat_action(state, Action::TypeChar(c));
            if let Some(list) = state.file_list.as_mut() {
                list.selected = 0;
            }
            return Some(effects);
        }
        Key::Backspace => {
            let effects = on_chat_action(state, Action::DeleteChar);
            if state.chat_view.caret <= at {
                state.file_list = None;
            } else if let Some(list) = state.file_list.as_mut() {
                list.selected = 0;
            }
            return Some(effects);
        }
        Key::Up => {
            if let Some(list) = state.file_list.as_mut() {
                list.selected = list.selected.saturating_sub(1);
            }
        }
        Key::Down => {
            let last = file_list_matches(state).len().saturating_sub(1);
            if let Some(list) = state.file_list.as_mut() {
                list.selected = (list.selected + 1).min(last);
            }
        }
        Key::Enter => {
            let matches = file_list_matches(state);
            let selected = state.file_list.as_ref().map_or(0, |list| list.selected);
            let caret = state.chat_view.caret;
            let draft: Vec<char> = state.chat_view.draft.chars().collect();
            // A path replaces only an `@` still standing where the list opened, before the caret.
            let anchored = caret > at && draft.get(at) == Some(&'@');
            if let Some(path) = matches.get(selected).filter(|_| anchored) {
                let mut text: String = draft[..at.min(draft.len())].iter().collect();
                text.push_str(path);
                let tail: String = draft[caret.min(draft.len())..].iter().collect();
                state.chat_view.caret = text.chars().count();
                text.push_str(&tail);
                state.chat_view.draft = text;
            }
            state.file_list = None;
        }
        Key::Esc => state.file_list = None,
        _ => {}
    }
    Some(Vec::new())
}

/// Whether `key` passes through an open file list to the table: only the exit, redraw and
/// suspend keys do, so the footer offers only those while the list is open.
pub fn file_list_passes(key: Key) -> bool {
    matches!(key, Key::Ctrl('d') | Key::Ctrl('l') | Key::Ctrl('z'))
}

/// The status line `Ctrl+G` draws when neither `VISUAL` nor `EDITOR` names an editor.
pub const EDITOR_UNSET: &str = "Ctrl+G: set VISUAL or EDITOR to edit the draft in an editor";

/// Puts what the editor left in the draft file back as the draft, or names on the status row why
/// the draft is unchanged.
///
/// The file is the whole draft, so a file the operator emptied empties the draft. The one line
/// feed an editor adds at the end of its last line is dropped, so the caret lands after the text.
/// The draft's chips were expanded into the file, so the pastes they stood for are dropped too,
/// and a selection made before the editor ran is cleared, because the frame under it is redrawn.
pub fn on_editor_done(state: &mut State, outcome: Result<String, String>) {
    state.selection = None;
    state.press = None;
    match outcome {
        Ok(text) => {
            let text = text.strip_suffix('\n').unwrap_or(&text);
            let text = text.strip_suffix('\r').unwrap_or(text);
            state.chat_view.draft = text.to_string();
            state.chat_view.pastes.clear();
            state.chat_view.caret = state.chat_view.draft.chars().count();
            state.chat_view.history_index = None;
            if matches!(&state.last_error, Some(line) if line.source == Source::Shell
                && line.text.starts_with("Ctrl+G"))
            {
                state.last_error = None;
            }
        }
        Err(reason) => {
            state.last_error = Some(StatusLine {
                source: Source::Shell,
                text: format!("Ctrl+G: {reason}; the draft is unchanged"),
            });
        }
    }
}

/// Puts the queued line back in front of the draft instead of sending it, as a failed send's text
/// is put back, so a failed first send never lets the line behind it go out of order.
///
/// The line belongs to its bot and conversation, so while the operator reads another one it goes
/// into no draft there, and the status note this returns names it instead.
fn restore_queued_text(state: &mut State) -> Option<String> {
    let queued = state.chat_view.queued.take()?;
    if state.chat_view.bot.as_ref() == Some(&queued.bot)
        && state.chat_view.conversation == queued.conversation
    {
        restore_failed_text(state, &queued.bot, queued.text);
        return None;
    }
    Some(format!("queued line to {} not sent", queued.bot.0))
}

/// Adds `note` to the send's status line, or makes it the line when the send drew none.
fn add_send_note(state: &mut State, note: String) {
    let text = match &state.last_error {
        Some(line) if line.source == Source::ChatSend => format!("{} · {note}", line.text),
        _ => note,
    };
    state.last_error = Some(StatusLine {
        source: Source::ChatSend,
        text,
    });
}

/// Reads the chosen bot's conversation list, once at a time.
pub fn list_conversations(state: &mut State) -> Vec<Effect> {
    let Some(bot) = state.chat_view.bot.clone() else {
        return Vec::new();
    };
    if state.chat_view.listing {
        return Vec::new();
    }
    state.chat_view.listing = true;
    vec![Effect::ListConversations { bot }]
}

/// Keeps a conversation list that still belongs to the chosen bot, and draws a failed read's line.
pub fn on_conversations_listed(
    state: &mut State,
    bot: BotId,
    outcome: Result<Read, ReadError>,
) -> Vec<Effect> {
    state.chat_view.listing = false;
    match outcome {
        Ok(Read {
            payload: Payload::Conversations(list),
            ..
        }) => {
            // A reply for the bot left behind would draw its conversations under another bot's name.
            if state.chat_view.bot.as_ref() == Some(&bot) {
                state.chat_view.conversations = list;
                state.chat_view.conversations_for = Some(bot);
            }
        }
        Ok(_) => {}
        Err(error) => {
            state.last_error = Some(StatusLine {
                source: Source::Read(Surface::Chat),
                text: error.line,
            });
        }
    }
    Vec::new()
}

/// The most lines a paste may hold and still land in the draft as its text rather than a chip.
const PASTE_CHIP_LINES: usize = 10;

/// The draft with every chip it still holds replaced by the paste it stands for.
fn expand_pastes(draft: &str, pastes: &[(String, String)]) -> String {
    // A put back can hold one chip twice, and each copy sends the paste. The chips are found in
    // the draft alone and filled in one pass, so a paste whose own text quotes another chip's
    // label reaches the bot as it was pasted.
    let mut found: Vec<(usize, usize, &str)> = pastes
        .iter()
        .flat_map(|(chip, text)| {
            draft
                .match_indices(chip.as_str())
                .map(|(at, _)| (at, at + chip.len(), text.as_str()))
        })
        .collect();
    found.sort_unstable_by_key(|(at, _, _)| *at);
    let mut full = String::with_capacity(draft.len());
    let mut from = 0;
    for (at, end, text) in found {
        if at < from {
            continue;
        }
        full.push_str(&draft[from..at]);
        full.push_str(text);
        from = end;
    }
    full.push_str(&draft[from..]);
    full
}

/// The character spans of every chip the draft holds, in the order they stand.
fn chip_spans(draft: &str, pastes: &[(String, String)]) -> Vec<(usize, usize)> {
    let mut spans: Vec<(usize, usize)> = pastes
        .iter()
        .flat_map(|(chip, _)| {
            draft.match_indices(chip.as_str()).map(|(at, _)| {
                let start = draft[..at].chars().count();
                (start, start + chip.chars().count())
            })
        })
        .collect();
    spans.sort_unstable();
    spans
}

/// Keeps every chip of the draft whole after one typed action, and keeps the paste store to the
/// chips the pane still holds.
///
/// A delete whose range cuts into a chip takes the whole chip, and the word and line deletes keep
/// it for the put back. A caret left inside a chip moves to the edge the key was heading for, so
/// typed text never lands in one. A paste leaves the store only once no draft, stash, saved draft
/// or put back text holds its chip, so a chip that comes back still sends in full.
fn keep_chips_whole(view: &mut ChatView, before: &str, action: Action) {
    let old: Vec<char> = before.chars().collect();
    let new_len = view.draft.chars().count();
    let delete = matches!(
        action,
        Action::DeleteChar
            | Action::DeleteWordBefore
            | Action::DeleteWordAfter
            | Action::DeleteToEnd
    );
    if delete && new_len < old.len() {
        let from = view.caret.min(new_len);
        let to = from + old.len() - new_len;
        let cut: String = old[..from].iter().chain(&old[to..]).collect();
        if cut == view.draft {
            let (mut start, mut end) = (from, to);
            for (chip_start, chip_end) in chip_spans(before, &view.pastes) {
                if chip_start < end && chip_end > start {
                    start = start.min(chip_start);
                    end = end.max(chip_end);
                }
            }
            if (start, end) != (from, to) {
                view.draft = old[..start].iter().chain(&old[end..]).collect();
                view.caret = start;
                if matches!(action, Action::DeleteWordBefore | Action::DeleteToEnd) {
                    view.killed = old[start..end].iter().collect();
                }
            }
        }
    }
    let caret = view.caret;
    if let Some((start, end)) = chip_spans(&view.draft, &view.pastes)
        .into_iter()
        .find(|(start, end)| *start < caret && caret < *end)
    {
        view.caret = match action {
            Action::CaretLeft | Action::WordLeft => start,
            Action::CaretRight | Action::WordRight => end,
            _ if caret - start <= end - caret => start,
            _ => end,
        };
    }
    let held = [&view.draft, &view.stash, &view.saved_draft, &view.killed];
    view.pastes
        .retain(|(chip, _)| held.iter().any(|text| text.contains(chip.as_str())));
}

/// Inserts a pasted text into the chat draft at the caret while typing, keeping its line feeds. A
/// carriage return and line feed pair or a lone carriage return each reads as one line feed. A
/// paste of more than ten lines lands as one chip naming its line count, which the send replaces
/// with the whole paste. A paste never sends.
fn chat_on_paste(state: &mut State, text: &str) {
    if state.active_tab != Tab::Chat || state.overlay.is_some() || state.palette.is_some() {
        return;
    }
    if state.chat_view.mode != ChatMode::Typing {
        return;
    }
    // A terminal sends a pasted line break as a carriage return and line feed pair or as a lone
    // carriage return, so the pair is read first and both forms land as one feed. A paste that
    // lands where the caret is keeps every other character as it came.
    let pasted = text.replace("\r\n", "\n").replace('\r', "\n");
    // A paste of more than ten lines would fill the composer, so the draft holds a chip naming its
    // line count and the send puts the whole paste back in its place.
    let lines = pasted.lines().count();
    let pasted = if lines > PASTE_CHIP_LINES {
        let base = format!("[pasted {lines} lines]");
        let mut chip = base.clone();
        let mut n = 1;
        while state.chat_view.pastes.iter().any(|(held, _)| *held == chip) {
            n += 1;
            chip = format!("[pasted {lines} lines #{n}]");
        }
        state.chat_view.pastes.push((chip.clone(), pasted));
        chip
    } else {
        pasted
    };
    let mut at = draft_byte(&state.chat_view.draft, state.chat_view.caret);
    for c in pasted.chars() {
        state.chat_view.draft.insert(at, c);
        at += c.len_utf8();
        state.chat_view.caret += 1;
    }
    state.chat_view.history_index = None;
}

/// The columns the transcript and the composer draw in. Beside the bots sidebar they take the
/// pane's own width, because the column of air in front of the pane is margin enough. Below that
/// width they take the terminal less the one column of margin the chat keeps at each side.
pub fn chat_width(state: &State) -> usize {
    // The sidebar takes the frame's left columns, so the transcript is cut to the pane the frame
    // splits off rather than to the terminal, which would measure a line wider than it draws.
    if state.sidebar() {
        return usize::from(crate::layout::frame::body_rect(state).width);
    }
    usize::from(state.size.cols).saturating_sub(2)
}

/// Whether the chat composer draws its two rules: a body of eight rows or more with a bot chosen.
///
/// The composer draws in every state a chosen bot's read can leave the pane in, loading and failed
/// included, so a key that types always types into a row the screen shows.
pub fn chat_composer_framed(state: &State) -> bool {
    state.body_rows() >= COMPOSER_FRAMED_ROWS
        && state.chat_view.bot.is_some()
        && state.chat_view.mode != ChatMode::Picking
}

/// The refusals of a chat read that no typed line can fix, so the composer draws held.
const HELD_REASONS: &[&str] = &["bot-unknown", "identity-unknown"];

/// The reason and the detail of a refusal the runtime printed as one JSON object under `--json`,
/// read from the line the read failed with.
pub fn refusal_of(line: &str) -> Option<(String, String)> {
    let at = line.find('{')?;
    let value: serde_json::Value = serde_json::from_str(line[at..].trim()).ok()?;
    let reason = value.get("reason")?.as_str()?.to_string();
    let detail = value
        .get("detail")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    Some((reason, detail))
}

/// What a refusal says to the operator: one sentence, and the next step when the reason has one.
///
/// A reason with no sentence of its own reads as the reason and its detail, never as the object
/// the runtime printed.
pub fn refusal_words(reason: &str, detail: &str) -> (String, Option<&'static str>) {
    match reason {
        "bot-unknown" if !detail.is_empty() => (
            format!("{detail} is not a bot in this repository."),
            Some("Press b to choose another bot, or run /bots:create."),
        ),
        _ if detail.is_empty() => (reason.to_string(), None),
        _ => (format!("{reason}: {detail}"), None),
    }
}

/// The line the status row draws for a failed read: a refusal as its sentence, any other failure
/// as the line it came with.
pub fn read_failure_text(line: &str) -> String {
    match line.lines().next().and_then(refusal_of) {
        Some((reason, detail)) => refusal_words(&reason, &detail).0,
        None => line.to_string(),
    }
}

/// The words a held composer shows in place of a draft, while the chosen bot's last read was a
/// refusal no typed line can fix.
pub fn chat_held(state: &State) -> Option<String> {
    let line = state.chat.error.as_deref()?.lines().next()?;
    let (reason, detail) = refusal_of(line)?;
    if !HELD_REASONS.contains(&reason.as_str()) {
        return None;
    }
    Some(if detail.is_empty() {
        reason
    } else {
        format!("{reason}: {detail}")
    })
}

/// Whether the chat pane draws its caption above the transcript.
///
/// The caption and the composer's rules arrive together, so the two rows the caption and its blank
/// row take are spent only on a body tall enough to frame the composer under them. A shorter body
/// gives them to the transcript, because a reply the reader can see is worth more than the count of
/// the replies it cannot.
pub fn chat_captioned(state: &State) -> bool {
    state.body_rows() >= COMPOSER_FRAMED_ROWS
}

/// The open Inbox item the chat's bot waits on, which the chat pane folds above its composer.
///
/// The row costs no read, because it comes from the inbox read the app already makes on every tab.
/// It stays away where the status row already carries the notice, which is under the width the bots
/// sidebar draws at. It stays away too where the body cannot hold the whole sentence, so one ask is
/// never said twice and never arrives cut in half.
pub fn chat_ask_item(state: &State) -> Option<&InboxItem> {
    if !chat_composer_framed(state) || !state.sidebar() || state.body_rows() < CHAT_ASK_ROWS {
        return None;
    }
    let bot = state.chat_view.bot.as_ref()?;
    state
        .inbox
        .rows
        .iter()
        .find(|item| item.state == ItemState::Open && item.bot_id == bot.0)
}

/// The rows above the transcript's window: the caption with the blank row under it, then the row
/// the folded ask takes.
fn chat_head_rows(state: &State) -> usize {
    let caption = if chat_captioned(state) { 2 } else { 0 };
    caption
        + usize::from(chat_ask_item(state).is_some())
        + usize::from(chat_notice(state).is_some())
        + usize::from(chat_held_step(state).is_some())
        + usize::from(chat_search_line(state).is_some())
        + usize::from(chat_queued_line(state).is_some())
        + chat_file_list_rows(state)
}

/// The most file rows the open file list draws: five on a body of 14 rows or more, two below.
pub fn file_list_window(state: &State) -> usize {
    if state.body_rows() >= 14 {
        5
    } else {
        2
    }
}

/// The rows the open file list takes above the composer: its file rows, or the one row that says
/// it is listing or found no file, and its key row. None while it is closed or off the Chat tab.
pub fn chat_file_list_rows(state: &State) -> usize {
    if state.file_list.is_none() || state.active_tab != Tab::Chat {
        return 0;
    }
    let files = file_list_matches(state).len().min(file_list_window(state));
    files.max(1) + 1
}

/// The next step a held composer's refusal gives, while the composer is held.
pub fn chat_held_step_words(state: &State) -> Option<&'static str> {
    chat_held(state)?;
    let line = state.chat.error.as_deref()?.lines().next()?;
    let (reason, detail) = refusal_of(line)?;
    refusal_words(&reason, &detail).1
}

/// The row under the notice that gives a held composer's next step once the transcript holds
/// turns, where no welcome block is left to give it.
pub fn chat_held_step(state: &State) -> Option<&'static str> {
    chat_notice(state)?;
    if state.chat.rows.messages.is_empty() {
        return None;
    }
    chat_held_step_words(state)
}

/// The key a chat notice names: a refused send's draft is back to send again, and a failed read
/// is read again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKey {
    /// `Enter` sends the draft the refused send put back.
    Resend,
    /// The refresh key reads the conversation again.
    Retry,
}

/// The chat failure the Chat pane draws on its notice row, directly above the composer's top rule,
/// with the key that acts on it. The status row keeps every screen-wide notice. Absent where the
/// composer draws no rules, as on a short body, where the status row carries the failure instead.
pub fn chat_notice(state: &State) -> Option<(&StatusLine, Option<NoticeKey>)> {
    if state.active_tab != Tab::Chat || !chat_composer_framed(state) {
        return None;
    }
    let line = state.last_error.as_ref()?;
    match line.source {
        Source::ChatSend if is_notice(line) => Some((line, None)),
        // A focused composer offers the resend key only while its draft holds a line for `Enter`
        // to send. At rest the key focuses the composer, which is still a step the reader can take.
        Source::ChatSend
            if state.chat_view.mode == ChatMode::Typing
                && state.chat_view.draft.trim().is_empty() =>
        {
            Some((line, None))
        }
        Source::ChatSend => Some((line, Some(NoticeKey::Resend))),
        Source::Read(Surface::Chat) => Some((line, Some(NoticeKey::Retry))),
        _ => None,
    }
}

/// The label of a notice's key in the mode the chat is in: a typed line sends with `Enter` and
/// reaches the refresh key only after `Esc`.
pub fn notice_key_label(state: &State, key: NoticeKey) -> &'static str {
    let typing = state.chat_view.mode == ChatMode::Typing;
    match (key, typing) {
        (NoticeKey::Resend, true) => "Enter send again",
        (NoticeKey::Resend, false) => "Enter type",
        (NoticeKey::Retry, true) => "Esc r retry",
        (NoticeKey::Retry, false) => "r retry",
    }
}

/// The rows the composer takes with a one-row draft: its two rules and the line between them, or
/// its one bare row under the height the rules need.
fn chat_composer_rows(state: &State) -> usize {
    if chat_composer_framed(state) {
        3
    } else {
        1
    }
}

/// The rows the transcript draws in: the body less the caption, the composer as it draws and the
/// folded ask.
pub fn chat_transcript_rows(state: &State) -> usize {
    let composer = if chat_composer_framed(state) {
        chat_draft_drawn_rows(state) + 2
    } else {
        1
    };
    state
        .body_rows()
        .saturating_sub(chat_head_rows(state) + composer)
}

/// The transcript window's rows: the transcript's rows less the blank row above the composer and
/// one row less again for each draft row the composer draws past its first.
pub fn chat_window_rows(state: &State) -> usize {
    chat_window_rows_one_row(state)
        .saturating_sub(chat_draft_drawn_rows(state).saturating_sub(1))
        .max(1)
}

/// The transcript window's rows with a one-row composer, which is what the draft rows come out of.
///
/// One blank row sets the transcript off from the composer's rule and the ask above it, and is kept
/// while the body can spare it, so a body of two rows gives both to the newest lines.
fn chat_window_rows_one_row(state: &State) -> usize {
    let room = state
        .body_rows()
        .saturating_sub(chat_head_rows(state) + chat_composer_rows(state));
    let rows = if room > 2 { room - 1 } else { room };
    rows.max(1)
}

/// The columns one draft row holds: the composer width less the two the prompt takes.
pub fn chat_draft_width(state: &State) -> usize {
    chat_width(state).saturating_sub(2).max(1)
}

/// The draft's rows at the composer width, top first.
pub fn chat_draft_rows(state: &State) -> Vec<String> {
    wrap_draft(&state.chat_view.draft, chat_draft_width(state))
}

/// The draft rows the composer draws: at most five, and only while the transcript keeps three rows.
pub fn chat_draft_drawn_rows(state: &State) -> usize {
    if !chat_composer_framed(state) {
        return 1;
    }
    let room = 1 + chat_window_rows_one_row(state).saturating_sub(3);
    chat_draft_rows(state)
        .len()
        .min(COMPOSER_MAX_ROWS)
        .min(room)
        .max(1)
}

/// Wraps a draft at a display width, breaking at each line feed and at the last space that fits.
///
/// A space at a break is dropped, so no row starts with one. A word wider than the width is broken
/// hard at the column, and a wide cell is never split across two rows.
pub fn wrap_draft(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut rows = Vec::new();
    let last = text.split('\n').count() - 1;
    for (number, piece) in text.split('\n').enumerate() {
        let piece = piece.strip_suffix('\r').unwrap_or(piece);
        let mut row = String::new();
        let mut used = 0usize;
        let mut space: Option<usize> = None;
        for c in piece.chars() {
            let step = UnicodeWidthChar::width(c).unwrap_or(0);
            if used.saturating_add(step) > width && !row.is_empty() {
                match space {
                    Some(at) => {
                        let rest = row[at + 1..].to_string();
                        row.truncate(at);
                        rows.push(std::mem::take(&mut row));
                        row = rest;
                    }
                    None => rows.push(std::mem::take(&mut row)),
                }
                used = UnicodeWidthStr::width(row.as_str());
                space = row.rfind(' ');
            }
            if c == ' ' && row.is_empty() {
                continue;
            }
            row.push(c);
            used = used.saturating_add(step);
            if c == ' ' {
                space = Some(row.len() - 1);
            }
        }
        // A full last row gets an empty row after it, as `draft_rows` gives the caret one.
        let full = used >= width && number == last;
        rows.push(row);
        if full {
            rows.push(String::new());
        }
    }
    rows
}

/// The byte offset of the character at this index of the draft, or its length past the last one.
fn draft_byte(draft: &str, index: usize) -> usize {
    draft
        .char_indices()
        .nth(index)
        .map_or(draft.len(), |(at, _)| at)
}

/// Applies one readline edit to a typed line and its caret, and reports whether the text changed.
///
/// A word is a run of letters and digits for the word moves and the next-word delete, and a run of
/// anything but white space for the word delete before the caret, as a shell reads them. The word
/// delete before the caret and the delete to the line end keep what they removed in `killed`, so
/// the put back can insert it again. A delete that removed nothing leaves the kept text alone.
fn readline_edit(
    text: &mut String,
    caret: &mut usize,
    killed: &mut String,
    action: &Action,
) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let at = (*caret).min(chars.len());
    let word = |c: char| c.is_alphanumeric();
    let mut back = at;
    let mut ahead = at;
    match action {
        Action::WordLeft | Action::DeleteWordBefore => {
            let inside: &dyn Fn(char) -> bool = if matches!(action, Action::WordLeft) {
                &word
            } else {
                &|c: char| !c.is_whitespace()
            };
            while back > 0 && !inside(chars[back - 1]) {
                back -= 1;
            }
            while back > 0 && inside(chars[back - 1]) {
                back -= 1;
            }
        }
        Action::WordRight | Action::DeleteWordAfter => {
            while ahead < chars.len() && !word(chars[ahead]) {
                ahead += 1;
            }
            while ahead < chars.len() && word(chars[ahead]) {
                ahead += 1;
            }
        }
        Action::DeleteToEnd => ahead = line_end(text, at),
        Action::PutBack => {
            if killed.is_empty() {
                return false;
            }
            text.insert_str(draft_byte(text, at), killed);
            *caret = at + killed.chars().count();
            return true;
        }
        _ => return false,
    }
    match action {
        Action::WordLeft => *caret = back,
        Action::WordRight => *caret = ahead,
        _ => {
            if back == ahead {
                return false;
            }
            let (from, to) = (draft_byte(text, back), draft_byte(text, ahead));
            let removed: String = text[from..to].to_string();
            text.replace_range(from..to, "");
            if !matches!(action, Action::DeleteWordAfter) {
                *killed = removed;
            }
            *caret = back;
            return true;
        }
    }
    false
}

/// The index just after the nearest line feed before this caret, or 0 when its line is the first.
fn line_start(draft: &str, caret: usize) -> usize {
    let mut start = 0;
    for (at, c) in draft.chars().take(caret).enumerate() {
        if c == '\n' {
            start = at + 1;
        }
    }
    start
}

/// The index of the nearest line feed at or after this caret, or the draft's length when its line
/// is the last.
fn line_end(draft: &str, caret: usize) -> usize {
    let mut end = draft.chars().count();
    for (at, c) in draft.chars().enumerate().skip(caret) {
        if c == '\n' {
            end = at;
            break;
        }
    }
    end
}

/// The row and the column a caret index sits at in the wrapped draft, measured as `wrap_draft`
/// breaks the text.
///
/// The caret's row is the last row that starts at or before it, and its column is the width of
/// that row's kept characters below the caret, so the composer can draw the cell the caret holds.
pub fn draft_caret(text: &str, width: usize, caret: usize) -> (usize, usize) {
    let rows = draft_rows(text, width);
    let row = rows.iter().rposition(|row| row.start <= caret).unwrap_or(0);
    let column = rows[row]
        .kept
        .iter()
        .filter(|(index, _)| *index < caret)
        .map(|(_, c)| UnicodeWidthChar::width(*c).unwrap_or(0))
        .sum::<usize>();
    // Only the last line has an empty row after a full row, so a caret at the end of an earlier
    // full line stands on that line's last cell, as a terminal's pending wrap shows it.
    (row, column.min(width.max(1) - 1))
}

/// The caret index on one row of the wrapped draft at a display column, or the row's end when the
/// row is shorter.
///
/// The row is walked as `draft_caret` walks it, so the index is the first kept character whose own
/// column is at or past the given one, and a column past the row's last character gives the index
/// just after it. An empty row gives its start index.
pub fn draft_index_at(text: &str, width: usize, row: usize, column: usize) -> usize {
    let rows = draft_rows(text, width);
    let Some(row) = rows.get(row) else {
        return text.chars().count();
    };
    let mut used = 0usize;
    for (index, c) in &row.kept {
        if used >= column {
            return *index;
        }
        used = used.saturating_add(UnicodeWidthChar::width(*c).unwrap_or(0));
    }
    row.kept.last().map_or(row.start, |(index, _)| index + 1)
}

/// The draft's rows with the index of every character kept, breaking exactly as `wrap_draft` does.
fn draft_rows(text: &str, width: usize) -> Vec<DraftRow> {
    let width = width.max(1);
    let mut rows: Vec<DraftRow> = Vec::new();
    let mut line = 0usize;
    let last = text.split('\n').count() - 1;
    for (number, piece) in text.split('\n').enumerate() {
        // A trailing carriage return belongs to a stored line ending rather than to the draft, so
        // it is dropped.
        let piece = piece.strip_suffix('\r').unwrap_or(piece);
        let mut row: Vec<(usize, char)> = Vec::new();
        // An empty row names the index its line begins at, and its first kept character replaces it.
        let mut start = line;
        let mut used = 0usize;
        let mut space: Option<usize> = None;
        for (offset, c) in piece.chars().enumerate() {
            let index = line + offset;
            let step = UnicodeWidthChar::width(c).unwrap_or(0);
            if used.saturating_add(step) > width && !row.is_empty() {
                match space {
                    Some(at) => {
                        let rest = row.split_off(at + 1);
                        row.truncate(at);
                        rows.push(DraftRow {
                            start,
                            kept: std::mem::take(&mut row),
                        });
                        row = rest;
                    }
                    None => rows.push(DraftRow {
                        start,
                        kept: std::mem::take(&mut row),
                    }),
                }
                // The row that the break leaves begins at its first kept character, or at the
                // start of the line when it keeps none.
                start = row.first().map_or(line, |(at, _)| *at);
                let row_text: String = row.iter().map(|(_, ch)| *ch).collect();
                used = UnicodeWidthStr::width(row_text.as_str());
                space = row.iter().rposition(|(_, ch)| *ch == ' ');
            }
            if c == ' ' && row.is_empty() {
                continue;
            }
            if row.is_empty() {
                start = index;
            }
            row.push((index, c));
            used = used.saturating_add(step);
            if c == ' ' {
                space = Some(row.len() - 1);
            }
        }
        let full = used >= width && number == last;
        rows.push(DraftRow { start, kept: row });
        // The last row the width fills leaves the caret after it no cell, so the caret wraps to an
        // empty row that starts where the line ends. An earlier full line already has the next
        // line's row after it, where its line-ending caret stands.
        if full {
            rows.push(DraftRow {
                start: line + piece.chars().count(),
                kept: Vec::new(),
            });
        }
        line += piece.chars().count() + 1;
    }
    rows
}

/// The widest the transcript's text column grows, so a line stays readable on a wide terminal.
const CHAT_TEXT_MAX: usize = 100;

/// A message's text as the lines its turn draws: split on each line feed, made printable and
/// wrapped to the text column, with the indent each line came with kept inside that column.
///
/// The column leaves two cells for the turn's mark and never grows past its own widest measure,
/// so a reply reads as one column on a terminal of any width.
pub fn chat_text_lines(text: &str, width: usize) -> Vec<String> {
    chat_text_rows(text, width)
        .into_iter()
        .map(|(line, _)| line)
        .collect()
}

/// The lines `chat_text_lines` gives, each with how it joins the line above it.
fn chat_text_rows(text: &str, width: usize) -> Vec<(String, crate::text::markdown::Join)> {
    let budget = chat_text_budget(width);
    let mut lines = Vec::new();
    for piece in text.split('\n') {
        let piece = piece.strip_suffix('\r').unwrap_or(piece);
        lines.extend(wrap_joined(&crate::text::printable(piece), budget));
    }
    lines
}

/// The cells a turn's text takes at a pane width: two fewer for the turn's mark, never past the
/// column's widest measure.
fn chat_text_budget(width: usize) -> usize {
    width.saturating_sub(2).clamp(1, CHAT_TEXT_MAX)
}

/// The text lines one turn draws at a pane width.
///
/// A reply's markdown renders as structure, so its markers take no cell and its wrap counts only
/// what draws. The operator's own turn keeps its text as typed.
pub fn chat_turn_lines(state: &State, index: usize, width: usize) -> Vec<TextLine> {
    let Some(message) = state.chat.rows.messages.get(index) else {
        return Vec::new();
    };
    if matches!(message.role, Role::Human) {
        return chat_text_rows(&message.text, width)
            .into_iter()
            .enumerate()
            .map(|(at, (line, join))| TextLine {
                index,
                line,
                first: at == 0,
                md: None,
                join,
            })
            .collect();
    }
    crate::text::markdown::render(&message.text, chat_text_budget(width))
        .into_iter()
        .enumerate()
        .map(|(at, md)| TextLine {
            index,
            line: md.text(),
            first: at == 0,
            join: md.join,
            md: Some(md),
        })
        .collect()
}

/// Wraps one line at a display width, breaking at the last space that fits and never splitting a wide cell.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    wrap_joined(text, width)
        .into_iter()
        .map(|(line, _)| line)
        .collect()
}

/// The lines `wrap` gives, each with how it joins the line above it.
fn wrap_joined(text: &str, width: usize) -> Vec<(String, crate::text::markdown::Join)> {
    use crate::text::markdown::Join;
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut used = 0;
    let mut join = Join::Line;
    for c in text.chars() {
        let step = UnicodeWidthChar::width(c).unwrap_or(0);
        if used + step > width && !line.is_empty() {
            match line.rfind(' ') {
                Some(at) => {
                    // The space is dropped and the rest of the line carries over to the next one.
                    let rest = line[at + 1..].to_string();
                    line.truncate(at);
                    lines.push((std::mem::take(&mut line), join));
                    join = Join::Space;
                    line = rest;
                    used = UnicodeWidthStr::width(line.as_str());
                }
                None => {
                    lines.push((std::mem::take(&mut line), join));
                    join = Join::Cut;
                    used = 0;
                }
            }
        }
        line.push(c);
        used += step;
    }
    lines.push((line, join));
    lines
}

/// How long a send has been out, in whole seconds, as the chat title and the working line draw it.
///
/// A negative span counts as no time at all, so a clock that steps back never draws a negative
/// label. From a minute on the seconds are two digits, so the label keeps one width per minute.
pub fn elapsed_label(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    if s < 60 {
        format!("{s}s")
    } else {
        format!("{}m {:02}s", s / 60, s % 60)
    }
}

/// Every display line of the transcript in file order, with the working line and the stale note after it.
///
/// A turn is its text lines and the facts line under them, and one blank line stands between two
/// turns, so a reply never sits against the message above it.
pub fn chat_lines(state: &State, width: usize) -> Vec<ChatLine> {
    let mut lines = Vec::new();
    for index in 0..state.chat.rows.messages.len() {
        if index > 0 {
            lines.push(ChatLine::Blank);
        }
        lines.extend(
            chat_turn_lines(state, index, width)
                .into_iter()
                .map(ChatLine::Text),
        );
        lines.push(ChatLine::Meta(index));
    }
    if state.chat_view.sending_to_chosen().is_some() {
        if !lines.is_empty() {
            lines.push(ChatLine::Blank);
        }
        lines.push(ChatLine::Working);
    }
    if state.chat.pane_state() == PaneState::Stale {
        if !lines.is_empty() {
            lines.push(ChatLine::Blank);
        }
        lines.push(ChatLine::StaleNote);
    }
    lines
}

/// The rows the marker for the messages below the window takes. A window of four rows or more
/// gives it its own row and the blank above it, except a five-row window, which gives it the
/// marker alone. A three-row window gives it the marker alone too. A shorter window gives it
/// nothing, so its rows stay with the messages. The rows left for messages are therefore never
/// exactly three, which is too few to hold the earlier marker, a blank and one message line.
fn chat_marker_rows(rows: usize) -> usize {
    match rows {
        0..=2 => 0,
        3 | 5 => 1,
        _ => 2,
    }
}

/// The lines the transcript window draws, top first, never more than its rows.
///
/// Scroll counts display lines up from the bottom. When the lines above the window's end do not
/// fit, whole turns are dropped from the top and the marker and a blank take their place, so no
/// turn is drawn without its mark. While the window is scrolled up past a turn, the marker for the
/// turns below it takes its last row, under a blank row when there is room for one. A window that does not fit
/// its lines and is either short, three rows or fewer for turns, or scrolled ends on a line of a
/// turn, a working line or a stale note, so it never ends on a blank. A window whose cut would
/// drop only status lines draws its last lines instead. The scroll stops where the first line
/// reaches the top of the window, and a transcript that fits its window whole does not scroll at
/// all.
pub fn chat_window(state: &State, width: usize, rows: usize) -> Vec<ChatLine> {
    let lines = chat_lines(state, width);
    let len = lines.len();
    let marker = chat_marker_rows(rows);
    let limit = if len <= rows {
        0
    } else {
        len.saturating_sub(rows.saturating_sub(marker))
    };
    let scroll = state.chat_view.scroll_from_bottom.min(limit);
    let tail = if scroll > 0 { marker } else { 0 };
    let room = rows - tail;
    let mut end = len - scroll;
    if len > rows && (room <= 3 || scroll > 0) {
        let keeps = |line: &ChatLine| {
            matches!(
                line,
                ChatLine::Text(_) | ChatLine::Meta(_) | ChatLine::Working | ChatLine::StaleNote
            )
        };
        let first = lines.iter().position(keeps);
        if let Some(first) = first {
            end = lines[..end]
                .iter()
                .rposition(keeps)
                .map_or(first + 1, |at| at + 1);
        }
    }
    let turns: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| matches!(line, ChatLine::Text(TextLine { first: true, .. })))
        .map(|(index, _)| index)
        .collect();
    let before: Vec<usize> = turns.iter().copied().filter(|at| *at < end).collect();
    let dropped = |at: usize| before.iter().filter(|turn| **turn < at).count();
    let (mut window, stop) = if room <= 3 && len > rows {
        (lines[end.saturating_sub(room)..end].to_vec(), end)
    } else if end <= room {
        (lines[..end].to_vec(), end)
    } else if let Some(at) = before.iter().copied().find(|at| 2 + (end - at) <= room) {
        let mut window = vec![ChatLine::Earlier(dropped(at)), ChatLine::Blank];
        window.extend(lines[at..end].iter().cloned());
        (window, end)
    } else if before
        .last()
        .copied()
        .filter(|at| {
            end - room <= *at
                && !lines[at + room - 2..end]
                    .iter()
                    .any(|line| matches!(line, ChatLine::Text(_) | ChatLine::Meta(_)))
        })
        .is_some()
    {
        (lines[end - room..end].to_vec(), end)
    } else if let Some(at) = before.last().copied() {
        let mut window = vec![ChatLine::Earlier(dropped(at)), ChatLine::Blank];
        window.extend(lines[at..at + room - 2].iter().cloned());
        (window, at + room - 2)
    } else {
        (lines[end - room..end].to_vec(), end)
    };
    let newer = turns.iter().filter(|at| **at >= stop).count();
    // The marker is the jump-to-bottom button, so it stands whenever the window is scrolled, also
    // when the scroll hides only the lines under the newest message and it has no message to count.
    if tail > 0 {
        if tail > 1 {
            window.push(ChatLine::Blank);
        }
        window.push(ChatLine::Newer(newer));
    }
    window
}

/// The largest scroll the window takes: the display lines that do not fit above it, less the rows
/// the marker for the messages below it takes, so the last step still reaches the first line. A
/// transcript that fits its window whole takes no scroll.
pub fn chat_max_scroll(state: &State) -> usize {
    let rows = chat_window_rows(state);
    let len = chat_lines(state, chat_width(state)).len();
    if len <= rows {
        0
    } else {
        len.saturating_sub(rows.saturating_sub(chat_marker_rows(rows)))
    }
}

/// Whether the message at this index is a human message with no bot message after it.
///
/// The newest human message is not unanswered while a send is in flight, because it draws the
/// working line instead.
pub fn chat_unanswered(state: &State, index: usize) -> bool {
    let messages = &state.chat.rows.messages;
    let Some(message) = messages.get(index) else {
        return false;
    };
    if message.role != Role::Human {
        return false;
    }
    if messages[index + 1..]
        .iter()
        .any(|later| later.role == Role::Bot)
    {
        return false;
    }
    if state.chat_view.sending_to_chosen().is_some() {
        let newest = messages.iter().rposition(|later| later.role == Role::Human);
        if newest == Some(index) {
            return false;
        }
    }
    true
}

// Counts the screen draws, kept with the data they count.

/// The items in the inbox that are open and carry no answer mark.
pub fn open_count(state: &State) -> usize {
    state
        .inbox
        .rows
        .iter()
        .filter(|item| item.state == ItemState::Open)
        .filter(|item| !state.answered.iter().any(|mark| mark.id == item.id))
        .count()
}

/// The number of bot rows, which is what the header counts.
pub fn bot_count(state: &State) -> usize {
    state
        .status
        .rows
        .rows
        .iter()
        .filter(|row| row.kind == "bot")
        .count()
}

/// The rows in state working across every group of the last good Activity read.
pub fn working_count(state: &State) -> usize {
    state
        .activity
        .rows
        .iter()
        .flat_map(|group| group.rows.iter())
        .filter(|row| row.state == RunState::Working)
        .count()
}

/// A run that was working in the read before and is done or failed in this one, matched by bot
/// and run id, with a count of the others that finished in the same read.
///
/// A failure leads whatever the read order, so a run that failed is never hidden in the count
/// behind one that finished well. Otherwise the first run in read order leads.
pub fn finished_run(
    before: &[ActivityGroup],
    after: &[ActivityGroup],
    now: EpochMs,
) -> Option<Finished> {
    let finished: Vec<&ActivityRow> = after
        .iter()
        .flat_map(|group| group.rows.iter())
        .filter(|row| matches!(row.state, RunState::Done | RunState::Failed))
        .filter(|row| {
            before
                .iter()
                .flat_map(|group| group.rows.iter())
                .any(|old| {
                    old.bot_id == row.bot_id
                        && old.run_id == row.run_id
                        && old.state == RunState::Working
                })
        })
        .collect();
    let first = finished
        .iter()
        .find(|row| row.state == RunState::Failed)
        .or_else(|| finished.first())?;
    Some(Finished {
        bot: first.bot_id.clone(),
        state: first.state.clone(),
        more: finished.len() - 1,
        until: now + FINISHED_MS,
    })
}

/// Whether the working mark is moving, which is while a chat send is out. The clock ticks
/// faster only then, because a faster tick with nothing moving costs wake-ups and draws
/// nothing new.
pub fn spinner_moving(state: &State) -> bool {
    state.chat_view.sending.is_some()
}

/// Whether the screen draws the first-run page: a status read has landed and it names no bot.
pub fn first_run(state: &State) -> bool {
    state.status.last_ok_at.is_some() && !state.status.rows.rows.iter().any(|row| row.kind == "bot")
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ActivityRow;
    use crate::model::StatusRow;

    fn item(id: &str) -> InboxItem {
        InboxItem {
            id: ItemId(id.to_string()),
            ..InboxItem::default()
        }
    }

    fn inbox_read(items: Vec<InboxItem>) -> Result<Read, ReadError> {
        Ok(Read {
            payload: Payload::Inbox(items),
            warning: None,
        })
    }

    /// One read's reply with the rows its surface already holds, so the read found nothing new.
    fn unchanged(surface: Surface) -> Result<Read, ReadError> {
        let payload = match surface {
            Surface::Status => Payload::Status(StatusPayload::default()),
            Surface::Activity => Payload::Activity(Vec::new()),
            Surface::Inbox => Payload::Inbox(Vec::new()),
            Surface::Routines => Payload::Routines(Vec::new()),
            Surface::Chat => Payload::Chat(Transcript::default()),
        };
        Ok(Read {
            payload,
            warning: None,
        })
    }

    fn overlay(phase: Phase) -> Overlay {
        Overlay {
            item_id: ItemId("x".to_string()),
            options: Vec::new(),
            item: item("x"),
            phase,
            buffer: String::new(),
            caret: 0,
            rerun: None,
        }
    }

    fn activity_row(identity: &str, run_id: &str) -> ActivityRow {
        ActivityRow {
            identity: identity.to_string(),
            bot_id: identity.to_string(),
            run_id: Some(run_id.to_string()),
            ..ActivityRow::default()
        }
    }

    /// The status rows the identity filter reads: two bot rows and two needs-you rows.
    fn status_payload() -> StatusPayload {
        StatusPayload {
            rows: vec![
                StatusRow {
                    kind: "bot".to_string(),
                    identity: "own/hello".to_string(),
                    path: Some("/r/hello".to_string()),
                    ..StatusRow::default()
                },
                StatusRow {
                    kind: "bot".to_string(),
                    identity: "other/far".to_string(),
                    path: Some("/r/far".to_string()),
                    ..StatusRow::default()
                },
                StatusRow {
                    kind: "needs-you".to_string(),
                    identity: "own/hello".to_string(),
                    item_id: Some("O1".to_string()),
                    ..StatusRow::default()
                },
                StatusRow {
                    kind: "needs-you".to_string(),
                    identity: "other/far".to_string(),
                    item_id: Some("F1".to_string()),
                    ..StatusRow::default()
                },
            ],
            ..StatusPayload::default()
        }
    }

    /// The two open inbox items the identity filter reads, one under each identity.
    fn inbox_payload() -> Vec<InboxItem> {
        vec![
            InboxItem {
                id: ItemId("O1".to_string()),
                state: ItemState::Open,
                ..InboxItem::default()
            },
            InboxItem {
                id: ItemId("F1".to_string()),
                state: ItemState::Open,
                ..InboxItem::default()
            },
        ]
    }

    /// The two activity groups the identity filter reads, the second one foreign only.
    fn activity_payload() -> Vec<ActivityGroup> {
        vec![
            ActivityGroup {
                id: "needs_you".to_string(),
                title: "Needs you".to_string(),
                rows: vec![
                    activity_row("own/hello", "run-1"),
                    activity_row("other/far", "run-2"),
                ],
            },
            ActivityGroup {
                id: "done".to_string(),
                title: "Done".to_string(),
                rows: vec![activity_row("other/far", "run-3")],
            },
        ]
    }

    /// Delivers one read at the generation the test set on its surface, as a landed fetch does.
    fn deliver(state: &mut State, surface: Surface, generation: u64, payload: Payload) {
        update(
            state,
            Msg::Fetched {
                surface,
                generation,
                outcome: Ok(Read {
                    payload,
                    warning: None,
                }),
            },
        );
    }

    /// The `Phase` the overlay is in, absent when it is closed.
    fn phase_of(state: &State) -> Option<Phase> {
        state.overlay.as_ref().map(|open| open.phase.clone())
    }

    /// Whether any effect carries an answer, the one write a foreign row must never reach.
    fn answers(effects: &[Effect]) -> bool {
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::Answer { .. }))
    }

    #[test]
    fn esc_produces_no_answer_effect() {
        let mut state = State::default();
        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(!effects
            .iter()
            .any(|effect| matches!(effect, Effect::Answer { .. })));

        let mut state = State {
            overlay: Some(overlay(Phase::Idle)),
            ..State::default()
        };
        let effects = apply(&mut state, Action::Close);
        assert!(!effects
            .iter()
            .any(|effect| matches!(effect, Effect::Answer { .. })));
    }

    #[test]
    fn selection_is_a_row_key_per_pane() {
        let mut state = State {
            inbox: Remote {
                generation: 1,
                ..Remote::default()
            },
            inbox_view: PaneView {
                selected: Some(ItemId("b".to_string())),
                ..PaneView::default()
            },
            ..State::default()
        };
        on_fetched(
            &mut state,
            Surface::Inbox,
            1,
            inbox_read(vec![item("c"), item("b"), item("a")]),
        );
        assert_eq!(state.inbox_view.selected, Some(ItemId("b".to_string())));

        let key = ActivityKey::Run {
            identity: "hello".to_string(),
            bot_id: "hello".to_string(),
            run_id: "run-1".to_string(),
        };
        let mut state = State {
            activity: Remote {
                generation: 1,
                ..Remote::default()
            },
            activity_view: PaneView {
                selected: Some(key.clone()),
                ..PaneView::default()
            },
            ..State::default()
        };
        on_fetched(
            &mut state,
            Surface::Activity,
            1,
            Ok(Read {
                payload: Payload::Activity(vec![ActivityGroup {
                    id: "needs-you".to_string(),
                    title: "Needs you".to_string(),
                    rows: vec![
                        activity_row("other", "run-2"),
                        activity_row("hello", "run-1"),
                    ],
                }]),
                warning: None,
            }),
        );
        assert_eq!(state.activity_view.selected, Some(key));

        let mut state = State {
            routines: Remote {
                generation: 1,
                ..Remote::default()
            },
            routines_view: PaneView {
                selected: Some(BotId("hello".to_string())),
                ..PaneView::default()
            },
            ..State::default()
        };
        on_fetched(
            &mut state,
            Surface::Routines,
            1,
            Ok(Read {
                payload: Payload::Routines(vec![
                    Routine {
                        bot_id: BotId("other".to_string()),
                        ..Routine::default()
                    },
                    Routine {
                        bot_id: BotId("hello".to_string()),
                        ..Routine::default()
                    },
                ]),
                warning: None,
            }),
        );
        assert_eq!(
            state.routines_view.selected,
            Some(BotId("hello".to_string()))
        );
    }

    #[test]
    fn stale_generation_is_dropped() {
        let mut state = State {
            inbox: Remote {
                generation: 2,
                in_flight: true,
                ..Remote::default()
            },
            ..State::default()
        };
        let before = state.inbox.clone();
        on_fetched(&mut state, Surface::Inbox, 1, inbox_read(vec![item("a")]));
        assert_eq!(state.inbox.rows, before.rows);
        assert!(state.inbox.in_flight);
        assert_eq!(state.inbox.last_ok_at, before.last_ok_at);

        on_fetched(&mut state, Surface::Inbox, 2, inbox_read(vec![item("a")]));
        assert_eq!(state.inbox.rows, vec![item("a")]);
        assert!(!state.inbox.in_flight);
    }

    #[test]
    fn answered_issues_no_fetch() {
        let mut state = State::default();
        let effects = update(
            &mut state,
            Msg::Answered {
                id: ItemId("x".to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert!(effects.is_empty());
        assert_eq!(state.answered.len(), 1);
        assert_eq!(state.answered[0].id, ItemId("x".to_string()));
        assert_eq!(state.answered[0].outcome, Outcome::Approved);

        let mut state = State::default();
        let effects = update(
            &mut state,
            Msg::Answered {
                id: ItemId("y".to_string()),
                text: "deny".to_string(),
                scope: Scope::Deny,
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert!(effects.is_empty());
        assert_eq!(state.answered.len(), 1);
        assert_eq!(state.answered[0].outcome, Outcome::Denied);
    }

    #[test]
    fn outcome_word_survives_an_older_read() {
        let mut state = State {
            inbox: Remote {
                rows: vec![item("x"), item("y")],
                generation: 1,
                in_flight: true,
                ..Remote::default()
            },
            ..State::default()
        };
        let generation = state.inbox.generation;
        on_answered(
            &mut state,
            ItemId("x".to_string()),
            "approve".to_string(),
            Scope::Once,
            Ok(AnswerOk { warning: None }),
        );
        assert_eq!(state.answered.len(), 1);
        assert_eq!(state.answered[0].inbox_generation, generation);

        on_fetched(
            &mut state,
            Surface::Inbox,
            generation,
            inbox_read(vec![item("y")]),
        );
        assert_eq!(state.answered.len(), 1);
        assert!(state
            .inbox
            .rows
            .iter()
            .any(|row| row.id == ItemId("x".to_string())));

        let effects = refresh(&mut state);
        assert!(
            effects.iter().any(|effect| matches!(
                effect,
                Effect::FetchRefresh { reads } if reads.contains(&(Surface::Inbox, generation + 1))
            )),
            "{effects:?}"
        );

        on_fetched(
            &mut state,
            Surface::Inbox,
            generation + 1,
            inbox_read(vec![item("y")]),
        );
        assert!(state.answered.is_empty());
        assert!(!state
            .inbox
            .rows
            .iter()
            .any(|row| row.id == ItemId("x".to_string())));
    }

    #[test]
    fn refresh_issues_at_most_three_fetches() {
        let mut state = State {
            active_tab: Tab::Activity,
            ..State::default()
        };
        let effects = update(&mut state, Msg::Tick { now: 0 });
        assert_eq!(
            effects,
            vec![Effect::FetchRefresh {
                reads: vec![
                    (Surface::Inbox, 1),
                    (Surface::Activity, 1),
                    (Surface::Status, 1),
                ],
            }]
        );
        assert_eq!(state.next_poll_at, 5000);

        let mut state = State {
            active_tab: Tab::Chat,
            ..State::default()
        };
        let effects = update(&mut state, Msg::Tick { now: 0 });
        assert_eq!(
            effects,
            vec![Effect::FetchRefresh {
                reads: vec![(Surface::Inbox, 1), (Surface::Status, 1)],
            }]
        );
    }

    #[test]
    fn in_flight_surface_is_not_fetched_twice() {
        let mut state = State {
            active_tab: Tab::Activity,
            ..State::default()
        };
        let first = update(&mut state, Msg::Tick { now: 0 });
        assert_eq!(
            first,
            vec![Effect::FetchRefresh {
                reads: vec![
                    (Surface::Inbox, 1),
                    (Surface::Activity, 1),
                    (Surface::Status, 1),
                ],
            }]
        );

        let second = update(&mut state, Msg::Tick { now: 5000 });
        assert!(second.is_empty());

        on_fetched(&mut state, Surface::Inbox, 1, inbox_read(vec![item("a")]));
        let third = update(&mut state, Msg::Tick { now: 15000 });
        assert_eq!(
            third,
            vec![Effect::Fetch {
                surface: Surface::Inbox,
                bot: None,
                generation: 2,
            }]
        );
    }

    /// One refresh reads the surfaces it has due in one call, and a chat read keeps its own.
    #[test]
    fn pf_06_refresh_merges_the_due_reads_into_one_call() {
        let mut state = State {
            active_tab: Tab::Activity,
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.status.last_ok_at = Some(0);
        let effects = refresh(&mut state);
        assert_eq!(
            effects,
            vec![Effect::FetchRefresh {
                reads: vec![
                    (Surface::Inbox, 1),
                    (Surface::Activity, 1),
                    (Surface::Status, 1),
                ],
            }]
        );

        let mut state = State {
            active_tab: Tab::Chat,
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.status.last_ok_at = Some(0);
        state.chat_view.bot = Some(BotId("hello".to_string()));
        let effects = refresh(&mut state);
        assert_eq!(
            effects,
            vec![
                Effect::FetchRefresh {
                    reads: vec![(Surface::Inbox, 1), (Surface::Status, 1)],
                },
                Effect::Fetch {
                    surface: Surface::Chat,
                    bot: Some(BotId("hello".to_string())),
                    generation: 1,
                },
            ]
        );

        let mut state = State {
            active_tab: Tab::Activity,
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.status.last_ok_at = Some(0);
        state.inbox.in_flight = true;
        let effects = refresh(&mut state);
        assert_eq!(
            effects,
            vec![
                Effect::Fetch {
                    surface: Surface::Activity,
                    bot: None,
                    generation: 1,
                },
                Effect::Fetch {
                    surface: Surface::Status,
                    bot: None,
                    generation: 1,
                },
            ]
        );
    }

    /// A screen whose reads find nothing new polls every ten seconds, and a key, a landed write or
    /// a read that finds new rows brings the five-second poll back.
    #[test]
    fn pf_06_a_quiet_screen_polls_every_ten_seconds() {
        let mut state = State {
            active_tab: Tab::Activity,
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.status.last_ok_at = Some(0);
        let effects = refresh(&mut state);
        assert_eq!(state.next_poll_at, 5_000);
        let reads = match &effects[0] {
            Effect::FetchRefresh { reads } => reads.clone(),
            other => panic!("a refresh issues one merged call, got {other:?}"),
        };
        for (surface, generation) in reads {
            on_fetched(&mut state, surface, generation, unchanged(surface));
        }

        let effects = update(&mut state, Msg::Tick { now: 5_000 });
        assert_eq!(
            effects,
            vec![Effect::FetchRefresh {
                reads: vec![
                    (Surface::Inbox, 2),
                    (Surface::Activity, 2),
                    (Surface::Status, 2),
                ],
            }]
        );
        assert_eq!(state.next_poll_at, 15_000);

        state.now = 6_000;
        let effects = update(&mut state, Msg::Key(Key::Char('z')));
        assert!(effects.is_empty());
        assert_eq!(state.next_poll_at, 11_000);
        assert!(!state.quiet);

        // Every read is still out, so this refresh issues nothing and the screen is quiet again.
        update(&mut state, Msg::Tick { now: 11_000 });
        assert_eq!(state.next_poll_at, 16_000);
        assert!(state.quiet);
        on_fetched(&mut state, Surface::Inbox, 2, inbox_read(vec![item("a")]));
        assert!(!state.quiet);
        let effects = update(&mut state, Msg::Tick { now: 16_000 });
        assert!(!effects.is_empty());
        assert_eq!(state.next_poll_at, 21_000);
    }

    /// A landed write is news, so the next poll comes in five seconds from now.
    #[test]
    fn pf_06_a_landed_write_pulls_the_next_poll_in() {
        let mut state = State {
            now: 20_000,
            next_poll_at: 30_000,
            quiet: true,
            ..State::default()
        };

        // An answer that landed.
        update(
            &mut state,
            Msg::Answered {
                id: ItemId("x".to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert_eq!(state.next_poll_at, 25_000);
        assert!(!state.quiet);

        // A verb that landed.
        state.now = 20_000;
        state.next_poll_at = 30_000;
        state.quiet = true;
        update(
            &mut state,
            Msg::VerbSent {
                verb: Verb::Pause,
                bot: BotId("digest".to_string()),
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert_eq!(state.next_poll_at, 25_000);
        // A landed verb reads again at once, and that refresh sets the screen quiet with the poll it
        // just scheduled, so the shorter wait is what the assertion above reads.
        assert!(state.quiet);

        // A chat send that landed.
        state.now = 20_000;
        state.next_poll_at = 30_000;
        state.quiet = true;
        update(
            &mut state,
            Msg::ChatSent {
                bot: BotId("hello".to_string()),
                text: "hi".to_string(),
                outcome: Ok(ChatOk {
                    code: 0,
                    warning: None,
                }),
            },
        );
        assert_eq!(state.next_poll_at, 25_000);
        assert!(!state.quiet);
    }

    /// A status read that carries another checkout's row is not news, because the own-rows filter
    /// drops it before the comparison.
    #[test]
    fn pf_06_another_checkouts_rows_are_not_news() {
        let mut state = State {
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        let payload = StatusPayload {
            rows: vec![
                StatusRow {
                    kind: "bot".to_string(),
                    identity: "own/hello".to_string(),
                    path: Some("/r/hello".to_string()),
                    ..StatusRow::default()
                },
                StatusRow {
                    kind: "bot".to_string(),
                    identity: "other/far".to_string(),
                    path: Some("/r/far".to_string()),
                    ..StatusRow::default()
                },
            ],
            ..StatusPayload::default()
        };
        state.status.generation = 1;
        deliver(
            &mut state,
            Surface::Status,
            1,
            Payload::Status(payload.clone()),
        );
        assert_eq!(state.own_identity, Some("own/hello".to_string()));

        state.quiet = true;
        state.status.generation = 2;
        deliver(&mut state, Surface::Status, 2, Payload::Status(payload));
        assert!(state.quiet);
    }

    #[test]
    fn failed_fetch_keeps_rows() {
        let mut state = State {
            inbox: Remote {
                generation: 1,
                ..Remote::default()
            },
            ..State::default()
        };
        on_fetched(
            &mut state,
            Surface::Inbox,
            1,
            inbox_read(vec![item("a"), item("b")]),
        );
        state.inbox.generation = 2;
        let line = "bots: inbox --json exited 1: index locked".to_string();
        on_fetched(
            &mut state,
            Surface::Inbox,
            2,
            Err(ReadError {
                kind: FailKind::Exit(1),
                line: line.clone(),
            }),
        );
        assert_eq!(state.inbox.rows.len(), 2);
        assert_eq!(state.inbox.error, Some(line.clone()));
        assert_eq!(
            state.last_error,
            Some(StatusLine {
                source: Source::Read(Surface::Inbox),
                text: line,
            })
        );
        assert_eq!(state.inbox.pane_state(), PaneState::Stale);
    }

    #[test]
    fn clean_read_clears_only_its_own_line() {
        let mut state = State {
            status: Remote {
                generation: 1,
                ..Remote::default()
            },
            last_error: Some(StatusLine {
                source: Source::Answer,
                text: "bots: answer-not-approver".to_string(),
            }),
            ..State::default()
        };
        on_fetched(
            &mut state,
            Surface::Status,
            1,
            Ok(Read {
                payload: Payload::Status(StatusPayload::default()),
                warning: None,
            }),
        );
        assert_eq!(
            state.last_error,
            Some(StatusLine {
                source: Source::Answer,
                text: "bots: answer-not-approver".to_string(),
            })
        );

        state.status.generation = 2;
        state.last_error = Some(StatusLine {
            source: Source::Read(Surface::Status),
            text: "bots: status --json exited 1".to_string(),
        });
        on_fetched(
            &mut state,
            Surface::Status,
            2,
            Ok(Read {
                payload: Payload::Status(StatusPayload::default()),
                warning: None,
            }),
        );
        assert_eq!(state.last_error, None);
    }

    /// A run id that differs is a different run, so only the same bot's same run id finishing
    /// is named.
    #[test]
    fn tx_08_finished_run_matches_by_bot_and_run() {
        let row = |run_id: &str, state: RunState| ActivityRow {
            bot_id: "hello".to_string(),
            state,
            run_id: Some(run_id.to_string()),
            ..ActivityRow::default()
        };
        let groups = |rows: Vec<ActivityRow>| {
            vec![ActivityGroup {
                id: "today".to_string(),
                title: "Today".to_string(),
                rows,
            }]
        };
        let now = 1_000_000;

        assert_eq!(
            finished_run(
                &groups(vec![row("r1", RunState::Working)]),
                &groups(vec![row("r2", RunState::Done)]),
                now
            ),
            None
        );
        assert_eq!(
            finished_run(
                &groups(vec![row("r1", RunState::Working)]),
                &groups(vec![row("r1", RunState::Failed)]),
                now
            ),
            Some(Finished {
                bot: "hello".to_string(),
                state: RunState::Failed,
                more: 0,
                until: now + FINISHED_MS,
            })
        );
    }

    #[test]
    fn quit_arms_return_their_codes() {
        let mut state = State::default();
        assert_eq!(
            update(&mut state, Msg::InputClosed),
            vec![Effect::Quit { code: 0 }]
        );
        assert_eq!(
            update(&mut state, Msg::Terminate { signal: 15 }),
            vec![Effect::Quit { code: 143 }]
        );
        assert_eq!(
            update(&mut state, Msg::ThreadLost { thread: "input" }),
            vec![Effect::Quit { code: 1 }]
        );
    }

    #[test]
    fn paste_does_nothing() {
        let mut state = State::default();
        let before = state.clone();
        let effects = update(&mut state, Msg::Paste("y".to_string()));
        assert!(effects.is_empty());
        assert_eq!(state, before);
    }

    /// A status read that names the own identity drops every foreign row before a pane draws it.
    #[test]
    fn foreign_identity_rows_reach_no_pane() {
        let mut state = State {
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.inbox.generation = 1;
        deliver(
            &mut state,
            Surface::Inbox,
            1,
            Payload::Inbox(inbox_payload()),
        );
        state.activity.generation = 1;
        deliver(
            &mut state,
            Surface::Activity,
            1,
            Payload::Activity(activity_payload()),
        );
        state.status.generation = 1;
        deliver(
            &mut state,
            Surface::Status,
            1,
            Payload::Status(status_payload()),
        );

        assert_eq!(state.own_identity, Some("own/hello".to_string()));
        assert_eq!(
            state
                .status
                .rows
                .rows
                .iter()
                .filter(|row| row.kind == "bot")
                .count(),
            1
        );
        assert!(!state
            .activity
            .rows
            .iter()
            .flat_map(|group| group.rows.iter())
            .any(|row| row.identity == "other/far"));
        assert!(!state.activity.rows.iter().any(|group| group.id == "done"));
        assert_eq!(state.inbox.rows.len(), 1);
        assert_eq!(state.inbox.rows[0].id, ItemId("O1".to_string()));
        assert_ne!(state.inbox_view.selected, Some(ItemId("F1".to_string())));

        state.activity.generation = 2;
        deliver(
            &mut state,
            Surface::Activity,
            2,
            Payload::Activity(activity_payload()),
        );
        assert!(!state
            .activity
            .rows
            .iter()
            .flat_map(|group| group.rows.iter())
            .any(|row| row.identity == "other/far"));
    }

    /// An overlay opened on a foreign item before the identity is known goes gone and answers nothing.
    #[test]
    fn foreign_item_cannot_be_answered() {
        let mut state = State {
            size: Size { cols: 80, rows: 24 },
            active_tab: Tab::Inbox,
            checkout: Some("/r/hello".to_string()),
            ..State::default()
        };
        state.inbox.generation = 1;
        deliver(
            &mut state,
            Surface::Inbox,
            1,
            Payload::Inbox(inbox_payload()),
        );
        state.inbox_view.selected = Some(ItemId("F1".to_string()));

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty());
        assert_eq!(phase_of(&state), Some(Phase::Idle));

        state.activity.generation = 1;
        deliver(
            &mut state,
            Surface::Activity,
            1,
            Payload::Activity(activity_payload()),
        );
        state.status.generation = 1;
        deliver(
            &mut state,
            Surface::Status,
            1,
            Payload::Status(status_payload()),
        );
        assert_eq!(phase_of(&state), Some(Phase::Gone));

        for key in [Key::Char('y'), Key::Char('n')] {
            let effects = update(&mut state, Msg::Key(key));
            assert!(!answers(&effects), "{key:?} answered a foreign item");
        }

        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());

        state.inbox_view.selected = Some(ItemId("F1".to_string()));
        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
    }

    /// A checkout no status bot row names leaves the own identity unknown, so nothing is dropped.
    #[test]
    fn unknown_identity_keeps_every_row() {
        let mut state = State {
            checkout: Some("/elsewhere".to_string()),
            ..State::default()
        };
        state.inbox.generation = 1;
        deliver(
            &mut state,
            Surface::Inbox,
            1,
            Payload::Inbox(inbox_payload()),
        );
        state.activity.generation = 1;
        deliver(
            &mut state,
            Surface::Activity,
            1,
            Payload::Activity(activity_payload()),
        );
        state.status.generation = 1;
        deliver(
            &mut state,
            Surface::Status,
            1,
            Payload::Status(status_payload()),
        );

        assert_eq!(state.own_identity, None);
        assert_eq!(state.inbox.rows.len(), 2);
        assert_eq!(state.status.rows.rows.len(), 4);
        assert_eq!(state.activity.rows.len(), 2);
    }

    /// A standing grant given now ends one hour later, the shortest grant the runtime accepts.
    #[test]
    fn ui_30_grant_expiry_is_one_hour_after_now() {
        assert_eq!(GRANT_HOURS, 1);
        assert_eq!(grant_expiry(1_795_641_244_000), 1_795_644_844_000);
    }
}

#[cfg(test)]
mod on_shell_action {
    use super::*;

    /// A state at a size the shell draws, so keys resolve against the shell and not the too-small context.
    fn state_on(tab: Tab) -> State {
        State {
            size: Size { cols: 80, rows: 24 },
            active_tab: tab,
            ..State::default()
        }
    }

    /// Ctrl+P opens the palette, Esc and Ctrl+C close it, and Ctrl+C quits once it is closed.
    #[test]
    fn palette_opens_and_closes() {
        let mut state = state_on(Tab::Activity);
        update(&mut state, Msg::Key(Key::Ctrl('p')));
        assert!(state.palette.is_some());

        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(state.palette.is_none());
        assert!(effects.is_empty());

        update(&mut state, Msg::Key(Key::Ctrl('p')));
        assert!(state.palette.is_some());

        let effects = update(&mut state, Msg::Key(Key::Ctrl('c')));
        assert!(state.palette.is_none());
        assert!(!effects
            .iter()
            .any(|effect| matches!(effect, Effect::Quit { .. })));

        let effects = update(&mut state, Msg::Key(Key::Ctrl('c')));
        assert!(effects.is_empty());
        let effects = update(&mut state, Msg::Key(Key::Ctrl('c')));
        assert_eq!(effects, vec![Effect::Quit { code: 0 }]);
    }

    /// Alt plus a digit and the brackets switch the tab and refresh the surfaces the new tab draws.
    #[test]
    fn select_tab_switches_and_refreshes() {
        let mut state = state_on(Tab::Activity);
        let effects = update(&mut state, Msg::Key(Key::Alt('2')));
        assert_eq!(state.active_tab, Tab::Inbox);
        assert_eq!(
            effects,
            vec![Effect::FetchRefresh {
                reads: vec![(Surface::Inbox, 1), (Surface::Status, 1)],
            }]
        );

        let mut state = state_on(Tab::Chat);
        update(&mut state, Msg::Key(Key::Char(']')));
        assert_eq!(state.active_tab, Tab::Activity);

        let mut state = state_on(Tab::Activity);
        update(&mut state, Msg::Key(Key::Char('[')));
        assert_eq!(state.active_tab, Tab::Chat);
    }

    /// Enter runs the command the menu holds where it was opened, and the same name elsewhere runs nothing.
    #[test]
    fn palette_run_takes_the_row_bound_where_it_opened() {
        // The inbox lists its open command once an item is selected there, and Enter raises that prompt.
        let mut state = state_on(Tab::Inbox);
        state.inbox.rows = vec![InboxItem {
            id: ItemId("i1".to_string()),
            ..InboxItem::default()
        }];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        update(&mut state, Msg::Key(Key::Ctrl('p')));
        for c in ['o', 'p', 'e', 'n'] {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        update(&mut state, Msg::Key(Key::Enter));
        assert!(state.palette.is_none());
        assert!(state.overlay.is_some());

        // On Activity the same entry runs the key's own action there, the drill, which raises no
        // prompt with no needs-you row selected.
        let mut state = state_on(Tab::Activity);
        update(&mut state, Msg::Key(Key::Ctrl('p')));
        for c in ['o', 'p', 'e', 'n'] {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty());
        assert!(state.palette.is_none());
        assert!(state.overlay.is_none());
    }

    /// The menu selection stops at the last command and the scroll keeps it inside the drawn window.
    #[test]
    fn palette_selection_stays_in_view() {
        let mut state = state_on(Tab::Routines);
        // A landed routine names the bot its five verbs act on, so the menu holds rows to walk.
        state.routines.rows = vec![Routine {
            bot_id: BotId("digest".to_string()),
            ..Routine::default()
        }];
        state.routines_view.selected = Some(BotId("digest".to_string()));
        update(&mut state, Msg::Key(Key::Ctrl('p')));
        for _ in 0..20 {
            update(&mut state, Msg::Key(Key::Down));
        }
        let palette = state.palette.as_ref().expect("the palette is open");
        assert_eq!(palette.selected, palette_listed(&state).len() - 1);
        assert!(palette.selected >= palette.scroll);
        assert!(palette.selected < palette.scroll + palette_visible(&state));

        for _ in 0..20 {
            update(&mut state, Msg::Key(Key::Up));
        }
        let palette = state.palette.as_ref().expect("the palette is open");
        assert_eq!(palette.selected, 0);
        assert_eq!(palette.scroll, 0);
    }
}

#[cfg(test)]
mod on_overlay_action {
    use super::*;

    /// A state at a size the screen draws, so keys resolve against the overlay and not the too-small context.
    fn state_on_inbox() -> State {
        State {
            size: Size { cols: 80, rows: 24 },
            active_tab: Tab::Inbox,
            ..State::default()
        }
    }

    /// One inbox item with the fields the answer flow reads.
    fn item(id: &str, state: ItemState, options: &[&str]) -> InboxItem {
        InboxItem {
            id: ItemId(id.to_string()),
            bot_id: "hello".to_string(),
            question: "Ship it?".to_string(),
            state,
            options: options.iter().map(|option| option.to_string()).collect(),
            ..InboxItem::default()
        }
    }

    /// A state on the inbox with one item listed and an overlay open on it.
    fn state_with(phase: Phase, rows: Vec<InboxItem>) -> State {
        let mut state = state_on_inbox();
        state.inbox.generation = 1;
        state.inbox.rows = rows;
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        if phase == Phase::Sending {
            state.pending_answers.push(ItemId("i1".to_string()));
        }
        state.overlay = Some(Overlay {
            item_id: ItemId("i1".to_string()),
            options: Vec::new(),
            item: item("i1", ItemState::Open, &[]),
            phase,
            buffer: String::new(),
            caret: 0,
            rerun: None,
        });
        state
    }

    /// One inbox read's reply at this generation.
    fn fetched(generation: u64, rows: Vec<InboxItem>) -> Msg {
        Msg::Fetched {
            surface: Surface::Inbox,
            generation,
            outcome: Ok(Read {
                payload: Payload::Inbox(rows),
                warning: None,
            }),
        }
    }

    /// One answer's reply for this item.
    fn answered(id: &str, outcome: Result<AnswerOk, AnswerError>) -> Msg {
        Msg::Answered {
            id: ItemId(id.to_string()),
            text: "approve".to_string(),
            scope: Scope::Once,
            outcome,
        }
    }

    /// The one effect an answer key returns for the overlay's item.
    fn answer(text: &str, scope: Scope) -> Vec<Effect> {
        vec![Effect::Answer {
            id: ItemId("i1".to_string()),
            text: text.to_string(),
            scope,
        }]
    }

    /// The `Phase` the overlay is in, absent when it is closed.
    fn phase_of(state: &State) -> Option<Phase> {
        state.overlay.as_ref().map(|open| open.phase.clone())
    }

    /// The typed line the overlay holds, empty when it is closed.
    fn buffer_of(state: &State) -> &str {
        state
            .overlay
            .as_ref()
            .map(|open| open.buffer.as_str())
            .unwrap_or("")
    }

    /// The first press sends one answer and every later answer key is a no-op until the reply lands.
    #[test]
    fn overlay_locks_after_first_press() {
        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty());
        assert_eq!(phase_of(&state), Some(Phase::Idle));

        let effects = update(&mut state, Msg::Key(Key::Char('y')));
        assert_eq!(effects, answer("approve", Scope::Once));
        assert_eq!(phase_of(&state), Some(Phase::Sending));
        assert_eq!(state.pending_answers, vec![ItemId("i1".to_string())]);

        for key in [
            Key::Char('y'),
            Key::Char('n'),
            Key::Char('t'),
            Key::Enter,
            Key::Char('1'),
            Key::Backspace,
        ] {
            let effects = update(&mut state, Msg::Key(key));
            assert!(effects.is_empty(), "{key:?} produced {effects:?}");
            assert_eq!(
                state.pending_answers,
                vec![ItemId("i1".to_string())],
                "{key:?} changed the pending list"
            );
        }
    }

    /// Every key the overlay binds, from each `Phase` it can start in, with where it lands.
    #[test]
    fn overlay_transition_table() {
        type Case = (
            Phase,
            &'static [&'static str],
            &'static str,
            Key,
            Option<Phase>,
            &'static str,
            Vec<Effect>,
        );
        let refused = || Phase::Refused("bots: answer-not-approver".to_string());
        let cases: Vec<Case> = vec![
            // Idle, the decision shape.
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('t'),
                Some(Phase::Typing),
                "",
                Vec::new(),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('n'),
                Some(Phase::Sending),
                "",
                answer("deny", Scope::Deny),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('y'),
                Some(Phase::Sending),
                "",
                answer("approve", Scope::Once),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('1'),
                Some(Phase::Sending),
                "",
                answer("approve", Scope::Once),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('2'),
                Some(Phase::Sending),
                "",
                answer("deny", Scope::Deny),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('3'),
                Some(Phase::Typing),
                "",
                Vec::new(),
            ),
            (Phase::Idle, &[], "", Key::Esc, None, "", Vec::new()),
            (Phase::Idle, &[], "", Key::Ctrl('c'), None, "", Vec::new()),
            (
                Phase::Idle,
                &[],
                "",
                Key::Char('x'),
                Some(Phase::Idle),
                "",
                Vec::new(),
            ),
            (
                Phase::Idle,
                &[],
                "",
                Key::Ctrl('d'),
                Some(Phase::Idle),
                "",
                Vec::new(),
            ),
            // Idle, the choice shape.
            (
                Phase::Idle,
                &["email", "chat"],
                "",
                Key::Char('2'),
                Some(Phase::Sending),
                "",
                answer("chat", Scope::Once),
            ),
            (
                Phase::Idle,
                &["email", "chat"],
                "",
                Key::Char('3'),
                Some(Phase::Sending),
                "",
                answer("deny", Scope::Deny),
            ),
            (
                Phase::Idle,
                &["email", "chat"],
                "",
                Key::Char('y'),
                Some(Phase::Idle),
                "",
                Vec::new(),
            ),
            (
                Phase::Idle,
                &["email", "chat"],
                "",
                Key::Char('t'),
                Some(Phase::Typing),
                "",
                Vec::new(),
            ),
            // Typing.
            (
                Phase::Typing,
                &[],
                "hol",
                Key::Char('d'),
                Some(Phase::Typing),
                "hold",
                Vec::new(),
            ),
            (
                Phase::Typing,
                &[],
                "hol",
                Key::Char('y'),
                Some(Phase::Typing),
                "holy",
                Vec::new(),
            ),
            (
                Phase::Typing,
                &[],
                "hold",
                Key::Backspace,
                Some(Phase::Typing),
                "hol",
                Vec::new(),
            ),
            (
                Phase::Typing,
                &[],
                "hold",
                Key::Enter,
                Some(Phase::Sending),
                "hold",
                answer("hold", Scope::Once),
            ),
            (
                Phase::Typing,
                &[],
                "   ",
                Key::Enter,
                Some(Phase::Typing),
                "   ",
                Vec::new(),
            ),
            (Phase::Typing, &[], "", Key::Esc, None, "", Vec::new()),
            // Sending.
            (
                Phase::Sending,
                &[],
                "",
                Key::Char('y'),
                Some(Phase::Sending),
                "",
                Vec::new(),
            ),
            (
                Phase::Sending,
                &[],
                "",
                Key::Char('n'),
                Some(Phase::Sending),
                "",
                Vec::new(),
            ),
            (
                Phase::Sending,
                &[],
                "",
                Key::Char('t'),
                Some(Phase::Sending),
                "",
                Vec::new(),
            ),
            (
                Phase::Sending,
                &[],
                "",
                Key::Enter,
                Some(Phase::Sending),
                "",
                Vec::new(),
            ),
            (
                Phase::Sending,
                &[],
                "",
                Key::Char('1'),
                Some(Phase::Sending),
                "",
                Vec::new(),
            ),
            (Phase::Sending, &[], "", Key::Esc, None, "", Vec::new()),
            // Refused.
            (
                refused(),
                &[],
                "",
                Key::Char('y'),
                Some(Phase::Sending),
                "",
                answer("approve", Scope::Once),
            ),
            (
                refused(),
                &[],
                "",
                Key::Char('n'),
                Some(Phase::Sending),
                "",
                answer("deny", Scope::Deny),
            ),
            (
                refused(),
                &[],
                "hold",
                Key::Char('t'),
                Some(Phase::Typing),
                "hold",
                Vec::new(),
            ),
            (refused(), &[], "", Key::Esc, None, "", Vec::new()),
            // Gone.
            (
                Phase::Gone,
                &[],
                "",
                Key::Char('y'),
                Some(Phase::Gone),
                "",
                Vec::new(),
            ),
            (
                Phase::Gone,
                &[],
                "",
                Key::Char('n'),
                Some(Phase::Gone),
                "",
                Vec::new(),
            ),
            (
                Phase::Gone,
                &[],
                "",
                Key::Char('t'),
                Some(Phase::Gone),
                "",
                Vec::new(),
            ),
            (
                Phase::Gone,
                &[],
                "",
                Key::Enter,
                Some(Phase::Gone),
                "",
                Vec::new(),
            ),
            (
                Phase::Gone,
                &[],
                "",
                Key::Char('1'),
                Some(Phase::Gone),
                "",
                Vec::new(),
            ),
            (Phase::Gone, &[], "", Key::Esc, None, "", Vec::new()),
            (Phase::Gone, &[], "", Key::Ctrl('c'), None, "", Vec::new()),
        ];

        for (phase, options, buffer, key, expected_phase, expected_buffer, expected_effects) in
            cases
        {
            let mut state = state_on_inbox();
            state.inbox.rows = vec![item("i1", ItemState::Open, options)];
            state.inbox_view.selected = Some(ItemId("i1".to_string()));
            if phase == Phase::Sending {
                state.pending_answers.push(ItemId("i1".to_string()));
            }
            state.overlay = Some(Overlay {
                item_id: ItemId("i1".to_string()),
                options: options.iter().map(|option| option.to_string()).collect(),
                item: item("i1", ItemState::Open, options),
                phase: phase.clone(),
                buffer: buffer.to_string(),
                caret: buffer.chars().count(),
                rerun: None,
            });

            let effects = update(&mut state, Msg::Key(key));
            let label = format!("{phase:?} {key:?}");
            assert_eq!(phase_of(&state), expected_phase, "phase after {label}");
            assert_eq!(buffer_of(&state), expected_buffer, "buffer after {label}");
            assert_eq!(effects, expected_effects, "effects after {label}");
        }

        // The first exit press draws the hint, and the second one leaves the screen.
        let mut state = state_with(Phase::Idle, vec![item("i1", ItemState::Open, &[])]);
        update(&mut state, Msg::Key(Key::Ctrl('d')));
        let effects = update(&mut state, Msg::Key(Key::Ctrl('d')));
        assert_eq!(effects, vec![Effect::Quit { code: 0 }]);
    }

    /// Closing the overlay leaves the answer in flight, and its reply still lands on the status row.
    #[test]
    fn close_while_sending_keeps_the_answer() {
        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));

        update(&mut state, Msg::Key(Key::Enter));
        update(&mut state, Msg::Key(Key::Char('y')));
        assert_eq!(state.pending_answers, vec![ItemId("i1".to_string())]);

        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
        assert_eq!(state.pending_answers, vec![ItemId("i1".to_string())]);

        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(phase_of(&state), Some(Phase::Sending));

        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());

        let effects = update(
            &mut state,
            Msg::Answered {
                id: ItemId("i1".to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
                outcome: Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: Some("answer-not-approver".to_string()),
                    rerun: None,
                    line: "bots: answer-not-approver".to_string(),
                }),
            },
        );
        assert!(effects.is_empty());
        assert!(state.pending_answers.is_empty());
        assert!(state.overlay.is_none());
        assert_eq!(
            state.last_error,
            Some(StatusLine {
                source: Source::Answer,
                text: "bots: answer-not-approver".to_string(),
            })
        );

        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));

        update(&mut state, Msg::Key(Key::Enter));
        update(&mut state, Msg::Key(Key::Char('y')));
        let effects = update(&mut state, Msg::Key(Key::Ctrl('c')));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
        assert_eq!(state.pending_answers, vec![ItemId("i1".to_string())]);

        let effects = update(
            &mut state,
            Msg::Answered {
                id: ItemId("i1".to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert!(effects.is_empty());
        assert!(state.pending_answers.is_empty());
        assert!(state.overlay.is_none());
        assert_eq!(state.answered.len(), 1);
        assert_eq!(state.answered[0].id, ItemId("i1".to_string()));
        assert_eq!(state.answered[0].outcome, Outcome::Approved);
    }

    /// A landed answer issues no read of its own, so the outcome word stays until the next poll.
    #[test]
    fn outcome_word_stays_until_the_next_poll() {
        let mut state = state_on_inbox();
        state.now = 1_000;
        state.next_poll_at = 6_000;
        state.inbox.generation = 1;
        state.inbox.in_flight = false;
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));

        update(&mut state, Msg::Key(Key::Enter));
        let effects = update(&mut state, Msg::Key(Key::Char('y')));
        assert_eq!(effects, answer("approve", Scope::Once));
        assert!(!effects
            .iter()
            .any(|effect| matches!(effect, Effect::Fetch { .. })));
        assert!(!effects
            .iter()
            .any(|effect| matches!(effect, Effect::FetchRefresh { .. })));

        let effects = update(
            &mut state,
            Msg::Answered {
                id: ItemId("i1".to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
                outcome: Ok(AnswerOk { warning: None }),
            },
        );
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
        assert_eq!(state.answered.len(), 1);
        assert_eq!(state.answered[0].outcome, Outcome::Approved);

        let effects = update(&mut state, Msg::Tick { now: 2_000 });
        assert!(effects.is_empty());
        assert_eq!(state.answered.len(), 1);

        update(
            &mut state,
            fetched(1, vec![item("i1", ItemState::Open, &[])]),
        );
        assert_eq!(state.answered.len(), 1);

        let effects = update(&mut state, Msg::Tick { now: 6_000 });
        assert_eq!(
            effects,
            vec![Effect::FetchRefresh {
                reads: vec![(Surface::Inbox, 2), (Surface::Status, 1)],
            }]
        );

        update(&mut state, fetched(2, Vec::new()));
        assert!(state.answered.is_empty());
    }

    /// A refresh that drops the item moves the overlay on, and a reply moves it by the refusal it carries.
    #[test]
    fn overlay_moves_on_refresh_and_reply() {
        for phase in [
            Phase::Idle,
            Phase::Typing,
            Phase::Refused("bots: answer-not-approver".to_string()),
        ] {
            let mut state = state_with(phase.clone(), vec![item("i1", ItemState::Open, &[])]);
            update(&mut state, fetched(1, Vec::new()));
            assert_eq!(
                phase_of(&state),
                Some(Phase::Gone),
                "dropped from {phase:?}"
            );

            let mut state = state_with(phase.clone(), vec![item("i1", ItemState::Open, &[])]);
            update(
                &mut state,
                fetched(1, vec![item("i1", ItemState::Expired, &[])]),
            );
            assert_eq!(
                phase_of(&state),
                Some(Phase::Gone),
                "expired from {phase:?}"
            );
        }

        let mut state = state_with(Phase::Sending, vec![item("i1", ItemState::Open, &[])]);
        update(&mut state, fetched(1, Vec::new()));
        assert_eq!(phase_of(&state), Some(Phase::Sending));

        let mut state = state_with(Phase::Sending, vec![item("i1", ItemState::Open, &[])]);
        update(
            &mut state,
            answered(
                "i1",
                Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: Some("item-answered-differently".to_string()),
                    rerun: None,
                    line: "bots: item-answered-differently".to_string(),
                }),
            ),
        );
        assert_eq!(phase_of(&state), Some(Phase::Gone));

        let mut state = state_with(Phase::Sending, vec![item("i1", ItemState::Open, &[])]);
        update(
            &mut state,
            answered(
                "i1",
                Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: Some("item-busy".to_string()),
                    rerun: None,
                    line: "bots: item-busy".to_string(),
                }),
            ),
        );
        assert_eq!(
            phase_of(&state),
            Some(Phase::Refused("bots: item-busy".to_string()))
        );

        let mut state = state_with(Phase::Sending, Vec::new());
        update(
            &mut state,
            answered(
                "i1",
                Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: Some("item-busy".to_string()),
                    rerun: None,
                    line: "bots: item-busy".to_string(),
                }),
            ),
        );
        assert_eq!(phase_of(&state), Some(Phase::Gone));

        let mut state = state_with(Phase::Sending, vec![item("i1", ItemState::Open, &[])]);
        update(
            &mut state,
            answered(
                "i1",
                Err(AnswerError {
                    kind: FailKind::Timeout,
                    refusal: None,
                    rerun: None,
                    line: "bots-ui: answer timed out after 30s, it may have landed".to_string(),
                }),
            ),
        );
        assert_eq!(
            phase_of(&state),
            Some(Phase::Refused(
                "bots-ui: answer timed out after 30s, it may have landed".to_string()
            ))
        );

        let mut state = state_with(Phase::Sending, vec![item("i1", ItemState::Open, &[])]);
        update(
            &mut state,
            answered("other", Ok(AnswerOk { warning: None })),
        );
        assert_eq!(phase_of(&state), Some(Phase::Sending));
    }

    /// A paste adds text to a typed line and never answers, opens a row or leaves the overlay alone.
    #[test]
    fn paste_appends_only_while_typing() {
        let mut state = state_with(Phase::Typing, vec![item("i1", ItemState::Open, &[])]);
        let open = state.overlay.as_mut().expect("the overlay is open");
        open.buffer = "a".to_string();
        open.caret = open.buffer.chars().count();
        let effects = update(&mut state, Msg::Paste("y\nz\r".to_string()));
        assert!(effects.is_empty());
        assert_eq!(buffer_of(&state), "ay z ");

        let mut state = state_with(Phase::Idle, vec![item("i1", ItemState::Open, &[])]);
        let effects = update(&mut state, Msg::Paste("y\nz\r".to_string()));
        assert!(effects.is_empty());
        assert_eq!(phase_of(&state), Some(Phase::Idle));
        assert_eq!(buffer_of(&state), "");

        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        let effects = update(&mut state, Msg::Paste("y\n".to_string()));
        assert!(effects.is_empty());
        assert!(state.overlay.is_none());
    }

    /// Opening an item reads its state, its answered mark and the answers already out.
    #[test]
    fn open_item_picks_its_phase() {
        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Expired, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(phase_of(&state), Some(Phase::Gone));

        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        state.answered.push(AnsweredRow {
            id: ItemId("i1".to_string()),
            outcome: Outcome::Approved,
            inbox_generation: 0,
        });
        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(phase_of(&state), Some(Phase::Gone));

        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        state.pending_answers.push(ItemId("i1".to_string()));
        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(phase_of(&state), Some(Phase::Sending));

        let mut state = state_on_inbox();
        let listed = item("i1", ItemState::Open, &["email", "chat"]);
        state.inbox.rows = vec![listed.clone()];
        state.inbox_view.selected = Some(ItemId("i1".to_string()));
        update(&mut state, Msg::Key(Key::Enter));
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(overlay.phase, Phase::Idle);
        assert_eq!(
            overlay.options,
            vec!["email".to_string(), "chat".to_string()]
        );
        assert_eq!(overlay.item, listed);

        let mut state = state_on_inbox();
        state.inbox.rows = vec![item("i1", ItemState::Open, &[])];
        update(&mut state, Msg::Key(Key::Enter));
        assert!(state.overlay.is_none());
    }

    /// The clock every grant test reads, so the grant row names a fixed end.
    const GRANT_NOW: i64 = 1_795_641_244_000;

    /// The id the grant item carries, so a test can open it by name.
    const GRANT_ID: &str = "20261125T211204Z-7c1e9a40";

    /// The decision item that carries a grant, the one shape the grant row is offered on.
    fn grant_item() -> InboxItem {
        InboxItem {
            id: ItemId(GRANT_ID.to_string()),
            bot_id: "hello".to_string(),
            question: "Ship the release?".to_string(),
            state: ItemState::Open,
            grants: Some(crate::model::Grant {
                kind: "send".to_string(),
                rung: "kind".to_string(),
            }),
            ..InboxItem::default()
        }
    }

    /// A state at the given size with the grant item listed and opened, so keys resolve against the overlay.
    fn grant_state(cols: u16, rows: u16) -> State {
        let mut state = State {
            size: Size { cols, rows },
            now: GRANT_NOW,
            active_tab: Tab::Inbox,
            ..State::default()
        };
        state.inbox.rows = vec![grant_item()];
        state.inbox_view.selected = Some(ItemId(GRANT_ID.to_string()));
        update(&mut state, Msg::Key(Key::Enter));
        state
    }

    /// A decision item that carries a grant lists the grant as row two, and no other shape does.
    /// An item the runtime raised itself carries a kind, so it lists no grant row.
    #[test]
    fn ui_30_a_decision_item_with_a_grant_lists_the_grant_as_row_two() {
        let state = grant_state(80, 24);
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(
            list_rows(overlay),
            vec![
                ListRow::Approve,
                ListRow::Grant,
                ListRow::Deny,
                ListRow::Type
            ]
        );
        assert_eq!(
            row_label(overlay, ListRow::Grant, GRANT_NOW, utc),
            "Approve and stop asking for send from hello until 22:14"
        );

        let mut bare = overlay.clone();
        bare.item.grants = None;
        assert_eq!(
            list_rows(&bare),
            vec![ListRow::Approve, ListRow::Deny, ListRow::Type]
        );

        let mut other = overlay.clone();
        let grant = other
            .item
            .grants
            .as_mut()
            .expect("the item carries a grant");
        grant.kind = "other".to_string();
        assert_eq!(
            list_rows(&other),
            vec![ListRow::Approve, ListRow::Deny, ListRow::Type]
        );

        let mut choice = overlay.clone();
        choice.options = vec!["email".to_string(), "chat".to_string()];
        assert_eq!(
            list_rows(&choice),
            vec![
                ListRow::Choice(0),
                ListRow::Choice(1),
                ListRow::Deny,
                ListRow::Type
            ]
        );

        let mut typing = overlay.clone();
        typing.phase = Phase::Typing;
        assert_eq!(
            list_rows(&typing),
            vec![ListRow::Approve, ListRow::Deny, ListRow::Type]
        );

        let mut failure = overlay.clone();
        failure.item.kind = Some("failure-notice".to_string());
        assert_eq!(
            list_rows(&failure),
            vec![ListRow::Approve, ListRow::Deny, ListRow::Type]
        );

        let mut proposal = overlay.clone();
        proposal.item.kind = Some("memory-proposal".to_string());
        assert_eq!(
            list_rows(&proposal),
            vec![ListRow::Approve, ListRow::Deny, ListRow::Type]
        );
    }

    /// The grant row and its confirming question name the end of the standing grant in the zone
    /// the state reads, with the hour and the minute and no zone word, so the operator meets the
    /// time their own clock will show.
    #[test]
    fn ui_30_the_grant_expiry_reads_as_a_local_time() {
        fn plus_hour(_: EpochMs) -> i64 {
            3_600
        }
        let mut state = grant_state(80, 24);
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(
            row_label(overlay, ListRow::Grant, GRANT_NOW, utc),
            "Approve and stop asking for send from hello until 22:14"
        );
        assert_eq!(
            row_label(overlay, ListRow::Grant, GRANT_NOW, plus_hour),
            "Approve and stop asking for send from hello until 23:14"
        );

        state.overlay_view.confirm = true;
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(
            crate::layout::overlay::grant_confirm_text(&state, overlay),
            Some("Approve this and stop asking for send from hello until 22:14?".to_string())
        );
        state.local_offset = plus_hour;
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(
            crate::layout::overlay::grant_confirm_text(&state, overlay),
            Some("Approve this and stop asking for send from hello until 23:14?".to_string())
        );
    }

    /// A decision item whose question wraps over two lines of the smallest panel, so the ask can
    /// sit outside the view the replies are inside.
    fn wrapped_ask_item() -> InboxItem {
        InboxItem {
            id: ItemId(GRANT_ID.to_string()),
            bot_id: "hello".to_string(),
            question: "Ship it before the freeze?".to_string(),
            state: ItemState::Open,
            ..InboxItem::default()
        }
    }

    /// A state at the smallest frame with the wrapping question listed, opened and scrolled to the
    /// bottom of the panel, which leaves the ask above the view.
    fn ask_scrolled_state() -> State {
        let mut state = State {
            size: Size { cols: 24, rows: 8 },
            now: GRANT_NOW,
            active_tab: Tab::Inbox,
            ..State::default()
        };
        state.inbox.rows = vec![wrapped_ask_item()];
        state.inbox_view.selected = Some(ItemId(GRANT_ID.to_string()));
        update(&mut state, Msg::Key(Key::Enter));
        for _ in 0..3 {
            update(&mut state, Msg::Key(Key::PageDown));
        }
        state
    }

    /// The `y` key approves only while the last line of the ask is in the view, and the status
    /// names the line the operator has to read before the key will act.
    #[test]
    fn ui_30_y_sends_only_while_the_last_line_of_the_ask_is_shown() {
        let mut state = ask_scrolled_state();

        let effects = update(&mut state, Msg::Key(Key::Char('y')));
        assert!(effects.is_empty(), "{effects:?}");
        assert_eq!(phase_of(&state), Some(Phase::Idle));
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(
            crate::layout::overlay::status_text(&state, overlay),
            Some("read the ask first".to_string())
        );

        // Paging back to the top brings the last line of the ask into the view, and the same key
        // then sends the answer it names.
        for _ in 0..3 {
            let effects = update(&mut state, Msg::Key(Key::PageUp));
            assert!(effects.is_empty(), "{effects:?}");
        }
        assert_eq!(state.overlay_view.top, 0);
        let overlay = state.overlay.as_ref().expect("the overlay is open");
        assert_eq!(crate::layout::overlay::status_text(&state, overlay), None);

        let effects = update(&mut state, Msg::Key(Key::Char('y')));
        assert_eq!(
            effects,
            vec![Effect::Answer {
                id: ItemId(GRANT_ID.to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
            }]
        );
    }

    /// A digit or Enter on the grant row opens its confirm line and sends nothing.
    #[test]
    fn ui_30_picking_the_grant_row_opens_the_confirm_line_and_sends_nothing() {
        let mut state = grant_state(80, 24);

        let effects = update(&mut state, Msg::Key(Key::Char('2')));
        assert!(effects.is_empty(), "{effects:?}");
        assert!(state.overlay_view.confirm);
        assert_eq!(state.overlay_view.cursor, Some(1));
        assert_eq!(phase_of(&state), Some(Phase::Idle));
        assert!(cond(&state).confirming);

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(
            effects,
            vec![Effect::Answer {
                id: ItemId(GRANT_ID.to_string()),
                text: "approve".to_string(),
                scope: Scope::Always(1),
            }]
        );
        assert_eq!(phase_of(&state), Some(Phase::Sending));
        assert!(!state.overlay_view.confirm);

        let mut state = grant_state(80, 24);
        update(&mut state, Msg::Key(Key::Down));
        update(&mut state, Msg::Key(Key::Down));
        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty(), "{effects:?}");
        assert!(state.overlay_view.confirm);
        assert_eq!(state.overlay_view.cursor, Some(1));
    }

    /// Esc on the confirm line goes back to the list with the cursor on the grant row.
    #[test]
    fn ui_30_esc_on_the_confirm_line_goes_back_to_the_grant_row() {
        let mut state = grant_state(80, 24);
        update(&mut state, Msg::Key(Key::Char('2')));
        assert!(state.overlay_view.confirm);

        let effects = update(&mut state, Msg::Key(Key::Esc));
        assert!(effects.is_empty(), "{effects:?}");
        assert_eq!(phase_of(&state), Some(Phase::Idle));
        assert!(!state.overlay_view.confirm);
        assert_eq!(state.overlay_view.cursor, Some(1));

        let effects = update(&mut state, Msg::Key(Key::Char('y')));
        assert_eq!(
            effects,
            vec![Effect::Answer {
                id: ItemId(GRANT_ID.to_string()),
                text: "approve".to_string(),
                scope: Scope::Once,
            }]
        );
    }

    /// Enter sends only while the confirm line is in the view, and pages toward it otherwise.
    #[test]
    fn ui_30_enter_sends_only_while_the_confirm_line_is_shown() {
        // A body of seven rows is shorter than the grant, its question and the notice it ends on,
        // so the panel pages and the confirm line can stand outside the view.
        let mut state = grant_state(80, 12);

        let effects = update(&mut state, Msg::Key(Key::Char('2')));
        assert!(effects.is_empty(), "{effects:?}");
        assert!(
            state.overlay_view.confirm,
            "the digit opens the confirm line"
        );
        assert_eq!(state.overlay_view.cursor, Some(1));

        // Paging up leaves the whole question above the view, so the line waits on a page back.
        let effects = update(&mut state, Msg::Key(Key::PageUp));
        assert!(effects.is_empty(), "{effects:?}");

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert!(effects.is_empty(), "{effects:?}");
        assert!(state.overlay_view.confirm);

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(
            effects,
            vec![Effect::Answer {
                id: ItemId(GRANT_ID.to_string()),
                text: "approve".to_string(),
                scope: Scope::Always(1),
            }]
        );
    }

    /// A gone item closes the confirm line, so no key sends the grant it named.
    #[test]
    fn ui_30_a_gone_item_closes_the_confirm_line() {
        let mut state = grant_state(80, 24);
        update(&mut state, Msg::Key(Key::Char('2')));
        assert!(state.overlay_view.confirm);

        state.inbox.rows = Vec::new();
        reconcile_overlay(&mut state);

        assert_eq!(phase_of(&state), Some(Phase::Gone));
        assert!(!state.overlay_view.confirm);
        assert!(!cond(&state).confirming);
    }
}

#[cfg(test)]
mod on_chat_action {
    use super::*;
    use crate::model::{Message, StatusRow};

    /// The status payload the picker reads, one bot row per id.
    fn status_with(bots: &[&str]) -> StatusPayload {
        StatusPayload {
            rows: bots
                .iter()
                .map(|bot_id| StatusRow {
                    kind: "bot".to_string(),
                    bot_id: bot_id.to_string(),
                    ..StatusRow::default()
                })
                .collect(),
            ..StatusPayload::default()
        }
    }

    /// A state on the chat tab with a bot chosen and four bots listed, so the picker has rows to move over.
    fn state_on_chat() -> State {
        let mut state = State {
            size: Size { cols: 80, rows: 24 },
            active_tab: Tab::Chat,
            ..State::default()
        };
        state.chat_view.bot = Some(BotId("hello".to_string()));
        state.status.rows = status_with(&["archive", "digest", "hello", "nightly-report"]);
        state
    }

    /// One message of the transcript, with the fields the window reads.
    fn message(role: Role, text: &str) -> Message {
        Message {
            role,
            text: text.to_string(),
            ..Message::default()
        }
    }

    /// The chat context is the stack in both of its modes, and the main context is the stack before them.
    #[test]
    fn context_follows_the_chat_mode() {
        let mut state = state_on_chat();
        assert_eq!(context_stack(&state), vec![Context::Main]);
        state.chat_view.mode = ChatMode::Typing;
        assert_eq!(context_stack(&state), vec![Context::Chat]);
        state.chat_view.mode = ChatMode::Picking;
        assert_eq!(context_stack(&state), vec![Context::Chat]);
    }

    /// Enter enters typing, the typed line is sent trimmed, and a second Enter finds the send still out.
    #[test]
    fn enter_types_and_send_hands_off_the_trimmed_draft() {
        let mut state = state_on_chat();
        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(state.chat_view.mode, ChatMode::Typing);
        for c in "  hi  ".chars() {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        assert_eq!(state.chat_view.draft, "  hi  ");

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(
            effects,
            vec![Effect::ChatSend {
                bot: BotId("hello".to_string()),
                text: "hi".to_string(),
            }]
        );
        assert_eq!(
            state.chat_view.sending,
            Some(ChatSending {
                bot: BotId("hello".to_string()),
                text: "hi".to_string(),
                removed: 0,
                started_at: 0,
            })
        );
        assert!(state.chat_view.draft.is_empty());
        assert!(update(&mut state, Msg::Key(Key::Enter)).is_empty());
    }

    /// A draft that is blank after trimming sends nothing and leaves the history alone.
    #[test]
    fn blank_draft_sends_nothing() {
        let mut state = state_on_chat();
        update(&mut state, Msg::Key(Key::Enter));
        for c in "   ".chars() {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        assert!(update(&mut state, Msg::Key(Key::Enter)).is_empty());
        assert_eq!(state.chat_view.sending, None);
        assert!(state.chat_view.history.is_empty());
    }

    /// Up walks the sent lines back to the oldest, and Down walks them forward to the kept draft.
    #[test]
    fn history_recalls_and_restores_the_draft() {
        let mut state = state_on_chat();
        update(&mut state, Msg::Key(Key::Enter));
        for text in ["one", "two"] {
            for c in text.chars() {
                update(&mut state, Msg::Key(Key::Char(c)));
            }
            update(&mut state, Msg::Key(Key::Enter));
            on_chat_sent(
                &mut state,
                BotId("hello".to_string()),
                text.to_string(),
                Ok(ChatOk {
                    code: 0,
                    warning: None,
                }),
            );
        }
        assert_eq!(
            state.chat_view.history,
            vec!["one".to_string(), "two".to_string()]
        );

        for c in "dra".chars() {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        update(&mut state, Msg::Key(Key::Up));
        assert_eq!(state.chat_view.draft, "two");
        update(&mut state, Msg::Key(Key::Up));
        assert_eq!(state.chat_view.draft, "one");
        update(&mut state, Msg::Key(Key::Down));
        assert_eq!(state.chat_view.draft, "two");
        update(&mut state, Msg::Key(Key::Down));
        assert_eq!(state.chat_view.draft, "dra");
    }

    /// A refused send appended nothing, so the text comes back and the next Enter sends it once.
    #[test]
    fn refused_send_puts_the_draft_back() {
        let mut state = state_on_chat();
        update(&mut state, Msg::Key(Key::Enter));
        for c in "hi".chars() {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        assert_eq!(update(&mut state, Msg::Key(Key::Enter)).len(), 1);

        let effects = on_chat_sent(
            &mut state,
            BotId("hello".to_string()),
            "hi".to_string(),
            Err(ChatError {
                kind: FailKind::Exit(4),
                line: "bots: body-secret".to_string(),
            }),
        );
        assert!(effects.is_empty());
        assert_eq!(state.chat_view.draft, "hi");
        assert_eq!(
            state.last_error,
            Some(StatusLine {
                source: Source::ChatSend,
                text: "bots: body-secret".to_string(),
            })
        );

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(
            effects,
            vec![Effect::ChatSend {
                bot: BotId("hello".to_string()),
                text: "hi".to_string(),
            }]
        );
    }

    /// A send that appended draws its warning and reads the transcript again.
    #[test]
    fn appended_send_reads_the_transcript_again() {
        let mut state = state_on_chat();
        let effects = on_chat_sent(
            &mut state,
            BotId("hello".to_string()),
            "hi".to_string(),
            Ok(ChatOk {
                code: 1,
                warning: Some("bots: chat --message exited 1: executor exited 1".to_string()),
            }),
        );
        assert_eq!(
            state.last_error,
            Some(StatusLine {
                source: Source::ChatSend,
                text: "bots: chat --message exited 1: executor exited 1".to_string(),
            })
        );
        assert_eq!(
            effects,
            vec![Effect::Fetch {
                surface: Surface::Chat,
                bot: Some(BotId("hello".to_string())),
                generation: 1,
            }]
        );
    }

    /// The picker opens on the chosen bot's row, moves up it and chooses the row it lands on.
    #[test]
    fn picker_moves_and_chooses() {
        let mut state = state_on_chat();
        update(&mut state, Msg::Key(Key::Char('b')));
        assert_eq!(state.chat_view.mode, ChatMode::Picking);
        assert_eq!(
            state.chat_view.picker_selected,
            Some(BotId("hello".to_string()))
        );

        update(&mut state, Msg::Key(Key::Up));
        assert_eq!(
            state.chat_view.picker_selected,
            Some(BotId("digest".to_string()))
        );

        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(state.chat_view.bot, Some(BotId("digest".to_string())));
        assert_eq!(state.chat_view.mode, ChatMode::Main);
        assert_eq!(
            effects,
            vec![Effect::Fetch {
                surface: Surface::Chat,
                bot: Some(BotId("digest".to_string())),
                generation: 1,
            }]
        );
    }

    /// The first visit opens the picker when several bots are listed and chooses the only one when one is.
    #[test]
    fn first_visit_opens_the_picker_for_four_bots_and_chooses_a_lone_bot() {
        let mut state = State {
            size: Size { cols: 80, rows: 24 },
            active_tab: Tab::Activity,
            ..State::default()
        };
        state.status.rows = status_with(&["archive", "digest", "hello", "nightly-report"]);
        update(&mut state, Msg::Key(Key::Alt('4')));
        assert_eq!(state.active_tab, Tab::Chat);
        assert_eq!(state.chat_view.mode, ChatMode::Picking);
        assert_eq!(
            state.chat_view.picker_selected,
            Some(BotId("archive".to_string()))
        );

        let mut state = State {
            size: Size { cols: 80, rows: 24 },
            active_tab: Tab::Activity,
            ..State::default()
        };
        state.status.rows = status_with(&["hello"]);
        let effects = update(&mut state, Msg::Key(Key::Alt('4')));
        assert_eq!(state.chat_view.bot, Some(BotId("hello".to_string())));
        assert!(effects.contains(&Effect::Fetch {
            surface: Surface::Chat,
            bot: Some(BotId("hello".to_string())),
            generation: 1,
        }));
    }

    /// A paste adds text to the draft while typing, each line break as one line feed, and never sends.
    #[test]
    fn paste_appends_while_typing_and_never_sends() {
        let mut state = state_on_chat();
        update(&mut state, Msg::Key(Key::Enter));
        let effects = update(&mut state, Msg::Paste("a\nb\rc".to_string()));
        assert!(effects.is_empty());
        assert_eq!(state.chat_view.draft, "a\nb\nc");
        assert_eq!(state.chat_view.sending, None);

        let mut state = state_on_chat();
        let effects = update(&mut state, Msg::Paste("a\nb\rc".to_string()));
        assert!(effects.is_empty());
        assert!(state.chat_view.draft.is_empty());
    }

    /// A paste on the open menu types its first line into the filter and drops the rest.
    #[test]
    fn tx_10_a_menu_paste_types_its_first_line_only() {
        let mut state = State {
            palette: Some(Palette::default()),
            ..State::default()
        };
        let effects = update(&mut state, Msg::Paste("pa\nuse\rx".to_string()));
        assert!(effects.is_empty());
        assert_eq!(
            state
                .palette
                .as_ref()
                .map(|palette| palette.filter.as_str()),
            Some("pa")
        );
    }

    /// A paste on the menu's confirm line types nothing and leaves the menu as it was.
    #[test]
    fn tx_10_a_menu_paste_on_the_confirm_line_changes_nothing() {
        let mut state = State {
            palette: Some(Palette {
                filter: "pau".to_string(),
                confirm: Some((Verb::Pause, BotId("hello".to_string()))),
                ..Palette::default()
            }),
            ..State::default()
        };
        let before = state.clone();
        let effects = update(&mut state, Msg::Paste("yes".to_string()));
        assert!(effects.is_empty());
        assert_eq!(state.palette, before.palette);
    }

    /// A message's text wraps to the pane less the two columns of the turn's mark and keeps the
    /// indent each of its own lines came with, so a list item and a code line hang inside the
    /// reply's column.
    #[test]
    fn text_lines_keep_the_column_and_their_own_indent() {
        assert_eq!(
            chat_text_lines("a reply:\n- a list item\n\n    cargo test", 80),
            vec![
                "a reply:".to_string(),
                "- a list item".to_string(),
                String::new(),
                "    cargo test".to_string(),
            ]
        );
    }

    /// The text column stops growing at 100 columns, so a line on a wide terminal never runs the
    /// whole width of the pane and a narrow one still gives the mark its two cells.
    #[test]
    fn text_lines_stop_at_the_text_column() {
        let long = "word ".repeat(60);
        for (width, most) in [(200, 100), (30, 28)] {
            let lines = chat_text_lines(&long, width);
            assert!(lines.len() > 1, "the text wraps at {width} columns");
            for line in lines {
                assert!(
                    UnicodeWidthStr::width(line.as_str()) <= most,
                    "a line of {width} columns draws {} cells",
                    UnicodeWidthStr::width(line.as_str())
                );
            }
        }
    }

    /// A window that cannot hold every line drops whole turns and marks how many it dropped.
    #[test]
    fn window_drops_whole_turns_and_marks_them() {
        let mut state = state_on_chat();
        state.chat.rows.messages = (0..5)
            .map(|index| message(Role::Human, &format!("m{index}")))
            .collect();
        state.chat_view.sending = Some(ChatSending {
            bot: BotId("hello".to_string()),
            text: "m4".to_string(),
            removed: 0,
            started_at: 0,
        });

        // The read never landed, so the pane is loading, and a loading pane frames its composer
        // as every other state with a bot does.
        let rows = chat_window_rows(&state);
        assert_eq!(rows, 13);
        let window = chat_window(&state, chat_width(&state), rows);
        assert_eq!(window[0], ChatLine::Earlier(2));
        assert_eq!(window[1], ChatLine::Blank);
        assert!(
            matches!(
                &window[2],
                ChatLine::Text(TextLine { index: 2, line, first: true, .. }) if line == "m2"
            ),
            "{:?}",
            window[2]
        );
        assert_eq!(window[window.len() - 2], ChatLine::Blank);
        assert_eq!(window[window.len() - 1], ChatLine::Working);
        assert!(window.len() <= rows);
    }

    /// The caption and the composer's rules cost the transcript their own rows, and the blank row
    /// above the composer is kept only while the body can spare it, so a body too short for the
    /// frame gives every row it has to the newest lines.
    #[test]
    fn window_rows_leave_room_for_the_caption_and_the_composer() {
        let mut state = state_on_chat();
        state.chat.last_ok_at = Some(0);
        // Twenty-four terminal rows leave nineteen body rows: the caption's two, the composer's
        // three, the blank row above the composer and thirteen rows of transcript.
        assert_eq!(state.body_rows(), 19);
        assert_eq!(chat_window_rows(&state), 13);

        // A phone in landscape leaves seven body rows, which is under the height the caption and
        // the rules need, so the composer keeps one bare row and the transcript takes the rest.
        state.size = Size { cols: 92, rows: 12 };
        assert!(!chat_composer_framed(&state));
        assert!(!chat_captioned(&state));
        assert_eq!(chat_window_rows(&state), 5);
    }

    /// The folded ask costs the transcript one row while the sidebar holds and the body is tall
    /// enough for the long form, and none anywhere else.
    #[test]
    fn the_folded_ask_costs_the_transcript_one_row() {
        let mut state = State {
            size: Size {
                cols: 140,
                rows: 40,
            },
            ..State::default()
        };
        state.chat_view.bot = Some(BotId("hello".to_string()));
        state.status.rows = status_with(&["hello"]);
        state.chat.last_ok_at = Some(0);
        state.inbox.rows = vec![InboxItem {
            id: ItemId("i1".to_string()),
            bot_id: "hello".to_string(),
            question: "Ship the release?".to_string(),
            state: ItemState::Open,
            ..InboxItem::default()
        }];
        // Forty terminal rows leave thirty-five body rows: the caption's two, the composer's three,
        // the ask's one and the blank row above the composer leave twenty-eight for the transcript.
        assert_eq!(state.body_rows(), 35);
        assert_eq!(chat_window_rows(&state), 28);

        // The same body with the item answered keeps the ask's row for the transcript.
        state.inbox.rows[0].state = ItemState::Answered;
        assert_eq!(chat_window_rows(&state), 29);
    }

    /// The scroll stops at the lines above the window and comes back to the bottom.
    #[test]
    fn scroll_clamps_to_the_lines_above_the_window() {
        let mut state = state_on_chat();
        state.chat.rows.messages = (0..30)
            .map(|index| message(Role::Human, &format!("m{index}")))
            .collect();

        for _ in 0..1_000 {
            update(&mut state, Msg::Key(Key::Up));
        }
        assert_eq!(state.chat_view.scroll_from_bottom, chat_max_scroll(&state));

        for _ in 0..1_000 {
            update(&mut state, Msg::Key(Key::Down));
        }
        assert_eq!(state.chat_view.scroll_from_bottom, 0);
    }
}

#[cfg(test)]
mod verb_tests {
    use super::*;

    /// Sending a verb hands the worker one write and remembers it until its reply lands.
    #[test]
    fn io_12_send_verb_queues_one_write_and_marks_it_pending() {
        let mut state = State::default();
        let effects = send_verb(&mut state, Verb::Pause, BotId("digest".to_string()));
        assert_eq!(
            effects,
            vec![Effect::Verb {
                verb: Verb::Pause,
                bot: BotId("digest".to_string()),
            }]
        );
        assert_eq!(
            state.pending_verbs,
            vec![(Verb::Pause, BotId("digest".to_string()))]
        );
    }

    /// A landed verb clears its pending entry, drops an old verb line and reads the tabs again.
    #[test]
    fn io_12_landed_verb_clears_pending_and_reads_again() {
        let mut state = State {
            pending_verbs: vec![(Verb::Pause, BotId("digest".to_string()))],
            last_error: Some(StatusLine {
                source: Source::Verb,
                text: "old".to_string(),
            }),
            ..State::default()
        };

        let effects = update(
            &mut state,
            Msg::VerbSent {
                verb: Verb::Pause,
                bot: BotId("digest".to_string()),
                outcome: Ok(AnswerOk { warning: None }),
            },
        );

        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, Effect::Fetch { .. } | Effect::FetchRefresh { .. })),
            "{effects:?}"
        );
        assert!(state.pending_verbs.is_empty());
        assert_eq!(state.last_error, None);
    }

    /// A refused verb draws its own line on the status row and asks for no read.
    #[test]
    fn io_12_refused_verb_draws_its_line_and_reads_nothing() {
        let mut state = State {
            pending_verbs: vec![(Verb::Pause, BotId("digest".to_string()))],
            ..State::default()
        };

        let effects = update(
            &mut state,
            Msg::VerbSent {
                verb: Verb::Pause,
                bot: BotId("digest".to_string()),
                outcome: Err(AnswerError {
                    kind: FailKind::Exit(4),
                    refusal: None,
                    rerun: None,
                    line: "bots: bot-disabled".to_string(),
                }),
            },
        );

        assert!(effects.is_empty(), "{effects:?}");
        assert!(state.pending_verbs.is_empty());
        assert_eq!(
            state.last_error,
            Some(StatusLine {
                source: Source::Verb,
                text: "bots: bot-disabled".to_string(),
            })
        );
    }
}

#[cfg(test)]
mod conversation_tests {
    use super::*;

    /// A state with one bot chosen, so a conversation list read has a bot to name.
    fn state_with_hello() -> State {
        let mut state = State::default();
        state.chat_view.bot = Some(BotId("hello".to_string()));
        state
    }

    /// One conversation summary, with the name and the time the list carries.
    fn summary(name: &str, at: &str) -> ConversationSummary {
        ConversationSummary {
            conversation_id: name.to_string(),
            last_message_at: at.to_string(),
        }
    }

    /// The read is issued for the chosen bot, and a second ask waits for the first reply.
    #[test]
    fn io_33_list_reads_the_chosen_bot_once_at_a_time() {
        let mut state = state_with_hello();

        assert_eq!(
            list_conversations(&mut state),
            vec![Effect::ListConversations {
                bot: BotId("hello".to_string()),
            }]
        );
        assert!(state.chat_view.listing);
        assert!(list_conversations(&mut state).is_empty());
    }

    /// A list that landed for the chosen bot is kept, so a picker can draw it.
    #[test]
    fn io_33_a_landed_list_is_kept_for_its_bot() {
        let mut state = state_with_hello();
        list_conversations(&mut state);
        let listed = vec![
            summary("standup", "2026-11-25T21:10:00.000Z"),
            summary("hello", "2026-11-25T21:04:00.000Z"),
        ];

        let effects = update(
            &mut state,
            Msg::ConversationsListed {
                bot: BotId("hello".to_string()),
                outcome: Ok(Read {
                    payload: Payload::Conversations(listed.clone()),
                    warning: None,
                }),
            },
        );

        assert!(effects.is_empty(), "{effects:?}");
        assert!(!state.chat_view.listing);
        assert_eq!(state.chat_view.conversations, listed);
        assert_eq!(
            state.chat_view.conversations_for,
            Some(BotId("hello".to_string()))
        );
    }

    /// A list that landed for another bot is dropped, so the chosen bot keeps its own conversations.
    #[test]
    fn io_33_a_list_for_another_bot_is_dropped() {
        let mut state = state_with_hello();
        list_conversations(&mut state);

        update(
            &mut state,
            Msg::ConversationsListed {
                bot: BotId("digest".to_string()),
                outcome: Ok(Read {
                    payload: Payload::Conversations(vec![summary(
                        "digest",
                        "2026-11-25T21:10:00.000Z",
                    )]),
                    warning: None,
                }),
            },
        );

        assert!(!state.chat_view.listing);
        assert!(state.chat_view.conversations.is_empty());
        assert_eq!(state.chat_view.conversations_for, None);
    }

    /// A refused list read draws its line and leaves the picker's rows as they were.
    #[test]
    fn io_33_a_refused_list_draws_its_line() {
        let mut state = state_with_hello();
        list_conversations(&mut state);
        let rows = crate::state::picker_rows(&state);

        let effects = on_conversations_listed(
            &mut state,
            BotId("hello".to_string()),
            Err(ReadError {
                kind: FailKind::Exit(2),
                line: "bots: chat takes no --list".to_string(),
            }),
        );

        assert!(effects.is_empty(), "{effects:?}");
        assert_eq!(
            state.last_error,
            Some(StatusLine {
                source: Source::Read(Surface::Chat),
                text: "bots: chat takes no --list".to_string(),
            })
        );
        assert!(!state.chat_view.listing);
        assert_eq!(crate::state::picker_rows(&state), rows);
    }
}

#[cfg(test)]
mod named_conversation_tests {
    use super::*;

    /// A state on the chat tab with the hello bot chosen and one named conversation picked.
    fn state_on_chat(conversation: Option<&str>) -> State {
        let mut state = State {
            size: Size { cols: 80, rows: 24 },
            active_tab: Tab::Chat,
            ..State::default()
        };
        state.chat_view.bot = Some(BotId("hello".to_string()));
        state.chat_view.conversation = conversation.map(str::to_string);
        state
    }

    /// The chat read one effect list carries, so a test names the read the pane issued.
    fn chat_read(effects: &[Effect]) -> Vec<&Effect> {
        effects
            .iter()
            .filter(|effect| {
                matches!(
                    effect,
                    Effect::Fetch {
                        surface: Surface::Chat,
                        ..
                    } | Effect::FetchConversation { .. }
                )
            })
            .collect()
    }

    /// A chosen conversation is read and sent by its own name, never as the bot's own conversation.
    #[test]
    fn io_33_a_named_conversation_reads_and_sends_by_name() {
        let mut state = state_on_chat(Some("standup"));
        let effects = refresh(&mut state);
        assert_eq!(
            chat_read(&effects),
            vec![&Effect::FetchConversation {
                bot: BotId("hello".to_string()),
                conversation: "standup".to_string(),
                generation: 1,
            }]
        );

        update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(state.chat_view.mode, ChatMode::Typing);
        for c in "hi".chars() {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(
            effects,
            vec![Effect::ChatSendTo {
                bot: BotId("hello".to_string()),
                conversation: "standup".to_string(),
                text: "hi".to_string(),
            }]
        );
    }

    /// With no name picked the chat pane reads and sends to the bot's own conversation as it did before.
    #[test]
    fn io_33_the_bots_own_conversation_reads_as_before() {
        let mut state = state_on_chat(None);
        let effects = refresh(&mut state);
        assert_eq!(
            chat_read(&effects),
            vec![&Effect::Fetch {
                surface: Surface::Chat,
                bot: Some(BotId("hello".to_string())),
                generation: 1,
            }]
        );

        update(&mut state, Msg::Key(Key::Enter));
        for c in "hi".chars() {
            update(&mut state, Msg::Key(Key::Char(c)));
        }
        let effects = update(&mut state, Msg::Key(Key::Enter));
        assert_eq!(
            effects,
            vec![Effect::ChatSend {
                bot: BotId("hello".to_string()),
                text: "hi".to_string(),
            }]
        );
    }
}
