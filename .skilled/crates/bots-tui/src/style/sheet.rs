//! How bots-ui looks. One line per entry. Change a value, then see every component with
//! `cargo test -q --locked --manifest-path .skilled/crates/bots-tui/Cargo.toml --test gallery -- --nocapture`.
//! A colour is a terminal word, idx(n) for the 256 table or hex("#rrggbb").

use super::look::*;

pub const SHEET: Sheet = Sheet {
    // Inks: the named colours every role draws in.
    colors: Inks {
        text: DEFAULT,
        dim: DARK_GRAY,
        accent: CYAN,
        stale: YELLOW,
        error: RED,
        needs_you: YELLOW,
        working: CYAN,
        scheduled: BLUE,
        done: GREEN,
        stopped: DARK_GRAY,
        failed: RED,
        recurring: MAGENTA,
        unknown: DEFAULT,
    },

    // Roles: the ink a part is drawn in, then its weights.
    roles: Roles {
        app_title: role(Text),
        flag_failed: role(Error),
        flag_stale: role(Stale),
        tab: role(Text),
        tab_active: role(Text).reversed(),
        rule: role(Dim),
        pane_title: role(Text),
        divider: role(Dim),
        group_heading: role(Text),
        row: role(Text),
        row_closed: role(Dim).dim(),
        row_selected: on_top().reversed(), // no ink: it patches the row it lies on
        detail: role(Text),
        mark_needs_you: role(NeedsYou),
        mark_working: role(Working),
        mark_scheduled: role(Scheduled),
        mark_done: role(Done),
        mark_stopped: role(Stopped),
        mark_failed: role(Failed),
        mark_recurring: role(Recurring),
        mark_unknown: role(Unknown),
        turn_label: role(Text),
        turn_text: role(Text),
        composer: role(Text),
        composer_rule: role(Dim),
        composer_rule_typing: role(Accent),
        hint: role(Dim),
        note: role(Text),
        banner: role(NeedsYou),
        status: role(Text),
        status_failed: role(Error),
        footer: role(Text),
        panel: role(Text),
        panel_sending: role(Dim),
        panel_refused: role(Error),
    },

    // Glyphs: the glyph, then its --ascii stand-in.
    glyphs: Glyphs {
        needs_you: glyph("!", "!"),
        working: glyph("·", "*"),
        scheduled: glyph("○", "o"),
        done: glyph("✓", "+"),
        stopped: glyph("–", "-"),
        failed: glyph("✗", "x"),
        recurring: glyph("↻", "r"),
        unknown: glyph("?", "?"),
        focus_mark: glyph("›", ">"),
        overlay_mark: glyph("❯", ">"),
        composer_prompt: glyph(">", ">"),
        rule: glyph("─", "-"),
        divider: glyph("│", "|"),
        separator: glyph("·", "-"),
        arrow_to: glyph("→", ">"),
        arrow_up: glyph("↑", "^"),
        arrow_down: glyph("↓", "v"),
        ellipsis: glyph("…", "..."),
        tab_open: glyph("[", "["),
        tab_close: glyph("]", "]"),
    },

    borders: Borders { panel: PLAIN },

    // Spacing: column widths, read by drawing only. Sizes the keys read are in metrics.rs.
    spacing: Spacing {
        bot_column: 17,
        activity_state_column: 12,
        inbox_state_column: 9,
        inbox_time_column: 9,
        detail_label: 9,
        chat_detail_label: 13,
        palette_name: 9,
    },
};

