//! egui integration (feature `egui`): one font setup for every egui app.
//!
//! The fallback chain of both [`FontFamily::Proportional`] and
//! [`FontFamily::Monospace`] is, in this order:
//!
//! 1. the faces an app asks to put first ([`FontSetup::primary`]),
//! 2. the Latin base: Noto Sans (`latn`) — and Noto Sans Mono (`latn_mono`)
//!    ahead of it in the monospace family,
//! 3. the enabled script fonts (`ar`, `hi`, `ja`, …), by feature name,
//! 4. the color emoji (`zsye`),
//! 5. the symbol fonts (`zsym`, `zsym2`) — ahead of the emoji with
//!    [`FontSetup::emoji_first`]`(false)`,
//! 6. the faces an app appends ([`FontSetup::fallback`]),
//! 7. egui's own fonts, last, if egui's `default_fonts` feature is on
//!    (Ubuntu-Light, Hack and the `egui-icons` of `egui::special_emojis`).
//!
//! egui takes a character from the first face of the chain that has it, so
//! our fonts always win and egui's are only a fallback.
//!
//! Color emoji need epaint's `color_fonts` feature, which egui does not
//! re-export: this crate turns it on when both `egui` and `zsye` are enabled
//! (Cargo unifies it with the epaint your egui uses).
//!
//! ```no_run
//! # let ctx = egui::Context::default();
//! noto_fonts_dl::egui::install(&ctx);
//! if let Err(missing) = noto_fonts_dl::egui::check(&ctx, "Aé한") {
//!     eprintln!("no font for {missing:?}");
//! }
//! ```

use ::egui::epaint::text::{FontData, FontDefinitions, FontFamily, Fonts, TextOptions};
use ::egui::Context;
use std::sync::Arc;

/// Name of the Noto Sans face in [`FontDefinitions::font_data`].
pub const LATIN: &str = "latn";
/// Name of the Noto Sans Mono face in [`FontDefinitions::font_data`].
pub const LATIN_MONO: &str = "latn_mono";
/// Name of the color emoji face in [`FontDefinitions::font_data`].
pub const EMOJI: &str = "zsye";
/// Names of the monochrome symbol faces, in fallback order.
pub const SYMBOLS: [&str; 2] = ["zsym", "zsym2"];

/// Builds the [`FontDefinitions`] described in the [module docs](self),
/// with room for an app's own faces.
///
/// ```no_run
/// # let ctx = egui::Context::default();
/// # let icons: &'static [u8] = &[];
/// noto_fonts_dl::egui::FontSetup::new()
///     .fallback("my-icons", egui::FontData::from_static(icons))
///     .install(&ctx);
/// ```
pub struct FontSetup {
    primary: Vec<(String, FontData)>,
    fallback: Vec<(String, FontData)>,
    emoji_first: bool,
}

impl Default for FontSetup {
    fn default() -> Self {
        Self {
            primary: Vec::new(),
            fallback: Vec::new(),
            emoji_first: true,
        }
    }
}

impl FontSetup {
    /// The default setup: our fonts, then egui's (if any).
    pub fn new() -> Self {
        Self::default()
    }

    /// Put a face of the app before all of ours, in both families (a brand
    /// font, say). Faces added this way keep the order they are added in.
    pub fn primary(mut self, name: impl Into<String>, data: FontData) -> Self {
        self.primary.push((name.into(), data));
        self
    }

    /// Put a face of the app after ours but before egui's, in both families
    /// (an icon font, say). Faces added this way keep the order they are
    /// added in.
    pub fn fallback(mut self, name: impl Into<String>, data: FontData) -> Self {
        self.fallback.push((name.into(), data));
        self
    }

    /// Put the color emoji ahead of the symbol fonts (the default).
    ///
    /// egui takes a character from the first face that has it, whatever its
    /// emoji or text presentation (U+FE0F is not consulted). Noto Sans
    /// Symbols 2 has many characters that are also emoji (❤ ☀ ✈ ⚠ ☑ …): by
    /// default they come out as color emoji. Pass `false` to have them
    /// monochrome, in the text color, like the rest of a symbol font.
    /// Only matters when `zsye` and `zsym`/`zsym2` are both enabled.
    pub fn emoji_first(mut self, yes: bool) -> Self {
        self.emoji_first = yes;
        self
    }

    /// The font definitions, ready for [`Context::set_fonts`].
    pub fn build(self) -> FontDefinitions {
        let ours = crate::load_fonts();
        let named = |names: &[&str]| -> Vec<String> {
            names
                .iter()
                .filter(|n| ours.iter().any(|(name, _)| name == *n))
                .map(|n| (*n).to_owned())
                .collect()
        };
        let base = named(&[LATIN]);
        let base_mono = named(&[LATIN_MONO, LATIN]);
        let symbols = named(&SYMBOLS);
        let emoji = named(&[EMOJI]);
        // Everything else is a script font: `load_fonts` lists them sorted.
        let scripts: Vec<String> = ours
            .iter()
            .map(|(name, _)| name.as_str())
            .filter(|n| *n != LATIN && *n != LATIN_MONO && *n != EMOJI && !SYMBOLS.contains(n))
            .map(str::to_owned)
            .collect();

        let mut defs = FontDefinitions::empty();
        // egui's own fonts (none unless its `default_fonts` feature is on).
        let egui_defaults = FontDefinitions::default();

        for (name, data) in ours {
            defs.font_data
                .insert(name.clone(), Arc::new(FontData::from_static(data)));
        }
        let app_names = |faces: &[(String, FontData)]| -> Vec<String> {
            faces.iter().map(|(n, _)| n.clone()).collect()
        };
        let primary = app_names(&self.primary);
        let fallback = app_names(&self.fallback);
        for (name, data) in self.primary.into_iter().chain(self.fallback) {
            defs.font_data.insert(name, Arc::new(data));
        }
        for (name, data) in &egui_defaults.font_data {
            // An app face of the same name wins over egui's.
            defs.font_data
                .entry(name.clone())
                .or_insert_with(|| Arc::clone(data));
        }

        for (family, latin) in [
            (FontFamily::Proportional, &base),
            (FontFamily::Monospace, &base_mono),
        ] {
            let mut chain: Vec<String> = Vec::new();
            let mut push = |names: &[String]| {
                for name in names {
                    if !chain.contains(name) {
                        chain.push(name.clone());
                    }
                }
            };
            push(&primary);
            push(latin);
            push(&scripts);
            if self.emoji_first {
                push(&emoji);
            }
            push(&symbols);
            push(&emoji);
            push(&fallback);
            push(egui_defaults.families.get(&family).map_or(&[][..], |v| v));
            defs.families.insert(family, chain);
        }
        defs
    }

