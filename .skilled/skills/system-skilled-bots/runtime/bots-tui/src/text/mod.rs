// ───────────────────────────────────────────────────────────────────
// MODULE: Text
// ───────────────────────────────────────────────────────────────────

//! Pure functions over strings: the sanitizers, the cut, the padding and the count.
//! Nothing here draws a cell, so a module can reach a helper without reaching the frame.

/// The age formatters.
pub mod age;
/// The draft's rows, its caret and the paste chips it stands in for.
pub mod draft;
/// The runs a fenced block's code splits into, by language.
pub mod highlight;
/// The markdown subset a reply draws as structure.
pub mod markdown;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// Replaces every control character and every bidirectional override with a question mark.
///
/// Runtime text passes through here before it is drawn, so a payload cannot move the cursor
/// or reorder a cell.
pub fn printable(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
                '?'
            } else {
                c
            }
        })
        .collect()
}

/// Removes the characters a draft must not carry into a send, and counts what it removed.
///
/// A line feed is kept, so a multi-line draft still sends its lines. The zero-width joiner stays
/// because emoji are joined with it.
pub fn strip_hidden(text: &str) -> (String, usize) {
    let mut kept = String::with_capacity(text.len());
    let mut removed = 0;
    for c in text.chars() {
        let hidden = (c.is_control() && c != '\n')
            || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            || matches!(c, '\u{200b}' | '\u{200c}' | '\u{2060}' | '\u{feff}')
            || matches!(c, '\u{e0000}'..='\u{e007f}');
        if hidden {
            removed += 1;
        } else {
            kept.push(c);
        }
    }
    (kept, removed)
}

/// Cuts text to a display width, marking the cut with the ellipsis the caller draws.
///
/// The walk stops at the first character that does not fit, so a double-width character is
/// never split across two cells and a combining mark is dropped with the base it modifies.
pub fn clip(text: &str, width: usize, ellipsis: &str) -> String {
    if UnicodeWidthStr::width(text) <= width {
        return text.to_string();
    }
    let ellipsis_width = UnicodeWidthStr::width(ellipsis);
    if width < ellipsis_width {
        return ellipsis.chars().take(width).collect();
    }
    let budget = width - ellipsis_width;
    let mut drawn = String::new();
    let mut used: usize = 0;
    for c in text.chars() {
        let step = UnicodeWidthChar::width(c).unwrap_or(0);
        if used.saturating_add(step) > budget {
            break;
        }
        drawn.push(c);
        used += step;
    }
    drawn.push_str(ellipsis);
    drawn
}

/// Pads text with spaces to a display width, always adding at least one.
pub fn pad(text: &str, width: usize) -> String {
    let mut out = String::from(text);
    let fill = width.saturating_sub(UnicodeWidthStr::width(text)).max(1);
    out.push_str(&" ".repeat(fill));
    out
}

/// A count with its singular or plural noun.
pub fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// The tail of a text that fits a display width, so the newest typed character stays on screen.
pub fn tail(text: &str, width: usize) -> String {
    let mut used = 0usize;
    let mut kept: Vec<char> = Vec::new();
    for c in text.chars().rev() {
        let step = UnicodeWidthChar::width(c).unwrap_or(0);
        if used.saturating_add(step) > width {
            break;
        }
        used += step;
        kept.push(c);
    }
    kept.iter().rev().collect()
}

/// The head of a line that fits a display width, so the text after the caret stops at the edge.
pub fn head_within(text: &str, width: usize) -> String {
    let mut kept = String::new();
    let mut used: usize = 0;
    for c in text.chars() {
        let step = UnicodeWidthChar::width(c).unwrap_or(0);
        if used.saturating_add(step) > width {
            break;
        }
        kept.push(c);
        used += step;
    }
    kept
}

/// The tail of a line that fits a display width, so the end of a long line stays in view.
pub fn tail_within(text: &str, width: usize) -> String {
    if UnicodeWidthStr::width(text) <= width {
        return text.to_string();
    }
    let mut kept: Vec<char> = Vec::new();
    let mut used: usize = 0;
    for c in text.chars().rev() {
        let step = UnicodeWidthChar::width(c).unwrap_or(0);
        if used.saturating_add(step) > width {
            break;
        }
        used += step;
        kept.push(c);
    }
    kept.iter().rev().collect()
}

/// Wraps one line at a display width, breaking at the last space that fits and never splitting a wide cell.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    wrap_joined(text, width)
        .into_iter()
        .map(|(line, _)| line)
        .collect()
}

