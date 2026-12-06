// ───────────────────────────────────────────────────────────────────
// MODULE: External Editor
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
// Lifted from OpenAI Codex, codex-rs/tui/src/external_editor.rs at commit
// 7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc. The licence text is in
// .skilled/skills/system-skilled-bots/THIRD_PARTY_NOTICES.md.
//
// This file was changed from the source: this header and the section banners
// were added; `tokio::process::Command` became `std::process::Command`, so the
// editor runs and is waited for on the calling thread; `tempfile::Builder`
// became a file made with `create_new` and mode 0600 under the system temporary
// folder, named `bots-ui-draft-<pid>-<n>.md` and removed on every return path,
// with a sweep that removes the drafts a crashed screen left; `shlex::split`
// became an in-file split on whitespace that keeps quoted parts whole;
// `which::which` and the Windows branches were dropped, as was the
// sandbox-policy editor directory and its `codex_protocol` types, because this
// screen writes only to the temporary folder; `color_eyre`'s `Report` and
// `Result` became `EditorError` and `std::result::Result`; `thiserror::Error`
// became a hand-written `Display` and `Error`; an empty `VISUAL` counts as unset,
// so `EDITOR` is read after it; the editor's stdin is the real terminal the
// crate's input interposer saved, rather than the screen's own stdin; and the
// tests use a static mutex, `assert_eq!` and a scratch folder in place of
// `serial_test`, `pretty_assertions` and `tempfile`.

//! Opens the chat draft in the operator's own editor: the draft goes to an owner-only temporary
//! file, `VISUAL` or else `EDITOR` runs on it with the terminal handed over, and the file comes
//! back as the draft and is removed.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::env;
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The start of every draft file's name, followed by the screen's pid.
const PREFIX: &str = "bots-ui-draft-";

/// How many draft files this process has made, so each one is a new name.
static COUNT: AtomicUsize = AtomicUsize::new(0);

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// Why the draft did not come back from the editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorError {
    /// Neither `VISUAL` nor `EDITOR` names an editor.
    MissingEditor,
    /// The editor command opens a quote it never closes.
    ParseFailed,
    /// The editor command holds no word.
    EmptyCommand,
    /// The draft file could not be written or read, or the editor did not start.
    Io(String),
    /// The editor exited with a status other than success.
    Exited(String),
}

/// The draft file, removed when it goes out of scope, so every return path leaves no file.
struct DraftFile {
    path: PathBuf,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl std::fmt::Display for EditorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EditorError::MissingEditor => write!(f, "neither VISUAL nor EDITOR is set"),
            EditorError::ParseFailed => write!(f, "failed to parse editor command"),
            EditorError::EmptyCommand => write!(f, "editor command is empty"),
            EditorError::Io(error) => write!(f, "{error}"),
            EditorError::Exited(status) => write!(f, "editor exited with {status}"),
        }
    }
}

impl std::error::Error for EditorError {}

impl Drop for DraftFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// The editor command from the environment: `VISUAL` when it holds a word, else `EDITOR`.
///
/// # Errors
///
/// Returns `MissingEditor` when neither is set, `ParseFailed` for an unclosed quote and
/// `EmptyCommand` when the command holds no word.
pub fn resolve_editor_command() -> Result<Vec<String>, EditorError> {
    let visual = env::var("VISUAL").ok().filter(|raw| !raw.trim().is_empty());
    let raw = visual
        .or_else(|| env::var("EDITOR").ok())
        .ok_or(EditorError::MissingEditor)?;
    let parts = split(&raw).ok_or(EditorError::ParseFailed)?;
    if parts.is_empty() {
        return Err(EditorError::EmptyCommand);
    }
    Ok(parts)
}

/// Splits an editor command on whitespace, keeping a single-quoted or double-quoted part whole
/// and letting a backslash outside single quotes keep the next character. Absent for an unclosed
/// quote.
fn split(raw: &str) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                in_word = true;
                loop {
                    match chars.next()? {
                        '\'' => break,
                        other => word.push(other),
                    }
                }
            }
            '"' => {
                in_word = true;
                loop {
                    match chars.next()? {
                        '"' => break,
                        '\\' => word.push(chars.next()?),
                        other => word.push(other),
                    }
                }
            }
            '\\' => {
                in_word = true;
                word.push(chars.next()?);
            }
            c if c.is_whitespace() => {
                if in_word {
                    parts.push(std::mem::take(&mut word));
                    in_word = false;
                }
            }
            c => {
                in_word = true;
                word.push(c);
            }
        }
    }
    if in_word {
        parts.push(word);
    }
    Some(parts)
}

