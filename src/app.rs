//! Native Apple-inspired egui desktop interface for CALCULADORA-XP/MEE6 by hansuke (v2.0).

use std::borrow::Cow;
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration as StdDuration, Instant};

use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime};
use eframe::egui::{
    self, Align, Color32, ColorImage, FontData, FontDefinitions, FontFamily, Frame, Key, Layout,
    Margin, RichText, Rounding, Stroke, TextureHandle, TextureOptions, Vec2,
};
use image::RgbaImage;
use tiny_skia::Pixmap;

use crate::i18n::Lang;
use crate::math::{calculate_xp_plan, xp_for_level, PlanMode, XPPlan};
use crate::ocr::{analyze_rank_image, make_circular_avatar, RankOcrResult};
use crate::renderer::{
    pixmap_to_half_preview_rgba, pixmap_to_straight_rgba, render_infographic, FontPack, CANVAS_H,
    CANVAS_W,
};
use crate::sound::{play_alert_sound, AlertSound};
use crate::theme::{AppPalette, AppTheme, ChartLayout, ChartTheme};

pub struct Mee6PlannerApp {
    // Language, Themes, Layout & Settings Modal
    lang: Lang,
    app_theme: AppTheme,
    chart_theme: ChartTheme,
    separate_png_theme: bool,
    chart_layout: ChartLayout,
    settings_open: bool,

    // Inputs
    username: String,
    current_level: u32,
    current_level_xp: u64,
    target_level: u32,
    has_deadline: bool,
    dl_day: u32,
    dl_month: u32,
    dl_year: i32,
    dl_hour: u32,
    dl_minute: u32,

    // Media & Rendering state (low-RAM: no persistent 8.3 MB Pixmap in memory)
    logo_tex: Option<TextureHandle>,
    avatar: Option<RgbaImage>,
    avatar_tex: Option<TextureHandle>,
    fonts: Result<FontPack, String>,
    cached_plan: XPPlan,
    preview_tex: Option<TextureHandle>,
    dirty: bool,

    // 1-Minute MEE6 Cooldown Reminder
    reminder_running: bool,
    reminder_remaining_secs: f32,
    reminder_last_tick: Option<Instant>,
    reminder_sound: bool,
    alert_sound: AlertSound,
    reminder_cycles: u32,
    reminder_flash_until: Option<Instant>,

    // Async OCR
    ocr_rx: Option<Receiver<RankOcrResult>>,
    ocr_busy: bool,

    // Status bar feedback
    status_msg: String,
}

