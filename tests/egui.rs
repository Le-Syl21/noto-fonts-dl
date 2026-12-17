//! The egui setup, headless: no window, no GPU.
#![cfg(feature = "egui")]

use egui::epaint::text::{FontDefinitions, FontFamily, FontId, Fonts, TextOptions};
use egui::{Color32, FontData};
use noto_fonts_dl::egui as noto;

fn family(defs: &FontDefinitions, family: FontFamily) -> Vec<String> {
    defs.families[&family].clone()
}

#[test]
#[cfg(all(feature = "latn", feature = "latn_mono"))]
fn our_latin_base_comes_first() {
    let defs = noto::font_definitions();
    assert_eq!(family(&defs, FontFamily::Proportional)[0], noto::LATIN);
    assert_eq!(
        family(&defs, FontFamily::Monospace)[..2],
        [noto::LATIN_MONO, noto::LATIN]
    );
}

#[test]
fn egui_default_fonts_come_last() {
    let ours = noto::font_definitions();
    let egui_defaults = FontDefinitions::default();
    for f in [FontFamily::Proportional, FontFamily::Monospace] {
        let chain = family(&ours, f.clone());
        let tail = &egui_defaults.families[&f];
        assert!(
            chain.ends_with(tail),
            "{f:?}: {chain:?} should end with {tail:?}"
        );
        // Every one of our fonts comes before all of egui's.
        for (name, _) in noto_fonts_dl::load_fonts() {
            if name == noto::LATIN_MONO && f == FontFamily::Proportional {
                continue; // Noto Sans Mono serves the monospace family only
            }
            let at = chain.iter().position(|n| n == name);
            assert!(
                at.is_some_and(|i| i < chain.len() - tail.len()),
                "{name} in {chain:?}"
            );
        }
    }
}

#[test]
fn chain_order_is_base_scripts_emoji_symbols_app_egui() {
    let defs = noto::FontSetup::new()
        .primary("app-first", FontData::from_static(&[]))
        .fallback("app-icons", FontData::from_static(&[]))
        .build();
    let chain = family(&defs, FontFamily::Proportional);
    let rank = |name: &str| chain.iter().position(|n| n == name);
    assert_eq!(rank("app-first"), Some(0));
    let mut last = 0;
    let mut ordered: Vec<&str> = Vec::new();
    ordered.extend(cfg!(feature = "latn").then_some(noto::LATIN));
    ordered.extend(cfg!(feature = "ko").then_some("ko"));
    ordered.extend(cfg!(feature = "zsye").then_some(noto::EMOJI));
    ordered.extend(cfg!(feature = "zsym").then_some("zsym"));
    ordered.extend(cfg!(feature = "zsym2").then_some("zsym2"));
    ordered.push("app-icons");
    let egui_defaults = FontDefinitions::default();
    ordered.extend(
        egui_defaults.families[&FontFamily::Proportional]
            .iter()
            .map(String::as_str),
    );
    for name in ordered {
        let at = rank(name).unwrap_or_else(|| panic!("{name} missing from {chain:?}"));
        assert!(at > last, "{name} at {at}, not after {last}: {chain:?}");
        last = at;
    }
}

#[test]
fn installed_fonts_cover_the_enabled_samples() {
    let ctx = egui::Context::default();
    noto::install(&ctx);
    noto::check(&ctx, &noto::sample_text()).unwrap();
    // Joiners and variation selectors have no glyph of their own.
    noto::check(&ctx, "\u{200D}\u{FE0F}\n\t ").unwrap();
}

#[test]
#[cfg(not(any(feature = "lina", feature = "xsux")))]
fn check_names_what_no_font_draws() {
    let ctx = egui::Context::default();
    noto::install(&ctx);
    // Linear A, Cuneiform: no feature here enables them, and neither do
    // egui's fonts.
    let err = noto::check(&ctx, "A\u{10600}\u{12000}\u{10600}").unwrap_err();
    assert_eq!(err, ['\u{10600}', '\u{12000}']);
}

