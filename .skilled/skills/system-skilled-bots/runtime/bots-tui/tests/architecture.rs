// ───────────────────────────────────────────────────────────────────
// MODULE: Architecture Tests
// ───────────────────────────────────────────────────────────────────

//! The module layout, held by the crate's own sources.
//! A module may name only the crate modules its row of the import table allows, and a file that
//! draws may hold no look of its own. Both checks are plain scanners taking `(path, source)`, so
//! the scanner tests below drive the same code the real checks do. A file its parent declares under
//! `#[cfg(test)]` is test code whole, so neither check reads it.
//!
//! The scanners read text, not Rust, so four forms that good-faith code never writes pass them:
//! a climb to the crate root inside a group (`use super::{super::x}`), a ratatui alias
//! (`use ratatui as rt`), a colour named by its full path (`ratatui::style::Color` in a turbofish)
//! and a colour reached through `use ratatui::style::*`. Review catches those, because a rule for
//! each would cost more scanner than the risk earns.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The import table: a module and the crate modules its files may name.
/// A module may always name itself, so no row repeats its own name.
const IMPORT_TABLE: &[(&str, &[&str])] = &[
    ("ids", &[]),
    ("model", &["ids"]),
    ("keys", &["ids"]),
    ("text", &["ids", "model"]),
    ("style", &["lib"]),
    // The state holds the chosen theme's name and the copy reply, and neither module imports the
    // state.
    (
        "state",
        &["ids", "model", "keys", "text", "style", "clipboard"],
    ),
    ("layout", &["ids", "model", "state", "text", "style"]),
    // The mouse hit tests ask the drawing code where a cell was drawn, and no drawing module
    // calls update, so the direction stays one way.
    (
        "update",
        &[
            "ids",
            "model",
            "keys",
            "state",
            "layout",
            "text",
            "style",
            "clipboard",
            "selection",
            "components",
            "screens",
        ],
    ),
    ("cli", &["ids", "model", "state", "lib"]),
    ("data", &["ids", "state", "cli"]),
    ("event", &["ids", "keys", "state", "terminal", "input"]),
    ("input", &[]),
    // The guard sets the real terminal's raw mode and pauses the copy thread through the input
    // interposer, which names no other module, so the direction stays one way.
    ("terminal", &["input"]),
    (
        "components",
        &[
            "ids",
            "model",
            "keys",
            "state",
            "layout",
            "text",
            "style",
            "components",
        ],
    ),
    (
        "screens",
        &[
            "ids",
            "model",
            "keys",
            "state",
            "layout",
            "text",
            "style",
            "components",
            "screens",
            "lib",
        ],
    ),
];

/// The ratatui column of the import table: per module, the one `ratatui::` path prefix its files
/// may name, with `None` for a module that may name no ratatui path at all. A module with no row
/// here may name any ratatui path.
const RATATUI_TABLE: &[(&str, Option<&str>)] = &[
    ("ids", None),
    ("model", None),
    ("keys", None),
    ("text", None),
    // The selection keeps the rectangle it was dragged in, a plain geometry value.
    ("state", Some("ratatui::layout")),
    ("layout", Some("ratatui::layout")),
    ("update", Some("ratatui::layout")),
    ("cli", None),
    ("data", None),
    ("event", None),
    ("input", None),
    ("terminal", None),
];

/// Import breaches the crate carries today, one `<path> -> <module>` line each.
/// A line lives here only until the table or the code that made it is fixed.
const IMPORT_DEBT: &[&str] = &[];

/// Look breaches the drawing files carry today, one `<path>: <word>` line each.
/// The split shrinks this list, and a line leaves it only when the file behind it no longer
/// spells the look.
const LOOK_DEBT: &[&str] = &[];

/// The words a drawing file may not hold: a colour, a weight or a border.
/// Each one is a look, and every look belongs to the style sheet rather than to the file that draws.
const LOOK_WORDS: &[&str] = &[
    "Color::",
    "Modifier::",
    ".fg(",
    ".bg(",
    "add_modifier",
    "Style::default(",
    "Style::new(",
    "Style::reset(",
    "Stylize",
    ".bold()",
    ".dim()",
    ".italic()",
    ".underlined()",
    ".reversed()",
    ".crossed_out()",
    "BorderType::",
    "Borders::",
    "Block::bordered(",
    "border_set(",
    "Padding::",
    "symbols::",
    "style::palette",
];

