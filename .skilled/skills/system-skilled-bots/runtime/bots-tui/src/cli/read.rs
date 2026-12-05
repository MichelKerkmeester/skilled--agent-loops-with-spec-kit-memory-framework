// ───────────────────────────────────────────────────────────────────
// MODULE: Bots CLI Reads
// ───────────────────────────────────────────────────────────────────

//! The read calls: status, lists, refresh and transcripts.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::collections::HashMap;
use std::sync::atomic::AtomicBool;

use serde::Deserialize;

use crate::ids::{BotId, Surface};
use crate::state::{FailKind, Payload, Read, ReadError};

use super::argv::{verb, Program};
use super::child::{read_output, Stop};
use super::{
    check_version_for, exit_line, first_line, no_payload_for, parse_conversations, parse_payload,
    parse_transcript, parse_transcript_as,
};

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// The document one refresh call prints: the inbox part and one part per named verb.
#[derive(Debug, Deserialize)]
struct RefreshDocument {
    /// The document contract major.
    version: u32,
    /// One part per verb name, the inbox part included.
    parts: HashMap<String, RefreshPart>,
}

/// One part of a refresh document: what that verb's own call would print and exit with.
#[derive(Debug, Deserialize)]
struct RefreshPart {
    /// The exit code that call would give.
    code: i32,
    /// The stdout that call would print.
    #[serde(default)]
    stdout: String,
    /// The stderr that call would write.
    #[serde(default)]
    stderr: String,
}

// ───────────────────────────────────────────────────────────────────
// 3. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Runs one read on the read worker and parses its payload.
///
/// Both reads share this path, so a deadline, a quit and a killed process
/// group behave the same for the transcript as for a surface. The spawn and
/// exit lines name the whole call, the timeout and quit lines name its verb.
fn read_call<F>(
    program: &Program,
    argv: Vec<String>,
    call: &str,
    verb: &str,
    cancel: &AtomicBool,
    parse: F,
) -> Result<Read, ReadError>
where
    F: FnOnce(&str) -> Result<Payload, String>,
{
    let output = read_output(program, &argv, call, cancel)?;

    match output.stop {
        Stop::Timeout => Err(ReadError {
            kind: FailKind::Timeout,
            line: format!(
                "bots-ui: {verb} timed out after {}s",
                program.read_timeout.as_secs()
            ),
        }),
        Stop::Cancel => Err(ReadError {
            kind: FailKind::Cancelled,
            line: format!("bots-ui: {verb} stopped at quit"),
        }),
        Stop::Exited(0) => match parse(&output.stdout) {
            Ok(payload) => Ok(Read {
                payload,
                warning: first_line(&output.stderr),
            }),
            Err(line) => Err(ReadError {
                kind: FailKind::Parse,
                line,
            }),
        },
        Stop::Exited(code) => Err(ReadError {
            kind: FailKind::Exit(code),
            line: exit_line(call, code, &output.stderr),
        }),
    }
}

/// Runs one read and parses its payload.
///
/// # Errors
///
/// Returns an error when the surface is the chat surface, which names no bot.
/// Returns an error when the child does not start. A read that passes its deadline or sees
/// the quit flag set fails, and so does a child that exits non-zero or prints a payload that
/// does not parse.
pub fn read(program: &Program, surface: Surface, cancel: &AtomicBool) -> Result<Read, ReadError> {
    // The chat read names one bot, so the surface alone cannot build its call.
    if surface == Surface::Chat {
        return Err(ReadError {
            kind: FailKind::Spawn,
            line: "bots-ui: chat --transcript --json needs a bot".to_string(),
        });
    }
    let verb = verb(surface);
    read_call(
        program,
        program.read_argv(surface),
        &format!("{verb} --json"),
        verb,
        cancel,
        |stdout| parse_payload(surface, stdout),
    )
}

