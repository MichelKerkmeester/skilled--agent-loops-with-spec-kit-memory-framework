// ───────────────────────────────────────────────────────────────────
// MODULE: Markdown
// ───────────────────────────────────────────────────────────────────

//! One rendered line of a reply's markdown, each run in the role its meaning names.

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::text::Span;

use crate::components::highlight::code_spans;
use crate::style::look::Look;
use crate::text::markdown::{Mark, MdLine};

// ───────────────────────────────────────────────────────────────────
// 2. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The spans of one rendered line, left to right.
///
/// A list item's mark draws the sheet's glyph in place of the marker the reply typed, so no
/// asterisk or hyphen of the source reaches the cell. Every glyph is one cell, so the line keeps
/// the width the wrap measured.
///
/// A fenced block's line is highlighted by its tag while `highlight` holds, and draws as one
/// plain run otherwise.
pub fn md_spans(look: &Look, line: &MdLine, highlight: bool) -> Vec<Span<'static>> {
    if let (true, Some(tag)) = (highlight, line.code.as_deref()) {
        return line
            .segs
            .iter()
            .flat_map(|seg| code_spans(look, tag, &seg.text))
            .collect();
    }
    line.segs
        .iter()
        .map(|seg| match seg.mark {
            Mark::Plain => Span::styled(seg.text.clone(), look.role(|roles| roles.turn_text)),
            Mark::Bold => Span::styled(seg.text.clone(), look.role(|roles| roles.md_bold)),
            Mark::Italic => Span::styled(seg.text.clone(), look.role(|roles| roles.md_italic)),
            Mark::Code => Span::styled(seg.text.clone(), look.role(|roles| roles.md_code)),
            Mark::Heading => Span::styled(seg.text.clone(), look.role(|roles| roles.md_heading)),
            Mark::Bullet => Span::styled(
                look.glyph(|glyphs| glyphs.list_bullet),
                look.role(|roles| roles.md_bullet),
            ),
            Mark::Block => Span::styled(seg.text.clone(), look.role(|roles| roles.md_block)),
        })
        .collect()
}

// ───────────────────────────────────────────────────────────────────
// 3. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    use crate::style::look::Tier;
    use crate::style::sheet::SHEET;
    use crate::text::markdown::render;

    /// The drawn text of a line, every span joined.
    fn drawn(look: &Look, line: &MdLine) -> String {
        md_spans(look, line, true)
            .iter()
            .map(|span| span.content.as_ref())
            .collect()
    }

    /// A list item draws the sheet's mark, and its ASCII stand-in under `--ascii`, never the
    /// asterisk the reply typed.
    #[test]
    fn tx_04_a_list_item_draws_the_sheet_mark() {
        let lines = render("* first", 40);
        let unicode = Look::new(&SHEET, Tier::C16, false, false);
        let ascii = Look::new(&SHEET, Tier::C16, false, true);
        assert_eq!(drawn(&unicode, &lines[0]), "\u{25e6} first");
        assert_eq!(drawn(&ascii, &lines[0]), "- first");
    }

    /// Bold, a heading and inline code each take their own role, and mono keeps the weights.
    #[test]
    fn tx_04_each_mark_takes_its_role() {
        let look = Look::new(&SHEET, Tier::C256, false, false);
        let line = &render("**b** `c`", 40)[0];
        let spans = md_spans(&look, line, true);
        assert_eq!(spans[0].style, look.role(|roles| roles.md_bold));
        assert_eq!(spans[2].style, look.role(|roles| roles.md_code));
        let heading = &render("# Title", 40)[0];
        assert_eq!(
            md_spans(&look, heading, true)[0].style,
            look.role(|roles| roles.md_heading)
        );
        let mono = Look::new(&SHEET, Tier::C256, true, false);
        let style = md_spans(&mono, line, true)[0].style;
        assert_eq!(style.fg, None);
        assert!(style.add_modifier.contains(ratatui::style::Modifier::BOLD));
    }
}