/// The words that spell a glyph: a unicode escape and a code point built at run time.
/// A sentence folder writes either one, so it is not read for them.
const GLYPH_WORDS: &[&str] = &["\\u{", "from_u32("];

/// The colour shorthands ratatui offers as a method on a style, before the `light_` and `on_` forms.
const COLOR_SHORTHANDS: &[&str] = &[
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "gray",
    "dark_gray",
    "white",
];

/// The folders that hold drawing files.
const DRAWING_FOLDERS: &[&str] = &["components/", "screens/"];

/// The folders that build sentences. A glyph inside a sentence stays in it, so these folders are
/// read for every look word but not for the glyph words and not for a character at or above U+0080.
const SENTENCE_FOLDERS: &[&str] = &["layout/", "text/"];

// ───────────────────────────────────────────────────────────────────
// 3. READING THE SOURCES
// ───────────────────────────────────────────────────────────────────

/// Every Rust file under `src/`, as a `/`-separated path relative to `src/` and its text,
/// sorted by path so a report names the same file in the same place on every run.
fn source_files() -> Vec<(String, String)> {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect(&root, &root, &mut files);
    files.sort_by(|left, right| left.0.cmp(&right.0));
    files
}

/// Every source file, with each folder the split depends on proven to hold one.
/// A walk that reached no file would let both real checks pass over nothing, so an empty folder
/// stops the run and names itself.
fn checked_sources() -> Vec<(String, String)> {
    let files = source_files();
    for folder in ["text/", "style/", "layout/", "components/", "screens/"] {
        assert!(
            files.iter().any(|(path, _)| path.starts_with(folder)),
            "the walk read no file under {folder}"
        );
    }
    files
}

/// Walks one folder, taking every `.rs` file it holds and then every folder beneath it.
/// A folder or a file the walk cannot read stops the run with its path, because a silent skip would
/// let a check pass over fewer files than the crate holds.
fn collect(root: &Path, dir: &Path, files: &mut Vec<(String, String)>) {
    let entries = fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("cannot read the folder {}: {error}", dir.display()));
    for entry in entries {
        let entry = entry
            .unwrap_or_else(|error| panic!("cannot read an entry of {}: {error}", dir.display()));
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, files);
            continue;
        }
        if path.extension().and_then(OsStr::to_str) != Some("rs") {
            continue;
        }
        let source = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("cannot read the file {}: {error}", path.display()));
        files.push((relative(root, &path), source));
    }
}

