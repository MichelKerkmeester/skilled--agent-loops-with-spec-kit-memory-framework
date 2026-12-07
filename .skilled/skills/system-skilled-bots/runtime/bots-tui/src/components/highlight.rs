// ───────────────────────────────────────────────────────────────────
// MODULE: Highlight
// ───────────────────────────────────────────────────────────────────

//! One line of a fenced block, its runs drawn in the role their kind names.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Style;
use ratatui::text::Span;

use crate::style::look::Look;
use crate::text::highlight::{lang, tokens, Token};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The spans of one standalone line of a block tagged `tag`.
///
/// A rendered reply does not come through here: its block runs carry their kinds from the
/// markdown renderer and meet their roles in `token_style`. The gallery draws single lines with
/// this, so a catalogue frame shows each language without a whole reply around it.
///
/// A block whose tag names no language the tokenizer knows draws as one plain run, the same run
/// a block draws while highlighting is off, so an untagged block never takes a colour by guess.
pub fn code_spans(look: &Look, tag: &str, text: &str) -> Vec<Span<'static>> {
    let Some(lang) = lang(tag) else {
        return vec![Span::styled(
            text.to_string(),
            look.role(|roles| roles.md_block),
        )];
    };
    tokens(lang, text)
        .into_iter()
        .map(|(run, token)| Span::styled(run, token_style(look, token)))
        .collect()
}

/// The style a kind of code draws in, the one place a token meets its role.
pub fn token_style(look: &Look, token: Token) -> Style {
    match token {
        Token::Plain => look.role(|roles| roles.md_block),
        Token::Keyword => look.role(|roles| roles.code_keyword),
        Token::Str => look.role(|roles| roles.code_string),
        Token::Comment => look.role(|roles| roles.code_comment),
        Token::Number => look.role(|roles| roles.code_number),
        Token::Added => look.role(|roles| roles.code_added),
        Token::Removed => look.role(|roles| roles.code_removed),
    }
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;

    /// A rust line draws its keyword and its string in two colours, an untagged line in one, and
    /// mono in none.
    #[test]
    fn tx_19_a_rust_line_takes_two_colours_and_an_untagged_one_none() {
        let look = Look::new(&SHEET, Tier::C16, false, false);
        let spans = code_spans(&look, "rust", "let s = \"hi\";");
        let keyword = spans.iter().find(|span| span.content == "let");
        let literal = spans.iter().find(|span| span.content == "\"hi\"");
        let (Some(keyword), Some(literal)) = (keyword, literal) else {
            panic!("the runs are {spans:?}");
        };
        assert!(keyword.style.fg.is_some() && literal.style.fg.is_some());
        assert_ne!(keyword.style.fg, literal.style.fg);
        assert_eq!(code_spans(&look, "", "let s = 1;").len(), 1);
        let mono = Look::new(&SHEET, Tier::C16, true, false);
        for span in code_spans(&mono, "rust", "let s = \"hi\";") {
            assert_eq!(span.style.fg, None);
        }
    }
}
