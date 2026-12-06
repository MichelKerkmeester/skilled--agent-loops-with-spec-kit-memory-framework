// ───────────────────────────────────────────────────────────────────
// MODULE: Desktop Notifications
// ───────────────────────────────────────────────────────────────────

// Copyright 2025 OpenAI
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// The source project's NOTICE file reads, verbatim:
//
// OpenAI Codex
// Copyright 2025 OpenAI
//
// This project includes code derived from [Ratatui](https://github.com/ratatui/ratatui), licensed under the MIT license.
// Copyright (c) 2016-2022 Florian Dehau
// Copyright (c) 2023-2025 The Ratatui Developers
//
// Lifted from OpenAI Codex, codex-rs/tui/src/notifications/osc.rs at commit
// 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc. The licence text is in
// .skilled/skills/system-skilled-bots/THIRD-PARTY-NOTICES.md.
//
// This file was changed from the source: this header and the section banners
// were added; `ratatui::crossterm::execute` became `crossterm::execute`; the
// capabilities that came from `crate::terminal_capabilities` are written here
// as a `TERM_PROGRAM` allow-list with a tmux check and a non-terminal check,
// together with the tmux wrap; the OSC 777 form and its title were dropped, so
// only OSC 9 is posted; `notify` writes to the writer it is given rather than
// to stdout; `passes_through_tmux` was added so the caller can ring the bell
// after a wrapped sequence; the items are public to the crate's callers; the
// tests use the standard `assert_eq!`, the OSC 777 snapshot test was dropped
// with that form and the Ghostty test keeps only its OSC 9 case; two tests
// of this crate's own were added, the terminal check and the manifest licence;
// and Kitty, which sets no `TERM_PROGRAM`, is found by its `TERM` or window id
// and gets Kitty's own OSC 99 form, written here from Kitty's protocol notes.

//! Writes terminal desktop notifications, wrapping the OSC sequence for tmux when needed.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::ffi::OsStr;
use std::fmt;
use std::io;
use std::io::IsTerminal;

use crossterm::execute;
use crossterm::Command;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The terminals known to show an OSC 9 notification, by their `TERM_PROGRAM` value, each with
/// the most body bytes it shows. Any other terminal gets the plain bell.
const OSC9_TERMINALS: &[(&str, usize)] = &[
    ("iTerm.app", usize::MAX),
    ("WezTerm", usize::MAX),
    ("ghostty", 255),
];

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// What the terminal the screen runs in does with a notification sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotificationCapabilities {
    /// The most body bytes the terminal shows; a longer body is cut with an ellipsis.
    pub max_body_bytes: usize,
    /// Whether the sequence must pass through tmux to reach the terminal outside it.
    pub dcs_passthrough: bool,
    /// Whether the terminal is Kitty, which takes the OSC 99 form instead of OSC 9.
    pub kitty: bool,
}

/// Posts OSC 9 notifications on a terminal that shows them.
#[derive(Debug)]
pub struct OscBackend {
    max_body_bytes: usize,
    dcs_passthrough: bool,
    kitty: bool,
}

struct PostNotification<'a> {
    message: &'a str,
    max_body_bytes: usize,
    dcs_passthrough: bool,
    kitty: bool,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl NotificationCapabilities {
    /// The capabilities of the terminal this process writes to, or `None` when it shows no
    /// notification and the plain bell is the fallback.
    pub fn detect() -> Option<Self> {
        let terminal = io::stdout().is_terminal();
        Self::from_env(
            terminal,
            std::env::var_os("TERM_PROGRAM").as_deref(),
            std::env::var_os("TMUX").as_deref(),
        )
        .or_else(|| {
            Self::from_kitty_env(
                terminal,
                std::env::var_os("TERM").as_deref(),
                std::env::var_os("KITTY_WINDOW_ID").as_deref(),
            )
        })
    }

    /// The capabilities for a stdout, a `TERM_PROGRAM` value and a `TMUX` value.
    ///
    /// A stdout that is not a terminal never gets an escape sequence. Inside tmux the terminal
    /// outside is not known, so the sequence is wrapped for tmux to pass through, at no body
    /// limit. Outside tmux only a terminal on the allow-list gets a sequence.
    pub fn from_env(
        stdout_is_terminal: bool,
        term_program: Option<&OsStr>,
        tmux: Option<&OsStr>,
    ) -> Option<Self> {
        if !stdout_is_terminal {
            return None;
        }
        if tmux.is_some_and(|value| !value.is_empty()) {
            return Some(Self {
                max_body_bytes: usize::MAX,
                dcs_passthrough: true,
                kitty: false,
            });
        }
        let program = term_program?.to_str()?;
        OSC9_TERMINALS
            .iter()
            .find(|(name, _)| *name == program)
            .map(|(_, max_body_bytes)| Self {
                max_body_bytes: *max_body_bytes,
                dcs_passthrough: false,
                kitty: false,
            })
    }
}

