// ───────────────────────────────────────────────────────────────────
// MODULE: Shared Names
// ───────────────────────────────────────────────────────────────────

//! The names every module shares: ids, the epoch clock, the tabs and the surfaces. It imports nothing from the crate.

// ───────────────────────────────────────────────────────────────────
// 1. TYPES
// ───────────────────────────────────────────────────────────────────

/// Milliseconds since the Unix epoch, UTC.
pub type EpochMs = i64;

/// An inbox item's id, the selection key and the only target an answer carries.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Deserialize)]
#[serde(transparent)]
pub struct ItemId(pub String);

/// A routine's bot id, the selection key inside one checkout.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Deserialize)]
#[serde(transparent)]
pub struct BotId(pub String);

/// The four tabs in Alt+1..4 order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tab {
    /// The activity tab.
    #[default]
    Activity,
    /// The inbox tab.
    Inbox,
    /// The routines tab.
    Routines,
    /// The chat tab, the one the screen opens on, which reads the chosen bot's conversation.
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

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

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