/// A path relative to `src/`, joined with `/` so the report reads the same on every host.
fn relative(root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    rel.components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// The source lines a scanner reads: every line but the items a `#[cfg(test)]` marks, with the
/// comments dropped so prose about a look or an import is never mistaken for the thing itself.
/// A test-only item is skipped whole, following its brackets to its own end, so a wrapped import
/// or a wrapped signature hides nothing below it and the code after the tests is read too.
fn code_lines(source: &str) -> Vec<String> {
    let all: Vec<&str> = source.lines().collect();
    let mut lines = Vec::new();
    let mut in_block = false;
    let mut at = 0;
    while at < all.len() {
        let line = all[at];
        at += 1;
        let stripped = strip_comments(line, &mut in_block);
        if line.trim() != "#[cfg(test)]" {
            lines.push(stripped);
            continue;
        }
        // The attribute marks the item below it, and a run of attributes belongs to that one item.
        // The skipped lines still move a block comment forward, so the state is read for them too.
        while at < all.len() && all[at].trim().starts_with("#[") {
            let _ = strip_comments(all[at], &mut in_block);
            at += 1;
        }
        let Some(item) = all.get(at).copied() else {
            break;
        };
        let item = strip_comments(item, &mut in_block);
        at += 1;
        // The item ends where its own brackets close, so a wrapped import or a wrapped signature
        // is skipped whole and the code written below it is still read.
        let mut depth = bracket_depth(&item);
        let mut done =
            depth == 0 && (item.trim_end().ends_with(';') || item.trim_end().ends_with('}'));
        while !done && at < all.len() {
            let stripped = strip_comments(all[at], &mut in_block);
            at += 1;
            depth += bracket_depth(&stripped);
            done = depth == 0
                && (stripped.trim_end().ends_with(';') || stripped.trim_end().ends_with('}'));
        }
    }
    lines
}

/// The net change in bracket depth for one comment-free line, ignoring brackets in a string or a
/// char literal.
fn bracket_depth(line: &str) -> i32 {
    let chars: Vec<char> = line.chars().collect();
    let mut depth = 0;
    let mut in_string = false;
    let mut escaped = false;
    let mut at = 0;
    while at < chars.len() {
        let ch = chars[at];
        at += 1;
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        if ch == '"' {
            in_string = true;
            continue;
        }
        if ch == '\'' {
            // A char literal holds a bracket as readily as code does, so counting one ends a test
            // item early and the code below it is read as production. A lifetime or a label is no
            // literal and leaves the text after it alone.
            if let Some(end) = char_literal_end(&chars, at) {
                at = end;
            }
            continue;
        }
        match ch {
            '{' | '(' | '[' => depth += 1,
            '}' | ')' | ']' => depth -= 1,
            _ => {}
        }
    }
    depth
}

/// The index just past the char literal whose body starts at `at`, or `None` when the quote before
/// `at` opens a lifetime or a label. A body is one char or one backslash escape, and the quote that
/// follows it closes the literal.
fn char_literal_end(chars: &[char], at: usize) -> Option<usize> {
    let end = match *chars.get(at)? {
        // The brace group belongs to the unicode form, so the body is crossed to the closing quote.
        '\\' if chars.get(at + 1) == Some(&'u') && chars.get(at + 2) == Some(&'{') => {
            chars[at + 2..].iter().position(|ch| *ch == '}')? + at + 3
        }
        '\\' => at + 2,
        _ => at + 1,
    };
    (chars.get(end) == Some(&'\'')).then_some(end + 1)
}

/// One line with its comments removed. A `//` inside a string literal is kept, which is why the
/// quote state is tracked at all. A block comment becomes spaces so the code either side of it
/// never fuses into one token.
fn strip_comments(line: &str, in_block: &mut bool) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut in_string = false;
    let mut at = 0;
    while at < chars.len() {
        let ch = chars[at];
        let next = chars.get(at + 1).copied();
        if *in_block {
            *in_block = ch != '*' || next != Some('/');
            out.push(' ');
            at += if *in_block { 1 } else { 2 };
            continue;
        }
        if in_string {
            out.push(ch);
            if ch == '\\' {
                if let Some(escaped) = next {
                    out.push(escaped);
                    at += 2;
                    continue;
                }
            } else if ch == '"' {
                in_string = false;
            }
            at += 1;
            continue;
        }
        if ch == '"' {
            in_string = true;
        } else if ch == '/' && next == Some('/') {
            break;
        } else if ch == '/' && next == Some('*') {
            *in_block = true;
            out.push(' ');
            out.push(' ');
            at += 2;
            continue;
        }
        out.push(ch);
        at += 1;
    }
    out
}

/// The module a source file belongs to: its first path segment without the `.rs`.
/// `components/rule.rs` and `components/mod.rs` are both `components`, and `state.rs` is `state`.
fn module_of(path: &str) -> &str {
    let first = path.split('/').next().unwrap_or(path);
    first.strip_suffix(".rs").unwrap_or(first)
}

/// The last segment of a source path.
fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The folder a module's children live in, with its trailing `/`, or empty at the crate root where
/// `lib.rs` names them.
fn folder_of(path: &str) -> &str {
    match path.rfind('/') {
        Some(at) => &path[..=at],
        None => "",
    }
}

/// The import table row for a module, or `None` for a module the table does not hold yet.
fn import_row(module: &str) -> Option<&'static [&'static str]> {
    IMPORT_TABLE
        .iter()
        .find(|(name, _)| *name == module)
        .map(|(_, allowed)| *allowed)
}

/// The files a parent module declares as test code, as `<dir>/<name>.rs` paths relative to `src/`.
/// A file its parent puts behind `#[cfg(test)]` is test code whole, so its imports answer to no
/// shipped module and the table binds only what ships.
fn test_only_files(files: &[(String, String)]) -> Vec<String> {
    let mut test_only = Vec::new();
    for (path, source) in files {
        if file_name(path) != "mod.rs" && path != "lib.rs" {
            continue;
        }
        let dir = folder_of(path);
        let lines = declaration_lines(source);
        for (at, line) in lines.iter().enumerate() {
            let Some(name) = declared_module(line) else {
                continue;
            };
            if marked_test(&lines[..at]) {
                test_only.push(format!("{dir}{name}.rs"));
            }
        }
    }
    test_only.sort();
    test_only.dedup();
    test_only
}

