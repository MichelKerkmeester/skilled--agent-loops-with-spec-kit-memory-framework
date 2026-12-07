// ───────────────────────────────────────────────────────────────────
// MODULE: Program And Argv
// ───────────────────────────────────────────────────────────────────

//! Program and the argv of every verb.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::ids::{BotId, ItemId, Surface};
use crate::state::{Scope, Verb};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The program and the arguments every call starts with.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    /// The program to run.
    pub program: PathBuf,
    /// The arguments that come before the verb.
    pub leading: Vec<String>,
    /// The checkout passed as `--repo` on every call.
    pub repo: PathBuf,
    /// How long a read may run.
    pub read_timeout: Duration,
    /// How long a write may run.
    pub answer_timeout: Duration,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

impl Program {
    /// The production program, the bots CLI inside the skilled tree.
    pub fn production(skilled_tree: &Path, repo: &Path) -> Program {
        Program {
            program: PathBuf::from("node"),
            leading: vec![skilled_tree
                .join(".skilled/bin/bots.cjs")
                .to_string_lossy()
                .into_owned()],
            repo: repo.to_path_buf(),
            read_timeout: Duration::from_secs(10),
            answer_timeout: Duration::from_secs(30),
        }
    }

    /// The argv of one read.
    pub fn read_argv(&self, surface: Surface) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push(verb(surface).to_string());
        argv.push("--json".to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv
    }

    /// The argv of one write.
    pub fn answer_argv(&self, id: &ItemId, text: &str, scope: Scope) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("answer".to_string());
        argv.push("--scope".to_string());
        argv.push(scope_word(scope).to_string());
        // A standing grant always names its length, because the runtime refuses one that does not.
        if let Scope::Always(hours) = scope {
            argv.push("--expires".to_string());
            argv.push(hours.to_string());
        }
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(id.0.clone());
        argv.push(text.to_string());
        argv
    }

    /// The argv of one operator verb. The `--` ends the options, so a bot id is never read as a flag.
    pub fn verb_argv(&self, verb: Verb, bot: &BotId) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push(verb.word().to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }

    /// The argv of the chat transcript read. The `--` ends the options, so a bot id is never read as a flag.
    pub fn chat_transcript_argv(&self, bot: &BotId) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("chat".to_string());
        argv.push("--transcript".to_string());
        argv.push("--json".to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }

    /// The argv of a read of one named conversation of a bot. The `--` ends the options, so a bot id is never read as a flag.
    pub fn chat_transcript_in_argv(&self, bot: &BotId, conversation: &str) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("chat".to_string());
        argv.push("--transcript".to_string());
        argv.push("--json".to_string());
        argv.push("--conversation".to_string());
        argv.push(conversation.to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }

    /// The argv of the chat conversation list read. The `--` ends the options, so a bot id is never read as a flag.
    pub fn chat_list_argv(&self, bot: &BotId) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("chat".to_string());
        argv.push("--list".to_string());
        argv.push("--json".to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }

    /// The argv of one conversation rename. The `--` ends the options, so a bot id is never read as a flag.
    ///
    /// The title is one argument, so it reaches the CLI as typed and no shell ever reads it.
    pub fn chat_rename_argv(
        &self,
        bot: &BotId,
        conversation: Option<&str>,
        title: &str,
    ) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("chat".to_string());
        argv.push("--rename".to_string());
        argv.push(title.to_string());
        if let Some(conversation) = conversation {
            argv.push("--conversation".to_string());
            argv.push(conversation.to_string());
        }
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }

    /// The argv of one chat send. `--message -` reads the text from stdin, so the draft is never in a process table.
    pub fn chat_send_argv(&self, bot: &BotId) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("chat".to_string());
        argv.push("--message".to_string());
        argv.push("-".to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }

    /// The argv of one chat send to a named conversation. `--message -` reads the text from stdin, so the draft is never in a process table.
    pub fn chat_send_in_argv(&self, bot: &BotId, conversation: &str) -> Vec<String> {
        let mut argv = self.leading.clone();
        argv.push("chat".to_string());
        argv.push("--message".to_string());
        argv.push("-".to_string());
        argv.push("--conversation".to_string());
        argv.push(conversation.to_string());
        argv.push("--repo".to_string());
        argv.push(self.repo.to_string_lossy().into_owned());
        argv.push("--".to_string());
        argv.push(bot.0.clone());
        argv
    }
}

/// The verb one surface reads.
pub fn verb(surface: Surface) -> &'static str {
    match surface {
        Surface::Status => "status",
        Surface::Activity => "activity",
        Surface::Inbox => "inbox",
        Surface::Routines => "routines",
        Surface::Chat => "chat",
    }
}

/// The word `--scope` carries.
fn scope_word(scope: Scope) -> &'static str {
    match scope {
        Scope::Once => "once",
        Scope::Deny => "deny",
        Scope::Always(_) => "always",
    }
}

/// One argument as a shell word, quoted only when it has to be.
///
/// A word of ASCII letters, digits and the punctuation a path or a flag carries is written
/// bare. Any other word is wrapped in single quotes, with each single quote inside it written
/// as `'\''`, so the whole line can be pasted back into a shell unchanged.
fn shell_word(argument: &str) -> String {
    let bare = !argument.is_empty()
        && argument
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./:@=+,%".contains(c));
    if bare {
        argument.to_string()
    } else {
        format!("'{}'", argument.replace('\'', r"'\''"))
    }
}

/// The command that re-runs one write, as the operator would type it.
///
/// The program's own leading arguments are dropped, so the line names the `bots` verb and its
/// arguments rather than the interpreter that runs them.
pub(super) fn rerun_command(program: &Program, argv: &[String]) -> String {
    let mut words = vec!["bots".to_string()];
    words.extend(
        argv.iter()
            .skip(program.leading.len())
            .map(|argument| shell_word(argument)),
    );
    words.join(" ")
}