/// The path of this process's next draft file in `dir`.
fn draft_path(dir: &Path) -> PathBuf {
    let n = COUNT.fetch_add(1, Ordering::SeqCst);
    dir.join(format!("{PREFIX}{}-{n}.md", std::process::id()))
}

/// Writes `seed` to a new owner-only draft file in the temporary folder, runs the editor command
/// on it and returns what the file holds once the editor exits. The file is removed on every
/// return path.
///
/// # Errors
///
/// Returns `EmptyCommand` for an empty command, `Io` when the file cannot be made, written or
/// read or the editor does not start, and `Exited` when the editor exits without success.
pub fn run_editor(seed: &str, editor_cmd: &[String]) -> Result<String, EditorError> {
    let Some((program, args)) = editor_cmd.split_first() else {
        return Err(EditorError::EmptyCommand);
    };
    let path = draft_path(&env::temp_dir());
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .map_err(|error| EditorError::Io(format!("the draft file did not open: {error}")))?;
    let draft = DraftFile { path };
    file.write_all(seed.as_bytes())
        .map_err(|error| EditorError::Io(format!("the draft file did not write: {error}")))?;
    drop(file);

    let status = Command::new(program)
        .args(args)
        .arg(&draft.path)
        .stdin(crate::input::terminal_stdin())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|error| EditorError::Io(format!("{program} did not start: {error}")))?;
    if !status.success() {
        let status = match status.code() {
            Some(code) => format!("status {code}"),
            None => "a signal".to_string(),
        };
        return Err(EditorError::Exited(status));
    }
    fs::read_to_string(&draft.path)
        .map_err(|error| EditorError::Io(format!("the draft file did not read: {error}")))
}

/// Removes every draft file in `dir` whose screen is no longer running, so a screen that crashed
/// with its editor open leaves no draft past the next start. A file of a live screen, this one
/// included, is kept.
pub fn sweep_stale_drafts(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name
            .to_str()
            .and_then(|name| name.strip_prefix(PREFIX))
            .and_then(|rest| rest.split('-').next())
            .and_then(|pid| pid.parse::<libc::pid_t>().ok())
        else {
            continue;
        };
        if pid <= 0 || !gone(pid) {
            continue;
        }
        let _ = fs::remove_file(entry.path());
    }
}

