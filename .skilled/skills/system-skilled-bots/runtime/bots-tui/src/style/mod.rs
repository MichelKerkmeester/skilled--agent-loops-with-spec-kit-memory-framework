// ───────────────────────────────────────────────────────────────────
// MODULE: Style
// ───────────────────────────────────────────────────────────────────

//! How bots-ui looks: the sheet, its resolver, the theme and the sizes the keys read.

/// The last ASCII pass's symbol table.
pub mod ascii;
/// The sheet's types, their const builders and the resolver.
pub mod look;
/// Sizes the drawing code and the key logic both read.
pub mod metrics;
/// The style sheet: inks, roles, glyphs, borders and spacing.
pub mod sheet;

// ───────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ───────────────────────────────────────────────────────────────────

use ratatui::style::Color;

use crate::style::look::{Colour, Ground, Look, Polarity, ThemeName, Tier};
use crate::style::sheet::sheet_for;
use crate::Options;

// ───────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ───────────────────────────────────────────────────────────────────

/// The palette a mono screen draws, where every colour resets so the glyph and the word carry
/// every meaning.
const NO_COLOUR: Colors = Colors {
    text: Color::Reset,
    dim: Color::Reset,
    accent: Color::Reset,
    stale: Color::Reset,
    error: Color::Reset,
    needs_you: Color::Reset,
    working: Color::Reset,
    scheduled: Color::Reset,
    done: Color::Reset,
    stopped: Color::Reset,
    failed: Color::Reset,
    recurring: Color::Reset,
    unknown: Color::Reset,
};

// ───────────────────────────────────────────────────────────────────
// 3. TYPES
// ───────────────────────────────────────────────────────────────────

/// The two drawing flags, the colour tier and the look they select.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Theme {
    /// Draw without colour.
    pub mono: bool,
    /// Draw with ASCII glyphs only.
    pub ascii: bool,
    /// The colour tier the terminal takes.
    pub tier: Tier,
    /// The theme whose sheet the look reads.
    pub name: ThemeName,
    /// What the terminal reported about its background at start.
    pub ground: Ground,
    /// The terminal is known to read an OSC 8 hyperlink pair, so a web link may carry one.
    pub links: bool,
    /// The working mark stands still.
    pub still: bool,
    /// The terminal has a Nerd Font, so a glyph with an icon draws the icon.
    pub nerd_font: bool,
}

/// One colour per meaning the screen draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    /// Ordinary text.
    pub text: Color,
    /// Secondary text.
    pub dim: Color,
    /// The accent the shell uses for focus.
    pub accent: Color,
    /// The header's stale warning.
    pub stale: Color,
    /// An error.
    pub error: Color,
    /// A run waiting for an answer.
    pub needs_you: Color,
    /// A run in progress.
    pub working: Color,
    /// A run that has not started.
    pub scheduled: Color,
    /// A run that finished.
    pub done: Color,
    /// A run that was stopped.
    pub stopped: Color,
    /// A run that failed.
    pub failed: Color,
    /// A run that repeats on a schedule.
    pub recurring: Color,
    /// A state word this build does not know.
    pub unknown: Color,
}

// ───────────────────────────────────────────────────────────────────
// 4. CORE LOGIC
// ───────────────────────────────────────────────────────────────────

/// One ink's colour at one tier, so every palette field reads the same way.
fn at_tier(ink: Colour, tier: Tier) -> Color {
    match tier {
        Tier::C16 => ink.c16,
        Tier::C256 => ink.c256,
        Tier::Rgb => ink.rgb,
    }
}

impl Theme {
    /// Copies the drawing flags and the tier out of the options.
    pub fn new(opts: &Options) -> Theme {
        Theme {
            mono: opts.mono,
            ascii: opts.ascii,
            tier: opts.tier,
            name: opts.theme,
            ground: opts.ground,
            links: opts.links,
            still: opts.no_motion,
            nerd_font: opts.nerd_font,
        }
    }

    /// This theme drawing the named theme instead, keeping its flags.
    ///
    /// A mono forced by the environment or the flag stays, so the named theme never puts a colour
    /// back on a screen that asked for none.
    pub fn with_name(self, name: ThemeName) -> Theme {
        Theme { name, ..self }
    }

    /// Whether the look draws without colour: forced, or the mono theme picked.
    pub fn draws_mono(&self) -> bool {
        self.mono || self.name == ThemeName::Mono
    }

