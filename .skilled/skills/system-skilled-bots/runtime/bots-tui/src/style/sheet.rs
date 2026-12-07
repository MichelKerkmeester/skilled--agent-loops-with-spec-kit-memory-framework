//! How bots-ui looks. One line per entry. Change a value, then see every component with
//! `cargo test -q --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery -- --nocapture`.
//! A colour is a terminal word, idx(n) for the 256 table or hex("#rrggbb").

use super::look::*;

pub const SHEET: Sheet = Sheet {
    // Inks: the named colours every role draws in.
    // The three hues a tier picks are Orca's light phone palette values, MIT, see
    // THIRD-PARTY-NOTICES.md.
    colors: Inks {
        text: DEFAULT,
        // The quiet inks take one soft grey, the secondary text of the agent apps this screen is
        // modelled on, light enough to read on a dark page. The light page darkens them.
        dim: tiers(DEFAULT, idx(145), hex("#afafaf")),
        // The accent marks focus alone: the pane that holds the keys, its title, its rules, the
        // input frame and a key on the status bar, in one pale blue.
        accent: tiers(LIGHT_BLUE, idx(153), hex("#afd7ff")),
        stale: YELLOW,
        error: tiers(RED, idx(160), hex("#e40014")),
        // Salmon for what waits on you. The sixteen words hold no salmon, so that tier keeps
        // yellow and the roles add bold there.
        needs_you: tiers(YELLOW, idx(174), hex("#d78787")),
        // A run at work shares the accent's pale blue, as the working line does.
        working: tiers(LIGHT_BLUE, idx(153), hex("#afd7ff")),
        scheduled: tiers(DEFAULT, idx(145), hex("#afafaf")),
        done: tiers(DEFAULT, idx(145), hex("#afafaf")),
        stopped: tiers(DEFAULT, idx(145), hex("#afafaf")),
        failed: tiers(RED, idx(160), hex("#e40014")),
        recurring: tiers(DEFAULT, idx(145), hex("#afafaf")),
        unknown: DEFAULT,
        tile_ink: tiers(BLACK, idx(16), hex("#000000")),
        // The picked bot's tile, in lavender.
        tile_band: tiers(DEFAULT, idx(189), hex("#d7d7ff")),
        code: tiers(CYAN, idx(31), hex("#0087af")),
        keyword: tiers(MAGENTA, idx(133), hex("#af5faf")),
        literal: tiers(GREEN, idx(64), hex("#5f8700")),
        added: tiers(GREEN, idx(28), hex("#008700")),
        // The active tab's chip: white on a grey fill. It has no 16-colour value, so the tab
        // draws in reverse there.
        tab_ink: tiers(DEFAULT, idx(231), hex("#ffffff")),
        tab_fill: tiers(DEFAULT, idx(59), hex("#5f5f5f")),
    },

    // Roles: the ink a part is drawn in, then its weights.
    roles: Roles {
        app_title: role(Text).bold(),
        flag_failed: role(Error),
        flag_stale: role(Stale),
        tab: role(Dim).dim16(),
        tab_active: role(Text).bold(),
        tab_chip: role(TabInk).on(TabFill).bold().reversed16(),
        tab_count: role(NeedsYou).bold(),
        pane_rule: role(Dim).dim16(),
        pane_rule_focus: role(Accent),
        pane_title_focus: role(Accent).bold(),
        footer_key: role(Accent).bold(),
        tile_selected: role(TileInk).on(TileBand).bold(), // Orca's avatar sky blue, MIT, see THIRD-PARTY-NOTICES.md.
        pane_title: role(Text),
        divider: role(Dim).dim16(),
        group_heading: role(Text).bold(),
        row: role(Text),
        row_closed: role(Dim).dim(),
        row_meta: role(Dim).dim16(),
        tile: role(Dim),
        row_selected: on_top().bold(), // no ink: it patches the row it lies on
        row_band: on_top().bold(),     // no ink: the selection surface fills its band
        selection: on_top().reversed(), // no ink: it patches the cells it lies on
        detail: role(Text),
        mark_needs_you: role(NeedsYou).bold16(),
        mark_working: role(Working),
        mark_scheduled: role(Scheduled).dim16(),
        mark_done: role(Done).dim16(),
        mark_done_unseen: role(Done).bold(),
        mark_stopped: role(Stopped).dim16(),
        mark_failed: role(Failed),
        mark_recurring: role(Recurring).dim16(),
        mark_unknown: role(Unknown),
        // The transcript reads plain on the page, so the operator's turn carries no band.
        turn_text: role(Text),
        turn_failed: role(Error),
        composer_frame: role(Accent),
        turn_bar: role(Accent),
        composer: role(Text),
        composer_rule: role(Dim).dim16(),
        composer_rule_typing: role(Accent).bold(),
        hint: role(Dim).dim16(),
        note: role(Text),
        status: role(Text),
        status_failed: role(Text),
        footer: role(Dim).dim16(),
        panel: role(Text),
        panel_rule: role(Accent).bold(),
        panel_sending: role(Dim).dim16(),
        panel_refused: role(Error),
        md_bold: role(Text).bold(),
        md_italic: role(Text).italic(),
        md_code: role(Code),
        md_heading: role(Text).bold().underlined(),
        md_bullet: role(Dim).dim16(),
        md_block: role(Text),
        code_keyword: role(Keyword),
        code_string: role(Literal),
        code_comment: role(Dim).italic(),
        code_number: role(Code),
        code_added: role(Added),
        code_removed: role(Error),
    },

    // Glyphs: the glyph, then its --ascii stand-in.
    glyphs: Glyphs {
        needs_you: glyph("●", "!"),
        working: glyph("◑", "*"),
        scheduled: glyph("◌", "o"),
        done: glyph("✓", "+"),
        stopped: glyph("⊘", "-"),
        failed: glyph("✗", "x"),
        recurring: glyph("↻", "r"),
        unknown: glyph("?", "?"),
        focus_mark: glyph("❯", ">"),
        overlay_mark: glyph("❯", ">"),
        composer_prompt: glyph("❯", ">"),
        reply: glyph("●", "+"),
        rule: glyph("─", "-"),
        divider: glyph("│", "|"),
        separator: glyph("·", "-"),
        nested: glyph("⎿", "\\"),
        arrow_to: glyph("→", ">"),
        arrow_up: glyph("↑", "^"),
        arrow_down: glyph("↓", "v"),
        ellipsis: glyph("…", "..."),
        list_bullet: glyph("◦", "-"),
        quote_bar: glyph("▎", "|"),
        idle: glyph("○", "."),
        fold_closed: glyph("▸", "+"),
        fold_open: glyph("▾", "-"),
        corner_top_left: glyph("╭", "+"),
        corner_top_right: glyph("╮", "+"),
        corner_bottom_left: glyph("╰", "+"),
        corner_bottom_right: glyph("╯", "+"),
        // Nerd Font icons, drawn only under --nerd-font. Each is an icon alone, so a terminal
        // without the font and every ASCII frame draw nothing in its place.
        bot: icon("\u{f06a9}"),
        branch: icon("\u{e0a0}"),
    },

    // Spinner: the working mark's frames, then their --ascii stand-ins.
    spinner: Frames {
        frames: &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"],
        stand_ins: &["|", "/", "-", "\\"],
    },

    borders: Borders { panel: PLAIN },

    // Spacing: column widths, read by drawing only. Sizes the keys read are in metrics.rs.
    spacing: Spacing {
        chat_detail_label: 13,
        palette_name: 9,
    },

    // Surfaces: one fill and five inks per plane. The fills are fixed greys, so a terminal that
    // reports its background can replace them with fills derived from the page it draws on.
    surfaces: Surfaces {
        dark: PairSet {
            chrome: pair(
                tiers(DEFAULT, idx(236), hex("#303030")),
                tiers(DEFAULT, idx(254), hex("#e4e4e4")),
                tiers(DEFAULT, idx(145), hex("#afafaf")),
                tiers(DEFAULT, idx(174), hex("#d78787")),
                tiers(DEFAULT, idx(153), hex("#afd7ff")),
                tiers(DEFAULT, idx(203), hex("#ff5f5f")),
            ),
            raised: pair(
                tiers(DEFAULT, idx(235), hex("#262626")),
                tiers(DEFAULT, idx(252), hex("#d0d0d0")),
                tiers(DEFAULT, idx(145), hex("#afafaf")),
                tiers(DEFAULT, idx(174), hex("#d78787")),
                tiers(DEFAULT, idx(153), hex("#afd7ff")),
                tiers(DEFAULT, idx(203), hex("#ff5f5f")),
            ),
            // The picked row stands on a lighter grey band, one step below the active tab's chip so the
            // two never read alike, and its inks lift to clear it.
            selection: pair(
                tiers(DEFAULT, idx(239), hex("#4e4e4e")),
                tiers(DEFAULT, idx(231), hex("#ffffff")),
                tiers(DEFAULT, idx(254), hex("#e4e4e4")),
                tiers(DEFAULT, idx(224), hex("#ffd7d7")),
                tiers(DEFAULT, idx(195), hex("#d7ffff")),
                tiers(DEFAULT, idx(224), hex("#ffd7d7")),
            ),
        },
        light: PairSet {
            chrome: pair(
                tiers(DEFAULT, idx(253), hex("#dadada")),
                tiers(DEFAULT, idx(234), hex("#1c1c1c")),
                tiers(DEFAULT, idx(240), hex("#585858")),
                tiers(DEFAULT, idx(95), hex("#875f5f")),
                tiers(DEFAULT, idx(24), hex("#005f87")),
                tiers(DEFAULT, idx(124), hex("#af0000")),
            ),
            raised: pair(
                tiers(DEFAULT, idx(254), hex("#e4e4e4")),
                tiers(DEFAULT, idx(234), hex("#1c1c1c")),
                tiers(DEFAULT, idx(240), hex("#585858")),
                tiers(DEFAULT, idx(95), hex("#875f5f")),
                tiers(DEFAULT, idx(24), hex("#005f87")),
                tiers(DEFAULT, idx(124), hex("#af0000")),
            ),
            selection: pair(
                tiers(DEFAULT, idx(252), hex("#d0d0d0")),
                tiers(DEFAULT, idx(232), hex("#080808")),
                tiers(DEFAULT, idx(238), hex("#444444")),
                tiers(DEFAULT, idx(95), hex("#875f5f")),
                tiers(DEFAULT, idx(24), hex("#005f87")),
                tiers(DEFAULT, idx(88), hex("#870000")),
            ),
        },
    },
};