/// The lines of a parent module that carry code, with every comment dropped and every blank left
/// out. A doc comment or a block comment sits between a declaration and the attribute that marks
/// it, so the reader crosses both rather than let either one hide the attribute.
fn declaration_lines(source: &str) -> Vec<String> {
    let mut in_block = false;
    let mut lines = Vec::new();
    for line in source.lines() {
        let stripped = strip_comments(line, &mut in_block);
        if !stripped.trim().is_empty() {
            lines.push(stripped);
        }
    }
    lines
}

/// The module a `mod` declaration names, or `None` for any other line. A visibility before the
/// keyword says who may reach the module and not which file it reads, so it is not parsed.
fn declared_module(line: &str) -> Option<&str> {
    let body = line.trim().strip_suffix(';')?;
    let words: Vec<&str> = body.split_whitespace().collect();
    match words.as_slice() {
        [.., "mod", name] => Some(name),
        _ => None,
    }
}

/// Whether the nearest attribute above a declaration is `#[cfg(test)]`. A run of attributes
/// belongs to the item below it, so the other attributes in the run are crossed to reach the one
/// that decides.
fn marked_test(above: &[String]) -> bool {
    for line in above.iter().rev() {
        let text = line.trim();
        if text == "#[cfg(test)]" {
            return true;
        }
        if !text.starts_with("#[") {
            return false;
        }
    }
    false
}

// ───────────────────────────────────────────────────────────────────
// 4. THE IMPORT SCANNER
// ───────────────────────────────────────────────────────────────────

/// The breaches a file's imports make, as `<path> -> <module>`, sorted and without repeats.
/// Only a module with a table row is checked. Every other module is free until the split is done.
/// A path that climbs two folders reaches the crate root and an alias hides the module a path
/// names, so both are refused for every checked file.
fn import_breaches(path: &str, source: &str) -> Vec<String> {
    let module = module_of(path);
    let Some(allowed) = import_row(module) else {
        return Vec::new();
    };
    // A row of `None` says the module may name no ratatui path at all, so only an absent row
    // leaves it free and the two cases never collapse into one.
    let ratatui_allowed = RATATUI_TABLE
        .iter()
        .find(|(name, _)| *name == module)
        .map(|(_, allowed)| *allowed);
    let is_mod = file_name(path) == "mod.rs";
    // The screens root and the body pick which pane screen draws, so they alone may call one.
    let other_screen =
        path.starts_with("screens/") && path != "screens/mod.rs" && path != "screens/body.rs";
    let mut breaches = Vec::new();
    for line in code_lines(source) {
        if line.contains("use crate::{") {
            breaches.push(breach(path, "crate::{"));
            continue;
        }
        // From `components/x.rs` the second `super` is the crate root, so the name it reaches skips
        // the row that governs the file.
        if line.contains("super::super") {
            breaches.push(breach(path, "super::super"));
        }
        // `use crate as root` puts a crate-root path behind a name the scan cannot follow.
        if line.contains("crate as ") {
            breaches.push(breach(path, "crate as"));
        }
        if line.contains("super::") && (is_mod || other_screen) {
            breaches.push(breach(path, "super"));
        }
        for (word, after) in crate_refs(&line) {
            if word == "screens" && other_screen {
                breaches.push(breach(path, word));
                continue;
            }
            // A module that computes a region reads the sheet's metric numbers and nothing else of
            // the sheet, so a colour and a look stay behind the one API that owns them. The state
            // also names the theme the operator picked, which is a name and not a look.
            let metrics_only = module == "layout" || module == "state";
            let theme_name = module == "state" && after.starts_with("::look::ThemeName");
            if metrics_only && word == "style" && !after.starts_with("::metrics") && !theme_name {
                breaches.push(breach(path, word));
                continue;
            }
            if word != module && !allowed.contains(&word) {
                breaches.push(breach(path, word));
            }
        }
        if let Some(allowed) = ratatui_allowed {
            for word in ratatui_breaches(&line, allowed) {
                breaches.push(breach(path, &word));
            }
        }
    }
    breaches.sort();
    breaches.dedup();
    breaches
}