/// The proof that color emoji render in color: lay a label out with epaint
/// (the CPU half of egui's text pipeline), composite its glyphs from the
/// font atlas onto a white canvas, and look at the pixels. Set
/// `NOTO_EMOJI_PNG=/some/path.png` to save the picture.
#[test]
#[cfg(feature = "zsye")]
fn emoji_render_in_color() {
    let text = "Noto 😀 🦀 🎉 ❤\u{FE0F} 🇫🇷 ok";
    let mut fonts = Fonts::new(TextOptions::default(), noto::font_definitions());
    let mut view = fonts.with_pixels_per_point(1.0);
    let galley = view.layout_no_wrap(
        text.to_owned(),
        FontId::new(64.0, FontFamily::Proportional),
        Color32::BLACK,
    );

    let glyphs: Vec<_> = galley
        .rows
        .iter()
        .flat_map(|r| r.row.glyphs.iter())
        .collect();
    for c in ['😀', '🦀', '🎉'] {
        let g = glyphs.iter().find(|g| g.chr == c).expect("glyph laid out");
        assert!(g.is_color, "{c} is not a color glyph");
    }
    let n = glyphs.iter().find(|g| g.chr == 'N').unwrap();
    assert!(!n.is_color, "Latin text must stay monochrome");

    // Composite.
    let atlas = view.image();
    let [aw, _] = atlas.resolution();
    let size = galley.size();
    let (w, h) = (size.x.ceil() as usize + 8, size.y.ceil() as usize + 8);
    let mut canvas = vec![[255u8; 3]; w * h];
    let mut colorful = 0;
    for row in &galley.rows {
        for g in &row.row.glyphs {
            let uv = g.uv_rect;
            if uv.is_nothing() {
                continue;
            }
            let x0 = (row.pos.x + g.pos.x + uv.offset.x).round() as i64 + 4;
            let y0 = (row.pos.y + g.pos.y + uv.offset.y).round() as i64 + 4;
            for ty in uv.min[1]..uv.max[1] {
                for tx in uv.min[0]..uv.max[0] {
                    let src = atlas.pixels()[ty as usize * aw + tx as usize];
                    let x = x0 + (tx - uv.min[0]) as i64;
                    let y = y0 + (ty - uv.min[1]) as i64;
                    if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 {
                        continue;
                    }
                    let a = src.a() as u32;
                    // Premultiplied: color glyphs as they are, outlines tinted black.
                    let rgb = if g.is_color {
                        [src.r(), src.g(), src.b()]
                    } else {
                        [0, 0, 0]
                    };
                    let dst = &mut canvas[y as usize * w + x as usize];
                    for i in 0..3 {
                        dst[i] = (rgb[i] as u32 + dst[i] as u32 * (255 - a) / 255).min(255) as u8;
                    }
                    if g.is_color {
                        let [r, gg, b] = [src.r() as i32, src.g() as i32, src.b() as i32];
                        if a > 200 && (r - b).abs().max((r - gg).abs()).max((gg - b).abs()) > 60 {
                            colorful += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(colorful > 1000, "only {colorful} saturated emoji pixels");

    if let Some(path) = std::env::var_os("NOTO_EMOJI_PNG") {
        let file = std::fs::File::create(path).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().unwrap();
        writer.write_image_data(canvas.as_flattened()).unwrap();
    }
}

#[test]
#[cfg(all(feature = "zsye", feature = "zsym2"))]
fn emoji_come_before_symbols_unless_asked_otherwise() {
    let lay_out_heart = |setup: noto::FontSetup| {
        let mut fonts = Fonts::new(TextOptions::default(), setup.build());
        let mut view = fonts.with_pixels_per_point(1.0);
        let galley = view.layout_no_wrap(
            "\u{2764}".to_owned(),
            FontId::new(32.0, FontFamily::Proportional),
            Color32::BLACK,
        );
        galley.rows[0].row.glyphs[0].is_color
    };
    // Noto Sans Symbols 2 has U+2764 too: the emoji win by default.
    assert!(lay_out_heart(noto::FontSetup::new()));
    assert!(!lay_out_heart(noto::FontSetup::new().emoji_first(false)));
}