// ───────────────────────────────────────────────────────────────────
// TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use unicode_width::UnicodeWidthStr;

    use super::SHEET;
    use crate::style::look::{Glyph, Glyphs, Inks, Look, Role, Roles, Tier};
    use crate::style::{Colors, Theme, GLYPHS, SYSTEM};

    /// Every glyph line of the sheet with its name, so a sweep cannot miss one.
    fn every_glyph() -> [(&'static str, Glyph); 20] {
        let Glyphs {
            needs_you,
            working,
            scheduled,
            done,
            stopped,
            failed,
            recurring,
            unknown,
            focus_mark,
            overlay_mark,
            composer_prompt,
            rule,
            divider,
            separator,
            arrow_to,
            arrow_up,
            arrow_down,
            ellipsis,
            tab_open,
            tab_close,
        } = SHEET.glyphs;
        [
            ("needs_you", needs_you),
            ("working", working),
            ("scheduled", scheduled),
            ("done", done),
            ("stopped", stopped),
            ("failed", failed),
            ("recurring", recurring),
            ("unknown", unknown),
            ("focus_mark", focus_mark),
            ("overlay_mark", overlay_mark),
            ("composer_prompt", composer_prompt),
            ("rule", rule),
            ("divider", divider),
            ("separator", separator),
            ("arrow_to", arrow_to),
            ("arrow_up", arrow_up),
            ("arrow_down", arrow_down),
            ("ellipsis", ellipsis),
            ("tab_open", tab_open),
            ("tab_close", tab_close),
        ]
    }

    /// Every role line of the sheet with its name, so a sweep cannot miss one.
    fn every_role() -> [(&'static str, Role); 35] {
        let Roles {
            app_title,
            flag_failed,
            flag_stale,
            tab,
            tab_active,
            rule,
            pane_title,
            divider,
            group_heading,
            row,
            row_closed,
            row_selected,
            detail,
            mark_needs_you,
            mark_working,
            mark_scheduled,
            mark_done,
            mark_stopped,
            mark_failed,
            mark_recurring,
            mark_unknown,
            turn_label,
            turn_text,
            composer,
            composer_rule,
            composer_rule_typing,
            hint,
            note,
            banner,
            status,
            status_failed,
            footer,
            panel,
            panel_sending,
            panel_refused,
        } = SHEET.roles;
        [
            ("app_title", app_title),
            ("flag_failed", flag_failed),
            ("flag_stale", flag_stale),
            ("tab", tab),
            ("tab_active", tab_active),
            ("rule", rule),
            ("pane_title", pane_title),
            ("divider", divider),
            ("group_heading", group_heading),
            ("row", row),
            ("row_closed", row_closed),
            ("row_selected", row_selected),
            ("detail", detail),
            ("mark_needs_you", mark_needs_you),
            ("mark_working", mark_working),
            ("mark_scheduled", mark_scheduled),
            ("mark_done", mark_done),
            ("mark_stopped", mark_stopped),
            ("mark_failed", mark_failed),
            ("mark_recurring", mark_recurring),
            ("mark_unknown", mark_unknown),
            ("turn_label", turn_label),
            ("turn_text", turn_text),
            ("composer", composer),
            ("composer_rule", composer_rule),
            ("composer_rule_typing", composer_rule_typing),
            ("hint", hint),
            ("note", note),
            ("banner", banner),
            ("status", status),
            ("status_failed", status_failed),
            ("footer", footer),
            ("panel", panel),
            ("panel_sending", panel_sending),
            ("panel_refused", panel_refused),
        ]
    }

    /// A glyph draws exactly one cell and an empty one draws none, so a column never shifts.
    #[test]
    fn sheet_glyphs_are_one_cell() {
        for (name, glyph) in every_glyph() {
            let width = UnicodeWidthStr::width(glyph.glyph);
            assert_eq!(
                width, 1,
                "the {} glyph {:?} draws {width} cell(s)",
                name, glyph.glyph
            );
        }
    }

    /// A stand-in is ASCII and one character, so an ASCII frame holds no byte at or above 0x80.
    #[test]
    fn sheet_stand_ins_are_ascii() {
        for (name, glyph) in every_glyph() {
            assert!(
                glyph.stand_in.is_ascii(),
                "the {name} stand-in {:?} is not ASCII",
                glyph.stand_in
            );
            let chars = glyph.stand_in.chars().count();
            if name == "ellipsis" {
                // `clip` measures the ellipsis, so its stand-in is the three dots it draws.
                assert_eq!(chars, 3, "the ellipsis stand-in {:?}", glyph.stand_in);
            } else {
                assert_eq!(
                    chars, 1,
                    "the {} stand-in {:?} is {chars} characters",
                    name, glyph.stand_in
                );
            }
        }
    }

    /// Mono holds no colour and no background, so a meaning never rides on colour alone.
    #[test]
    fn sheet_mono_holds_no_colour() {
        let look = Look::new(&SHEET, Tier::C16, true, false);
        for (name, role) in every_role() {
            let style = look.role(|_| role);
            assert_eq!(
                style.fg, None,
                "the {name} role keeps a foreground under mono"
            );
            assert_eq!(
                style.bg, None,
                "the {name} role keeps a background under mono"
            );
        }
    }

    /// Mono takes the 16-colour weights, so a weight that carries a meaning survives with no colour.
    #[test]
    fn sheet_mono_keeps_the_16_colour_weights() {
        let mono = Look::new(&SHEET, Tier::C16, true, false);
        let colour = Look::new(&SHEET, Tier::C16, false, false);
        for (name, role) in every_role() {
            let held = mono.role(|_| role).add_modifier;
            assert!(
                held.contains(role.weights),
                "the {name} role loses its weights under mono"
            );
            assert!(
                held.contains(role.weights16),
                "the {name} role loses its 16-colour weights under mono"
            );
            assert_eq!(
                held,
                colour.role(|_| role).add_modifier,
                "the {name} role at 16 colours"
            );
        }
    }

    /// The sheet's 16-colour tier is the palette and the glyph table the components read today, so
    /// switching them to the sheet draws the same cells.
    #[test]
    fn sheet_matches_the_consts() {
        let Inks {
            text,
            dim,
            accent,
            stale,
            error,
            needs_you,
            working,
            scheduled,
            done,
            stopped,
            failed,
            recurring,
            unknown,
        } = SHEET.colors;
        let Colors {
            text: text_word,
            dim: dim_word,
            accent: accent_word,
            stale: stale_word,
            error: error_word,
            needs_you: needs_you_word,
            working: working_word,
            scheduled: scheduled_word,
            done: done_word,
            stopped: stopped_word,
            failed: failed_word,
            recurring: recurring_word,
            unknown: unknown_word,
        } = SYSTEM;
        let inks = [
            ("text", text, text_word),
            ("dim", dim, dim_word),
            ("accent", accent, accent_word),
            ("stale", stale, stale_word),
            ("error", error, error_word),
            ("needs_you", needs_you, needs_you_word),
            ("working", working, working_word),
            ("scheduled", scheduled, scheduled_word),
            ("done", done, done_word),
            ("stopped", stopped, stopped_word),
            ("failed", failed, failed_word),
            ("recurring", recurring, recurring_word),
            ("unknown", unknown, unknown_word),
        ];
        for (name, ink, word) in inks {
            assert_eq!(ink.c16, word, "the {name} ink at 16 colours");
        }

        for entry in GLYPHS {
            let found = every_glyph()
                .into_iter()
                .find_map(|(name, glyph)| (name == entry.state).then_some(glyph));
            let Some(glyph) = found else {
                panic!("the sheet holds no {} glyph", entry.state);
            };
            assert_eq!(
                glyph.glyph, entry.unicode,
                "the {} unicode glyph",
                entry.state
            );
            assert_eq!(
                glyph.stand_in, entry.ascii,
                "the {} ascii glyph",
                entry.state
            );
        }

        for ascii in [false, true] {
            let theme = Theme { mono: false, ascii };
            let look = Look::new(&SHEET, Tier::C16, false, ascii);
            assert_eq!(
                look.glyph(|glyphs| glyphs.focus_mark),
                theme.focus_mark(),
                "the focus mark at ascii {ascii}"
            );
            assert_eq!(
                look.glyph(|glyphs| glyphs.rule),
                theme.rule(),
                "the rule at ascii {ascii}"
            );
        }
    }
}
