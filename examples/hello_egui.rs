//! Run with the fonts you want to see, e.g.
//! `cargo run --example hello_egui --features egui,ko,hi,ar,bn,ja,zh,zsym,zsym2,zsye`

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default(),
        ..Default::default()
    };

    eframe::run_native(
        "noto-fonts-dl POC",
        options,
        Box::new(|cc| {
            for (name, data) in noto_fonts_dl::load_fonts() {
                println!("  {} — {} bytes", name, data.len());
            }

            // Our fonts first, egui's last (eframe's `default_fonts` is on here).
            noto_fonts_dl::egui::install(&cc.egui_ctx);

            // Log what the enabled fonts cannot draw rather than show tofu.
            if let Err(missing) =
                noto_fonts_dl::egui::check(&cc.egui_ctx, &noto_fonts_dl::egui::sample_text())
            {
                eprintln!("no font for {missing:?}");
            }

            Ok(Box::new(HelloApp))
        }),
    )
}

struct HelloApp;

impl eframe::App for HelloApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading("noto-fonts-dl POC");
            ui.separator();
            ui.label("English: Hello World!");
            ui.label("Korean: 안녕하세요 세계!");
            ui.label("Hindi: नमस्ते दुनिया!");
            ui.label("Arabic: مرحبا بالعالم!");
            ui.label("Bengali: হ্যালো বিশ্ব!");
            ui.label("Japanese: こんにちは世界！");
            ui.label("Chinese: 你好世界！");
            ui.separator();
            ui.heading("Emoji Test (zsye — color)");
            ui.label("Faces: 😀😂🥹😍🤩🥳😎🤔😴🫠");
            ui.label("Hands: 👋🤝👏🙌🤞✌️👍👎🫶🤙");
            ui.label("Animals: 🐶🐱🐻🦊🐼🐨🦁🐸🦋🐝");
            ui.label("Food: 🍕🍔🌮🍣🍩🍪🍰🧁🍫🥐");
            ui.label("Travel: 🚀✈️🚂🏔️🌋🏖️🗼🎡⛵🛸");
            ui.label("Symbols: ❤️🧡💛💚💙💜🖤🤍💯✨");
            ui.label("Flags: 🇫🇷🇯🇵🇰🇷🇨🇳🇮🇳🇧🇷🇺🇸🇬🇧🇩🇪🇪🇸");
            ui.separator();
            ui.heading("Symbols Test (zsym — N&B)");
            ui.label("Arrows: ← → ↑ ↓ ↔ ↕ ⇐ ⇒ ⇑ ⇓");
            ui.label("Math: ∞ ∑ √ ∫ ≈ ≠ ≤ ≥ ± ÷");
            ui.label("Misc: ☀ ☁ ☂ ☃ ★ ☆ ♠ ♣ ♥ ♦");
            ui.label("Music: ♩ ♪ ♫ ♬ ♭ ♮ ♯");
            ui.label("Dingbats: ✓ ✗ ✠ ✡ ✢ ✣ ✤ ✥ ✦ ✧");
            ui.label("Zodiac: ♈ ♉ ♊ ♋ ♌ ♍ ♎ ♏ ♐ ♑ ♒ ♓");
            ui.label("Chess: ♔ ♕ ♖ ♗ ♘ ♙ ♚ ♛ ♜ ♝ ♞ ♟");
            ui.label("Braille: ⠁ ⠃ ⠉ ⠙ ⠑ ⠋ ⠛ ⠝ ⠏ ⠟");
            ui.separator();
            ui.heading("Symbols 2 Test (zsym2 — N&B)");
            ui.label("Ballot: ☐ ☑ ☒");
            ui.label("Technical: ⏻ ⏼ ⏽ ⌨ ⌘ ⌥ ⎋ ⏏");
            ui.label("Clocks: ⏰ ⏱ ⏲ ⏳");
            ui.label("Weather: ☔ ☕ ⛄ ⛅ ⛈");
        });
    }
}
