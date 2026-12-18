use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Layout,
    Margin, RichText, Stroke, Vec2,
};
use viet_rs_core::config::{EngineConfig, InputMethod};
use viet_rs_core::telex::{KeyAction, TypingEngine};

const BG_DARK: Color32 = Color32::from_rgb(15, 19, 26);
const CARD_BG: Color32 = Color32::from_rgb(24, 30, 41);
const CARD_BORDER: Color32 = Color32::from_rgb(44, 54, 71);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(236, 241, 248);
const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);
const ACCENT: Color32 = Color32::from_rgb(249, 115, 22);
const GREEN: Color32 = Color32::from_rgb(34, 197, 94);
const GREEN_SOFT: Color32 = Color32::from_rgb(20, 62, 41);
const RED_SOFT: Color32 = Color32::from_rgb(69, 25, 29);

struct VietRsSettingsApp {
    config: EngineConfig,
    auto_english_text: String,
    status_msg: Option<(bool, String)>,
    // Live sandbox state
    sandbox_input: String,
}

impl VietRsSettingsApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_vietnamese_fonts(&cc.egui_ctx);
        configure_visuals(&cc.egui_ctx);
        let config = EngineConfig::load();
        let auto_english_text = config.auto_english_apps.join(", ");
        Self {
            config,
            auto_english_text,
            status_msg: None,
            sandbox_input: "tooi ddang code Rust: fn getUser(user_id: u32) -> Result<String, Error> // raats muowtj!".to_string(),
        }
    }

    fn save_config(&mut self) {
        self.config.auto_english_apps = self
            .auto_english_text
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_ascii_lowercase())
            .collect();

        match self.config.save() {
            Ok(()) => {
                self.status_msg = Some((
                    false,
                    "Đã lưu cấu hình — Fcitx5 Viet-RS tự động áp dụng ngay lập tức!".to_string(),
                ));
            }
            Err(err) => {
                self.status_msg = Some((true, err));
            }
        }
    }

    fn simulate_sandbox(&self) -> String {
        let mut engine = TypingEngine::new(self.config.clone());
        let mut out = String::new();
        for ch in self.sandbox_input.chars() {
            match engine.process_char(ch) {
                KeyAction::PassThrough => out.push(ch),
                KeyAction::UpdatePreedit(_) => {}
                KeyAction::Commit(word) => {
                    out.push_str(&word);
                    out.push(ch);
                }
            }
        }
        out.push_str(&engine.flush());
        out
    }
}

