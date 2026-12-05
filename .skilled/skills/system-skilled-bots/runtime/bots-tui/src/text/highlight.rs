// ───────────────────────────────────────────────────────────────────
// MODULE: Highlight
// ───────────────────────────────────────────────────────────────────

//! The syntax highlighter for a fenced code block: the language a fence tag names and the runs a
//! single line splits into, so a code pane can draw one colour per kind of run.
//!
//! A line is read on its own, with no state carried in from the line above it, so a pane can
//! colour the lines it shows without reading past them.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

// Nothing is imported beyond the prelude, so the module compiles on its own and a test can read it
// without the rest of the crate.

// ───────────────────────────────────────────────────────────────────
// 2. TYPES
// ───────────────────────────────────────────────────────────────────

/// A language a fenced block can be tagged with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    /// Rust.
    Rust,
    /// The scripting family: JavaScript, TypeScript and their module variants.
    Script,
    /// Python.
    Python,
    /// A shell or console transcript.
    Shell,
    /// JSON and its variant that carries comments: a `//` remark and a `/* */` one on its line.
    Json,
    /// A unified diff.
    Diff,
}

/// What a run of code is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    /// Text that carries no meaning of its own.
    Plain,
    /// A word the language reserves.
    Keyword,
    /// A quoted literal, its quotes included.
    Str,
    /// A remark that runs to the end of the line.
    Comment,
    /// A numeric literal.
    Number,
    /// A diff line that adds.
    Added,
    /// A diff line that removes.
    Removed,
}

// ───────────────────────────────────────────────────────────────────
// 3. KEYWORD TABLES
// ───────────────────────────────────────────────────────────────────

/// The words a Rust block draws as a keyword.
const RUST_WORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

/// The words a scripting family block draws as a keyword.
const SCRIPT_WORDS: &[&str] = &[
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "from",
    "function",
    "if",
    "import",
    "in",
    "instanceof",
    "interface",
    "let",
    "new",
    "null",
    "return",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "type",
    "typeof",
    "undefined",
    "var",
    "void",
    "while",
    "yield",
];

/// The words a Python block draws as a keyword.
const PYTHON_WORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "False", "finally", "for", "from", "global", "if", "import", "in", "is",
    "lambda", "None", "nonlocal", "not", "or", "pass", "raise", "return", "True", "try", "while",
    "with", "yield",
];

/// The words a shell block draws as a keyword.
const SHELL_WORDS: &[&str] = &[
    "case", "do", "done", "elif", "else", "esac", "export", "fi", "for", "function", "if", "in",
    "local", "return", "then", "until", "while",
];

/// The words a JSON block draws as a keyword.
const JSON_WORDS: &[&str] = &["true", "false", "null"];

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The language a fence tag names, or None for an untagged or other block.
///
/// The tag is lowercased first, so a fence written in capitals names the same language as one
/// written in lower case.
pub fn lang(tag: &str) -> Option<Lang> {
    match tag.to_ascii_lowercase().as_str() {
        "rust" | "rs" => Some(Lang::Rust),
        "ts" | "typescript" | "js" | "javascript" | "jsx" | "tsx" | "mjs" | "cjs" => {
            Some(Lang::Script)
        }
        "py" | "python" => Some(Lang::Python),
        "sh" | "bash" | "shell" | "zsh" | "console" => Some(Lang::Shell),
        "json" | "jsonc" => Some(Lang::Json),
        "diff" | "patch" => Some(Lang::Diff),
        _ => None,
    }
}