/// Runs one refresh read: the inbox call that answers every surface it names.
///
/// The surfaces are in the order inbox first, then the others, and the chat surface never
/// appears because it is read for one bot. One child answers them all, so a refresh costs one
/// process rather than one per surface. A child that fails, or a document that does not parse,
/// gives every surface the same error, because none of them was answered. A merged read that
/// passes its deadline reads the inbox alone once, because a slow part must not keep needs-you
/// items off the inbox.
pub fn read_refresh(
    program: &Program,
    surfaces: &[Surface],
    cancel: &AtomicBool,
) -> Vec<(Surface, Result<Read, ReadError>)> {
    debug_assert!(
        !surfaces.contains(&Surface::Chat),
        "the chat surface is read for one bot"
    );
    let names = surfaces
        .iter()
        .skip(1)
        .map(|surface| verb(*surface))
        .collect::<Vec<&str>>()
        .join(",");
    let call = format!("inbox --json --with {names}");
    let mut argv = program.leading.clone();
    argv.push("inbox".to_string());
    argv.push("--json".to_string());
    argv.push("--with".to_string());
    argv.push(names);
    argv.push("--repo".to_string());
    argv.push(program.repo.to_string_lossy().into_owned());

    let failed = |error: ReadError| -> Vec<(Surface, Result<Read, ReadError>)> {
        surfaces
            .iter()
            .map(|surface| (*surface, Err(error.clone())))
            .collect()
    };

    let output = match read_output(program, &argv, &call, cancel) {
        Ok(output) => output,
        Err(error) => return failed(error),
    };

    match output.stop {
        Stop::Timeout => {
            let error = ReadError {
                kind: FailKind::Timeout,
                line: format!(
                    "bots-ui: inbox timed out after {}s",
                    program.read_timeout.as_secs()
                ),
            };
            // A slow part must not keep needs-you items off the inbox, so the inbox is read
            // alone once when the merged read times out.
            surfaces
                .iter()
                .map(|surface| {
                    let outcome = if *surface == Surface::Inbox {
                        read(program, Surface::Inbox, cancel)
                    } else {
                        Err(error.clone())
                    };
                    (*surface, outcome)
                })
                .collect()
        }
        Stop::Cancel => failed(ReadError {
            kind: FailKind::Cancelled,
            line: "bots-ui: inbox stopped at quit".to_string(),
        }),
        Stop::Exited(0) => match parse_refresh(&call, &output.stdout) {
            Ok(document) => match missing_part(&call, surfaces, &document) {
                Some(line) => failed(ReadError {
                    kind: FailKind::Parse,
                    line,
                }),
                None => surfaces
                    .iter()
                    .map(|surface| {
                        let part = document
                            .parts
                            .get(verb(*surface))
                            .expect("every requested part was checked");
                        (*surface, part_read(*surface, part))
                    })
                    .collect(),
            },
            Err(line) => failed(ReadError {
                kind: FailKind::Parse,
                line,
            }),
        },
        Stop::Exited(code) => failed(ReadError {
            kind: FailKind::Exit(code),
            line: exit_line(&call, code, &output.stderr),
        }),
    }
}

/// Parses one refresh document and checks its version.
///
/// # Errors
///
/// Returns an error when the stdout does not parse as the document or speaks a contract
/// version newer than this build reads.
fn parse_refresh(call: &str, stdout: &str) -> Result<RefreshDocument, String> {
    let document: RefreshDocument =
        serde_json::from_str(stdout).map_err(|error| no_payload_for(call, &error))?;
    check_version_for(call, document.version)?;
    Ok(document)
}

/// The line a refresh document composes when it omits a requested part.
fn missing_part(call: &str, surfaces: &[Surface], document: &RefreshDocument) -> Option<String> {
    surfaces
        .iter()
        .map(|surface| verb(*surface))
        .find(|name| !document.parts.contains_key(*name))
        .map(|name| format!("bots-ui: {call} printed no {name} part"))
}

/// The result one surface takes from its part of a refresh document.
///
/// A part is the answer that verb's own call would give, so a zero code parses the payload and
/// keeps the first stderr line as its warning, and a non-zero code composes the exit line.
fn part_read(surface: Surface, part: &RefreshPart) -> Result<Read, ReadError> {
    let verb = verb(surface);
    if part.code == 0 {
        match parse_payload(surface, &part.stdout) {
            Ok(payload) => Ok(Read {
                payload,
                warning: first_line(&part.stderr),
            }),
            Err(line) => Err(ReadError {
                kind: FailKind::Parse,
                line,
            }),
        }
    } else {
        Err(ReadError {
            kind: FailKind::Exit(part.code),
            line: exit_line(&format!("{verb} --json"), part.code, &part.stderr),
        })
    }
}

/// Reads the chosen bot's conversation on the read worker, under the read deadline.
///
/// # Errors
///
/// Returns an error when the child does not start. A read that passes its deadline or sees
/// the quit flag set fails, and so does a child that exits non-zero or prints a transcript
/// that does not parse or names another conversation.
pub fn chat_transcript(
    program: &Program,
    bot: &BotId,
    cancel: &AtomicBool,
) -> Result<Read, ReadError> {
    read_call(
        program,
        program.chat_transcript_argv(bot),
        "chat --transcript --json",
        "chat",
        cancel,
        |stdout| parse_transcript(bot, stdout),
    )
}

/// Reads one named conversation of the chosen bot on the read worker, under the read deadline.
///
/// # Errors
///
/// Returns an error when the child does not start. A read that passes its deadline or sees
/// the quit flag set fails, and so does a child that exits non-zero or prints a transcript
/// that does not parse or names another conversation.
pub fn chat_transcript_in(
    program: &Program,
    bot: &BotId,
    conversation: &str,
    cancel: &AtomicBool,
) -> Result<Read, ReadError> {
    read_call(
        program,
        program.chat_transcript_in_argv(bot, conversation),
        "chat --transcript --json",
        "chat",
        cancel,
        |stdout| parse_transcript_as(conversation, stdout),
    )
}

/// Reads one bot's conversation list on the read worker, under the read deadline.
///
/// # Errors
///
/// Returns an error when the child does not start. A read that passes its deadline or sees
/// the quit flag set fails, and so does a child that exits non-zero or prints a list
/// that does not parse or names another bot.
pub fn chat_list(program: &Program, bot: &BotId, cancel: &AtomicBool) -> Result<Read, ReadError> {
    read_call(
        program,
        program.chat_list_argv(bot),
        "chat --list --json",
        "chat",
        cancel,
        |stdout| parse_conversations(bot, stdout),
    )
}