impl eframe::App for VietRsSettingsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_DARK).inner_margin(Margin::same(18)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    // Header
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Viet-RS Settings")
                                    .size(21.0)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            ui.label(
                                RichText::new("Bộ gõ tiếng Việt lõi Rust cho Fcitx5 • Phím tắt: Ctrl+Space")
                                    .size(12.0)
                                    .color(TEXT_MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Lưu cấu hình")
                                            .size(13.0)
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(ACCENT)
                                    .min_size(Vec2::new(108.0, 34.0))
                                    .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                            {
                                self.save_config();
                            }
                        });
                    });

                    if let Some((is_err, text)) = &self.status_msg {
                        ui.add_space(10.0);
                        let (bg, fg) = if *is_err {
                            (RED_SOFT, Color32::from_rgb(254, 202, 202))
                        } else {
                            (GREEN_SOFT, Color32::from_rgb(187, 247, 208))
                        };
                        Frame::new()
                            .fill(bg)
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(text).color(fg).size(12.5));
                            });
                    }

                    ui.add_space(14.0);

                    // Input Method & Typing Behavior Card
                    card_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new("Kiểu gõ & Thông minh Code/English")
                                .size(14.0)
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        ui.add_space(8.0);

                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Kiểu gõ:").size(13.0).color(TEXT_PRIMARY));
                            ui.radio_value(&mut self.config.input_method, InputMethod::Telex, "Telex");
                            ui.radio_value(&mut self.config.input_method, InputMethod::Vni, "VNI");
                        });

                        ui.add_space(6.0);
                        ui.checkbox(
                            &mut self.config.smart_code_guard,
                            "Smart Code/English Guard (tự khôi phục từ tiếng Anh, camelCase, snake_case, git/code)",
                        );
                        ui.checkbox(
                            &mut self.config.modern_tone,
                            "Bỏ dấu kiểu mới (hòa, khỏe, thúy thay vì hoà, khoẻ, thuý)",
                        );
                        ui.checkbox(
                            &mut self.config.w_to_u,
                            "Gõ w thành ư sau phụ âm (tw → tư; vẫn giữ nguyên word, while, width)",
                        );
                        ui.checkbox(
                            &mut self.config.free_marking,
                            "Bỏ dấu tự do ở cuối từ (duocwj → được, tiengs → tiếng)",
                        );
                        ui.checkbox(
                            &mut self.config.preedit_underline,
                            "Hiển thị gạch chân dưới từ đang gõ (tắt để gõ sạch mắt hơn)",
                        );
                    });

                    ui.add_space(12.0);

                    // Per-app Auto-English Card
                    card_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new("Tự động gõ tiếng Anh theo ứng dụng (tùy chọn)")
                                .size(14.0)
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        ui.label(
                            RichText::new(
                                "Nhập tên tiến trình cách nhau bằng dấu phẩy. Để trống nếu vẫn muốn gõ tiếng Việt trong mọi app (Smart Code Guard vẫn tự bảo vệ code).",
                            )
                            .size(11.5)
                            .color(TEXT_MUTED),
                        );
                        ui.add_space(6.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.auto_english_text)
                                .desired_width(f32::INFINITY)
                                .hint_text("Ví dụ: gnome-terminal, kitty, alacritty")
                                .font(egui::TextStyle::Monospace),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Gợi ý:").size(11.5).color(TEXT_MUTED));
                            if ui.button("Chỉ Terminal").clicked() {
                                self.auto_english_text =
                                    "gnome-terminal, kitty, alacritty, wezterm, warp".to_string();
                            }
                            if ui.button("Terminal + VS Code").clicked() {
                                self.auto_english_text =
                                    "code, gnome-terminal, kitty, alacritty, wezterm".to_string();
                            }
                            if ui.button("Xóa (Bật mọi app)").clicked() {
                                self.auto_english_text.clear();
                            }
                        });
                    });

                    ui.add_space(12.0);

                    // Live Sandbox Card
                    card_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new("Kiểm thử trực tiếp lõi Viet-RS (gõ chuỗi phím Telex/VNI)")
                                .size(14.0)
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        ui.add_space(6.0);
                        ui.add(
                            egui::TextEdit::multiline(&mut self.sandbox_input)
                                .desired_rows(2)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace),
                        );
                        ui.add_space(8.0);
                        ui.label(RichText::new("Kết quả đầu ra:").size(12.0).color(TEXT_MUTED));
                        let preview = self.simulate_sandbox();
                        Frame::new()
                            .fill(Color32::from_rgb(17, 24, 39))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(51, 65, 85)))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(preview).size(13.5).color(GREEN));
                            });
                    });
                });
            });
    }
}

fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD_BG)
        .stroke(Stroke::new(1.0_f32, CARD_BORDER))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
}

fn configure_visuals(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_DARK;
    visuals.window_fill = BG_DARK;
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(35, 44, 60);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(47, 59, 80);
    visuals.widgets.active.bg_fill = Color32::from_rgb(56, 70, 95);
    ctx.set_visuals(visuals);
}

fn configure_vietnamese_fonts(ctx: &egui::Context) {
    let candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    ];
    let mono_candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/truetype/noto/NotoMono-Regular.ttf",
    ];

    let mut fonts = FontDefinitions::default();
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("vn_sans".to_owned(), FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "vn_sans".to_owned());
            break;
        }
    }
    for path in mono_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("vn_mono".to_owned(), FontData::from_owned(bytes).into());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .insert(0, "vn_mono".to_owned());
            break;
        }
    }
    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Viet-RS Settings")
            .with_inner_size([560.0, 620.0])
            .with_min_inner_size([480.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Viet-RS Settings",
        options,
        Box::new(|cc| Ok(Box::new(VietRsSettingsApp::new(cc)))),
    )
}