impl Mee6PlannerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_native_ui_font(&cc.egui_ctx);
        let app_theme = AppTheme::Obsidian;
        let chart_theme = ChartTheme::Obsidian;
        let chart_layout = ChartLayout::UltraRings;
        apply_app_theme(&cc.egui_ctx, app_theme);

        let default_dl = Local::now().naive_local() + Duration::days(10);
        let lang = Lang::Pt;
        let fonts = FontPack::load();
        let initial_status = match &fonts {
            Ok(_) => lang.ui_ready_status().into(),
            Err(e) => format!("Font error: {e}"),
        };

        let initial_plan = calculate_xp_plan("Player", 45, 7780, 60, false, None, None, 14, lang);
        let logo_tex = image::load_from_memory(include_bytes!("../assets/logo.png"))
            .ok()
            .map(|img| {
                let rgba = img.to_rgba8();
                let ci = ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                );
                cc.egui_ctx
                    .load_texture("app_logo", ci, TextureOptions::LINEAR)
            });

        Self {
            lang,
            app_theme,
            chart_theme,
            separate_png_theme: false,
            chart_layout,
            settings_open: false,
            username: "Player".to_string(),
            current_level: 45,
            current_level_xp: 7780,
            target_level: 60,
            has_deadline: false,
            dl_day: default_dl.day(),
            dl_month: default_dl.month(),
            dl_year: default_dl.year(),
            dl_hour: 23,
            dl_minute: 50,
            logo_tex,
            avatar: None,
            avatar_tex: None,
            fonts,
            cached_plan: initial_plan,
            preview_tex: None,
            dirty: true,
            reminder_running: false,
            reminder_remaining_secs: 60.0,
            reminder_last_tick: None,
            reminder_sound: true,
            alert_sound: AlertSound::AppleChime,
            reminder_cycles: 0,
            reminder_flash_until: None,
            ocr_rx: None,
            ocr_busy: false,
            status_msg: initial_status,
        }
    }

    fn current_deadline(&self) -> Option<NaiveDateTime> {
        if !self.has_deadline {
            return None;
        }
        let max_d = days_in_month(self.dl_year, self.dl_month);
        let day = self.dl_day.clamp(1, max_d);
        let date = NaiveDate::from_ymd_opt(self.dl_year, self.dl_month, day)?;
        date.and_hms_opt(self.dl_hour.min(23), self.dl_minute.min(59), 0)
    }

    fn effective_chart_theme(&self) -> ChartTheme {
        if self.separate_png_theme {
            self.chart_theme
        } else {
            self.app_theme.matching_chart_theme()
        }
    }

    fn render_full_export_pixmap(&self) -> Option<Pixmap> {
        let fonts = self.fonts.as_ref().ok()?;
        Some(render_infographic(
            &self.cached_plan,
            self.avatar.as_ref(),
            fonts,
            self.lang,
            self.effective_chart_theme(),
            self.chart_layout,
        ))
    }

    fn rebuild_if_dirty(&mut self, ctx: &egui::Context) {
        if !self.dirty {
            return;
        }
        self.dirty = false;

        let max_xp = xp_for_level(self.current_level);
        if self.current_level_xp > max_xp {
            self.current_level_xp = max_xp;
        }

        let dl = self.current_deadline();
        self.cached_plan = calculate_xp_plan(
            &self.username,
            self.current_level,
            self.current_level_xp,
            self.target_level,
            self.has_deadline,
            dl,
            None,
            14,
            self.lang,
        );

        // Render and downscale to 960x540 for live preview, then immediately drop the 8.3 MB 1080p Pixmap
        if let Some(pm) = self.render_full_export_pixmap() {
            let (pw, ph, rgba) = pixmap_to_half_preview_rgba(&pm);
            let color_img = ColorImage::from_rgba_unmultiplied([pw, ph], &rgba);
            self.preview_tex =
                Some(ctx.load_texture("infographic_preview", color_img, TextureOptions::LINEAR));
        }
    }

    fn tick_reminder(&mut self, ctx: &egui::Context) {
        if !self.reminder_running {
            self.reminder_last_tick = None;
            return;
        }
        let now = Instant::now();
        if let Some(last) = self.reminder_last_tick {
            let dt = now.duration_since(last).as_secs_f32();
            self.reminder_remaining_secs -= dt;
            if self.reminder_remaining_secs <= 0.0 {
                self.reminder_cycles += 1;
                self.reminder_remaining_secs = 60.0;
                self.reminder_flash_until = Some(now + StdDuration::from_secs(5));
                self.status_msg = self.lang.ui_reminder_alert(self.reminder_cycles);
                if self.reminder_sound {
                    play_alert_sound(self.alert_sound);
                }
            }
        }
        self.reminder_last_tick = Some(now);
        ctx.request_repaint_after(StdDuration::from_millis(250));
    }

    fn set_avatar(&mut self, ctx: &egui::Context, img: Option<RgbaImage>) {
        if let Some(av) = img {
            let ci = ColorImage::from_rgba_unmultiplied(
                [av.width() as usize, av.height() as usize],
                av.as_raw(),
            );
            self.avatar_tex = Some(ctx.load_texture("avatar_thumb", ci, TextureOptions::LINEAR));
            self.avatar = Some(av);
        } else {
            self.avatar = None;
            self.avatar_tex = None;
        }
        self.dirty = true;
    }

    fn start_ocr(&mut self, img: RgbaImage, source_label: &str) {
        if self.ocr_busy {
            self.status_msg = "OCR em andamento...".into();
            return;
        }
        self.ocr_busy = true;
        self.status_msg = format!("OCR: '{source_label}'...");
        let (tx, rx) = mpsc::channel();
        self.ocr_rx = Some(rx);

        thread::spawn(move || {
            let res = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                analyze_rank_image(&img)
            })) {
                Ok(r) => r,
                Err(_) => RankOcrResult {
                    warnings: vec!["Erro interno inesperado ao processar a imagem via OCR.".into()],
                    ..Default::default()
                },
            };
            let _ = tx.send(res);
        });
    }

    fn poll_ocr(&mut self, ctx: &egui::Context) {
        let received = self.ocr_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(res) = received {
            self.ocr_busy = false;
            self.ocr_rx = None;

            if let Some(av) = res.avatar {
                self.set_avatar(ctx, Some(av));
            }
            if let Some(name) = res.username {
                self.username = name;
            }
            if let Some(lvl) = res.level {
                self.current_level = lvl.min(999);
                if self.target_level == self.current_level {
                    self.target_level = (self.current_level + 5).min(999);
                }
            }
            if let Some(xp) = res.current_xp {
                let max_xp = xp_for_level(self.current_level);
                self.current_level_xp = xp.min(max_xp);
            }

            self.dirty = true;
            if res.warnings.is_empty() {
                self.status_msg = format!(
                    "OCR OK: {} • {} {} • {} XP",
                    self.username,
                    self.lang.level_word(),
                    self.current_level,
                    self.lang.format_number(self.current_level_xp)
                );
            } else {
                self.status_msg = format!("OCR: {}", res.warnings.join(" | "));
            }
        } else if self.ocr_busy {
            ctx.request_repaint();
        }
    }

    fn handle_paste_image(&mut self, silent_if_no_image: bool) {
        if let Ok(mut cb) = arboard::Clipboard::new() {
            if let Ok(img_data) = cb.get_image() {
                if let Some(rgba) = RgbaImage::from_raw(
                    img_data.width as u32,
                    img_data.height as u32,
                    img_data.bytes.into_owned(),
                ) {
                    self.start_ocr(rgba, "clipboard");
                    return;
                } else {
                    self.status_msg = "Invalid clipboard image format.".into();
                    return;
                }
            }

            if let Ok(text) = cb.get_text() {
                let candidate = text.trim().trim_matches('"');
                let p = Path::new(candidate);
                if p.is_file() {
                    if let Ok(dyn_img) = image::open(p) {
                        let name = p
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "print".into());
                        self.start_ocr(dyn_img.to_rgba8(), &name);
                        return;
                    }
                }
            }
        }

        if !silent_if_no_image {
            self.status_msg = self.lang.ui_no_clipboard_img().into();
        }
    }

    fn detect_ctrl_v(&self, ctx: &egui::Context) -> bool {
        if self.ocr_busy || !ctx.input(|i| i.focused) {
            return false;
        }
        ctx.input(|i| {
            i.events.iter().any(|ev| {
                matches!(
                    ev,
                    egui::Event::Key {
                        key: Key::V,
                        pressed: false,
                        modifiers,
                        ..
                    } if modifiers.ctrl || modifiers.command
                )
            })
        })
    }

    fn import_print_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Importar Print (/rank)")
            .add_filter("Imagens", &["png", "jpg", "jpeg", "webp", "bmp"])
            .pick_file()
        {
            match image::open(&path) {
                Ok(dyn_img) => {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "print".into());
                    self.start_ocr(dyn_img.to_rgba8(), &name);
                }
                Err(e) => {
                    self.status_msg = format!("Error: {e}");
                }
            }
        }
    }

    fn pick_avatar_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Avatar")
            .add_filter("Imagens", &["png", "jpg", "jpeg", "webp", "bmp"])
            .pick_file()
        {
            match image::open(&path) {
                Ok(dyn_img) => {
                    let circ = make_circular_avatar(&dyn_img.to_rgba8(), 256);
                    self.set_avatar(ctx, Some(circ));
                    self.status_msg = self.lang.ui_ready_status().into();
                }
                Err(e) => {
                    self.status_msg = format!("Avatar error: {e}");
                }
            }
        }
    }

    fn save_png_dialog(&mut self) {
        let Some(pm) = self.render_full_export_pixmap() else {
            return;
        };

        let slug: String = self
            .username
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .take(30)
            .collect();
        let default_name = format!(
            "mee6_xp_{}_lvl{}.png",
            if slug.is_empty() { "usuario" } else { &slug },
            self.target_level
        );

        if let Some(path) = rfd::FileDialog::new()
            .set_title("Salvar PNG (1920x1080)")
            .set_file_name(&default_name)
            .add_filter("PNG Image", &["png"])
            .save_file()
        {
            match pm.encode_png() {
                Ok(bytes) => match std::fs::write(&path, bytes) {
                    Ok(_) => {
                        self.status_msg = format!("PNG 1920x1080: {}", path.display());
                    }
                    Err(e) => {
                        self.status_msg = format!("Write error: {e}");
                    }
                },
                Err(e) => {
                    self.status_msg = format!("PNG error: {e}");
                }
            }
        }
    }

    fn copy_image_to_clipboard(&mut self) {
        let Some(pm) = self.render_full_export_pixmap() else {
            return;
        };
        let rgba = pixmap_to_straight_rgba(&pm);
        let img_data = arboard::ImageData {
            width: CANVAS_W as usize,
            height: CANVAS_H as usize,
            bytes: Cow::Owned(rgba),
        };
        match arboard::Clipboard::new().and_then(|mut cb| cb.set_image(img_data)) {
            Ok(_) => {
                self.status_msg = self.lang.ui_copied_ok().into();
            }
            Err(e) => {
                self.status_msg = format!("Clipboard error: {e}");
            }
        }
    }
}

