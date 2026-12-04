// ───────────────────────────────────────────────────────────────────
// MODULE: Clipboard
// ───────────────────────────────────────────────────────────────────

//! Where a copy goes: the local clipboard tool, the tmux paste buffer inside tmux, and OSC 52 over
//! SSH, chosen from the environment the screen runs in.
//!
//! Every tool is a child process run through `cli::run_helper`, and OSC 52 is a sequence the screen
//! writes, so the crate takes no clipboard library.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use crate::cli::run_helper;

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// One clipboard tool: the name a toast gives it, the program and its arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    /// The name the toast gives the path.
    pub label: String,
    /// The program to run.
    pub program: String,
    /// Its arguments.
    pub args: Vec<String>,
}

/// The paths one copy takes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Clipboard {
    /// The local tools in the order they are tried; the first that works takes the copy.
    pub local: Vec<Tool>,
    /// The tmux paste buffer, taken as well inside tmux.
    pub tmux: Option<Tool>,
    /// Whether the copy goes out as OSC 52, which a terminal over SSH puts on its own clipboard.
    pub osc52: bool,
}

/// What one copy did: the paths that took it and the ones that failed, each named.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Copied {
    /// The characters copied.
    pub chars: usize,
    /// The paths that took the copy.
    pub via: Vec<String>,
    /// Why each failed path failed.
    pub failed: Vec<String>,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

fn tool(label: &str, program: &str, args: &[&str]) -> Tool {
    Tool {
        label: label.to_string(),
        program: program.to_string(),
        args: args.iter().map(|arg| arg.to_string()).collect(),
    }
}

impl Clipboard {
    /// The paths for an environment read through `var`, on macOS or not.
    ///
    /// Over SSH (`SSH_CONNECTION` set) the local tools would copy on the remote host, so the copy
    /// goes out as OSC 52 instead. Otherwise macOS takes `pbcopy`, and Linux takes `wl-copy` under
    /// Wayland, then `xclip`, then `xsel`. Inside tmux (`TMUX` set) the tmux paste buffer takes the
    /// copy too.
    pub fn plan(var: impl Fn(&str) -> Option<String>, macos: bool) -> Clipboard {
        let set = |name: &str| var(name).is_some_and(|value| !value.is_empty());
        let osc52 = set("SSH_CONNECTION");
        let local = if osc52 {
            Vec::new()
        } else if macos {
            vec![tool("pbcopy", "pbcopy", &[])]
        } else {
            let mut tools = Vec::new();
            if set("WAYLAND_DISPLAY") {
                tools.push(tool("wl-copy", "wl-copy", &[]));
            }
            tools.push(tool("xclip", "xclip", &["-selection", "clipboard"]));
            tools.push(tool("xsel", "xsel", &["--clipboard", "--input"]));
            tools
        };
        let tmux = set("TMUX").then(|| tool("tmux", "tmux", &["load-buffer", "-"]));
        Clipboard { local, tmux, osc52 }
    }

    /// The paths for the environment this process runs in.
    pub fn from_env() -> Clipboard {
        Clipboard::plan(|name| std::env::var(name).ok(), cfg!(target_os = "macos"))
    }

    /// Runs the tools for one copy: the first local tool that works, then the tmux buffer. The
    /// OSC 52 sequence is written by the caller, which owns the terminal, and counted here when
    /// `osc52_written` says it went out.
    pub fn run_tools(&self, text: &str, osc52_written: bool) -> Copied {
        let mut copied = Copied {
            chars: text.chars().count(),
            ..Copied::default()
        };
        if osc52_written {
            copied.via.push("OSC 52".to_string());
        }
        let mut local_failures = Vec::new();
        for one in &self.local {
            match run_helper(&one.program, &one.args, Some(text)) {
                Ok(()) => {
                    copied.via.push(one.label.clone());
                    local_failures.clear();
                    break;
                }
                Err(reason) => local_failures.push(reason),
            }
        }
        copied.failed.extend(local_failures);
        if let Some(tmux) = &self.tmux {
            match run_helper(&tmux.program, &tmux.args, Some(text)) {
                Ok(()) => copied.via.push(tmux.label.clone()),
                Err(reason) => copied.failed.push(reason),
            }
        }
        copied
    }
}

