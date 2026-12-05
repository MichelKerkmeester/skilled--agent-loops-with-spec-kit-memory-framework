// ───────────────────────────────────────────────────────────────────
// MODULE: Help
// ───────────────────────────────────────────────────────────────────

//! The help panel's data, groups and lines.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use unicode_width::UnicodeWidthStr;

use crate::ids::Tab;
use crate::keys::{self, Cond, Context, FooterLine};
use crate::style::metrics::{
    HELP_CELL, HELP_DESCRIPTION_MIN, PANEL_MARGIN, PANEL_MAX_COLS, PANEL_PADDING,
};
use crate::text::wrap;

use super::{cond_with, help_stack, State};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The help panel's scroll, the first text row it draws.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Help {
    /// The first text row the panel draws.
    pub scroll: usize,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The labels one help group lists: the rows a stack and a set of facts bind, one footer line at a time, each label once.
pub(crate) fn help_labels(stack: &[Context], facts: &[Cond]) -> Vec<&'static str> {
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