impl eframe::App for Mee6PlannerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_ocr(ctx);
        self.tick_reminder(ctx);

        if self.detect_ctrl_v(ctx) {
            let text_focused = ctx.wants_keyboard_input();
            self.handle_paste_image(text_focused);
        }

        let dropped: Vec<_> = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(file) = dropped.first() {
            if let Some(path) = &file.path {
                match image::open(path) {
                    Ok(dyn_img) => {
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "print".into());
                        self.start_ocr(dyn_img.to_rgba8(), &name);
                    }
                    Err(e) => {
                        self.status_msg = format!("Drop error: {e}");
                    }
                }
            } else if let Some(bytes) = &file.bytes {
                match image::load_from_memory(bytes) {
                    Ok(dyn_img) => {
                        let name = if file.name.is_empty() {
                            "print"
                        } else {
                            &file.name
                        };
                        self.start_ocr(dyn_img.to_rgba8(), name);
                    }
                    Err(e) => {
                        self.status_msg = format!("Drop error: {e}");
                    }
                }
            }
        }

        self.rebuild_if_dirty(ctx);

        let pal = self.app_theme.palette();
        let mode_accent = match self.cached_plan.mode {
            PlanMode::Progression => pal.accent,
            PlanMode::Regression => pal.red,
            PlanMode::Reached => pal.green,
        };

        // ---- Bottom Status Bar ----
        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                Frame::none()
                    .fill(pal.status_bar)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(Margin::symmetric(16.0, 7.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 3.5, mode_accent);
                    ui.add_space(4.0);
                    ui.label(RichText::new(&self.status_msg).size(12.0).color(pal.text_secondary));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("CALCULADORA-XP/MEE6 by hansuke • v2.2")
                                .size(11.5)
                                .color(pal.text_muted),
                        );
                    });
                });
            });

        // ---- Left Sidebar (Guided 4-step Apple Flow) ----
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(334.0)
            .frame(
                Frame::none()
                    .fill(pal.sidebar)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(Margin::same(14.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Brand Header + Gear Settings Button
                        ui.horizontal(|ui| {
                            if let Some(logo) = &self.logo_tex {
                                ui.image((logo.id(), Vec2::splat(38.0)));
                            }
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("CALCULADORA-XP/MEE6")
                                            .size(13.5)
                                            .strong()
                                            .color(pal.text_primary),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if gear_icon_button(ui, pal, self.settings_open)
                                            .on_hover_text(self.lang.ui_settings_title())
                                            .clicked()
                                        {
                                            self.settings_open = !self.settings_open;
                                        }
                                    });
                                });
                                ui.label(
                                    RichText::new("by hansuke")
                                        .size(11.5)
                                        .strong()
                                        .color(pal.accent),
                                );
                            });
                        });

                        ui.add_space(12.0);

                        // STEP 1: Import Print
                        step_card(ui, pal, "1", self.lang.ui_sec_import(), |ui| {
                            ui.columns(2, |cols| {
                                let imp_txt = if self.ocr_busy {
                                    self.lang.ui_btn_reading()
                                } else {
                                    self.lang.ui_btn_import()
                                };
                                let btn_imp = egui::Button::new(
                                    RichText::new(imp_txt)
                                        .size(12.5)
                                        .strong()
                                        .color(pal.text_primary),
                                )
                                .fill(pal.input)
                                .stroke(Stroke::new(1.0_f32, pal.border_strong))
                                .rounding(Rounding::same(10.0))
                                .min_size(Vec2::new(cols[0].available_width(), 38.0));

                                if cols[0].add_enabled(!self.ocr_busy, btn_imp).clicked() {
                                    self.import_print_dialog();
                                }

                                let btn_paste = egui::Button::new(
                                    RichText::new(self.lang.ui_btn_paste())
                                        .size(12.5)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(pal.accent)
                                .stroke(Stroke::NONE)
                                .rounding(Rounding::same(10.0))
                                .min_size(Vec2::new(cols[1].available_width(), 38.0));

                                if cols[1].add_enabled(!self.ocr_busy, btn_paste).clicked() {
                                    self.handle_paste_image(false);
                                }
                            });

                            ui.add_space(7.0);
                            ui.horizontal(|ui| {
                                keycap_pill(ui, pal, "Ctrl + V");
                                ui.label(
                                    RichText::new(self.lang.ui_hint_drag())
                                        .size(11.0)
                                        .color(pal.text_muted),
                                );
                            });
                        });

                        ui.add_space(10.0);

                        // STEP 2: Profile, Levels & XP (unified & super clear)
                        step_card(ui, pal, "2", self.lang.ui_sec_levels(), |ui| {
                            ui.horizontal(|ui| {
                                if let Some(tex) = &self.avatar_tex {
                                    ui.image((tex.id(), Vec2::splat(48.0)));
                                } else {
                                    let (rect, _) =
                                        ui.allocate_exact_size(Vec2::splat(48.0), egui::Sense::hover());
                                    ui.painter().circle_filled(rect.center(), 24.0, pal.input);
                                    ui.painter().circle_stroke(
                                        rect.center(),
                                        24.0,
                                        Stroke::new(1.0_f32, pal.border_strong),
                                    );
                                    let initials = extract_initials(&self.username);
                                    ui.painter().text(
                                        rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        initials,
                                        egui::FontId::proportional(15.5),
                                        pal.text_primary,
                                    );
                                }
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    if ui
                                        .add(
                                            egui::TextEdit::singleline(&mut self.username)
                                                .desired_width(ui.available_width())
                                                .margin(Margin::symmetric(9.0, 6.0))
                                                .hint_text(self.lang.ui_lbl_username()),
                                        )
                                        .changed()
                                    {
                                        self.dirty = true;
                                    }
                                    ui.add_space(3.0);
                                    ui.horizontal(|ui| {
                                        if subtle_button(ui, pal, self.lang.ui_btn_change()).clicked() {
                                            self.pick_avatar_dialog(ctx);
                                        }
                                        if subtle_button(ui, pal, self.lang.ui_btn_remove()).clicked() {
                                            self.set_avatar(ctx, None);
                                            self.status_msg = self.lang.ui_ready_status().into();
                                        }
                                    });
                                });
                            });

                            ui.add_space(10.0);

                            // Level Current -> Level Target
                            ui.columns(2, |cols| {
                                Frame::none()
                                    .fill(pal.input)
                                    .rounding(Rounding::same(10.0))
                                    .inner_margin(Margin::symmetric(10.0, 7.0))
                                    .show(&mut cols[0], |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(self.lang.ui_lbl_current_lvl())
                                                .size(11.0)
                                                .color(pal.text_secondary),
                                        );
                                        ui.add_space(2.0);
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut self.current_level)
                                                    .range(0..=999)
                                                    .speed(0.2),
                                            )
                                            .changed()
                                        {
                                            self.dirty = true;
                                        }
                                    });

                                Frame::none()
                                    .fill(pal.input)
                                    .rounding(Rounding::same(10.0))
                                    .inner_margin(Margin::symmetric(10.0, 7.0))
                                    .show(&mut cols[1], |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(self.lang.ui_lbl_target_lvl())
                                                .size(11.0)
                                                .color(pal.text_secondary),
                                        );
                                        ui.add_space(2.0);
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut self.target_level)
                                                    .range(0..=999)
                                                    .speed(0.2),
                                            )
                                            .changed()
                                        {
                                            self.dirty = true;
                                        }
                                    });
                            });

                            ui.add_space(9.0);
                            let max_xp = xp_for_level(self.current_level);
                            let lvl_pct = if max_xp > 0 {
                                (self.current_level_xp as f32 / max_xp as f32).clamp(0.0, 1.0)
                            } else {
                                0.0
                            };

                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(self.lang.ui_lbl_current_xp())
                                        .size(11.5)
                                        .color(pal.text_secondary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{:.1}%", lvl_pct * 100.0))
                                            .size(11.5)
                                            .strong()
                                            .color(mode_accent),
                                    );
                                });
                            });
                            ui.add_space(3.0);
                            if ui
                                .add_sized(
                                    Vec2::new(ui.available_width(), 28.0),
                                    egui::DragValue::new(&mut self.current_level_xp)
                                        .range(0..=max_xp)
                                        .speed(50.0)
                                        .suffix(" XP"),
                                )
                                .changed()
                            {
                                self.dirty = true;
                            }

                            ui.add_space(5.0);
                            let (bar_rect, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 6.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(bar_rect, Rounding::same(3.0), pal.track);
                            let mut fill_rect = bar_rect;
                            fill_rect.set_width((bar_rect.width() * lvl_pct).max(0.0));
                            if fill_rect.width() >= 2.0 {
                                ui.painter().rect_filled(fill_rect, Rounding::same(3.0), mode_accent);
                            }

                            ui.add_space(3.0);
                            ui.label(
                                RichText::new(self.lang.ui_max_level_xp(
                                    self.current_level,
                                    &self.lang.format_number(max_xp),
                                ))
                                .size(11.0)
                                .color(pal.text_muted),
                            );
                        });

                        ui.add_space(10.0);

                        // STEP 3: Optional Deadline
                        step_card(ui, pal, "3", self.lang.ui_sec_deadline(), |ui| {
                            if ui
                                .checkbox(
                                    &mut self.has_deadline,
                                    RichText::new(self.lang.ui_chk_deadline())
                                        .size(12.5)
                                        .color(pal.text_primary),
                                )
                                .changed()
                            {
                                self.dirty = true;
                            }

                            if self.has_deadline {
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    let max_d = days_in_month(self.dl_year, self.dl_month);
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut self.dl_day)
                                                .range(1..=max_d)
                                                .prefix(self.lang.ui_prefix_day()),
                                        )
                                        .changed()
                                    {
                                        self.dirty = true;
                                    }
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut self.dl_month)
                                                .range(1..=12)
                                                .prefix(self.lang.ui_prefix_month()),
                                        )
                                        .changed()
                                    {
                                        self.dirty = true;
                                    }
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut self.dl_year)
                                                .range(2024..=2040),
                                        )
                                        .changed()
                                    {
                                        self.dirty = true;
                                    }
                                });
                                ui.add_space(5.0);
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut self.dl_hour)
                                                .range(0..=23)
                                                .suffix(" h"),
                                        )
                                        .changed()
                                    {
                                        self.dirty = true;
                                    }
                                    ui.label(RichText::new(":").color(pal.text_muted));
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut self.dl_minute)
                                                .range(0..=59)
                                                .suffix(" min"),
                                        )
                                        .changed()
                                    {
                                        self.dirty = true;
                                    }
                                });
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    for (lbl, days) in [("+3d", 3), ("+7d", 7), ("+15d", 15), ("+30d", 30)] {
                                        if subtle_button(ui, pal, lbl).clicked() {
                                            let dt = Local::now().naive_local() + Duration::days(days);
                                            self.dl_day = dt.day();
                                            self.dl_month = dt.month();
                                            self.dl_year = dt.year();
                                            self.dl_hour = 23;
                                            self.dl_minute = 50;
                                            self.dirty = true;
                                        }
                                    }
                                });
                            }
                        });

                        ui.add_space(10.0);

                        // STEP 4: 1-Minute MEE6 Cooldown Message Reminder
                        step_card(ui, pal, "4", self.lang.ui_sec_reminder(), |ui| {
                            let secs = self.reminder_remaining_secs.ceil().clamp(0.0, 60.0) as u32;
                            let mins = secs / 60;
                            let rem_s = secs % 60;
                            let progress = (1.0 - (self.reminder_remaining_secs / 60.0)).clamp(0.0, 1.0);

                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{mins:02}:{rem_s:02}"))
                                        .size(26.0)
                                        .strong()
                                        .color(if self.reminder_running {
                                            pal.accent
                                        } else {
                                            pal.text_primary
                                        }),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if subtle_button(ui, pal, self.lang.ui_btn_reset()).clicked() {
                                        self.reminder_remaining_secs = 60.0;
                                        self.reminder_last_tick = if self.reminder_running {
                                            Some(Instant::now())
                                        } else {
                                            None
                                        };
                                    }
                                    ui.add_space(4.0);
                                    let toggle_lbl = if self.reminder_running {
                                        self.lang.ui_btn_pause()
                                    } else {
                                        self.lang.ui_btn_start()
                                    };
                                    let toggle_btn = egui::Button::new(
                                        RichText::new(toggle_lbl)
                                            .size(11.5)
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(if self.reminder_running {
                                        pal.red
                                    } else {
                                        pal.accent
                                    })
                                    .rounding(Rounding::same(8.0))
                                    .min_size(Vec2::new(62.0, 26.0));
                                    if ui.add(toggle_btn).clicked() {
                                        self.reminder_running = !self.reminder_running;
                                        self.reminder_last_tick = if self.reminder_running {
                                            Some(Instant::now())
                                        } else {
                                            None
                                        };
                                    }
                                });
                            });

                            ui.add_space(6.0);
                            let (bar_rect, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 6.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(bar_rect, Rounding::same(3.0), pal.track);
                            let mut fill_rect = bar_rect;
                            fill_rect.set_width((bar_rect.width() * progress).max(0.0));
                            if fill_rect.width() >= 2.0 {
                                ui.painter().rect_filled(fill_rect, Rounding::same(3.0), pal.accent);
                            }

                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.checkbox(
                                    &mut self.reminder_sound,
                                    RichText::new(self.lang.ui_chk_sound())
                                        .size(11.5)
                                        .color(pal.text_secondary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if subtle_button(ui, pal, self.lang.ui_btn_test_sound()).clicked() {
                                        play_alert_sound(self.alert_sound);
                                    }
                                });
                            });

                            ui.add_space(3.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(self.alert_sound.label(self.lang))
                                        .size(11.0)
                                        .color(pal.accent),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(self.lang.ui_reminder_cycles(self.reminder_cycles))
                                            .size(11.0)
                                            .color(pal.text_muted),
                                    );
                                });
                            });
                        });
                    });
            });

        // ---- Top Action Bar (responsive, zero overlap) ----
        egui::TopBottomPanel::top("top_bar")
            .frame(
                Frame::none()
                    .fill(pal.sidebar)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .inner_margin(Margin::symmetric(16.0, 10.0)),
            )
            .show(ctx, |ui| {
                let avail_w = ui.available_width();
                let show_avg_pill = avail_w >= 650.0;
                let compact_buttons = avail_w < 560.0;

                let (badge_txt, badge_fg, badge_bg) = match self.cached_plan.mode {
                    PlanMode::Progression => (
                        self.lang.ui_badge_progression(
                            &self.lang.format_number(self.cached_plan.abs_xp_difference),
                        ),
                        pal.accent,
                        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 30),
                    ),
                    PlanMode::Regression => (
                        self.lang.ui_badge_regression(
                            &self.lang.format_number(self.cached_plan.abs_xp_difference),
                        ),
                        pal.red,
                        Color32::from_rgba_unmultiplied(pal.red.r(), pal.red.g(), pal.red.b(), 30),
                    ),
                    PlanMode::Reached => (
                        self.lang.ui_badge_reached().to_string(),
                        pal.green,
                        Color32::from_rgba_unmultiplied(pal.green.r(), pal.green.g(), pal.green.b(), 30),
                    ),
                };

                let save_label = if compact_buttons {
                    match self.lang {
                        Lang::Pt => "Salvar PNG",
                        Lang::En => "Save PNG",
                        Lang::Es => "Guardar PNG",
                    }
                } else {
                    self.lang.ui_btn_save()
                };
                let copy_label = if compact_buttons {
                    match self.lang {
                        Lang::Pt => "Copiar",
                        Lang::En => "Copy",
                        Lang::Es => "Copiar",
                    }
                } else {
                    self.lang.ui_btn_copy()
                };

                ui.horizontal(|ui| {
                    Frame::none()
                        .fill(badge_bg)
                        .rounding(Rounding::same(99.0))
                        .inner_margin(Margin::symmetric(11.0, 6.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new(badge_txt).size(12.0).strong().color(badge_fg));
                        });

                    if show_avg_pill {
                        ui.add_space(4.0);
                        let summary_txt = if let Some(daily) = &self.cached_plan.medium.daily_time_str {
                            self.lang.ui_summary_avg(daily)
                        } else {
                            self.lang.ui_summary_avg(&self.cached_plan.medium.total_time_str)
                        };
                        Frame::none()
                            .fill(pal.pill)
                            .rounding(Rounding::same(99.0))
                            .inner_margin(Margin::symmetric(10.0, 6.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(summary_txt).size(11.5).color(pal.text_secondary));
                            });
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let save_btn = egui::Button::new(
                            RichText::new(save_label)
                                .size(12.5)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(pal.accent)
                        .rounding(Rounding::same(10.0))
                        .min_size(Vec2::new(if compact_buttons { 98.0 } else { 164.0 }, 34.0));
                        if ui.add(save_btn).clicked() {
                            self.save_png_dialog();
                        }

                        ui.add_space(6.0);

                        let copy_btn = egui::Button::new(
                            RichText::new(copy_label)
                                .size(12.5)
                                .strong()
                                .color(pal.text_primary),
                        )
                        .fill(pal.input)
                        .stroke(Stroke::new(1.0_f32, pal.border_strong))
                        .rounding(Rounding::same(10.0))
                        .min_size(Vec2::new(if compact_buttons { 74.0 } else { 112.0 }, 34.0));
                        if ui.add(copy_btn).clicked() {
                            self.copy_image_to_clipboard();
                        }
                    });
                });
            });

        // ---- Central Live 16:9 Preview Stage ----
        egui::CentralPanel::default()
            .frame(Frame::none().fill(pal.studio).inner_margin(Margin::same(16.0)))
            .show(ctx, |ui| {
                // Flash reminder banner for 5 seconds when 60s timer triggers
                if let Some(until) = self.reminder_flash_until {
                    if Instant::now() < until {
                        Frame::none()
                            .fill(pal.accent)
                            .rounding(Rounding::same(12.0))
                            .inner_margin(Margin::symmetric(16.0, 9.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(self.lang.ui_reminder_alert(self.reminder_cycles))
                                            .size(13.0)
                                            .strong()
                                            .color(Color32::WHITE),
                                    );
                                });
                            });
                        ui.add_space(10.0);
                    } else {
                        self.reminder_flash_until = None;
                    }
                }

                Frame::none()
                    .fill(pal.preview_frame)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .rounding(Rounding::same(18.0))
                    .inner_margin(Margin::same(14.0))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            let avail = ui.available_size();
                            let footer_h = 24.0;
                            let img_avail_h = (avail.y - footer_h).max(100.0);
                            let aspect = CANVAS_W as f32 / CANVAS_H as f32;
                            let mut draw_w = avail.x;
                            let mut draw_h = draw_w / aspect;
                            if draw_h > img_avail_h {
                                draw_h = img_avail_h;
                                draw_w = draw_h * aspect;
                            }

                            ui.allocate_ui_with_layout(
                                Vec2::new(avail.x, img_avail_h),
                                Layout::centered_and_justified(egui::Direction::TopDown),
                                |ui| {
                                    if let Some(tex) = &self.preview_tex {
                                        ui.add(
                                            egui::Image::new((tex.id(), Vec2::new(draw_w, draw_h)))
                                                .rounding(Rounding::same(12.0)),
                                        );
                                    } else {
                                        ui.label(RichText::new("Font load error.").color(pal.red));
                                    }
                                },
                            );

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} • {}",
                                        self.lang.ui_preview_caption(),
                                        self.chart_layout.label(self.lang)
                                    ))
                                    .size(11.5)
                                    .color(pal.text_muted),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new("1920 × 1080 px • 16:9 PNG")
                                            .size(11.5)
                                            .color(pal.text_muted),
                                    );
                                });
                            });
                        });
                    });
            });

        // Visual overlay while dragging a file over the window
        if !ctx.input(|i| i.raw.hovered_files.is_empty()) {
            let screen = ctx.screen_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("drop_overlay"),
            ));
            painter.rect_filled(
                screen,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(8, 12, 24, 210),
            );
            painter.rect_stroke(
                screen.shrink(20.0),
                Rounding::same(18.0),
                Stroke::new(2.0_f32, pal.accent),
            );
            painter.text(
                screen.center(),
                egui::Align2::CENTER_CENTER,
                self.lang.ui_drop_overlay(),
                egui::FontId::proportional(22.0),
                Color32::WHITE,
            );
        }

        // ---- Floating Settings Modal (Gear Icon) ----
        if self.settings_open {
            let mut open = self.settings_open;
            let mut close_clicked = false;
            egui::Window::new(self.lang.ui_settings_title())
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .default_width(420.0)
                .max_width(420.0)
                .frame(
                    Frame::none()
                        .fill(pal.card)
                        .stroke(Stroke::new(1.5_f32, pal.border_strong))
                        .rounding(Rounding::same(18.0))
                        .inner_margin(Margin::same(18.0)),
                )
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(500.0)
                        .show(ui, |ui| {
                            // 1. Language
                            ui.label(
                                RichText::new(self.lang.ui_lbl_language())
                                    .size(12.0)
                                    .strong()
                                    .color(pal.text_secondary),
                            );
                            ui.add_space(5.0);
                            ui.columns(3, |cols| {
                                let labels = [
                                    (Lang::Pt, "Português"),
                                    (Lang::En, "English"),
                                    (Lang::Es, "Español"),
                                ];
                                for (idx, (option, name)) in labels.iter().enumerate() {
                                    let active = self.lang == *option;
                                    let btn = egui::Button::new(
                                        RichText::new(*name)
                                            .size(12.0)
                                            .strong()
                                            .color(if active {
                                                Color32::WHITE
                                            } else {
                                                pal.text_primary
                                            }),
                                    )
                                    .fill(if active { pal.accent } else { pal.input })
                                    .stroke(if active {
                                        Stroke::NONE
                                    } else {
                                        Stroke::new(1.0_f32, pal.border)
                                    })
                                    .rounding(Rounding::same(9.0))
                                    .min_size(Vec2::new(cols[idx].available_width(), 32.0));
                                    if cols[idx].add(btn).clicked() && !active {
                                        self.lang = *option;
                                        self.status_msg = self.lang.ui_ready_status().into();
                                        self.dirty = true;
                                    }
                                }
                            });

                            ui.add_space(14.0);

                            // 2. Chart Layout
                            ui.label(
                                RichText::new(self.lang.ui_lbl_chart_layout())
                                    .size(12.0)
                                    .strong()
                                    .color(pal.text_secondary),
                            );
                            ui.add_space(5.0);
                            ui.columns(3, |cols| {
                                for (idx, layout) in ChartLayout::ALL.iter().enumerate() {
                                    let active = self.chart_layout == *layout;
                                    let btn = egui::Button::new(
                                        RichText::new(layout.label(self.lang))
                                            .size(11.5)
                                            .strong()
                                            .color(if active {
                                                Color32::WHITE
                                            } else {
                                                pal.text_primary
                                            }),
                                    )
                                    .fill(if active { pal.accent } else { pal.input })
                                    .stroke(if active {
                                        Stroke::NONE
                                    } else {
                                        Stroke::new(1.0_f32, pal.border)
                                    })
                                    .rounding(Rounding::same(9.0))
                                    .min_size(Vec2::new(cols[idx].available_width(), 32.0));
                                    if cols[idx].add(btn).clicked() && !active {
                                        self.chart_layout = *layout;
                                        self.dirty = true;
                                    }
                                }
                            });

                            ui.add_space(14.0);

                            // 3. Themes (App + optional separate PNG)
                            ui.label(
                                RichText::new(self.lang.ui_lbl_app_theme())
                                    .size(12.0)
                                    .strong()
                                    .color(pal.text_secondary),
                            );
                            ui.add_space(5.0);
                            ui.columns(2, |cols| {
                                for (idx, theme) in AppTheme::ALL.iter().enumerate() {
                                    let col = idx % 2;
                                    let active = self.app_theme == *theme;
                                    if theme_swatch_button(
                                        &mut cols[col],
                                        pal,
                                        theme.label(self.lang),
                                        theme.swatch(),
                                        active,
                                    )
                                    .clicked()
                                        && !active
                                    {
                                        self.app_theme = *theme;
                                        apply_app_theme(ctx, self.app_theme);
                                        if !self.separate_png_theme {
                                            self.chart_theme = self.app_theme.matching_chart_theme();
                                            self.dirty = true;
                                        }
                                    }
                                    if idx < 4 {
                                        cols[col].add_space(5.0);
                                    }
                                }
                            });

                            ui.add_space(8.0);
                            if ui
                                .checkbox(
                                    &mut self.separate_png_theme,
                                    RichText::new(self.lang.ui_chk_separate_png_theme())
                                        .size(12.0)
                                        .color(pal.text_secondary),
                                )
                                .changed()
                            {
                                if !self.separate_png_theme {
                                    self.chart_theme = self.app_theme.matching_chart_theme();
                                }
                                self.dirty = true;
                            }

                            if self.separate_png_theme {
                                ui.add_space(5.0);
                                ui.columns(2, |cols| {
                                    for (idx, theme) in ChartTheme::ALL.iter().enumerate() {
                                        let col = idx % 2;
                                        let active = self.chart_theme == *theme;
                                        if theme_swatch_button(
                                            &mut cols[col],
                                            pal,
                                            theme.label(self.lang),
                                            theme.swatch(),
                                            active,
                                        )
                                        .clicked()
                                            && !active
                                        {
                                            self.chart_theme = *theme;
                                            self.dirty = true;
                                        }
                                        if idx < 4 {
                                            cols[col].add_space(5.0);
                                        }
                                    }
                                });
                            }

                            ui.add_space(14.0);

                            // 4. Alert Sound Selector + Test button
                            ui.label(
                                RichText::new(self.lang.ui_lbl_alert_sound())
                                    .size(12.0)
                                    .strong()
                                    .color(pal.text_secondary),
                            );
                            ui.add_space(5.0);
                            for snd in AlertSound::ALL {
                                let active = self.alert_sound == snd;
                                ui.horizontal(|ui| {
                                    let btn = egui::Button::new(
                                        RichText::new(snd.label(self.lang))
                                            .size(12.0)
                                            .strong()
                                            .color(if active {
                                                Color32::WHITE
                                            } else {
                                                pal.text_primary
                                            }),
                                    )
                                    .fill(if active { pal.accent } else { pal.input })
                                    .stroke(if active {
                                        Stroke::NONE
                                    } else {
                                        Stroke::new(1.0_f32, pal.border)
                                    })
                                    .rounding(Rounding::same(8.0))
                                    .min_size(Vec2::new(ui.available_width() - 68.0, 28.0));
                                    if ui.add(btn).clicked() {
                                        self.alert_sound = snd;
                                        play_alert_sound(snd);
                                    }
                                    if subtle_button(ui, pal, self.lang.ui_btn_test_sound()).clicked() {
                                        play_alert_sound(snd);
                                    }
                                });
                                ui.add_space(3.0);
                            }

                            ui.add_space(10.0);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let close_btn = egui::Button::new(
                                    RichText::new(self.lang.ui_btn_close())
                                        .size(12.5)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(pal.accent)
                                .rounding(Rounding::same(9.0))
                                .min_size(Vec2::new(90.0, 32.0));
                                if ui.add(close_btn).clicked() {
                                    close_clicked = true;
                                }
                            });
                        });
                });
            self.settings_open = open && !close_clicked;
        }
    }
}