/// Every `crate::` reference on one line, as the named word and the text that follows it.
/// A capitalised word names an item at the crate root and is recorded as the module `lib`.
fn crate_refs(line: &str) -> Vec<(&str, &str)> {
    let mut refs = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("crate::") {
        let tail = &rest[at + "crate::".len()..];
        let len = tail
            .find(|ch: char| !ch.is_alphanumeric() && ch != '_')
            .unwrap_or(tail.len());
        let (word, after) = tail.split_at(len);
        if !word.is_empty() {
            refs.push((if starts_upper(word) { "lib" } else { word }, after));
        }
        rest = tail;
    }
    refs
}

/// Whether a word starts with a capital, which makes it an item rather than a module.
fn starts_upper(word: &str) -> bool {
    word.chars().next().is_some_and(char::is_uppercase)
}

/// The ratatui paths one line names that its module may not, as `ratatui` or `ratatui::<segment>`.
/// `None` allows no ratatui path at all, so every path the line opens is a breach. A prefix names
/// a family rather than a run of text, so `ratatui::layout` admits `ratatui::layout::Rect` and
/// refuses `ratatui::layouts`.
fn ratatui_breaches(line: &str, allowed: Option<&str>) -> Vec<String> {
    let mut words = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("ratatui") {
        let from = &rest[at..];
        let tail = &from["ratatui".len()..];
        rest = tail;
        // Only a word that opens a path counts. `::` opens one, and the bare `use ratatui` form a
        // file writes to name the crate root opens one at its terminator.
        if !tail.starts_with("::") && !tail.starts_with(';') {
            continue;
        }
        let Some(prefix) = allowed else {
            words.push("ratatui".to_string());
            continue;
        };
        // The character after the prefix has to end the family rather than extend its name, or
        // every module whose name merely starts with the allowed one would pass.
        let inside = from.strip_prefix(prefix).is_some_and(|after| {
            after.starts_with("::")
                || after
                    .chars()
                    .next()
                    .is_some_and(|ch| !ch.is_alphanumeric() && ch != '_')
        });
        if inside {
            continue;
        }
        let opened = from.strip_prefix("ratatui::").unwrap_or("");
        let len = opened
            .find(|ch: char| !ch.is_alphanumeric() && ch != '_')
            .unwrap_or(opened.len());
        match &opened[..len] {
            "" if opened.starts_with('{') => words.push("ratatui::{".to_string()),
            "" => words.push("ratatui".to_string()),
            segment => words.push(format!("ratatui::{segment}")),
        }
    }
    words
}

/// One import breach line.
fn breach(path: &str, word: &str) -> String {
    format!("{path} -> {word}")
}

// ───────────────────────────────────────────────────────────────────
// 5. THE LOOK SCANNER
// ───────────────────────────────────────────────────────────────────

/// The breaches a drawing file makes, as `<path>: <word>`, sorted and without repeats.
/// One line per file and word, so a look used five times is still one thing to move.
/// `glyphs` adds the glyph words and the character rule, which a sentence folder keeps out of
/// because a glyph inside a sentence belongs to that sentence.
fn look_breaches(path: &str, source: &str, glyphs: bool) -> Vec<String> {
    let mut words = look_words();
    if glyphs {
        words.extend(GLYPH_WORDS.iter().map(|word| (*word).to_string()));
    }
    let mut breaches = Vec::new();
    for line in code_lines(source) {
        for word in &words {
            if line.contains(word.as_str()) {
                breaches.push(format!("{path}: {word}"));
            }
        }
        if glyphs && !line.is_ascii() {
            breaches.push(format!("{path}: non-ascii"));
        }
        // A struct literal builds a style, while a signature that returns one only names the type.
        if let Some(at) = line.find("Style {") {
            if !line[..at].trim_end().ends_with("->") {
                breaches.push(format!("{path}: Style {{"));
            }
        }
        // A style import of a colour or a weight hides the look behind a name no plain word sees.
        if line.contains("use ratatui::style") {
            for word in ["Color", "Modifier"] {
                if has_word(&line, word) {
                    breaches.push(format!("{path}: {word}"));
                }
            }
        }
    }
    breaches.sort();
    breaches.dedup();
    breaches
}

/// The forbidden words, with every colour shorthand in its plain, `light_` and `on_` forms.
fn look_words() -> Vec<String> {
    let mut words: Vec<String> = LOOK_WORDS.iter().map(|word| (*word).to_string()).collect();
    for base in COLOR_SHORTHANDS {
        words.push(format!(".{base}()"));
        words.push(format!(".light_{base}()"));
        words.push(format!(".on_{base}()"));
        words.push(format!(".on_light_{base}()"));
    }
    words
}

