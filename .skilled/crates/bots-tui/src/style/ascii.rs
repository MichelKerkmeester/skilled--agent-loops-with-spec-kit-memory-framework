// ───────────────────────────────────────────────────────────────────
// MODULE: ASCII
// ───────────────────────────────────────────────────────────────────

//! The last ASCII pass's symbol table.

// ───────────────────────────────────────────────────────────────────
// 1. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// The ASCII fallback for one drawn cell symbol, or `None` when the symbol is already ASCII.
///
/// This is the last pass of an ASCII frame. The per-site choices pick the glyphs they know, and
/// this maps whatever is left, so a border or a payload cannot put a byte at or above 0x80 on
/// the screen. Every fallback is itself ASCII, so one pass is enough.
pub fn ascii_symbol(symbol: &str) -> Option<&'static str> {
    if symbol.is_ascii() {
        return None;
    }
    Some(match symbol {
        "\u{b7}" => "-",
        "\u{2026}" => ".",
        "\u{2192}" => ">",
        "\u{2190}" => "<",
        "\u{2191}" => "^",
        "\u{2193}" => "v",
        "\u{276f}" => ">",
        "\u{203a}" => ">",
        "\u{2500}" => "-",
        "\u{2502}" => "|",
        "\u{25cf}" => "!",
        "\u{25d1}" => "*",
        "\u{25cc}" => "o",
        "\u{2298}" => "-",
        "\u{23bf}" => "\\",
        other => {
            let mut chars = other.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) if ('\u{2500}'..='\u{257f}').contains(&c) => "+",
                _ => "?",
            }
        }
    })
}

// ───────────────────────────────────────────────────────────────────
// 2. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Every symbol the frame can draw maps to an ASCII fallback, and an ASCII symbol is left
    /// alone so the pass can run over every cell.
    #[test]
    fn ascii_symbol_maps_every_drawn_glyph() {
        assert_eq!(ascii_symbol("\u{b7}"), Some("-"));
        assert_eq!(ascii_symbol("\u{2026}"), Some("."));
        assert_eq!(ascii_symbol("\u{2192}"), Some(">"));
        assert_eq!(ascii_symbol("\u{2190}"), Some("<"));
        assert_eq!(ascii_symbol("\u{2191}"), Some("^"));
        assert_eq!(ascii_symbol("\u{2193}"), Some("v"));
        assert_eq!(ascii_symbol("\u{276f}"), Some(">"));
        assert_eq!(ascii_symbol("\u{203a}"), Some(">"));
        assert_eq!(ascii_symbol("\u{2500}"), Some("-"));
        assert_eq!(ascii_symbol("\u{2502}"), Some("|"));
        assert_eq!(ascii_symbol("\u{25cf}"), Some("!"));
        assert_eq!(ascii_symbol("\u{25d1}"), Some("*"));
        assert_eq!(ascii_symbol("\u{25cc}"), Some("o"));
        assert_eq!(ascii_symbol("\u{2298}"), Some("-"));
        assert_eq!(ascii_symbol("\u{23bf}"), Some("\\"));
        assert_eq!(ascii_symbol("\u{250c}"), Some("+"));
        assert_eq!(ascii_symbol("\u{2514}"), Some("+"));
        assert_eq!(ascii_symbol("\u{257f}"), Some("+"));
        assert_eq!(ascii_symbol("\u{2713}"), Some("?"));
        assert_eq!(ascii_symbol("\u{1f680}"), Some("?"));
        assert_eq!(ascii_symbol("caf\u{e9}"), Some("?"));

        assert_eq!(ascii_symbol(""), None);
        assert_eq!(ascii_symbol(" "), None);
        assert_eq!(ascii_symbol("a"), None);
        assert_eq!(ascii_symbol("..."), None);

        // Every fallback is itself ASCII, so one pass over the frame is enough.
        for symbol in [
            "\u{b7}",
            "\u{2026}",
            "\u{2192}",
            "\u{2190}",
            "\u{2191}",
            "\u{2193}",
            "\u{276f}",
            "\u{203a}",
            "\u{2500}",
            "\u{2502}",
            "\u{25cf}",
            "\u{25d1}",
            "\u{25cc}",
            "\u{2298}",
            "\u{23bf}",
            "\u{250c}",
            "\u{2713}",
            "\u{1f680}",
        ] {
            let fallback = ascii_symbol(symbol).expect("a non-ASCII symbol has a fallback");
            assert!(fallback.is_ascii(), "{symbol} falls back to {fallback}");
        }
    }
}