/// The lines `wrap` gives, each with how it joins the line above it.
pub(crate) fn wrap_joined(text: &str, width: usize) -> Vec<(String, crate::text::markdown::Join)> {
    use crate::text::markdown::Join;
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut used = 0;
    let mut join = Join::Line;
    for c in text.chars() {
        let step = UnicodeWidthChar::width(c).unwrap_or(0);
        if used + step > width && !line.is_empty() {
            match line.rfind(' ') {
                Some(at) => {
                    // The space is dropped and the rest of the line carries over to the next one.
                    let rest = line[at + 1..].to_string();
                    line.truncate(at);
                    lines.push((std::mem::take(&mut line), join));
                    join = Join::Space;
                    line = rest;
                    used = UnicodeWidthStr::width(line.as_str());
                }
                None => {
                    lines.push((std::mem::take(&mut line), join));
                    join = Join::Cut;
                    used = 0;
                }
            }
        }
        line.push(c);
        used += step;
    }
    lines.push((line, join));
    lines
}

/// The most characters a title keeps before it is drawn, so a payload of any length costs one cut.
pub const TITLE_MAX_CHARS: usize = 320;

/// Whether a character is a format character a title must not carry: the bidirectional marks,
/// overrides and isolates, the zero-width space and word joiner, the byte-order mark, the soft
/// hyphen, the invisible operators and the tag characters. The zero-width joiner and non-joiner
/// stay, because emoji sequences and some scripts are built with them.
fn format_char(c: char) -> bool {
    matches!(
        c,
        '\u{ad}'
            | '\u{600}'..='\u{605}'
            | '\u{61c}'
            | '\u{6dd}'
            | '\u{70f}'
            | '\u{180e}'
            | '\u{200b}'
            | '\u{200e}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206f}'
            | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{e0000}'..='\u{e007f}'
    )
}

/// A conversation title made safe to draw, absent when nothing printable is left.
///
/// A title is runtime text the screen did not write, so it is cleaned again here: every control
/// character becomes a space, every format character leaves, runs of white space become one space
/// and the ends are trimmed. At most `TITLE_MAX_CHARS` characters are kept, and the drawing site
/// cuts the rest to its width by display cells.
pub fn title_line(text: &str) -> Option<String> {
    let mut line = String::new();
    // The characters kept so far, counted as they are pushed so the cut costs one pass.
    let mut kept = 0;
    let mut blank = false;
    for c in text.chars() {
        if format_char(c) {
            continue;
        }
        if c.is_control() || c.is_whitespace() {
            blank = !line.is_empty();
            continue;
        }
        if kept >= TITLE_MAX_CHARS {
            break;
        }
        if blank {
            line.push(' ');
            kept += 1;
            blank = false;
        }
        line.push(c);
        kept += 1;
    }
    (!line.is_empty()).then_some(line)
}

/// The `http` and `https` links in one drawn row, as half-open ranges of char indexes.
///
/// Only those two schemes are links, so a payload cannot hand the terminal a target for another
/// scheme. A range ends at the first character a link cannot hold and leaves off the punctuation
/// a sentence adds to its end, so the drawn text keeps its full stop while the link does not.
pub fn web_links(text: &str) -> Vec<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    let mut links = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let opening = match scheme_len(&chars, at) {
            Some(len) if at == 0 || !chars[at - 1].is_ascii_alphanumeric() => len,
            _ => {
                at += 1;
                continue;
            }
        };
        let body = at + opening;
        let mut end = body;
        while end < chars.len() && link_char(chars[end]) {
            end += 1;
        }
        let mut stop = end;
        while stop > body && matches!(chars[stop - 1], '.' | ',' | ';' | ':' | '!' | '?') {
            stop -= 1;
        }
        if stop > body && chars[stop - 1] == ')' && !chars[at..stop].contains(&'(') {
            stop -= 1;
        }
        if stop > body {
            links.push((at, stop));
        }
        at = end.max(at + 1);
    }
    links
}

/// The width in chars of the scheme that opens a link at `at`, absent when none does.
fn scheme_len(chars: &[char], at: usize) -> Option<usize> {
    ["https://", "http://"].into_iter().find_map(|scheme| {
        let len = scheme.chars().count();
        let run = chars.get(at..at + len)?;
        let same = scheme
            .chars()
            .zip(run)
            .all(|(want, got)| want.eq_ignore_ascii_case(got));
        same.then_some(len)
    })
}