/// Whether a line holds a word on its own, so `Colors` does not answer for `Color`.
fn has_word(line: &str, word: &str) -> bool {
    let mut rest = line;
    while let Some(at) = rest.find(word) {
        let before = rest[..at].chars().next_back();
        let after = rest[at + word.len()..].chars().next();
        let joined = |ch: Option<char>| ch.is_some_and(|ch| ch.is_alphanumeric() || ch == '_');
        if !joined(before) && !joined(after) {
            return true;
        }
        rest = &rest[at + word.len()..];
    }
    false
}

// ───────────────────────────────────────────────────────────────────
// 6. THE REAL CHECKS
// ───────────────────────────────────────────────────────────────────

/// Every module names only what its row of the import table allows.
#[test]
fn imports_follow_the_table() {
    let sources = checked_sources();
    // A file the crate ships only under `#[cfg(test)]` is test code whole, so the table binds what
    // ships and a test file may name whatever its own tests need.
    let test_only = test_only_files(&sources);
    let mut found = Vec::new();
    for (path, source) in sources {
        if test_only.contains(&path) {
            continue;
        }
        found.extend(import_breaches(&path, &source));
    }
    found.sort();
    found.dedup();
    eprintln!("IMPORT_DEBT holds {} line(s)", IMPORT_DEBT.len());
    assert_debt(
        &found,
        IMPORT_DEBT,
        "add the import to the table or fix the code",
    );
}

/// No drawing file holds a look. The colour, the weight, the border and the glyph are the style
/// sheet's, so a file that draws takes them from there and never spells one itself.
#[test]
fn components_hold_no_look() {
    let sources = checked_sources();
    // A test file draws no shipped frame, so a look it spells is no look of drawing code and the
    // style sheet owns nothing of it.
    let test_only = test_only_files(&sources);
    let mut found = Vec::new();
    for (path, source) in sources {
        if test_only.contains(&path) {
            continue;
        }
        // A sentence folder keeps its glyphs, so it is read for every look word and for neither
        // glyph rule.
        let glyphs = if draws(&path) {
            true
        } else if SENTENCE_FOLDERS
            .iter()
            .any(|folder| path.starts_with(folder))
        {
            false
        } else {
            continue;
        };
        found.extend(look_breaches(&path, &source, glyphs));
    }
    found.sort();
    found.dedup();
    eprintln!("LOOK_DEBT holds {} line(s)", LOOK_DEBT.len());
    assert_debt(
        &found,
        LOOK_DEBT,
        "move the look to the style sheet or fix the code",
    );
}

/// Whether a source file draws, which makes it subject to the look rule.
fn draws(path: &str) -> bool {
    DRAWING_FOLDERS
        .iter()
        .any(|folder| path.starts_with(folder))
}

/// Fails on any disagreement between the scan and the debt list, naming both sides so the reader
/// knows which way the fix goes.
fn assert_debt(found: &[String], debt: &[&str], hint: &str) {
    let new: Vec<&str> = found
        .iter()
        .map(String::as_str)
        .filter(|line| !debt.contains(line))
        .collect();
    let stale: Vec<&str> = debt
        .iter()
        .copied()
        .filter(|line| !found.iter().any(|found| found.as_str() == *line))
        .collect();
    if new.is_empty() && stale.is_empty() {
        return;
    }
    let mut report = String::new();
    for line in &new {
        report.push_str(&format!("new breach {line}: {hint}\n"));
    }
    for line in &stale {
        report.push_str(&format!("stale debt {line}: remove it from the list\n"));
    }
    panic!("{report}");
}

// ───────────────────────────────────────────────────────────────────
// 7. THE SCANNER CHECKS
// ───────────────────────────────────────────────────────────────────

/// The file lister names the file a parent declares under `#[cfg(test)]` and leaves a declaration
/// for a shipped module alone, so a test file never counts toward its module's row.
#[test]
fn test_only_files_are_found() {
    let files = vec![
        (
            "keys/mod.rs".to_string(),
            "#[cfg(test)]\nmod tests;\n".to_string(),
        ),
        (
            "keys/tests.rs".to_string(),
            "use crate::components;\n".to_string(),
        ),
        (
            "update/mod.rs".to_string(),
            "/// Shared.\npub mod lists;\n".to_string(),
        ),
    ];
    let found = test_only_files(&files);
    assert_eq!(found, ["keys/tests.rs"]);
}