    /// The look a component draws with, so a component holds a look and never a value.
    ///
    /// The sheet is the one source of every colour, glyph and width, and the theme's tier is read
    /// once at start. A picked theme overrides what the terminal reported, so light page inks never
    /// sit under dark surfaces, and a live switch back to system takes what the start read found,
    /// the no-reply pairs when it was skipped.
    pub fn look(&self) -> Look {
        let polarity = match self.name {
            ThemeName::Light => Polarity::Light,
            ThemeName::Dark => Polarity::Dark,
            ThemeName::System | ThemeName::Mono => self.ground.polarity,
        };
        // A page measured on the other side of mid grey is dropped, so a fill never derives from a
        // background the theme's inks were not chosen against.
        let ground = Ground {
            polarity,
            page: self
                .ground
                .page
                .filter(|_| self.ground.polarity == polarity),
        };
        Look::new(
            sheet_for(self.name, polarity),
            self.tier,
            self.draws_mono(),
            self.ascii,
        )
        .linked(self.links)
        .stilled(self.still)
        .with_nerd_font(self.nerd_font)
        .grounded(ground)
    }

    /// The palette this theme draws with.
    ///
    /// The sheet decides every colour, so the palette is its inks at the theme's tier and a mono
    /// screen resets all thirteen.
    pub fn colors(&self) -> Colors {
        if self.draws_mono() {
            return NO_COLOUR;
        }
        let inks = sheet_for(self.name, self.ground.polarity).colors;
        Colors {
            text: at_tier(inks.text, self.tier),
            dim: at_tier(inks.dim, self.tier),
            accent: at_tier(inks.accent, self.tier),
            stale: at_tier(inks.stale, self.tier),
            error: at_tier(inks.error, self.tier),
            needs_you: at_tier(inks.needs_you, self.tier),
            working: at_tier(inks.working, self.tier),
            scheduled: at_tier(inks.scheduled, self.tier),
            done: at_tier(inks.done, self.tier),
            stopped: at_tier(inks.stopped, self.tier),
            failed: at_tier(inks.failed, self.tier),
            recurring: at_tier(inks.recurring, self.tier),
            unknown: at_tier(inks.unknown, self.tier),
        }
    }
}

impl Colors {
    /// The thirteen colours in declaration order, so a caller can sweep them all.
    pub fn all(&self) -> [Color; 13] {
        [
            self.text,
            self.dim,
            self.accent,
            self.stale,
            self.error,
            self.needs_you,
            self.working,
            self.scheduled,
            self.done,
            self.stopped,
            self.failed,
            self.recurring,
            self.unknown,
        ]
    }
}

// ───────────────────────────────────────────────────────────────────
// 5. TESTS
// ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::sheet::SHEET;

    /// The palette a caller reads is the sheet's inks at the 16-colour tier, and a mono screen
    /// resets all thirteen, so the sheet stays the one place a colour is decided.
    #[test]
    fn colors_match_the_sheet_inks() {
        let inks = SHEET.colors;
        let drawn = Theme {
            mono: false,
            ascii: false,
            tier: Tier::C16,
            name: ThemeName::System,
            ground: Ground::default(),
            links: false,
            still: false,
            nerd_font: false,
        }
        .colors();
        let pairs = [
            ("text", drawn.text, inks.text.c16),
            ("dim", drawn.dim, inks.dim.c16),
            ("accent", drawn.accent, inks.accent.c16),
            ("stale", drawn.stale, inks.stale.c16),
            ("error", drawn.error, inks.error.c16),
            ("needs_you", drawn.needs_you, inks.needs_you.c16),
            ("working", drawn.working, inks.working.c16),
            ("scheduled", drawn.scheduled, inks.scheduled.c16),
            ("done", drawn.done, inks.done.c16),
            ("stopped", drawn.stopped, inks.stopped.c16),
            ("failed", drawn.failed, inks.failed.c16),
            ("recurring", drawn.recurring, inks.recurring.c16),
            ("unknown", drawn.unknown, inks.unknown.c16),
        ];
        for (name, drawn, ink) in pairs {
            assert_eq!(drawn, ink, "the {name} colour");
        }

        let Colors {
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
        } = Theme {
            mono: true,
            ascii: false,
            tier: Tier::C16,
            name: ThemeName::System,
            ground: Ground::default(),
            links: false,
            still: false,
            nerd_font: false,
        }
        .colors();
        let fields = [
            ("text", text),
            ("dim", dim),
            ("accent", accent),
            ("stale", stale),
            ("error", error),
            ("needs_you", needs_you),
            ("working", working),
            ("scheduled", scheduled),
            ("done", done),
            ("stopped", stopped),
            ("failed", failed),
            ("recurring", recurring),
            ("unknown", unknown),
        ];
        for (name, color) in fields {
            assert_eq!(color, Color::Reset, "the {name} colour under mono");
        }
    }
}