// Dark: the system sheet as written, which is chosen for a dark page.
pub const DARK: Sheet = SHEET;

// Light: the sheet for a light background. The same roles take darker inks, because the pale blue,
// soft grey and lavender of the dark page vanish on a light one: a mid grey for quiet text, blue for
// focus and work, a deep salmon for what waits on you, magenta for a stale reading and a light grey
// chip for the active tab.
pub const LIGHT: Sheet = Sheet {
    colors: Inks {
        dim: tiers(BLACK, idx(241), hex("#636363")),
        scheduled: tiers(BLACK, idx(241), hex("#636363")),
        done: tiers(BLACK, idx(241), hex("#636363")),
        stopped: tiers(BLACK, idx(241), hex("#636363")),
        recurring: tiers(BLACK, idx(241), hex("#636363")),
        accent: tiers(BLUE, idx(25), hex("#1d6fb8")),
        working: tiers(BLUE, idx(25), hex("#1d6fb8")),
        needs_you: tiers(YELLOW, idx(131), hex("#af5f5f")),
        tile_band: tiers(DEFAULT, idx(147), hex("#afafff")),
        tab_fill: tiers(DEFAULT, idx(252), hex("#d0d0d0")),
        tab_ink: tiers(DEFAULT, idx(232), hex("#080808")),
        stale: MAGENTA,
        ..SHEET.colors
    },
    ..SHEET
};

