// ───────────────────────────────────────────────────────────────────
// MODULE: Bots CLI Parsing
// ───────────────────────────────────────────────────────────────────

//! Turns a child's stdout and stderr into payloads, lines and refusals.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::io::Write as _;
use std::process::{Command, Stdio};

use crate::ids::{BotId, Surface};
use crate::model::{
    ActivityPayload, ConversationList, InboxPayload, RoutinesPayload, StatusPayload, Transcript,
};
use crate::state::Payload;

use super::argv::verb;

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Parses one read's stdout into the payload its surface carries.
///
/// # Errors
///
/// Returns an error when the stdout does not parse as the surface's payload or speaks a
/// contract version newer than this build reads. The chat surface is an error too, because
/// it is read for one bot.
pub fn parse_payload(surface: Surface, stdout: &str) -> Result<Payload, String> {
    let verb = verb(surface);
    match surface {
        Surface::Status => {
            let payload: StatusPayload =
                serde_json::from_str(stdout).map_err(|error| no_payload(verb, &error))?;
            check_version(verb, payload.version)?;
            Ok(Payload::Status(payload))
        }
        Surface::Activity => {
            let payload: ActivityPayload =
                serde_json::from_str(stdout).map_err(|error| no_payload(verb, &error))?;
            check_version(verb, payload.version)?;
            Ok(Payload::Activity(payload.groups))
        }
        Surface::Inbox => {
            let payload: InboxPayload =
                serde_json::from_str(stdout).map_err(|error| no_payload(verb, &error))?;
            check_version(verb, payload.version)?;
            Ok(Payload::Inbox(payload.items))
        }
        Surface::Routines => {
            let payload: RoutinesPayload =
                serde_json::from_str(stdout).map_err(|error| no_payload(verb, &error))?;
            check_version(verb, payload.version)?;
            Ok(Payload::Routines(payload.routines))
        }
        Surface::Chat => Err(
            "bots-ui: chat --transcript --json is read for one bot, not as a surface".to_string(),
        ),
    }
}

/// Parses the transcript payload and checks it is the chosen bot's conversation in a version this build reads.
///
/// # Errors
///
/// Returns an error when the stdout does not parse as a transcript or speaks a contract
/// version newer than this build reads. A transcript that names another conversation is an
/// error too.
pub fn parse_transcript(bot: &BotId, stdout: &str) -> Result<Payload, String> {
    parse_transcript_as(&bot.0, stdout)
}

/// Parses the transcript payload of one named conversation and checks it is that conversation in
/// a version this build reads.
///
/// # Errors
///
/// Returns an error when the stdout does not parse as a transcript or speaks a contract
/// version newer than this build reads. A transcript that names another conversation is an
/// error too.
pub fn parse_transcript_as(conversation: &str, stdout: &str) -> Result<Payload, String> {
    let payload: Transcript =
        serde_json::from_str(stdout).map_err(|error| no_payload("chat --transcript", &error))?;
    check_version("chat --transcript", payload.version)?;
    if payload.conversation_id != conversation {
        return Err(format!(
            "bots-ui: chat --transcript --json printed conversation {}, not {}",
            payload.conversation_id, conversation
        ));
    }
    Ok(Payload::Chat(payload))
}

/// Parses the conversation list payload and checks it is the chosen bot's list in a version this build reads.
///
/// # Errors
///
/// Returns an error when the stdout does not parse as a conversation list or speaks a contract
/// version newer than this build reads. A list that names another bot is an error too.
pub fn parse_conversations(bot: &BotId, stdout: &str) -> Result<Payload, String> {
    let payload: ConversationList =
        serde_json::from_str(stdout).map_err(|error| no_payload("chat --list", &error))?;
    check_version("chat --list", payload.version)?;
    if payload.bot_id != bot.0 {
        return Err(format!(
            "bots-ui: chat --list --json printed bot {}, not {}",
            payload.bot_id, bot.0
        ));
    }
    Ok(Payload::Conversations(payload.conversations))
}

/// The line a read composes when its stdout does not parse.
fn no_payload(verb: &str, error: &serde_json::Error) -> String {
    no_payload_for(&format!("{verb} --json"), error)
}

/// The line a call composes when its stdout does not parse, named by its whole call.
pub(crate) fn no_payload_for(call: &str, error: &serde_json::Error) -> String {
    format!("bots-ui: {call} printed no payload: {error}")
}

/// Rejects a payload whose contract major is newer than this build reads.
fn check_version(verb: &str, version: u32) -> Result<(), String> {
    check_version_for(&format!("{verb} --json"), version)
}

/// Rejects a document whose contract major is newer than this build reads, named by its whole call.
pub(crate) fn check_version_for(call: &str, version: u32) -> Result<(), String> {
    if version > crate::CONTRACT {
        Err(format!(
            "bots-ui: {call} speaks version {version}, the screen reads version {}",
            crate::CONTRACT
        ))
    } else {
        Ok(())
    }
}

/// The failure line one call composes from its exit code and its stderr.
pub(crate) fn exit_line(call: &str, code: i32, stderr: &str) -> String {
    match first_line(stderr) {
        Some(line) => {
            let rest = line.strip_prefix("bots: ").unwrap_or(line.as_str());
            format!("bots: {call} exited {code}: {rest}")
        }
        None => format!("bots: {call} exited {code}"),
    }
}

/// Runs a helper outside the bots CLI, such as a clipboard tool or a link opener, with `input` on
/// its stdin when given, and waits for it. The error names the program: not found, or the exit it
/// ended with.
pub fn run_helper(program: &str, args: &[String], input: Option<&str>) -> Result<(), String> {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = command.spawn().map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => format!("{program} not found"),
        _ => format!("{program} did not start"),
    })?;
    if let (Some(text), Some(mut stdin)) = (input, child.stdin.take()) {
        let _ = stdin.write_all(text.as_bytes());
    }
    let status = child
        .wait()
        .map_err(|_| format!("{program} did not finish"))?;
    match status.code() {
        Some(0) => Ok(()),
        Some(code) => Err(format!("{program} exited {code}")),
        None => Err(format!("{program} was stopped")),
    }
}

/// The first line of a stderr stream, when it holds one.
pub fn first_line(stderr: &str) -> Option<String> {
    stderr
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

/// The refusal name a stderr line carries, when it names one.
pub fn refusal_name(line: &str) -> Option<String> {
    let rest = line.strip_prefix("bots: ")?;
    let name = match rest.find(':') {
        Some(index) => &rest[..index],
        None => rest,
    }
    .trim();
    let parts: Vec<&str> = name.split('-').collect();
    if parts.len() < 2 {
        return None;
    }
    let shaped = parts.iter().all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
    });
    if shaped {
        Some(name.to_string())
    } else {
        None
    }
}