/// Splits one line of code into runs, left to right.
///
/// The text of the runs joined back together is the line itself, so a pane can colour a line
/// without measuring or rewriting it. Neighbouring runs of one kind are merged and no run is
/// empty, so a draw loop walks as few runs as the line allows.
pub fn tokens(lang: Lang, line: &str) -> Vec<(String, Token)> {
    if lang == Lang::Diff {
        return diff_runs(line);
    }
    let chars: Vec<char> = line.chars().collect();
    let mut runs: Vec<(String, Token)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        // A comment is tested first, because it swallows the rest of the line. A comment opener
        // inside a string is never reached, since the string is consumed whole.
        if comment_opens(lang, &chars, i) {
            push(&mut runs, &chars[i..], Token::Comment);
            break;
        }
        if lang == Lang::Json && chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
            let end = block_comment_end(&chars, i);
            push(&mut runs, &chars[i..end], Token::Comment);
            i = end;
            continue;
        }
        let c = chars[i];
        if let Some(end) = char_literal_end(lang, &chars, i) {
            push(&mut runs, &chars[i..end], Token::Str);
            i = end;
        } else if opens_string(lang, c) {
            let end = string_end(&chars, i, c);
            push(&mut runs, &chars[i..end], Token::Str);
            i = end;
        } else if starts_word(c) {
            let end = word_end(&chars, i);
            let word: String = chars[i..end].iter().copied().collect();
            let kind = if is_keyword(lang, &word) {
                Token::Keyword
            } else {
                Token::Plain
            };
            push(&mut runs, &chars[i..end], kind);
            i = end;
        } else if c.is_ascii_digit() && starts_number(&chars, i) {
            let end = number_end(&chars, i);
            push(&mut runs, &chars[i..end], Token::Number);
            i = end;
        } else {
            push(&mut runs, &chars[i..i + 1], Token::Plain);
            i += 1;
        }
    }
    runs
}

/// The runs of a diff line, where the marker alone decides the kind of the whole line.
///
/// The file headers `+++` and `---` are markers of the diff itself, so they stay plain and never
/// read as an added or a removed line.
fn diff_runs(line: &str) -> Vec<(String, Token)> {
    if line.is_empty() {
        return Vec::new();
    }
    let kind = if line.starts_with("+++") || line.starts_with("---") {
        Token::Plain
    } else if line.starts_with('+') {
        Token::Added
    } else if line.starts_with('-') {
        Token::Removed
    } else if line.starts_with("@@") {
        Token::Keyword
    } else {
        Token::Plain
    };
    vec![(line.to_string(), kind)]
}

// ───────────────────────────────────────────────────────────────────
// 5. SCANNING HELPERS
// ───────────────────────────────────────────────────────────────────

/// The keyword table of a language.
fn words(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Rust => RUST_WORDS,
        Lang::Script => SCRIPT_WORDS,
        Lang::Python => PYTHON_WORDS,
        Lang::Shell => SHELL_WORDS,
        Lang::Json => JSON_WORDS,
        Lang::Diff => &[],
    }
}

/// Whether a whole word is reserved by a language.
///
/// The table is matched exactly, so a name that merely starts like a keyword stays plain.
fn is_keyword(lang: Lang, word: &str) -> bool {
    words(lang).contains(&word)
}