/// The sheet a theme draws with on the page the terminal reported. The system theme follows the
/// page, so its pale dark-page inks never land on a light background, and silence reads as dark.
/// Mono draws the system sheet, because the look drops its every colour after the sheet is read.
pub const fn sheet_for(name: ThemeName, page: Polarity) -> &'static Sheet {
    match (name, page) {
        (ThemeName::System, Polarity::Light) | (ThemeName::Light, _) => &LIGHT,
        (ThemeName::System, Polarity::Dark) | (ThemeName::Mono, _) => &SHEET,
        (ThemeName::Dark, _) => &DARK,
    }
}

// ───────────────────────────────────────────────────────────────────
// TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use unicode_width::UnicodeWidthStr;

    use super::SHEET;
    use crate::style::look::{Glyph, Glyphs, Look, Role, Roles, Tier};

    /// Every glyph line of the sheet with its name, so a sweep cannot miss one.
    fn every_glyph() -> [(&'static str, Glyph); 31] {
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
            reply,
            rule,
            divider,
            separator,
            nested,
            arrow_to,
            arrow_up,
            arrow_down,
            ellipsis,
            list_bullet,
            quote_bar,
            idle,
            fold_closed,
            fold_open,
            corner_top_left,
            corner_top_right,
            corner_bottom_left,
            corner_bottom_right,
            bot,
            branch,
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
            ("reply", reply),
            ("rule", rule),
            ("divider", divider),
            ("separator", separator),
            ("nested", nested),
            ("arrow_to", arrow_to),
            ("arrow_up", arrow_up),
            ("arrow_down", arrow_down),
            ("ellipsis", ellipsis),
            ("list_bullet", list_bullet),
            ("quote_bar", quote_bar),
            ("idle", idle),
            ("fold_closed", fold_closed),
            ("fold_open", fold_open),
            ("corner_top_left", corner_top_left),
            ("corner_top_right", corner_top_right),
            ("corner_bottom_left", corner_bottom_left),
            ("corner_bottom_right", corner_bottom_right),
            ("bot", bot),
            ("branch", branch),
        ]
    }

    /// Every role line of the sheet with its name, so a sweep cannot miss one.
    fn every_role() -> [(&'static str, Role); 60] {
        let Roles {
            app_title,
            flag_failed,
            flag_stale,
            tab,
            tab_active,
            tab_chip,
            tab_count,
            pane_rule,
            pane_rule_focus,
            pane_title_focus,
            footer_key,
            tile_selected,
            pane_title,
            divider,
            group_heading,
            row,
            row_closed,
            row_meta,
            tile,
            row_selected,
            row_band,
            selection,
            detail,
            mark_needs_you,
            mark_working,
            mark_scheduled,
            mark_done,
            mark_done_unseen,
            mark_stopped,
            mark_failed,
            mark_recurring,
            mark_unknown,
            turn_text,
            turn_failed,
            composer_frame,
            turn_bar,
            composer,
            composer_rule,
            composer_rule_typing,
            hint,
            note,
            status,
            status_failed,
            footer,
            panel,
            panel_rule,
            panel_sending,
            panel_refused,
            md_bold,
            md_italic,
            md_code,
            md_heading,
            md_bullet,
            md_block,
            code_keyword,
            code_string,
            code_comment,
            code_number,
            code_added,
            code_removed,
        } = SHEET.roles;
        [
            ("app_title", app_title),
            ("flag_failed", flag_failed),
            ("flag_stale", flag_stale),
            ("tab", tab),
            ("tab_active", tab_active),
            ("tab_chip", tab_chip),
            ("tab_count", tab_count),
            ("pane_rule", pane_rule),
            ("pane_rule_focus", pane_rule_focus),
            ("pane_title_focus", pane_title_focus),
            ("footer_key", footer_key),
            ("tile_selected", tile_selected),
            ("pane_title", pane_title),
            ("divider", divider),
            ("group_heading", group_heading),
            ("row", row),
            ("row_closed", row_closed),
            ("row_meta", row_meta),
            ("tile", tile),
            ("row_selected", row_selected),
            ("row_band", row_band),
            ("selection", selection),
            ("detail", detail),
            ("mark_needs_you", mark_needs_you),
            ("mark_working", mark_working),
            ("mark_scheduled", mark_scheduled),
            ("mark_done", mark_done),
            ("mark_done_unseen", mark_done_unseen),
            ("mark_stopped", mark_stopped),
            ("mark_failed", mark_failed),
            ("mark_recurring", mark_recurring),
            ("mark_unknown", mark_unknown),
            ("turn_text", turn_text),
            ("turn_failed", turn_failed),
            ("composer_frame", composer_frame),
            ("turn_bar", turn_bar),
            ("composer", composer),
            ("composer_rule", composer_rule),
            ("composer_rule_typing", composer_rule_typing),
            ("hint", hint),
            ("note", note),
            ("status", status),
            ("status_failed", status_failed),
            ("footer", footer),
            ("panel", panel),
            ("panel_rule", panel_rule),
            ("panel_sending", panel_sending),
            ("panel_refused", panel_refused),
            ("md_bold", md_bold),
            ("md_italic", md_italic),
            ("md_code", md_code),
            ("md_heading", md_heading),
            ("md_bullet", md_bullet),
            ("md_block", md_block),
            ("code_keyword", code_keyword),
            ("code_string", code_string),
            ("code_comment", code_comment),
            ("code_number", code_number),
            ("code_added", code_added),
            ("code_removed", code_removed),
        ]
    }

    /// Whether a glyph is an icon alone: no mark and no stand-in, so only the font draws it.
    fn icon_only(glyph: &Glyph) -> bool {
        glyph.icon.is_some() && glyph.glyph.is_empty() && glyph.stand_in.is_empty()
    }

    /// A glyph draws exactly one cell and an empty one draws none, so a column never shifts.
    #[test]
    fn sheet_glyphs_are_one_cell() {
        for (name, glyph) in every_glyph() {
            if let Some(icon) = glyph.icon {
                let width = UnicodeWidthStr::width(icon);
                assert_eq!(width, 1, "the {name} icon {icon:?} draws {width} cell(s)");
            }
            // A mark that is an icon alone draws nothing without the font, so its glyph is empty.
            if icon_only(&glyph) {
                continue;
            }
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
            if icon_only(&glyph) {
                continue;
            }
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

    /// The eight run states draw eight distinct glyphs and eight distinct stand-ins, so with the
    /// colour off the glyph alone still tells one state from the next.
    #[test]
    fn sheet_run_glyphs_are_distinct() {
        let Glyphs {
            needs_you,
            working,
            scheduled,
            done,
            stopped,
            failed,
            recurring,
            unknown,
            ..
        } = SHEET.glyphs;
        let runs = [
            ("needs_you", needs_you),
            ("working", working),
            ("scheduled", scheduled),
            ("done", done),
            ("stopped", stopped),
            ("failed", failed),
            ("recurring", recurring),
            ("unknown", unknown),
        ];
        for (index, (name, glyph)) in runs.iter().enumerate() {
            for (other, other_glyph) in &runs[index + 1..] {
                assert_ne!(
                    glyph.glyph, other_glyph.glyph,
                    "the {name} and {other} glyphs are both {:?}",
                    glyph.glyph
                );
                assert_ne!(
                    glyph.stand_in, other_glyph.stand_in,
                    "the {name} and {other} stand-ins are both {:?}",
                    glyph.stand_in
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

    /// Every frame draws one cell and no two frames read alike, so the mark never shifts a column
    /// as it steps. Each ASCII frame is one character, so a frame under --ascii stays one cell.
    #[test]
    fn tx_07_spinner_frames_are_one_cell() {
        let frames = SHEET.spinner.frames;
        assert_eq!(frames.len(), 10, "the spinner draws ten frames");
        for (index, frame) in frames.iter().enumerate() {
            let width = UnicodeWidthStr::width(*frame);
            assert_eq!(width, 1, "the frame {frame:?} draws {width} cells");
            for other in &frames[index + 1..] {
                assert_ne!(frame, other, "two frames read {frame:?}");
            }
        }
        let stand_ins = SHEET.spinner.stand_ins;
        assert_eq!(stand_ins.len(), 4, "the spinner draws four frames");
        for frame in stand_ins {
            assert!(frame.is_ascii(), "the frame {frame:?} is not ASCII");
            let chars = frame.chars().count();
            assert_eq!(chars, 1, "the frame {frame:?} is {chars} long");
        }
    }

    /// The dark page draws the colour roles of the agent apps the screen is modelled on: soft grey
    /// for secondary text, pale blue for rules, focus and work, lavender for the picked bot's tile,
    /// salmon for what waits on you and a grey chip for the active tab. A line that drifts fails
    /// here with the ink's name.
    #[test]
    fn dark_page_inks_hold_the_agent_app_roles() {
        use ratatui::style::Color;

        let inks = super::SHEET.colors;
        for (name, ink, c256, rgb) in [
            ("dim", inks.dim, 145, (175, 175, 175)),
            ("scheduled", inks.scheduled, 145, (175, 175, 175)),
            ("done", inks.done, 145, (175, 175, 175)),
            ("stopped", inks.stopped, 145, (175, 175, 175)),
            ("recurring", inks.recurring, 145, (175, 175, 175)),
            ("accent", inks.accent, 153, (175, 215, 255)),
            ("working", inks.working, 153, (175, 215, 255)),
            ("needs_you", inks.needs_you, 174, (215, 135, 135)),
            ("tile_band", inks.tile_band, 189, (215, 215, 255)),
            ("tab_fill", inks.tab_fill, 59, (95, 95, 95)),
            ("tab_ink", inks.tab_ink, 231, (255, 255, 255)),
        ] {
            assert_eq!(ink.c256, Color::Indexed(c256), "{name} at 256 colours");
            assert_eq!(
                ink.rgb,
                Color::Rgb(rgb.0, rgb.1, rgb.2),
                "{name} at truecolor"
            );
        }
        assert_eq!(
            super::DARK.colors,
            super::SHEET.colors,
            "the dark theme draws the dark page's inks"
        );
    }

    /// The system theme follows the page the terminal reported, so the pale inks of the dark page
    /// never land on a light one. Silence reads as dark, and Mono keeps the system sheet.
    #[test]
    fn system_theme_takes_the_sheet_for_its_page() {
        use super::{sheet_for, DARK, LIGHT};
        use crate::style::look::{Polarity, ThemeName};

        for (name, page, want) in [
            (ThemeName::System, Polarity::Dark, SHEET.colors),
            (ThemeName::System, Polarity::Light, LIGHT.colors),
            (ThemeName::Mono, Polarity::Light, SHEET.colors),
            (ThemeName::Dark, Polarity::Light, DARK.colors),
            (ThemeName::Light, Polarity::Dark, LIGHT.colors),
        ] {
            assert_eq!(
                sheet_for(name, page).colors,
                want,
                "{name:?} on a {page:?} page"
            );
        }
        assert_ne!(
            LIGHT.colors, SHEET.colors,
            "the light page has inks of its own"
        );
    }
}
