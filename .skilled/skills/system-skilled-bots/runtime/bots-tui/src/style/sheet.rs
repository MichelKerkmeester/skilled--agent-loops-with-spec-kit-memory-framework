//! How bots-ui looks. One line per entry. Change a value, then see every component with
//! `cargo test -q --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml --test gallery -- --nocapture`.
//! A colour is a terminal word, idx(n) for the 256 table or hex("#rrggbb").

use super::look::*;

pub const SHEET: Sheet = Sheet {
    // Inks: the named colours every role draws in.
    // The dark page takes Claude Code's dark theme: white ink on neutral greys, its suggestion
    // blue-violet for focus and work, Claude orange for what waits on you, its error pink for a
    // failure and its warning yellow for a stale reading. Orange marks only what waits on you, so
    // the colour that asks for action is never spent on chrome. The sixteen-colour words stay the
    // terminal's own, because that tier draws in the reader's palette, not this one.
    colors: Inks {
        text: DEFAULT,
        // The quiet inks take the theme's one inactive grey, light enough to read on a dark page.
        // The light page darkens them.
        dim: tiers(DEFAULT, idx(246), hex("#999999")),
        // The accent marks focus alone: the pane that holds the keys, its title, its rules, the
        // input frame and a key on the status bar, in the blue-violet the theme picks a choice in.
        accent: tiers(LIGHT_BLUE, idx(147), hex("#b1b9f9")),
        stale: tiers(YELLOW, idx(214), hex("#ffc107")),
        error: tiers(RED, idx(204), hex("#ff6b80")),
        // Claude orange for what waits on you. The sixteen words hold no orange, so that tier keeps
        // yellow and the roles add bold there.
        needs_you: tiers(YELLOW, idx(173), hex("#d77757")),
        // A run at work shares the accent's blue-violet, as the working line does.
        working: tiers(LIGHT_BLUE, idx(147), hex("#b1b9f9")),
        scheduled: tiers(DEFAULT, idx(246), hex("#999999")),
        done: tiers(DEFAULT, idx(246), hex("#999999")),
        stopped: tiers(DEFAULT, idx(246), hex("#999999")),
        failed: tiers(RED, idx(204), hex("#ff6b80")),
        recurring: tiers(DEFAULT, idx(246), hex("#999999")),
        unknown: DEFAULT,
        tile_ink: tiers(BLACK, idx(231), hex("#ffffff")),
        // The picked bot's tile: white on the grey the active tab's chip shares.
        tile_band: tiers(DEFAULT, idx(239), hex("#505050")),
        code: tiers(CYAN, idx(147), hex("#b1b9f9")),
        keyword: tiers(MAGENTA, idx(205), hex("#fd5db1")),
        literal: tiers(GREEN, idx(71), hex("#4eba65")),
        added: tiers(GREEN, idx(71), hex("#4eba65")),
        // The active tab's chip: white on a grey fill. It has no 16-colour value, so the tab draws
        // in reverse there.
        tab_ink: tiers(DEFAULT, idx(231), hex("#ffffff")),
        tab_fill: tiers(DEFAULT, idx(239), hex("#505050")),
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
        tile_selected: role(TileInk).on(TileBand).bold(),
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

    // Surfaces: one fill and five inks per plane. The fills are fixed greys, so a terminal
    // that reports its background can replace them with fills derived from the page it draws on.
    // Each ink is lifted on its fill so it keeps 4.5:1 against it.
    surfaces: Surfaces {
        dark: PairSet {
            chrome: pair(
                tiers(DEFAULT, idx(236), hex("#303030")),
                tiers(DEFAULT, idx(231), hex("#ffffff")),
                tiers(DEFAULT, idx(248), hex("#a8a8a8")),
                tiers(DEFAULT, idx(173), hex("#e08a6d")),
                tiers(DEFAULT, idx(147), hex("#b1b9f9")),
                tiers(DEFAULT, idx(210), hex("#ff8095")),
            ),
            raised: pair(
                tiers(DEFAULT, idx(235), hex("#262626")),
                tiers(DEFAULT, idx(231), hex("#ffffff")),
                tiers(DEFAULT, idx(248), hex("#a8a8a8")),
                tiers(DEFAULT, idx(173), hex("#e08a6d")),
                tiers(DEFAULT, idx(147), hex("#b1b9f9")),
                tiers(DEFAULT, idx(210), hex("#ff8095")),
            ),
            // The picked row stands on the theme's message grey, one step below the active tab's
            // chip so the two never read alike, and its inks lift to clear it.
            selection: pair(
                tiers(DEFAULT, idx(237), hex("#373737")),
                tiers(DEFAULT, idx(231), hex("#ffffff")),
                tiers(DEFAULT, idx(250), hex("#bcbcbc")),
                tiers(DEFAULT, idx(174), hex("#eb9a7d")),
                tiers(DEFAULT, idx(153), hex("#c3c9fb")),
                tiers(DEFAULT, idx(211), hex("#ff94a6")),
            ),
        },
        light: PairSet {
            chrome: pair(
                tiers(DEFAULT, idx(255), hex("#efeeeb")),
                tiers(DEFAULT, idx(234), hex("#1f1e1c")),
                tiers(DEFAULT, idx(59), hex("#5f5d58")),
                tiers(DEFAULT, idx(95), hex("#9a4a28")),
                tiers(DEFAULT, idx(234), hex("#1f1e1c")),
                tiers(DEFAULT, idx(88), hex("#a8221a")),
            ),
            raised: pair(
                tiers(DEFAULT, idx(254), hex("#e7e6e1")),
                tiers(DEFAULT, idx(234), hex("#1f1e1c")),
                tiers(DEFAULT, idx(59), hex("#5f5d58")),
                tiers(DEFAULT, idx(95), hex("#944726")),
                tiers(DEFAULT, idx(234), hex("#1f1e1c")),
                tiers(DEFAULT, idx(88), hex("#a32119")),
            ),
            selection: pair(
                tiers(DEFAULT, idx(188), hex("#dcdad3")),
                tiers(DEFAULT, idx(234), hex("#1f1e1c")),
                tiers(DEFAULT, idx(238), hex("#4f4d49")),
                tiers(DEFAULT, idx(95), hex("#8a4223")),
                tiers(DEFAULT, idx(234), hex("#1f1e1c")),
                tiers(DEFAULT, idx(88), hex("#981f18")),
            ),
        },
    },
};

// Dark: the system sheet as written, which is chosen for a dark page.
pub const DARK: Sheet = SHEET;

// Light: the sheet for a light background, in Claude's day palette. The same roles take darker
// inks, because the white and pale inks of the dark page vanish on a light one: warm ink for focus,
// a warm mid grey for quiet text and work, deepened clay for what waits on you, a warm red for a
// failure, ochre for a stale reading and a light warm chip for the active tab.
pub const LIGHT: Sheet = Sheet {
    colors: Inks {
        dim: tiers(BLACK, idx(242), hex("#6b6963")),
        scheduled: tiers(BLACK, idx(242), hex("#6b6963")),
        done: tiers(BLACK, idx(242), hex("#6b6963")),
        stopped: tiers(BLACK, idx(242), hex("#6b6963")),
        recurring: tiers(BLACK, idx(242), hex("#6b6963")),
        accent: tiers(BLUE, idx(233), hex("#121212")),
        working: tiers(BLUE, idx(242), hex("#6b6963")),
        needs_you: tiers(YELLOW, idx(130), hex("#a8502c")),
        error: tiers(RED, idx(124), hex("#b3261e")),
        failed: tiers(RED, idx(124), hex("#b3261e")),
        tile_ink: tiers(BLACK, idx(233), hex("#121212")),
        tile_band: tiers(DEFAULT, idx(254), hex("#e7e6e1")),
        code: tiers(CYAN, idx(233), hex("#121212")),
        keyword: tiers(MAGENTA, idx(239), hex("#6b4f2a")),
        literal: tiers(GREEN, idx(240), hex("#5c5a55")),
        added: tiers(GREEN, idx(58), hex("#6b5a2a")),
        tab_fill: tiers(DEFAULT, idx(254), hex("#e7e6e1")),
        tab_ink: tiers(DEFAULT, idx(233), hex("#121212")),
        stale: tiers(MAGENTA, idx(94), hex("#8a5a17")),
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

    /// The dark page draws Claude Code's dark theme: one inactive grey for secondary text, the
    /// suggestion blue-violet for focus and work, Claude orange for what waits on you and a grey chip
    /// for the active tab and the picked bot's tile. A line that drifts fails here with the ink's
    /// name.
    #[test]
    fn dark_page_inks_hold_the_agent_app_roles() {
        use ratatui::style::Color;

        let inks = super::SHEET.colors;
        for (name, ink, c256, rgb) in [
            ("dim", inks.dim, 246, (0x99, 0x99, 0x99)),
            ("scheduled", inks.scheduled, 246, (0x99, 0x99, 0x99)),
            ("done", inks.done, 246, (0x99, 0x99, 0x99)),
            ("stopped", inks.stopped, 246, (0x99, 0x99, 0x99)),
            ("recurring", inks.recurring, 246, (0x99, 0x99, 0x99)),
            ("accent", inks.accent, 147, (0xb1, 0xb9, 0xf9)),
            ("working", inks.working, 147, (0xb1, 0xb9, 0xf9)),
            ("needs_you", inks.needs_you, 173, (0xd7, 0x77, 0x57)),
            ("tile_band", inks.tile_band, 239, (0x50, 0x50, 0x50)),
            ("tab_fill", inks.tab_fill, 239, (0x50, 0x50, 0x50)),
            ("tab_ink", inks.tab_ink, 231, (0xff, 0xff, 0xff)),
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