impl NotificationCapabilities {
    /// The capabilities of a Kitty terminal, found by its `TERM` of `xterm-kitty` or a set
    /// `KITTY_WINDOW_ID`, since Kitty sets no `TERM_PROGRAM`. A stdout that is not a terminal
    /// gets nothing.
    pub fn from_kitty_env(
        stdout_is_terminal: bool,
        term: Option<&OsStr>,
        kitty_window_id: Option<&OsStr>,
    ) -> Option<Self> {
        let named = term.and_then(OsStr::to_str) == Some("xterm-kitty");
        let windowed = kitty_window_id.is_some_and(|value| !value.is_empty());
        (stdout_is_terminal && (named || windowed)).then_some(Self {
            max_body_bytes: usize::MAX,
            dcs_passthrough: false,
            kitty: true,
        })
    }
}

impl OscBackend {
    /// A backend for a terminal with these capabilities.
    pub fn new(capabilities: NotificationCapabilities) -> Self {
        Self {
            max_body_bytes: capabilities.max_body_bytes,
            dcs_passthrough: capabilities.dcs_passthrough,
            kitty: capabilities.kitty,
        }
    }

    /// A backend for the terminal this process writes to, or `None` when it shows no
    /// notification.
    pub fn detect() -> Option<Self> {
        NotificationCapabilities::detect().map(Self::new)
    }

    /// Whether the notification is wrapped for tmux, which drops it unless the operator allowed
    /// passthrough, so the caller still rings the plain bell after it.
    pub fn passes_through_tmux(&self) -> bool {
        self.dcs_passthrough
    }

    /// Writes one notification for `message` to `out` and flushes it.
    pub fn notify<W: io::Write>(&mut self, out: &mut W, message: &str) -> io::Result<()> {
        execute!(
            out,
            PostNotification {
                message,
                max_body_bytes: self.max_body_bytes,
                dcs_passthrough: self.dcs_passthrough,
                kitty: self.kitty,
            }
        )
    }
}

impl Command for PostNotification<'_> {
    fn write_ansi(&self, f: &mut impl fmt::Write) -> fmt::Result {
        let mut body: String = self
            .message
            .chars()
            .map(|c| match c {
                c if c.is_control() => ' ',
                c => c,
            })
            .collect();
        if body.len() > self.max_body_bytes {
            body.truncate(body.floor_char_boundary(self.max_body_bytes - '…'.len_utf8()));
            body.push('…');
        }
        // Kitty reads its own form, a payload after an empty metadata field ended by ST.
        let sequence = if self.kitty {
            format!("\x1b]99;;{body}\x1b\\")
        } else {
            format!("\x1b]9;{body}\x07")
        };
        if self.dcs_passthrough {
            f.write_str(&escaped_dcs(&sequence))
        } else {
            f.write_str(&sequence)
        }
    }

    #[cfg(windows)]
    fn execute_winapi(&self) -> io::Result<()> {
        Err(std::io::Error::other(
            "tried to execute PostNotification using WinAPI; use ANSI instead",
        ))
    }

    #[cfg(windows)]
    fn is_ansi_code_supported(&self) -> bool {
        true
    }
}

