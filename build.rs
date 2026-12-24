use lzma_rust2::{XzOptions, XzWriter};
use std::collections::HashMap;
use std::io::{Read, Write};

const FONTS_JSON: &str = include_str!("fonts.json");

/// Base URL for Google Fonts CSS API — we parse the CSS to get the actual .ttf URL
const GOOGLE_FONTS_CSS: &str = "https://fonts.googleapis.com/css2?family=";

/// Fallback: direct download from notofonts GitHub repo
const NOTO_GITHUB_BASE: &str =
    "https://github.com/notofonts/noto-fonts/raw/main/unhinted/slim-variable-ttf/";
const NOTO_CJK_GITHUB_BASE: &str = "https://github.com/notofonts/noto-cjk/raw/main/Sans/SubsetOTF/";

fn main() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let bundle_path = std::path::Path::new(&out_dir).join("fonts.bundle.xz");

    // docs.rs builds offline: an empty bundle (no fonts) is enough for docs.
    if std::env::var_os("DOCS_RS").is_some() {
        std::fs::write(&bundle_path, []).unwrap();
        return;
    }

    // Parse fonts.json: feature_name -> font_filename
    let font_map: HashMap<String, String> =
        serde_json::from_str(FONTS_JSON).expect("Failed to parse fonts.json");

    // Collect fonts for enabled features
    let mut fonts_data: Vec<(String, Vec<u8>)> = Vec::new();

    for (feature, filename) in &font_map {
        let env_key = format!("CARGO_FEATURE_{}", feature.to_uppercase());
        if std::env::var(&env_key).is_err() {
            continue;
        }

        // Use feature-specific cache key for CJK (they all share the same
        // filename in fonts.json but resolve to different region-specific files)
        let cache_name = if filename.contains("CJK") {
            format!("{}_{}", feature, filename)
        } else {
            filename.clone()
        };
        let cache_path = std::path::Path::new(&out_dir).join(&cache_name);
        let data = if cache_path.exists() {
            eprintln!("cargo:warning=Using cached: {} ({})", filename, feature);
            std::fs::read(&cache_path).unwrap()
        } else {
            eprintln!("cargo:warning=Downloading font: {} ({})", filename, feature);
            let data = download_font(feature, filename);
            std::fs::write(&cache_path, &data).unwrap();
            eprintln!(
                "cargo:warning=Downloaded {} ({} bytes)",
                filename,
                data.len()
            );
            data
        };

        fonts_data.push((feature.clone(), data));
    }

    if fonts_data.is_empty() {
        std::fs::write(&bundle_path, []).unwrap();
        return;
    }

    // Sort for deterministic output
    fonts_data.sort_by(|a, b| a.0.cmp(&b.0));

    // Pack into minimal format:
    //   u32le: number of fonts
    //   For each font:
    //     u32le: name length
    //     [u8]: name bytes (feature/language code)
    //     u32le: data length
    //     [u8]: font data
    let mut raw = Vec::new();
    raw.extend_from_slice(&(fonts_data.len() as u32).to_le_bytes());
    for (name, data) in &fonts_data {
        let name_bytes = name.as_bytes();
        raw.extend_from_slice(&(name_bytes.len() as u32).to_le_bytes());
        raw.extend_from_slice(name_bytes);
        raw.extend_from_slice(&(data.len() as u32).to_le_bytes());
        raw.extend_from_slice(data);
    }

    eprintln!("cargo:warning=Raw bundle size: {} bytes", raw.len());

    // Compress with XZ
    let mut encoder = XzWriter::new(Vec::new(), XzOptions::with_preset(6)).unwrap();
    encoder.write_all(&raw).unwrap();
    let compressed = encoder.finish().unwrap();

    eprintln!(
        "cargo:warning=Compressed bundle size: {} bytes (ratio: {:.0}%)",
        compressed.len(),
        compressed.len() as f64 / raw.len() as f64 * 100.0
    );

    std::fs::write(&bundle_path, &compressed).unwrap();
}

fn download_font(feature: &str, filename: &str) -> Vec<u8> {
    // CJK fonts need special handling — use SubsetOTF from noto-cjk repo
    if filename.contains("CJK") {
        return download_cjk_font(feature);
    }

    // Color Emoji — hosted in the noto-emoji repo, not noto-fonts. Pinned to
    // a release: the file moved from fonts/ to 2D/fonts/ on main, which broke
    // every build that asked for it. The COLRv1 build (vector color layers)
    // rather than the CBDT one (PNG bitmaps): 5 MB against 10.7 MB, it
    // compresses to 2.3 MB against 9.6 MB, and it scales to any size where
    // the bitmaps are a single 109 px strike resampled.
    if filename.starts_with("Noto-COLRv1") {
        let url = format!(
            "https://github.com/googlefonts/noto-emoji/raw/v2026-09-24-unicode18_0/2D/fonts/{filename}"
        );
        return download_url(&url);
    }

    // Noto Sans Symbols 2 has no variable build, so the slim-variable-ttf
    // fallback below cannot find it, and Google Fonts spells the family
    // "Noto Sans Symbols 2" — the name derived below would ask for
    // "Symbols2" and get nothing. Go straight to the per-family ttf tree.
    if filename.starts_with("NotoSansSymbols2") {
        let url = format!(
            "https://github.com/notofonts/noto-fonts/raw/main/unhinted/ttf/NotoSansSymbols2/{filename}"
        );
        return download_url(&url);
    }

    // Try Google Fonts CSS API first (gives optimized/subset fonts)
    let font_name = google_fonts_family(filename);

    let css_url = format!("{}{}&display=swap", GOOGLE_FONTS_CSS, font_name);
    if let Ok(data) = try_google_fonts(&css_url) {
        return data;
    }

    // Fallback: download directly from notofonts GitHub. The slim-variable
    // tree only has `-VF` builds, so a static `-Regular` family (Nastaliq
    // Urdu) lives in the per-family ttf tree instead.
    let family = filename.split('-').next().unwrap_or(filename);
    let candidates = [
        format!("{NOTO_GITHUB_BASE}{filename}"),
        format!("{NOTO_GITHUB_BASE}{family}-VF.ttf"),
        format!(
            "https://github.com/notofonts/noto-fonts/raw/main/unhinted/ttf/{family}/{filename}"
        ),
    ];
    let mut errors = Vec::new();
    for url in &candidates {
        match fetch(url) {
            Ok(data) => return data,
            Err(e) => errors.push(e),
        }
    }
    panic!("Failed to download {filename}:\n  {}", errors.join("\n  "))
}