/// The import scanner names a module outside the row, a grouped `use` line, a `super::` that
/// leaves a folder, a `super::super` that reaches the crate root and a `crate as` alias, and it
/// stays quiet about a test-only import, one written in a comment and a test module that holds a
/// char literal.
#[test]
fn import_scanner_names_a_bad_import() {
    let found = import_breaches(
        "components/x.rs",
        "use crate::cli::Program;\nuse crate::{state, keys};\n",
    );
    assert!(
        found
            .iter()
            .any(|line| line.as_str() == "components/x.rs -> cli"),
        "cli missed: {found:?}"
    );
    assert!(
        found
            .iter()
            .any(|line| line.as_str() == "components/x.rs -> crate::{"),
        "grouped use missed: {found:?}"
    );

    let module_file = import_breaches("components/mod.rs", "pub use super::x;\n");
    assert!(
        module_file
            .iter()
            .any(|line| line.as_str() == "components/mod.rs -> super"),
        "super:: in mod.rs missed: {module_file:?}"
    );

    let climbs = import_breaches("components/rule.rs", "use super::super::cli::Program;\n");
    assert!(
        climbs
            .iter()
            .any(|line| line.as_str() == "components/rule.rs -> super::super"),
        "super::super missed: {climbs:?}"
    );

    let alias = import_breaches(
        "layout/pane.rs",
        "use crate as root;\nuse root::cli::Program;\n",
    );
    assert!(
        alias
            .iter()
            .any(|line| line.as_str() == "layout/pane.rs -> crate as"),
        "crate alias missed: {alias:?}"
    );

    let colour = import_breaches("layout/x.rs", "use ratatui::style::Color;\n");
    assert!(
        colour
            .iter()
            .any(|line| line.as_str() == "layout/x.rs -> ratatui::style"),
        "ratatui outside the row missed: {colour:?}"
    );

    let crate_only = import_breaches("text/x.rs", "use ratatui::text::Line;\n");
    assert!(
        crate_only
            .iter()
            .any(|line| line.as_str() == "text/x.rs -> ratatui"),
        "a module that may name no ratatui path missed: {crate_only:?}"
    );

    let row = import_breaches("layout/x.rs", "use ratatui::layout::Rect;\n");
    assert!(row.is_empty(), "the layout row named {row:?}");

    for source in [
        "#[cfg(test)]\nuse crate::cli::Program;\n",
        "// use crate::cli::Program;\n",
    ] {
        let quiet = import_breaches("components/x.rs", source);
        assert!(quiet.is_empty(), "{source:?} named {quiet:?}");
    }

    for (path, source, word) in [
        (
            "screens/inbox.rs",
            "use crate::screens::chat::chat_pane;\n",
            "screens",
        ),
        ("layout/x.rs", "use crate::style::look::Look;\n", "style"),
        ("components/x.rs", "use crate::Options;\n", "lib"),
        (
            "components/x.rs",
            "#[cfg(test)]\nuse crate::state::X;\nuse crate::cli::Program;\n",
            "cli",
        ),
        (
            "components/x.rs",
            "#[cfg(test)]\nmod tests {\n    use crate::cli::Program;\n}\nuse crate::cli::Program;\n",
            "cli",
        ),
        (
            "components/x.rs",
            "#[cfg(test)]\nuse crate::{\n    cli,\n};\npub fn f() {\n    let _ = crate::cli::Program;\n}\n",
            "cli",
        ),
        (
            "components/x.rs",
            "#[cfg(test)]\nfn helper(\n    a: u8,\n) -> u8 {\n    a\n}\npub fn f() {\n    let _ = crate::cli::Program;\n}\n",
            "cli",
        ),
    ] {
        let found = import_breaches(path, source);
        let wanted = format!("{path} -> {word}");
        assert!(
            found.iter().any(|line| line.as_str() == wanted),
            "{source:?} missed {wanted}: {found:?}"
        );
    }

    let test_only = import_breaches(
        "components/x.rs",
        "#[cfg(test)]\nmod tests {\n    use crate::cli::Program;\n}\n",
    );
    assert!(
        test_only.is_empty(),
        "a test-only module named {test_only:?}"
    );

    // A char literal holds a bracket as readily as code does, so the skip has to pass over the
    // literal rather than take it for the end of the test module. The import inside the module
    // names a module this file may not name either, which is what a broken skip shows up as.
    let literal = import_breaches(
        "keys.rs",
        "#[cfg(test)]\nmod tests {\n    let k = Key::Char(']');\n    use crate::model;\n}\nuse crate::screens;\n",
    );
    assert!(
        literal.len() == 1 && literal[0] == "keys.rs -> screens",
        "a char literal ended the test module early: {literal:?}"
    );
}