/// Whether a character can sit inside a word or a number.
fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Whether a character can start a word that a keyword table can hold.
fn starts_word(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

/// Whether the digit at an index begins a number rather than the tail of a name.
///
/// A digit glued to a letter or an underscore belongs to the word that holds it, so `x1` stays one
/// plain run and a literal like `42` draws apart from the text around it.
fn starts_number(chars: &[char], i: usize) -> bool {
    i == 0 || !is_word_char(chars[i - 1])
}

/// Whether a comment opens at an index.
fn comment_opens(lang: Lang, chars: &[char], i: usize) -> bool {
    match lang {
        Lang::Rust | Lang::Script | Lang::Json => chars[i] == '/' && chars.get(i + 1) == Some(&'/'),
        Lang::Python => chars[i] == '#',
        // A shell word may hold a hash, so only a hash at a word boundary opens a comment.
        Lang::Shell => chars[i] == '#' && (i == 0 || matches!(chars[i - 1], ' ' | '\t')),
        Lang::Diff => false,
    }
}

/// Whether a character opens a string run in a language.
///
/// Rust takes only double quotes, so a lifetime such as `'a` stays plain text.
fn opens_string(lang: Lang, c: char) -> bool {
    match c {
        '"' => true,
        '\'' => matches!(lang, Lang::Script | Lang::Python | Lang::Shell),
        '`' => lang == Lang::Script,
        _ => false,
    }
}

/// The end of a Rust character literal that opens at an index, or None when the quote there is
/// not one.
///
/// A literal is one character between quotes, or an escape of up to ten characters, so a quote
/// held in `'"'` opens no string and a lifetime such as `'a` stays plain.
fn char_literal_end(lang: Lang, chars: &[char], i: usize) -> Option<usize> {
    if lang != Lang::Rust || chars[i] != '\'' {
        return None;
    }
    if chars.get(i + 1) == Some(&'\\') {
        let mut j = i + 3;
        while j < chars.len() && j <= i + 12 {
            if chars[j] == '\'' {
                return Some(j + 1);
            }
            j += 1;
        }
        return None;
    }
    match (chars.get(i + 1), chars.get(i + 2)) {
        (Some(inner), Some('\'')) if *inner != '\'' => Some(i + 3),
        _ => None,
    }
}

/// The end of a block comment that opens at an index, its closing `*/` included, or the end of
/// the line when it does not close there.
fn block_comment_end(chars: &[char], start: usize) -> usize {
    let mut j = start + 2;
    while j + 1 < chars.len() {
        if chars[j] == '*' && chars[j + 1] == '/' {
            return j + 2;
        }
        j += 1;
    }
    chars.len()
}

/// The end of the string that opens at an index, its closing quote included.
///
/// A backslash escapes the character after it, so an escaped quote stays part of the string. A
/// string that never closes runs to the end of the line, so a half typed line still draws.
fn string_end(chars: &[char], start: usize, quote: char) -> usize {
    let mut j = start + 1;
    while j < chars.len() {
        if chars[j] == '\\' {
            j += 2;
        } else if chars[j] == quote {
            return j + 1;
        } else {
            j += 1;
        }
    }
    chars.len()
}

/// The end of the word that starts at an index.
fn word_end(chars: &[char], start: usize) -> usize {
    let mut j = start;
    while j < chars.len() && is_word_char(chars[j]) {
        j += 1;
    }
    j
}

/// The end of the number that starts at an index.
///
/// A number runs over letters too, so a literal such as `0x1f` or `1e9` stays one run.
fn number_end(chars: &[char], start: usize) -> usize {
    let mut j = start;
    while j < chars.len() && (is_word_char(chars[j]) || chars[j] == '.') {
        j += 1;
    }
    j
}

/// Appends a run, merging it into the run before when both carry the same kind.
fn push(runs: &mut Vec<(String, Token)>, chars: &[char], kind: Token) {
    if chars.is_empty() {
        return;
    }
    let text: String = chars.iter().copied().collect();
    if let Some(last) = runs.last_mut() {
        if last.1 == kind {
            last.0.push_str(&text);
            return;
        }
    }
    runs.push((text, kind));
}

// ───────────────────────────────────────────────────────────────────
// 6. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// The text of every run of one kind, so a case can name what a line drew.
    fn texts(lang: Lang, line: &str, kind: Token) -> Vec<String> {
        tokens(lang, line)
            .into_iter()
            .filter(|(_, run)| *run == kind)
            .map(|(text, _)| text)
            .collect()
    }

    /// The runs of a line joined back together, which must always be the line itself.
    fn joined(lang: Lang, line: &str) -> String {
        tokens(lang, line)
            .into_iter()
            .map(|(text, _)| text)
            .collect()
    }

    /// One expected run, spelled short so a case reads as the line it describes.
    fn run(text: &str, kind: Token) -> (String, Token) {
        (text.to_string(), kind)
    }

    /// A Rust line draws its reserved words apart from its string and its trailing remark.
    #[test]
    fn tx_19_rust_line_marks_words_string_and_comment() {
        let line = "fn main() { let s = \"hi\"; } // done";
        assert_eq!(texts(Lang::Rust, line, Token::Keyword), ["fn", "let"]);
        assert_eq!(texts(Lang::Rust, line, Token::Str), ["\"hi\""]);
        assert_eq!(texts(Lang::Rust, line, Token::Comment), ["// done"]);
        assert_eq!(joined(Lang::Rust, line), line);
    }

    /// Whatever a line holds, the runs give the line back character for character.
    #[test]
    fn tx_19_every_line_keeps_its_text() {
        let lines = [
            "",
            "    ",
            "let x = 1;",
            "  \"unclosed",
            "if (a) { return `t`; }",
            "const re = \"a\\\"b\";",
            "x = 'y' + \"z\"",
            "\u{65e5}\u{672c}\u{8a9e}\u{30c6}\u{30ad}\u{30b9}\u{30c8}",
            "\u{1f680} let e = \"\u{1f680}\";\u{1f680}",
            "# note",
            "@@ -1 +1 @@",
            "+added",
            "-removed",
        ];
        for lang in [
            Lang::Rust,
            Lang::Script,
            Lang::Python,
            Lang::Shell,
            Lang::Json,
            Lang::Diff,
        ] {
            for line in lines {
                assert_eq!(joined(lang, line), line, "{lang:?} lost text on {line:?}");
                for (text, _) in tokens(lang, line) {
                    assert!(!text.is_empty(), "{lang:?} drew an empty run on {line:?}");
                }
            }
        }
    }

    /// A Rust lifetime is not a character literal, so an apostrophe opens no string there.
    #[test]
    fn tx_19_rust_lifetime_stays_plain() {
        let line = "fn f<'a>(x: &'a str) -> &'a str { x }";
        assert!(texts(Lang::Rust, line, Token::Str).is_empty());
        assert_eq!(joined(Lang::Rust, line), line);
        assert_eq!(
            texts(Lang::Rust, "&'a str", Token::Str),
            Vec::<String>::new()
        );
        assert_eq!(texts(Lang::Python, "x = 'a'", Token::Str), ["'a'"]);
    }

    /// A Rust character literal holding a quote opens no string, so the string after it is the
    /// only string run, and a lifetime still stays plain.
    #[test]
    fn tx_19_a_rust_char_literal_opens_no_string() {
        let line = "let c = '\"'; let d = \"x\";";
        assert_eq!(texts(Lang::Rust, line, Token::Str), ["'\"'", "\"x\""]);
        assert_eq!(joined(Lang::Rust, line), line);
        assert_eq!(texts(Lang::Rust, "let e = '\\''; x", Token::Str), ["'\\''"]);
        assert!(texts(Lang::Rust, "fn f<'a>(x: &'a str)", Token::Str).is_empty());
    }

    /// A JSON block opens line and block comments, and a slash pair inside a string stays text.
    #[test]
    fn tx_19_json_opens_its_comments() {
        assert_eq!(
            texts(Lang::Json, "{\"a\": 1} // note", Token::Comment),
            ["// note"]
        );
        let block = "{\"a\": /* x */ 1}";
        assert_eq!(texts(Lang::Json, block, Token::Comment), ["/* x */"]);
        assert_eq!(texts(Lang::Json, block, Token::Number), ["1"]);
        assert_eq!(joined(Lang::Json, block), block);
        assert!(texts(Lang::Json, "{\"url\": \"http://x\"}", Token::Comment).is_empty());
    }

    /// An escaped quote inside a string stays part of it, so the string closes at the real quote.
    #[test]
    fn tx_19_an_escaped_quote_stays_inside_the_string() {
        let line = "let s = \"a\\\"b\"; x";
        assert_eq!(texts(Lang::Rust, line, Token::Str), ["\"a\\\"b\""]);
        assert_eq!(joined(Lang::Rust, line), line);
    }

    /// A shell hash only opens a comment at a word boundary, so a hash inside a word stays text.
    #[test]
    fn tx_19_shell_comment_needs_a_boundary() {
        let line = "echo a#b # note";
        assert_eq!(texts(Lang::Shell, line, Token::Comment), ["# note"]);
        assert_eq!(joined(Lang::Shell, line), line);
        assert_eq!(texts(Lang::Shell, "# top", Token::Comment), ["# top"]);
        assert!(texts(Lang::Shell, "echo a#b", Token::Comment).is_empty());
    }

    /// A number draws apart from a name it is glued to, and a hex or exponent literal stays whole.
    #[test]
    fn tx_19_number_starts_after_a_boundary() {
        let line = "x1 = 42";
        assert_eq!(texts(Lang::Rust, line, Token::Number), ["42"]);
        assert_eq!(texts(Lang::Rust, line, Token::Plain), ["x1 = "]);
        assert_eq!(
            texts(Lang::Rust, "let n = 0x1f + 1e9", Token::Number),
            ["0x1f", "1e9"]
        );
        assert!(texts(Lang::Rust, "abc42", Token::Number).is_empty());
    }

    /// A diff line reads its marker alone, and the file headers stay plain.
    #[test]
    fn tx_19_diff_lines_read_their_marker() {
        assert_eq!(tokens(Lang::Diff, "+a"), [run("+a", Token::Added)]);
        assert_eq!(tokens(Lang::Diff, "-b"), [run("-b", Token::Removed)]);
        assert_eq!(
            tokens(Lang::Diff, "@@ -1 +1 @@"),
            [run("@@ -1 +1 @@", Token::Keyword)]
        );
        assert_eq!(
            tokens(Lang::Diff, "+++ b/x"),
            [run("+++ b/x", Token::Plain)]
        );
        assert_eq!(tokens(Lang::Diff, " c"), [run(" c", Token::Plain)]);
        assert_eq!(
            tokens(Lang::Diff, "--- a/x"),
            [run("--- a/x", Token::Plain)]
        );
        assert!(tokens(Lang::Diff, "").is_empty());
    }

    /// Every fence tag names its language, and a tag outside the list names none.
    #[test]
    fn tx_19_fence_tags_name_a_language() {
        let cases = [
            ("rust", Some(Lang::Rust)),
            ("rs", Some(Lang::Rust)),
            ("ts", Some(Lang::Script)),
            ("typescript", Some(Lang::Script)),
            ("js", Some(Lang::Script)),
            ("javascript", Some(Lang::Script)),
            ("jsx", Some(Lang::Script)),
            ("tsx", Some(Lang::Script)),
            ("mjs", Some(Lang::Script)),
            ("cjs", Some(Lang::Script)),
            ("py", Some(Lang::Python)),
            ("python", Some(Lang::Python)),
            ("sh", Some(Lang::Shell)),
            ("bash", Some(Lang::Shell)),
            ("shell", Some(Lang::Shell)),
            ("zsh", Some(Lang::Shell)),
            ("console", Some(Lang::Shell)),
            ("json", Some(Lang::Json)),
            ("jsonc", Some(Lang::Json)),
            ("diff", Some(Lang::Diff)),
            ("patch", Some(Lang::Diff)),
            ("", None),
            ("text", None),
            ("toml", None),
        ];
        for (tag, want) in cases {
            assert_eq!(lang(tag), want, "tag {tag:?}");
        }
        assert_eq!(lang("Rust"), Some(Lang::Rust));
        assert_eq!(lang("JSONC"), Some(Lang::Json));
    }

    /// Neighbouring runs of one kind merge and no run is empty, so a draw loop walks few runs.
    #[test]
    fn tx_19_runs_merge_and_never_empty() {
        for line in [
            "let a = 1;",
            "  // only a note",
            "fn f() {}",
            "plain words here",
            "",
        ] {
            let runs = tokens(Lang::Rust, line);
            assert_eq!(joined(Lang::Rust, line), line);
            for (text, _) in &runs {
                assert!(!text.is_empty(), "{line:?} drew an empty run");
            }
            for pair in runs.windows(2) {
                assert_ne!(pair[0].1, pair[1].1, "{line:?} drew two runs of one kind");
            }
        }
    }
}