/// The OSC 52 sequence that puts `text` on the terminal's clipboard.
pub fn osc52(text: &str) -> String {
    format!("\x1b]52;c;{}\x07", base64(text.as_bytes()))
}

/// Standard base64 with padding, which OSC 52 carries.
fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (at, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if at <= chunk.len() {
                out.push(char::from(TABLE[((n >> shift) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The toast a copy leaves: the paths that took it, or why it failed.
pub fn toast_text(copied: &Copied) -> (String, bool) {
    if copied.via.is_empty() {
        let why = if copied.failed.is_empty() {
            "no clipboard tool".to_string()
        } else {
            copied.failed.join(", ")
        };
        return (format!("Copy failed: {why}"), true);
    }
    let what = crate::text::count(copied.chars, "character", "characters");
    (
        format!("Copied {what} with {}", copied.via.join(" and ")),
        false,
    )
}

// ───────────────────────────────────────────────────────────────────
// 4. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        }
    }

    fn labels(tools: &[Tool]) -> Vec<&str> {
        tools.iter().map(|one| one.label.as_str()).collect()
    }

    #[test]
    fn tx_26_the_copy_path_follows_the_environment() {
        let mac = Clipboard::plan(env(&[]), true);
        assert_eq!(labels(&mac.local), vec!["pbcopy"]);
        assert!(!mac.osc52 && mac.tmux.is_none());
        let wayland = Clipboard::plan(env(&[("WAYLAND_DISPLAY", "wayland-0")]), false);
        assert_eq!(labels(&wayland.local), vec!["wl-copy", "xclip", "xsel"]);
        let x11 = Clipboard::plan(env(&[]), false);
        assert_eq!(labels(&x11.local), vec!["xclip", "xsel"]);
        let tmux = Clipboard::plan(env(&[("TMUX", "/tmp/tmux-1/default,1,0")]), true);
        assert_eq!(tmux.tmux.map(|one| one.label), Some("tmux".to_string()));
        let ssh = Clipboard::plan(env(&[("SSH_CONNECTION", "10.0.0.1 22 10.0.0.2 22")]), true);
        assert!(ssh.osc52);
        assert!(ssh.local.is_empty(), "over SSH no local tool copies");
    }

    #[test]
    fn tx_26_osc52_carries_the_text_in_base64() {
        assert_eq!(osc52("hi"), "\x1b]52;c;aGk=\x07");
        assert_eq!(base64(b"abc"), "YWJj");
        assert_eq!(base64(b"ab"), "YWI=");
        assert_eq!(base64("中".as_bytes()), "5Lit");
    }

    #[test]
    fn tx_26_the_toast_names_the_path_or_the_failure() {
        let ok = Copied {
            chars: 12,
            via: vec!["pbcopy".to_string(), "tmux".to_string()],
            failed: Vec::new(),
        };
        assert_eq!(
            toast_text(&ok),
            (
                "Copied 12 characters with pbcopy and tmux".to_string(),
                false
            )
        );
        let failed = Copied {
            chars: 3,
            via: Vec::new(),
            failed: vec!["xclip not found".to_string(), "xsel not found".to_string()],
        };
        assert_eq!(
            toast_text(&failed),
            (
                "Copy failed: xclip not found, xsel not found".to_string(),
                true
            )
        );
    }

    #[test]
    fn tx_26_a_missing_tool_falls_to_the_next_and_its_failure_is_named() {
        let clipboard = Clipboard {
            local: vec![
                tool("first", "/nonexistent/bots-tui-no-such-tool", &[]),
                tool("second", "true", &[]),
            ],
            tmux: Some(tool("tmux", "false", &[])),
            osc52: false,
        };
        let copied = clipboard.run_tools("abc", false);
        assert_eq!(copied.via, vec!["second".to_string()]);
        assert_eq!(copied.failed, vec!["false exited 1".to_string()]);
    }
}