/// The Google Fonts family of a Noto file name, words joined by `+`:
/// `NotoSansCaucasianAlbanian-Regular.ttf` is "Noto Sans Caucasian Albanian".
/// Each word starts where a capital follows a lowercase letter, so a family
/// in several words is not asked for as one ("SyriacWestern" got nothing, and
/// every such family fell back to the GitHub trees). Syriac Estrangela is
/// the default style of the "Noto Sans Syriac" family, its name there.
fn google_fonts_family(filename: &str) -> String {
    let stem = filename
        .trim_end_matches(".ttf")
        .trim_end_matches("-VF")
        .trim_end_matches("-Regular");
    let mut out = String::new();
    let mut prev_lower = false;
    for c in stem.chars() {
        if c.is_ascii_uppercase() && prev_lower {
            out.push('+');
        }
        prev_lower = c.is_ascii_lowercase();
        out.push(c);
    }
    if out == "Noto+Sans+Syriac+Estrangela" {
        out.truncate("Noto+Sans+Syriac".len());
    }
    out
}

fn download_cjk_font(feature: &str) -> Vec<u8> {
    // Map feature code to region-specific SubsetOTF file.
    // The fonts.json maps ja/ko/zh/zh_tw all to NotoSansCJK-Regular.ttc
    // but we download the correct region-specific SubsetOTF instead.
    let (region, otf_name) = match feature {
        "ja" => ("JP", "NotoSansJP-Regular.otf"),
        "ko" => ("KR", "NotoSansKR-Regular.otf"),
        "zh_tw" => ("TC", "NotoSansTC-Regular.otf"),
        _ => ("SC", "NotoSansSC-Regular.otf"),
    };

    let url = format!("{}{}/{}", NOTO_CJK_GITHUB_BASE, region, otf_name);
    download_url(&url)
}

fn try_google_fonts(css_url: &str) -> Result<Vec<u8>, String> {
    // Google Fonts serves a different CSS per user agent — it decides which
    // font format to point at from what it thinks the client supports. Ask as
    // a browser or it answers with woff2, which we cannot use.
    let mut resp = agent()
        .get(css_url)
        .header("User-Agent", "Mozilla/5.0")
        .call()
        .map_err(|e| format!("CSS fetch failed: {}", e))?;

    let css = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("CSS read failed: {}", e))?;

    // Extract first .ttf URL from CSS
    let url = css
        .split("url(")
        .nth(1)
        .and_then(|s| s.split(')').next())
        .ok_or_else(|| "No font URL in CSS".to_string())?;

    fetch(url)
}

fn download_url(url: &str) -> Vec<u8> {
    fetch(url).unwrap_or_else(|e| panic!("{e}"))
}

/// GET `url`, retrying a few times: one dropped connection on a CI runner
/// should not fail the whole build. GitHub also answers "429 Too Many
/// Requests" to the shared addresses of its own runners, for up to a minute or
/// so: that, and a server in trouble, is worth a longer wait. A missing file
/// is not worth any.
fn fetch(url: &str) -> Result<Vec<u8>, String> {
    let mut attempt = 0;
    loop {
        attempt += 1;
        let (status, error) = match fetch_once(url) {
            Ok(data) => return Ok(data),
            Err(failure) => failure,
        };
        eprintln!("cargo:warning=  attempt {attempt} failed: {error}");
        let waits: &[u64] = match status {
            Some(429 | 500..) => &[4, 15, 45, 90],
            Some(_) => &[],
            None => &[4, 6],
        };
        match waits.get(attempt - 1) {
            Some(wait) => std::thread::sleep(std::time::Duration::from_secs(*wait)),
            None => return Err(error),
        }
    }
}

/// An HTTP client that gives up. ureq waits forever by default, and a
/// connection that stalls mid-body then hangs the whole build with no output.
fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(std::time::Duration::from_secs(20)))
        .timeout_global(Some(std::time::Duration::from_secs(180)))
        .build()
        .into()
}

/// The error comes with the HTTP status, when there was an answer.
fn fetch_once(url: &str) -> Result<Vec<u8>, (Option<u16>, String)> {
    eprintln!("cargo:warning=  GET {}", url);
    let mut resp = agent().get(url).call().map_err(|e| {
        let status = match &e {
            ureq::Error::StatusCode(code) => Some(*code),
            _ => None,
        };
        (status, format!("Failed to download {url}: {e}"))
    })?;
    let mut data = Vec::new();
    // ureq 3 caps a response body at 10 MB unless told otherwise. The CJK
    // fonts run past that, so lift the limit rather than truncate a font into
    // a file that looks downloaded and is not.
    resp.body_mut()
        .with_config()
        .limit(64 * 1024 * 1024)
        .reader()
        .read_to_end(&mut data)
        .map_err(|e| (None, format!("Failed to read {url}: {e}")))?;
    Ok(data)
}