/// Crisp vector-drawn gear icon button (never depends on Unicode symbol fonts).
fn gear_icon_button(ui: &mut egui::Ui, pal: AppPalette, active: bool) -> egui::Response {
    let size = Vec2::splat(30.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let bg = if active {
        pal.accent
    } else if response.hovered() {
        pal.input_hover
    } else {
        pal.input
    };
    let stroke = if active {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, pal.border_strong)
    };
    ui.painter().rect(rect, Rounding::same(8.0), bg, stroke);

    let c = rect.center();
    let fg = if active { Color32::WHITE } else { pal.text_primary };

    // Draw 8 crisp gear teeth
    for i in 0..8 {
        let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
        let p1 = egui::pos2(c.x + ang.cos() * 5.8, c.y + ang.sin() * 5.8);
        let p2 = egui::pos2(c.x + ang.cos() * 9.0, c.y + ang.sin() * 9.0);
        ui.painter().line_segment([p1, p2], Stroke::new(2.3_f32, fg));
    }
    // Outer ring + inner hub
    ui.painter().circle_stroke(c, 5.5, Stroke::new(2.0_f32, fg));
    ui.painter().circle_filled(c, 2.3, bg);

    response
}

fn step_card(
    ui: &mut egui::Ui,
    pal: AppPalette,
    step_num: &str,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    Frame::none()
        .fill(pal.card)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(Rounding::same(16.0))
        .inner_margin(Margin::same(13.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                ui.painter().circle_filled(
                    rect.center(),
                    9.0,
                    Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 38),
                );
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    step_num,
                    egui::FontId::proportional(10.5),
                    pal.accent,
                );
                ui.label(RichText::new(title).size(10.5).strong().color(pal.text_secondary));
            });
            ui.add_space(8.0);
            add_contents(ui);
        });
}