/// The look scanner names a style default, a foreground colour, a colour item, a unicode escape and
/// a literal above ASCII, and it stays quiet about the same text written in a comment.
#[test]
fn look_scanner_names_a_literal() {
    let found = look_breaches(
        "components/x.rs",
        r#"let style = Style::default().fg(Color::Red);
let ellipsis = "\u{2026}";
let glyph = "…";
"#,
        true,
    );
    for word in ["Style::default(", ".fg(", "Color::", "\\u{", "non-ascii"] {
        let wanted = format!("components/x.rs: {word}");
        assert!(
            found.iter().any(|line| line.as_str() == wanted),
            "{word} missed: {found:?}"
        );
    }

    let commented = look_breaches(
        "components/x.rs",
        r#"// let style = Style::default().fg(Color::Red);
// let ellipsis = "\u{2026}";
// let glyph = "…";
"#,
        true,
    );

    let sentence = look_breaches(
        "layout/x.rs",
        "let c = Color::Red;\nlet s = \"a · b\";\n",
        false,
    );
    assert!(
        sentence
            .iter()
            .any(|line| line.as_str() == "layout/x.rs: Color::"),
        "a colour in a sentence file missed: {sentence:?}"
    );
    for word in ["non-ascii", "\\u{"] {
        let unwanted = format!("layout/x.rs: {word}");
        assert!(
            !sentence.iter().any(|line| line.as_str() == unwanted),
            "a glyph rule named {unwanted}: {sentence:?}"
        );
    }
    assert!(commented.is_empty(), "comment named {commented:?}");

    let after_tests = look_breaches(
        "screens/x.rs",
        "#[cfg(test)]\nmod tests {\n}\nlet c = Color::Red;\n",
        true,
    );
    assert!(
        after_tests
            .iter()
            .any(|line| line.as_str() == "screens/x.rs: Color::"),
        "the code after a test module missed: {after_tests:?}"
    );

    for (line, word) in [
        ("let v = ratatui::symbols::line::VERTICAL;", "symbols::"),
        ("let b = b.border_set(B);", "border_set("),
        ("let s = Style::reset();", "Style::reset("),
        ("let s = s.crossed_out();", ".crossed_out()"),
        ("use ratatui::style::Color as C;", "Color"),
        (
            "let c = ratatui::style::palette::tailwind::RED.c500;",
            "style::palette",
        ),
        ("let c = char::from_u32(0x2026);", "from_u32("),
        ("let s = Style { fg: None, ..x };", "Style {"),
        ("use ratatui::style::Stylize;", "Stylize"),
    ] {
        let found = look_breaches("components/x.rs", line, true);
        let wanted = format!("components/x.rs: {word}");
        assert!(
            found.iter().any(|row| row.as_str() == wanted),
            "{line:?} missed {wanted}: {found:?}"
        );
    }

    let signature = look_breaches("components/x.rs", "fn f() -> Style {\n", true);
    assert!(signature.is_empty(), "a return type named {signature:?}");
}

/// The keys reach the screen through crossterm's own event reader, unmodified. The crate keeps no
/// copy of crossterm's byte parser, so a crossterm upgrade needs no hand re-sync, and the key loop
/// reads through `crossterm::event` itself.
#[test]
fn keys_go_through_crosstermss_own_reader() {
    let sources = checked_sources();
    let copies: Vec<&str> = sources
        .iter()
        .filter(|(_, source)| {
            code_lines(source)
                .iter()
                .any(|line| line.contains("fn parse_event(") || line.contains("fn parse_csi("))
        })
        .map(|(path, _)| path.as_str())
        .collect();
    assert!(
        copies.is_empty(),
        "these files hold a copy of crossterm's parser: {copies:?}"
    );
    let event = sources
        .iter()
        .find(|(path, _)| path == "event.rs")
        .map(|(_, source)| code_lines(source).join("\n"))
        .expect("event.rs is read");
    assert!(
        event.contains("crossterm::event::poll") && event.contains("crossterm::event::read("),
        "the key loop does not read through crossterm's own reader"
    );
}