/// Whether no process holds this pid.
fn gone(pid: libc::pid_t) -> bool {
    // SAFETY: signal 0 sends nothing; the call only asks whether the pid names a process.
    let alive = unsafe { libc::kill(pid, 0) } == 0;
    !alive && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt as _;
    use std::sync::Mutex;

    /// Held by every test that sets `VISUAL` or `EDITOR` or runs an editor, so no two change the
    /// variables at once and a check for left drafts never sees another test's draft in flight.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    /// Puts `VISUAL` and `EDITOR` back as they were when it goes out of scope.
    struct EnvGuard {
        visual: Option<String>,
        editor: Option<String>,
    }

    impl EnvGuard {
        fn new() -> Self {
            Self {
                visual: env::var("VISUAL").ok(),
                editor: env::var("EDITOR").ok(),
            }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            restore_env("VISUAL", self.visual.take());
            restore_env("EDITOR", self.editor.take());
        }
    }

    fn restore_env(key: &str, value: Option<String>) {
        // SAFETY: every test that changes these variables holds `ENV_LOCK`.
        match value {
            Some(val) => unsafe { env::set_var(key, val) },
            None => unsafe { env::remove_var(key) },
        }
    }

    /// A scratch folder named for this process and the test, removed when the test ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir =
                env::temp_dir().join(format!("bots-tui-editor-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("the scratch folder is created");
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Writes an executable shell script.
    fn write_executable(path: &Path, text: &str) {
        fs::write(path, text).expect("the script is written");
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("the script runs");
    }

    #[test]
    fn resolve_editor_prefers_visual() {
        let _lock = ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let _guard = EnvGuard::new();
        unsafe {
            env::set_var("VISUAL", "vis");
            env::set_var("EDITOR", "ed");
        }
        let cmd = resolve_editor_command().expect("an editor");
        assert_eq!(cmd, vec!["vis".to_string()]);
    }

    #[test]
    fn resolve_editor_errors_when_unset() {
        let _lock = ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let _guard = EnvGuard::new();
        unsafe {
            env::remove_var("VISUAL");
            env::remove_var("EDITOR");
        }
        assert_eq!(resolve_editor_command(), Err(EditorError::MissingEditor));
    }

    /// An empty `VISUAL` counts as unset, so `EDITOR` is the editor.
    #[test]
    fn tx_15_an_empty_visual_falls_back_to_editor() {
        let _lock = ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let _guard = EnvGuard::new();
        unsafe {
            env::set_var("VISUAL", " ");
            env::set_var("EDITOR", "code --wait");
        }
        assert_eq!(
            resolve_editor_command(),
            Ok(vec!["code".to_string(), "--wait".to_string()])
        );
    }

    /// The split keeps quoted parts whole and an escaped space in its word, and refuses an
    /// unclosed quote.
    #[test]
    fn tx_15_the_command_splits_like_a_shell_word_list() {
        assert_eq!(
            split(r#"'/Applications/My Editor' --wait "a b" c\ d"#),
            Some(vec![
                "/Applications/My Editor".to_string(),
                "--wait".to_string(),
                "a b".to_string(),
                "c d".to_string(),
            ])
        );
        assert_eq!(split("  "), Some(Vec::new()));
        assert_eq!(split("vim 'open"), None);
    }

    #[test]
    fn run_editor_returns_updated_content() {
        let _lock = ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let dir = Scratch::new("updated");
        let script_path = dir.0.join("edit.sh");
        write_executable(&script_path, "#!/bin/sh\nprintf \"edited\" > \"$1\"\n");

        let cmd = vec![script_path.to_string_lossy().to_string()];
        let result = run_editor("seed", &cmd).expect("the editor ran");
        assert_eq!(result, "edited".to_string());
    }

    /// The draft file is owner-only while the editor runs, takes the command's own arguments
    /// before it, and is removed after the editor exits, on success and on failure alike.
    #[test]
    fn tx_15_the_draft_file_is_owner_only_and_removed_on_every_path() {
        let _lock = ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let dir = Scratch::new("paths");
        let seen = dir.0.join("seen.txt");
        let script_one = dir.0.join("one.sh");
        write_executable(
            &script_one,
            &format!(
                "#!/bin/sh\nls -l \"$1\" > '{}'\nprintf ' more' >> \"$1\"\n",
                seen.display()
            ),
        );
        let back = run_editor("seed", &[script_one.to_string_lossy().to_string()]);
        assert_eq!(back, Ok("seed more".to_string()));
        let listing = fs::read_to_string(&seen).expect("the editor listed its file");
        assert!(listing.starts_with("-rw-------"), "{listing}");

        // The command's own arguments come before the file.
        let with_args = dir.0.join("args.sh");
        write_executable(&with_args, "#!/bin/sh\nprintf '%s' \"$1\" >> \"$2\"\n");
        let back = run_editor(
            "seed ",
            &[with_args.to_string_lossy().to_string(), "arg".to_string()],
        );
        assert_eq!(back, Ok("seed arg".to_string()));

        let failing = dir.0.join("fail.sh");
        write_executable(&failing, "#!/bin/sh\nexit 1\n");
        let failed = run_editor("seed", &[failing.to_string_lossy().to_string()]);
        assert_eq!(failed, Err(EditorError::Exited("status 1".to_string())));

        let missing = run_editor(
            "seed",
            &[dir.0.join("no-such-editor").display().to_string()],
        );
        assert!(matches!(missing, Err(EditorError::Io(_))), "{missing:?}");

        let own = format!("{PREFIX}{}-", std::process::id());
        let left: Vec<String> = fs::read_dir(env::temp_dir())
            .expect("the temporary folder reads")
            .flatten()
            .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
            .filter(|name| name.starts_with(&own))
            .collect();
        assert!(left.is_empty(), "draft files left behind: {left:?}");
    }

    /// The sweep removes the draft of a screen that is gone and keeps a live screen's.
    #[test]
    fn tx_15_the_sweep_removes_only_a_dead_screens_draft() {
        let dir = Scratch::new("sweep");
        let mut child = Command::new("true").spawn().expect("true starts");
        let dead = child.id();
        child.wait().expect("true exits");
        let stale = dir.0.join(format!("{PREFIX}{dead}-0.md"));
        let live = dir.0.join(format!("{PREFIX}{}-0.md", std::process::id()));
        let other = dir.0.join("notes-1-0.md");
        for path in [&stale, &live, &other] {
            fs::write(path, "x").expect("the file is planted");
        }
        sweep_stale_drafts(&dir.0);
        assert!(!stale.exists(), "the dead screen's draft is left");
        assert!(live.exists(), "the live screen's draft is gone");
        assert!(other.exists(), "a file of another name is gone");
    }
}