fn subtle_button(ui: &mut egui::Ui, pal: AppPalette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(11.0).color(pal.text_primary))
            .fill(pal.input)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .rounding(Rounding::same(8.0))
            .min_size(Vec2::new(0.0, 24.0)),
    )
}

fn theme_swatch_button(
    ui: &mut egui::Ui,
    pal: AppPalette,
    label: &str,
    swatch: Color32,
    active: bool,
) -> egui::Response {
    let desired = Vec2::new(ui.available_width(), 30.0);
    let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::click());
    let bg = if active {
        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 36)
    } else if response.hovered() {
        pal.input_hover
    } else {
        pal.input
    };
    let stroke = if active {
        Stroke::new(1.5_f32, pal.accent)
    } else {
        Stroke::new(1.0_f32, pal.border)
    };
    ui.painter().rect(rect, Rounding::same(9.0), bg, stroke);
    let dot_center = egui::pos2(rect.left() + 14.0, rect.center().y);
    ui.painter().circle_filled(dot_center, 5.0, swatch);
    ui.painter().text(
        egui::pos2(rect.left() + 26.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(11.5),
        if active { pal.text_primary } else { pal.text_secondary },
    );
    response
}

fn keycap_pill(ui: &mut egui::Ui, pal: AppPalette, text: &str) {
    Frame::none()
        .fill(pal.pill)
        .stroke(Stroke::new(1.0_f32, pal.border_strong))
        .rounding(Rounding::same(6.0))
        .inner_margin(Margin::symmetric(7.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.0).strong().color(pal.text_primary));
        });
}