    /// Build the font definitions and hand them to `ctx`.
    pub fn install(self, ctx: &Context) {
        ctx.set_fonts(self.build());
    }
}

/// The default [`FontSetup`]'s definitions, for an app that edits them.
pub fn font_definitions() -> FontDefinitions {
    FontSetup::new().build()
}

/// Install the default [`FontSetup`] in `ctx`.
pub fn install(ctx: &Context) {
    FontSetup::new().install(ctx);
}

/// Can the fonts installed in `ctx` draw every character of `text`, in both
/// the proportional and the monospace family?
///
/// Only the installed fonts count: not the system fonts that eframe's
/// `system_fonts` provider would find on this machine (and maybe not on the
/// user's). Control characters, joiners and variation selectors, which have
/// no glyph of their own, are skipped.
///
/// Returns the characters that would be drawn as a box ("tofu"), each once,
/// in the order they appear. Call it once at startup and log the error.
pub fn check(ctx: &Context, text: &str) -> Result<(), Vec<char>> {
    check_definitions(&ctx.fonts(|f| f.definitions().clone()), text)
}

/// [`check`], on font definitions not installed yet.
pub fn check_definitions(definitions: &FontDefinitions, text: &str) -> Result<(), Vec<char>> {
    let mut fonts = Fonts::new(TextOptions::default(), definitions.clone());
    let families: Vec<&FontFamily> = definitions.families.keys().collect();
    let mut view = fonts.with_pixels_per_point(1.0);
    let mut missing: Vec<char> = Vec::new();
    for c in text.chars() {
        if has_no_glyph_of_its_own(c) || missing.contains(&c) {
            continue;
        }
        let drawn = [FontFamily::Proportional, FontFamily::Monospace]
            .iter()
            .filter(|family| families.contains(family))
            .all(|family| view.has_glyph(&::egui::FontId::new(14.0, family.clone()), c));
        if !drawn || families.is_empty() {
            missing.push(c);
        }
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}

/// Characters that only change their neighbours: fonts need no glyph for them.
fn has_no_glyph_of_its_own(c: char) -> bool {
    c.is_control()
        || c.is_whitespace()
        || matches!(c,
            '\u{200B}'..='\u{200F}'     // zero-width space, (non-)joiners, marks
            | '\u{2060}'..='\u{2064}'   // word joiner, invisible operators
            | '\u{FE00}'..='\u{FE0F}'   // variation selectors (text / emoji)
            | '\u{E0000}'..='\u{E007F}' // tags (subdivision flags)
            | '\u{E0100}'..='\u{E01EF}') // variation selectors supplement
}

/// One sample character per enabled font this crate knows a sample for:
/// Latin, Greek, Cyrillic, the common scripts, symbols and emoji.
/// `check(ctx, &sample_text())` proves every enabled font made it in.
pub fn sample_text() -> String {
    let samples: &[(bool, &str)] = &[
        (cfg!(feature = "latn"), "Aé€ΩЖệ"),
        (cfg!(feature = "latn_mono"), "{}"),
        (cfg!(feature = "ar"), "ع"),
        (cfg!(feature = "bn"), "অ"),
        (cfg!(feature = "hi"), "न"),
        (cfg!(feature = "ja"), "あア"),
        (cfg!(feature = "ko"), "한"),
        (cfg!(feature = "zh"), "汉"),
        (cfg!(feature = "zh_tw"), "漢"),
        (cfg!(feature = "he"), "ש"),
        (cfg!(feature = "th"), "ก"),
        (cfg!(feature = "ka"), "ა"),
        (cfg!(feature = "hy"), "Ա"),
        (cfg!(feature = "am"), "ሀ"),
        (cfg!(feature = "ta"), "த"),
        (cfg!(feature = "te"), "త"),
        (cfg!(feature = "kn"), "ಕ"),
        (cfg!(feature = "ml"), "മ"),
        (cfg!(feature = "gu"), "ગ"),
        (cfg!(feature = "pa"), "ਪ"),
        (cfg!(feature = "or"), "ଓ"),
        (cfg!(feature = "si"), "ස"),
        (cfg!(feature = "km"), "ក"),
        (cfg!(feature = "my"), "မ"),
        (cfg!(feature = "lo"), "ກ"),
        (cfg!(feature = "bo"), "ཀ"),
        (cfg!(feature = "ur"), "ے"),
        (cfg!(feature = "zsym"), "♔"),
        (cfg!(feature = "zsym2"), "⏻"),
        (cfg!(feature = "zsye"), "😀"),
    ];
    samples
        .iter()
        .filter(|(on, _)| *on)
        .map(|(_, s)| *s)
        .collect()
}
