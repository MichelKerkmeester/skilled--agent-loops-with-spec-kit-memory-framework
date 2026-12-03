// ───────────────────────────────────────────────────────────────────
// MODULE: Architecture Tests
// ───────────────────────────────────────────────────────────────────

//! The module layout, held by the crate's own sources.
//! A module may name only the crate modules its row of the import table allows, and a file that
//! draws may hold no look of its own. Both checks are plain scanners taking `(path, source)`, so
//! the two scanner tests below drive the same code the two real checks do.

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
    ("text", &["model", "state"]),
    ("style", &["lib"]),
    ("layout", &["model", "state", "text", "style"]),
    (
        "components",
        &[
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

/// Import breaches the crate carries today, one `<path> -> <module>` line each.
/// A line lives here only until the table or the code that made it is fixed.
const IMPORT_DEBT: &[&str] = &[
    "components/activity_row.rs -> theme",
    "components/banner.rs -> theme",
    "components/composer.rs -> theme",
    "components/empty_state.rs -> theme",
    "components/error_body.rs -> theme",
    "components/first_run.rs -> theme",
    "components/footer_keys.rs -> theme",
    "components/header.rs -> theme",
    "components/help_panel.rs -> theme",
    "components/inbox_row.rs -> theme",
    "components/loading.rs -> theme",
    "components/overlay_panel.rs -> theme",
    "components/palette_panel.rs -> theme",
    "components/pane_frame.rs -> theme",
    "components/picker_row.rs -> theme",
    "components/routine_row.rs -> theme",
    "components/rule.rs -> theme",
    "components/status_line.rs -> theme",
    "components/status_mark.rs -> theme",
    "components/tab_bar.rs -> theme",
    "components/turn.rs -> theme",
    "components/working_line.rs -> theme",
    "screens/activity.rs -> theme",
    "screens/body.rs -> theme",
    "screens/chat.rs -> theme",
    "screens/inbox.rs -> theme",
    "screens/mod.rs -> theme",
    "screens/routines.rs -> theme",
    "style/mod.rs -> components",
    "style/mod.rs -> model",
];

/// Look breaches the drawing files carry today, one `<path>: <word>` line each.
/// The split shrinks this list, and a line leaves it only when the file behind it no longer
/// spells the look.
const LOOK_DEBT: &[&str] = &[
    "components/activity_row.rs: .fg(",
    "components/activity_row.rs: Modifier::",
    "components/activity_row.rs: Style::default(",
    "components/activity_row.rs: add_modifier",
    "components/banner.rs: .fg(",
    "components/banner.rs: Style::default(",
    "components/banner.rs: \\u{",
    "components/composer.rs: .fg(",
    "components/composer.rs: Style::default(",
    "components/composer.rs: \\u{",
    "components/detail_block.rs: \\u{",
    "components/first_run.rs: \\u{",
    "components/footer_keys.rs: .fg(",
    "components/footer_keys.rs: Style::default(",
    "components/footer_keys.rs: \\u{",
    "components/header.rs: .fg(",
    "components/header.rs: Style::default(",
    "components/header.rs: \\u{",
    "components/help_panel.rs: .fg(",
    "components/help_panel.rs: Style::default(",
    "components/inbox_row.rs: .fg(",
    "components/inbox_row.rs: Modifier::",
    "components/inbox_row.rs: Style::default(",
    "components/inbox_row.rs: add_modifier",
    "components/loading.rs: \\u{",
    "components/mod.rs: \\u{",
    "components/overlay_panel.rs: .fg(",
    "components/overlay_panel.rs: Style::default(",
    "components/overlay_panel.rs: \\u{",
    "components/palette_panel.rs: .fg(",
    "components/palette_panel.rs: Modifier::",
    "components/palette_panel.rs: Style::default(",
    "components/palette_panel.rs: add_modifier",
    "components/pane_frame.rs: .fg(",
    "components/pane_frame.rs: Style::default(",
    "components/pane_frame.rs: \\u{",
    "components/pane_title.rs: \\u{",
    "components/panel.rs: Block::bordered(",
    "components/panel.rs: Padding::",
    "components/panel.rs: \\u{",
    "components/picker_row.rs: Modifier::",
    "components/picker_row.rs: Style::default(",
    "components/picker_row.rs: add_modifier",
    "components/routine_row.rs: Modifier::",
    "components/routine_row.rs: Style::default(",
    "components/routine_row.rs: \\u{",
    "components/routine_row.rs: add_modifier",
    "components/rule.rs: .fg(",
    "components/rule.rs: Style::default(",
    "components/scroll_marker.rs: \\u{",
    "components/status_line.rs: .fg(",
    "components/status_line.rs: Style::default(",
    "components/tab_bar.rs: .fg(",
    "components/tab_bar.rs: Modifier::",
    "components/tab_bar.rs: Style::default(",
    "components/tab_bar.rs: add_modifier",
    "components/too_small.rs: non-ascii",
    "components/turn.rs: .fg(",
    "components/turn.rs: Style::default(",
    "components/turn.rs: \\u{",
    "components/working_line.rs: .fg(",
    "components/working_line.rs: Style::default(",
    "components/working_line.rs: \\u{",
    "screens/activity.rs: \\u{",
    "screens/chat.rs: \\u{",
    "screens/inbox.rs: \\u{",
    "screens/routines.rs: \\u{",
];

/// The words a drawing file may not hold: a colour, a weight, a border or a glyph.
/// Each one is a look, and every look belongs to the style sheet rather than to the file that draws.
const LOOK_WORDS: &[&str] = &[
    "Color::",
    "Modifier::",
    ".fg(",
    ".bg(",
    "add_modifier",
    "Style::default(",
    "Style::new(",
    ".bold()",
    ".dim()",
    ".italic()",
    ".underlined()",
    ".reversed()",
    "BorderType::",
    "Borders::",
    "Block::bordered(",
    "Padding::",
    "\\u{",
];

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

/// The folders that hold drawing files. `view` stays here until the split moves its files away.
const DRAWING_FOLDERS: &[&str] = &["components/", "screens/", "view/"];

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

/// Walks one folder, taking every `.rs` file it holds and then every folder beneath it.
fn collect(root: &Path, dir: &Path, files: &mut Vec<(String, String)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, files);
            continue;
        }
        if path.extension().and_then(OsStr::to_str) != Some("rs") {
            continue;
        }
        let Ok(source) = fs::read_to_string(&path) else {
            continue;
        };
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

/// The source lines a scanner reads: the file cut at its first test-only module, and the comments
/// dropped so prose about a look or an import is never mistaken for the thing itself.
fn code_lines(source: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut in_block = false;
    for line in source.lines() {
        if line.trim() == "#[cfg(test)]" {
            break;
        }
        lines.push(strip_comments(line, &mut in_block));
    }
    lines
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
/// `view/panes.rs` and `view/mod.rs` are both `view`, and `state.rs` is `state`.
fn module_of(path: &str) -> &str {
    let first = path.split('/').next().unwrap_or(path);
    first.strip_suffix(".rs").unwrap_or(first)
}

/// The last segment of a source path.
fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The import table row for a module, or `None` for a module the table does not hold yet.
fn import_row(module: &str) -> Option<&'static [&'static str]> {
    IMPORT_TABLE
        .iter()
        .find(|(name, _)| *name == module)
        .map(|(_, allowed)| *allowed)
}

// ───────────────────────────────────────────────────────────────────
// 4. THE IMPORT SCANNER
// ───────────────────────────────────────────────────────────────────

/// The breaches a file's imports make, as `<path> -> <module>`, sorted and without repeats.
/// Only a module with a table row is checked. Every other module is free until the split is done.
fn import_breaches(path: &str, source: &str) -> Vec<String> {
    let module = module_of(path);
    let Some(allowed) = import_row(module) else {
        return Vec::new();
    };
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
        if line.contains("super::") && (is_mod || other_screen) {
            breaches.push(breach(path, "super"));
        }
        for (word, after) in crate_refs(&line) {
            if word == "screens" && other_screen {
                breaches.push(breach(path, word));
                continue;
            }
            if module == "layout" && word == "style" && !after.starts_with("::metrics") {
                breaches.push(breach(path, word));
                continue;
            }
            if word != module && !allowed.contains(&word) {
                breaches.push(breach(path, word));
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

/// One import breach line.
fn breach(path: &str, word: &str) -> String {
    format!("{path} -> {word}")
}

// ───────────────────────────────────────────────────────────────────
// 5. THE LOOK SCANNER
// ───────────────────────────────────────────────────────────────────

/// The breaches a drawing file makes, as `<path>: <word>`, sorted and without repeats.
/// One line per file and word, so a look used five times is still one thing to move.
fn look_breaches(path: &str, source: &str) -> Vec<String> {
    let words = look_words();
    let mut breaches = Vec::new();
    for line in code_lines(source) {
        for word in &words {
            if line.contains(word.as_str()) {
                breaches.push(format!("{path}: {word}"));
            }
        }
        if !line.is_ascii() {
            breaches.push(format!("{path}: non-ascii"));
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

// ───────────────────────────────────────────────────────────────────
// 6. THE REAL CHECKS
// ───────────────────────────────────────────────────────────────────

/// Every module names only what its row of the import table allows.
#[test]
fn imports_follow_the_table() {
    let mut found = Vec::new();
    for (path, source) in source_files() {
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
    let mut found = Vec::new();
    for (path, source) in source_files() {
        if draws(&path) {
            found.extend(look_breaches(&path, &source));
        }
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

/// The import scanner names a module outside the row, a grouped `use` line and a `super::` that
/// leaves a folder, and it stays quiet about a test-only import or one written in a comment.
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

    for source in [
        "#[cfg(test)]\nuse crate::cli::Program;\n",
        "// use crate::cli::Program;\n",
    ] {
        let quiet = import_breaches("components/x.rs", source);
        assert!(quiet.is_empty(), "{source:?} named {quiet:?}");
    }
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
    );
    assert!(commented.is_empty(), "comment named {commented:?}");
}