fn extract_initials(name: &str) -> String {
    let parts: Vec<&str> = name.split_whitespace().filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        return "?".to_string();
    }
    if parts.len() == 1 {
        return parts[0].chars().take(2).collect::<String>().to_uppercase();
    }
    let a = parts[0].chars().next().unwrap_or('?');
    let b = parts[parts.len() - 1].chars().next().unwrap_or('?');
    format!("{a}{b}").to_uppercase()
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

fn install_native_ui_font(ctx: &egui::Context) {
    let candidates = [
        "Inter-Regular.ttf",
        "assets/Inter-Regular.ttf",
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
    ];
    for p in candidates {
        if Path::new(p).exists() {
            if let Ok(bytes) = std::fs::read(p) {
                let mut fonts = FontDefinitions::default();
                fonts
                    .font_data
                    .insert("native_sans".to_owned(), FontData::from_owned(bytes));
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, "native_sans".to_owned());
                ctx.set_fonts(fonts);
                return;
            }
        }
    }
}

fn apply_app_theme(ctx: &egui::Context, theme: AppTheme) {
    let pal = theme.palette();
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(10.0, 5.0);

    let mut visuals = if theme.is_light() {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.override_text_color = Some(pal.text_primary);
    visuals.window_fill = pal.sidebar;
    visuals.window_stroke = Stroke::new(1.0_f32, pal.border_strong);
    visuals.panel_fill = pal.studio;
    visuals.extreme_bg_color = pal.input;
    visuals.widgets.noninteractive.bg_fill = pal.card;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.inactive.bg_fill = pal.input;
    visuals.widgets.inactive.weak_bg_fill = pal.input;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.inactive.rounding = Rounding::same(9.0);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.border_strong);
    visuals.widgets.hovered.bg_fill = pal.input_hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.hovered.rounding = Rounding::same(9.0);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pal.border_strong);
    visuals.widgets.active.bg_fill = pal.accent;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.rounding = Rounding::same(9.0);
    visuals.selection.bg_fill = pal.accent;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

    style.visuals = visuals;
    ctx.set_style(style);
}
