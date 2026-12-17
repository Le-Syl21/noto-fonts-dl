# noto-fonts-dl

[![Crates.io](https://img.shields.io/crates/v/noto-fonts-dl.svg)](https://crates.io/crates/noto-fonts-dl)
[![License: MIT/Apache-2.0](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE-MIT)
[![Discord](https://img.shields.io/badge/Discord-Le--Syl21%20Tools-5865F2?logo=discord&logoColor=white)](https://discord.gg/T37DYHmt2j)

Download and embed [Google Noto fonts](https://fonts.google.com/noto) at build time with Cargo feature flags. **134 languages/scripts supported** — just enable the ones you need.

- Fonts are downloaded from Google Fonts at compile time (cached for subsequent builds)
- All selected fonts are compressed together into a single XZ bundle
- Decompressed in memory at runtime, in pure Rust: no C library is built into your binary
- Zero font files stored in the crate itself
- Language-to-font mapping derived from [Android's official Noto configuration](https://github.com/notofonts/noto-fonts)

## Community & support

Questions, bug reports, beta testing, or just want to chat? Join the Discord:

[![Discord](https://img.shields.io/badge/Discord-Le--Syl21%20Tools-5865F2?logo=discord&logoColor=white)](https://discord.gg/T37DYHmt2j)

## Quick Start

```toml
[dependencies]
noto-fonts-dl = { version = "0.2", features = ["ko", "ar", "hi"] }
```

```rust
let fonts = noto_fonts_dl::load_fonts();
for (lang, data) in fonts {
    println!("{}: {} bytes", lang, data.len());
}
```

The Latin base — `latn` (Noto Sans: Latin, Greek, Cyrillic, Vietnamese) and
`latn_mono` (Noto Sans Mono) — is a default feature since 0.2.0. Use
`default-features = false` to ship only the fonts you list.

## Integration with egui

Enable the `egui` feature (egui 0.38) and install the fonts in one line:

```toml
[dependencies]
noto-fonts-dl = { version = "0.2", features = ["egui", "ko", "ar", "hi", "zsym2", "zsye"] }
```

```rust
// In your eframe App setup:
noto_fonts_dl::egui::install(&cc.egui_ctx);

// Once at startup: log what the installed fonts cannot draw.
if let Err(missing) = noto_fonts_dl::egui::check(&cc.egui_ctx, "Aé한ع😀") {
    log::error!("no font for {missing:?}");
}
```

Both the proportional and the monospace family get the same fallback chain,
first face first:

1. faces the app puts first (`FontSetup::primary`),
2. the Latin base: Noto Sans (`latn`), with Noto Sans Mono (`latn_mono`) ahead
   of it in the monospace family,
3. the enabled script fonts (`ar`, `hi`, `ja`, …),
4. the color emoji (`zsye`),
5. the symbol fonts (`zsym`, `zsym2`) — ahead of the emoji with
   `FontSetup::emoji_first(false)`,
6. faces the app appends (`FontSetup::fallback`),
7. egui's own fonts (Ubuntu-Light, Hack, `egui-icons`) **last**, and only if
   egui's `default_fonts` feature is on. They are a fallback, never the main
   face. Since egui 0.38, egui no longer turns `default_fonts` on by itself:
   with `eframe` and `default-features = false`, an app without fonts of its
   own shows no text at all. `install` gives it a Latin base either way.

An app with fonts of its own (icons, a brand face) uses the builder:

```rust
noto_fonts_dl::egui::FontSetup::new()
    .fallback("my-icons", egui::FontData::from_static(include_bytes!("icons.ttf")))
    .install(ctx);
// or `.build()` for the `egui::FontDefinitions`, to edit them further
```

`check` only counts the fonts installed in the context, not the system fonts
eframe's `system_fonts` provider may find on your machine (and maybe not on
your users'). Add a test so that a missing font fails CI rather than showing
boxes ("tofu") on screen:

```rust
#[test]
fn ui_text_has_fonts() {
    let ctx = egui::Context::default();
    noto_fonts_dl::egui::install(&ctx);
    noto_fonts_dl::egui::check(&ctx, "Aé한ع😀⏻").unwrap();
}
```

`noto_fonts_dl::egui::sample_text()` returns one character per enabled font,
for `check(&ctx, &sample_text())`.

## Integration with other frameworks

`load_fonts()` returns `&Vec<(String, Vec<u8>)>` — a list of `(language_code, raw_ttf_bytes)` pairs. Use the raw bytes with any font loading API:

### iced

```rust
let fonts = noto_fonts_dl::load_fonts();
for (_, data) in fonts {
    iced::font::load(data.clone());
}
```

### wgpu-text / glyph-brush

```rust
let fonts = noto_fonts_dl::load_fonts();
for (_, data) in fonts {
    let font = ab_glyph::FontArc::try_from_vec(data.clone()).unwrap();
    glyph_brush.add_font(font);
}
```

### Any framework

The font data is standard TrueType/OpenType — it works with any library that accepts `&[u8]` font data: `fontdue`, `rusttype`, `cosmic-text`, `swash`, `ab_glyph`, etc.

## Available Features

### Common Languages

| Feature | Language | Font |
|---------|----------|------|
| `ar` | Arabic | Noto Naskh Arabic |
| `bn` | Bengali | Noto Sans Bengali |
| `hi` | Hindi | Noto Sans Devanagari |
| `ja` | Japanese | Noto Sans CJK JP |
| `ko` | Korean | Noto Sans CJK KR |
| `zh` | Chinese (Simplified) | Noto Sans CJK SC |
| `zh_tw` | Chinese (Traditional) | Noto Sans CJK TC |
| `he` | Hebrew | Noto Serif Hebrew |
| `th` | Thai | Noto Looped Thai |
| `ka` | Georgian | Noto Sans Georgian |
| `hy` | Armenian | Noto Sans Armenian |
| `am` | Amharic (Ethiopic) | Noto Sans Ethiopic |
| `ta` | Tamil | Noto Sans Tamil |
| `te` | Telugu | Noto Sans Telugu |
| `kn` | Kannada | Noto Sans Kannada |
| `ml` | Malayalam | Noto Sans Malayalam |
| `gu` | Gujarati | Noto Sans Gujarati |
| `pa` | Punjabi | Noto Sans Gurmukhi |
| `or` | Odia | Noto Sans Oriya |
| `si` | Sinhala | Noto Sans Sinhala |
| `km` | Khmer | Noto Sans Khmer |
| `my` | Myanmar | Noto Sans Myanmar |
| `lo` | Lao | Noto Looped Lao |
| `bo` | Tibetan | Noto Serif Tibetan |
| `ur` | Urdu | Noto Nastaliq Urdu |

### Latin base (default)

| Feature | Covers | Font |
|---------|--------|------|
| `latn` | Latin, Greek, Cyrillic, Vietnamese | Noto Sans |
| `latn_mono` | the same, monospace | Noto Sans Mono |

`vi` (Vietnamese) is now an alias of `latn`: up to 0.1.12 it downloaded the
same Noto Sans file under the name `vi`, which `load_fonts()` now calls `latn`.

### Symbols & Emoji

| Feature | Description | Font |
|---------|-------------|------|
| `zsye` | Color Emoji | Noto Color Emoji (COLRv1) |
| `zsym` | Symbols (monochrome) | Noto Sans Symbols |
| `zsym2` | Symbols 2 (monochrome) | Noto Sans Symbols 2 |

The feature codes `zsye` and `zsym` come from [ISO 15924](https://en.wikipedia.org/wiki/ISO_15924) script codes. **Zsye** stands for "Symbols (emoji variant)" — the standard script subtag for color emoji presentation. **Zsym** stands for "Symbols" — for monochrome symbol glyphs. These are not language codes but script codes used in [BCP 47](https://en.wikipedia.org/wiki/IETF_language_tag) to distinguish emoji rendering from plain text symbols.

### Convenience Groups

| Feature | Includes |
|---------|----------|
| `all-common` | ar, bn, hi, ja, ko, zh, zh_tw, he, th |
| `all-indic` | hi, bn, ta, te, kn, ml, gu, pa, or, si |
| `all-cjk` | ja, ko, zh, zh_tw |

### 100+ Additional Scripts

The crate supports 134 scripts total, including historical and rare writing systems (Cuneiform, Egyptian Hieroglyphs, Runic, Gothic, etc.). See `Cargo.toml` for the full list.

## Color Emoji

`zsye` downloads **Noto Color Emoji** in its **COLRv1** build: vector glyphs
made of colored layers and gradients. Up to 0.1.12 it was the CBDT build
(PNG bitmaps in the font). COLRv1 is half the size (5.0 MB against 10.7 MB),
compresses far better (2.3 MB against 9.6 MB in the bundle), and stays sharp
at any size, where CBDT is one 109 px bitmap strike scaled up or down.

### egui

egui 0.38 draws color glyphs (COLR, sbix, CBDT and EBDT, through `vello_cpu`)
when epaint's `color_fonts` feature is on. egui does not re-export that
feature: with `egui` and `zsye` both enabled, this crate turns it on for you,
and Cargo unifies it with the epaint your egui uses. The crate's tests lay a
label out with epaint and check that the emoji come out as color glyphs, in
color pixels.

egui takes each character from the first font of the chain that has it, and
does not look at the emoji/text presentation selectors (U+FE0F, U+FE0E). So
characters that are both a symbol and an emoji (❤ ☀ ✈ ⚠ ☑ …) come from
the color emoji font, which comes before the symbol fonts. Use
`FontSetup::new().emoji_first(false)` to take them from Noto Sans Symbols 2
instead: monochrome, in the text color.

### Other toolkits

| Font | Format | egui 0.38 | iced | cosmic-text |
|------|--------|-----------|------|-------------|
| Noto Color Emoji (`zsye`) | COLRv1 | Color (`egui` feature) | Depends on its renderer | Depends on its renderer |
| Noto Sans Symbols (`zsym`) | TrueType outlines | Works | Works | Works |
| Noto Sans Symbols 2 (`zsym2`) | TrueType outlines | Works | Works | Works |

A rasterizer that reads only outlines (`ab_glyph`, `fontdue`, `rusttype`)
draws nothing for a COLRv1 glyph: use `zsym`/`zsym2` for monochrome symbols
there. `skrifa` (with a painter such as `vello_cpu`) and `swash` read COLR.

### Symbols

The `zsym` feature (Noto Sans Symbols) works everywhere since it uses standard vector outlines. It covers arrows, math symbols, dingbats, zodiac signs, chess pieces, musical notation, braille, and other monochrome Unicode symbols.

`zsym2` (Noto Sans Symbols 2) is a **different set, not a newer version** — the two barely overlap, so pick by the glyphs you need rather than by the number. Symbols 2 carries Miscellaneous Symbols and Miscellaneous Technical: ballot boxes (`☐` `☑`), the power symbol (`⏻`), keyboard and clock glyphs, and a much wider dingbat range — 2655 codepoints against 840. Several of those are missing from the fonts a GUI toolkit bundles by default, which is usually why you end up needing it.

## How It Works

1. **Build time**: `build.rs` reads `fonts.json` (a mapping from language codes to Noto font filenames, derived from Android's official configuration)
2. **Download**: For each enabled feature, downloads the corresponding font from Google Fonts (with fallback to the notofonts GitHub repository for CJK)
3. **Cache**: Downloaded fonts are cached in `OUT_DIR` — subsequent builds don't re-download
4. **Compress**: All fonts are packed into a minimal binary format and compressed with XZ, preset 6 (pure Rust, `lzma-rust2`)
5. **Embed**: The compressed bundle is embedded in the binary via `include_bytes!`
6. **Runtime**: `load_fonts()` decompresses the bundle on first call (about 1 s for a 24 MB bundle) and returns the font data. Cached via `OnceLock` for instant subsequent calls.

## Bundle Sizes

| Features | Raw | Compressed | Binary overhead |
|----------|-----|------------|----------------|
| *(default)* `latn,latn_mono` | 945 KB | 332 KB | 332 KB |
| `zsye` alone (COLRv1, 0.2) | 5.0 MB | 2.27 MB | 2.27 MB |
| `zsye` alone (CBDT, ≤ 0.1.12) | 10.7 MB | ~9.6 MB | ~9.6 MB |
| default + `zsye` | 6.0 MB | 2.60 MB | 2.60 MB |
| `hi` | 220 KB | ~100 KB | ~100 KB |
| `ar` | 200 KB | ~90 KB | ~90 KB |
| `ko` | 4.6 MB | ~3 MB | ~3 MB |
| `ko,hi` | 4.8 MB | ~3.1 MB | ~3.1 MB |
| `all-cjk` | ~23 MB | ~13 MB | ~13 MB |
| `all-common` | ~28 MB | ~15 MB | ~15 MB |

## Compression: XZ, in pure Rust

Since 0.1.10 the bundle is compressed and decompressed with
[`lzma-rust2`](https://crates.io/crates/lzma-rust2), a pure-Rust XZ. Up to
0.1.8 it was XZ through `xz2`, which builds and links liblzma, a C library.

- **No C in your binary**: the bundle format and its size are the same as
  0.1.8 (12.3 MB for 23.7 MB of Arabic, Bengali, Hindi and CJK fonts), and
  the decoder that ships is pure Rust. No liblzma, no `pkg-config`, no C
  compiler for the target, which also makes cross-compiling simpler.
- **Build time**: Cargo builds build scripts without optimizations by
  default, so the compression runs slower than an optimized build would:
  about a minute for the CJK fonts, once per set of enabled fonts (the
  downloaded fonts and the bundle stay cached).
- At build time only, the downloader (`ureq` with `rustls`) uses `ring`,
  which compiles some C and assembly on the build machine. None of it ends
  up in your binary.

0.1.9 used Brotli at quality 11. Because Cargo compiles build scripts
without optimizations, that compression took hours for large bundles: do
not use 0.1.9.

## Requirements

- Internet connection at build time (first build only — fonts are cached)
- No runtime dependency beyond `lzma-rust2` (pure Rust) for decompression
  (plus egui/epaint 0.38 with the optional `egui` feature)

## License

MIT OR Apache-2.0

Noto fonts are licensed under the [SIL Open Font License](https://scripts.sil.org/OFL).