/// Wraps a sequence for tmux to pass through: every escape inside is doubled, and the whole sits
/// in a `tmux;` device control string.
fn escaped_dcs(sequence: &str) -> String {
    format!("\x1bPtmux;{}\x1b\\", sequence.replace('\x1b', "\x1b\x1b"))
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use crossterm::Command;

    use super::NotificationCapabilities;
    use super::PostNotification;

    #[test]
    fn post_notification_writes_plain_osc9_sequence() {
        let message = "a".repeat(2048);
        let mut ansi = String::new();
        let command = PostNotification {
            message: &message,
            max_body_bytes: usize::MAX,
            dcs_passthrough: false,
            kitty: false,
        };

        command
            .write_ansi(&mut ansi)
            .expect("OSC 9 command should format");

        assert_eq!(ansi, format!("\u{1b}]9;{message}\u{7}"));
    }

    #[test]
    fn long_approval_in_ghostty_fits_the_notification_body() {
        // The next UTF-8 character crosses the cutoff for the ellipsis.
        let prefix = format!("Approval requested: {}", "a".repeat(231));
        let message = format!("{prefix}🦀{}", "b".repeat(2048));
        let mut ansi = String::new();
        PostNotification {
            message: &message,
            max_body_bytes: 255,
            dcs_passthrough: false,
            kitty: false,
        }
        .write_ansi(&mut ansi)
        .expect("format Ghostty notification");
        assert_eq!(ansi, format!("\x1b]9;{prefix}…\x07"));
    }

    #[test]
    fn post_notification_writes_tmux_dcs_wrapped_osc9_sequence() {
        let mut ansi = String::new();
        let command = PostNotification {
            message: "done",
            max_body_bytes: usize::MAX,
            dcs_passthrough: true,
            kitty: false,
        };

        command
            .write_ansi(&mut ansi)
            .expect("OSC 9 command should format");

        assert_eq!(ansi, "\u{1b}Ptmux;\u{1b}\u{1b}]9;done\u{7}\u{1b}\\");
    }

    #[test]
    fn post_notification_keeps_control_characters_out_of_osc9_body() {
        let mut ansi = String::new();
        let command = PostNotification {
            message: "before\x07\x1bafter",
            max_body_bytes: usize::MAX,
            dcs_passthrough: true,
            kitty: false,
        };

        command
            .write_ansi(&mut ansi)
            .expect("OSC 9 command should format");

        assert_eq!(
            ansi,
            "\u{1b}Ptmux;\u{1b}\u{1b}]9;before  after\u{7}\u{1b}\\"
        );
    }

    #[test]
    fn tx_01_only_a_listed_terminal_or_tmux_on_a_tty_gets_a_sequence() {
        let os = |value: &'static str| Some(OsStr::new(value));
        for program in ["iTerm.app", "WezTerm"] {
            assert_eq!(
                NotificationCapabilities::from_env(true, os(program), None),
                Some(NotificationCapabilities {
                    max_body_bytes: usize::MAX,
                    dcs_passthrough: false,
                    kitty: false,
                }),
                "{program}"
            );
        }
        assert_eq!(
            NotificationCapabilities::from_env(true, os("ghostty"), None),
            Some(NotificationCapabilities {
                max_body_bytes: 255,
                dcs_passthrough: false,
                kitty: false,
            })
        );
        for program in ["Apple_Terminal", "vscode", ""] {
            assert_eq!(
                NotificationCapabilities::from_env(true, os(program), None),
                None,
                "{program:?} is not on the allow-list"
            );
        }
        assert_eq!(NotificationCapabilities::from_env(true, None, None), None);
        assert_eq!(
            NotificationCapabilities::from_env(true, os("tmux"), os("/tmp/tmux-501/default,1,0")),
            Some(NotificationCapabilities {
                max_body_bytes: usize::MAX,
                dcs_passthrough: true,
                kitty: false,
            })
        );
        assert_eq!(
            NotificationCapabilities::from_env(true, os("Apple_Terminal"), os("")),
            None,
            "an empty TMUX is not tmux"
        );
        for (program, tmux) in [
            (os("iTerm.app"), None),
            (os("ghostty"), None),
            (os("tmux"), os("/tmp/tmux-501/default,1,0")),
        ] {
            assert_eq!(
                NotificationCapabilities::from_env(false, program, tmux),
                None,
                "a stdout that is not a terminal never gets a sequence"
            );
        }
    }

    /// This file is Apache-2.0 inside an MIT crate, so the manifest's licence field names both.
    #[test]
    fn tx_01_the_manifest_licence_names_this_files_licence() {
        let manifest = include_str!("../Cargo.toml");
        let field = manifest
            .lines()
            .find_map(|line| line.trim().strip_prefix("license = "))
            .expect("the manifest has a licence field");
        let ids: Vec<&str> = field.trim_matches('"').split(" AND ").collect();
        assert!(ids.contains(&"MIT"), "the crate stays MIT: {field}");
        assert!(
            ids.contains(&"Apache-2.0"),
            "the ported file is Apache-2.0: {field}"
        );
    }
}