/// Whether a character may sit inside a link: ASCII graphic, minus the ones that close a word in
/// markdown or in shell text.
fn link_char(c: char) -> bool {
    c.is_ascii_graphic()
        && !matches!(
            c,
            '<' | '>' | '"' | '\'' | '`' | '{' | '}' | '|' | '\\' | '^'
        )
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Control characters and bidirectional overrides become question marks, the rest stays.
    #[test]
    fn printable_replaces_control_characters() {
        assert_eq!(printable("bots: bad\u{1b}[2Jvalue"), "bots: bad?[2Jvalue");
        assert_eq!(printable("a\nb\rc\td"), "a?b?c?d");
        assert_eq!(printable("x\u{202e}y\u{2066}z"), "x?y?z");
        assert_eq!(printable("caf\u{e9} \u{2713}"), "caf\u{e9} \u{2713}");
    }

    /// A draft loses the hidden characters and keeps the line feed and the zero-width joiner.
    #[test]
    fn strip_hidden_removes_the_hidden_characters() {
        assert_eq!(strip_hidden("hi\u{200b}there"), ("hithere".to_string(), 1));
        assert_eq!(
            strip_hidden("a\u{200c}b\u{2060}c\u{feff}d"),
            ("abcd".to_string(), 3)
        );
        assert_eq!(strip_hidden("x\u{202e}y\u{2066}z"), ("xyz".to_string(), 2));
        assert_eq!(
            strip_hidden("t\u{e0001}u\u{e007f}v"),
            ("tuv".to_string(), 2)
        );
        assert_eq!(strip_hidden("a\u{1}b\tc\rd"), ("abcd".to_string(), 3));
        assert_eq!(strip_hidden("one\ntwo"), ("one\ntwo".to_string(), 0));
        assert_eq!(strip_hidden("a\u{200d}b"), ("a\u{200d}b".to_string(), 0));
        assert_eq!(strip_hidden(""), (String::new(), 0));
    }

    /// A clipped string keeps its text when it fits and never draws wider than its width.
    #[test]
    fn clips_by_display_width() {
        let ellipsis = "\u{2026}";
        let dots = "...";
        assert_eq!(clip("hello", 5, ellipsis), "hello");
        assert_eq!(clip("hello", 9, dots), "hello");

        assert_eq!(clip("hello world", 8, ellipsis), "hello w\u{2026}");
        assert_eq!(clip("hello world", 8, dots), "hello...");

        // A double-width character is dropped whole rather than split across two cells.
        assert_eq!(
            clip(
                "\u{65e5}\u{672c}\u{8a9e}\u{30c6}\u{30ad}\u{30b9}\u{30c8}",
                7,
                ellipsis
            ),
            "\u{65e5}\u{672c}\u{8a9e}\u{2026}"
        );
        assert_eq!(
            clip(
                "\u{65e5}\u{672c}\u{8a9e}\u{30c6}\u{30ad}\u{30b9}\u{30c8}",
                6,
                ellipsis
            ),
            "\u{65e5}\u{672c}\u{2026}"
        );
        assert_eq!(clip("ab\u{1f680}cd", 4, ellipsis), "ab\u{2026}");

        // A combining mark stays with the base character it modifies.
        assert_eq!(
            clip("e\u{301}e\u{301}e\u{301}xyz", 3, ellipsis),
            "e\u{301}e\u{301}\u{2026}"
        );

        assert_eq!(clip("hello", 0, ellipsis), "");
        assert_eq!(clip("hello world", 2, dots), "..");

        for width in 0..=12 {
            for text in [
                "hello world",
                "\u{65e5}\u{672c}\u{8a9e}\u{30c6}\u{30ad}\u{30b9}\u{30c8}",
                "ab\u{1f680}cd",
                "e\u{301}e\u{301}e\u{301}xyz",
            ] {
                for end in [ellipsis, dots] {
                    let drawn = clip(text, width, end);
                    assert!(
                        UnicodeWidthStr::width(drawn.as_str()) <= width,
                        "{text:?} at {width} with {end:?} drew {drawn:?}"
                    );
                }
            }
        }
    }

    /// Only `http` and `https` links are found, as char ranges that leave the sentence's own
    /// punctuation outside the link.
    #[test]
    fn web_links_find_http_and_https_only() {
        let rows: [(&str, &[(usize, usize)]); 13] = [
            ("see https://example.com/a?b=1.", &[(4, 29)]),
            ("http://x.y", &[(0, 10)]),
            ("HTTPS://EXAMPLE.COM", &[(0, 19)]),
            ("javascript:alert(1)", &[]),
            ("file:///etc/passwd", &[]),
            ("data:text/html,hi", &[]),
            ("xhttps://a.b", &[]),
            ("https://", &[]),
            ("(https://a.b/c)", &[(1, 14)]),
            ("https://a.b/c_(d)", &[(0, 17)]),
            ("two https://a.b and http://c.d", &[(4, 15), (20, 30)]),
            ("https://a.b\u{1b}]8;;evil", &[(0, 11)]),
            ("caf\u{e9} https://a.b", &[(5, 16)]),
        ];
        for (text, want) in rows {
            assert_eq!(web_links(text), want, "{text:?}");
        }
    }
}
