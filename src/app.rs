//! Native Apple-dark egui desktop interface for CALCULADORA-XP/MEE6 by hansuke.

use std::borrow::Cow;
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::thread;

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
    pixmap_to_straight_rgba, render_infographic, FontPack, CANVAS_H, CANVAS_W,
};

const BG_STUDIO: Color32 = Color32::from_rgb(7, 7, 9);
const BG_SIDEBAR: Color32 = Color32::from_rgb(14, 14, 17);
const BG_CARD: Color32 = Color32::from_rgb(22, 22, 26);
const BG_INPUT: Color32 = Color32::from_rgb(30, 30, 36);
const BG_PILL: Color32 = Color32::from_rgb(34, 34, 40);

const TEXT_PRIMARY: Color32 = Color32::from_rgb(245, 245, 247);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(152, 152, 157);
const TEXT_MUTED: Color32 = Color32::from_rgb(108, 108, 114);

const APPLE_BLUE: Color32 = Color32::from_rgb(10, 132, 255);
const APPLE_RED: Color32 = Color32::from_rgb(255, 69, 58);
const APPLE_GREEN: Color32 = Color32::from_rgb(48, 209, 88);

pub struct Mee6PlannerApp {
    // Language
    lang: Lang,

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

    // Media & Rendering state
    logo_tex: Option<TextureHandle>,
    avatar: Option<RgbaImage>,
    avatar_tex: Option<TextureHandle>,
    fonts: Result<FontPack, String>,
    cached_plan: XPPlan,
    cached_pixmap: Option<Pixmap>,
    preview_tex: Option<TextureHandle>,
    dirty: bool,

    // Async OCR
    ocr_rx: Option<Receiver<RankOcrResult>>,
    ocr_busy: bool,

    // Status bar feedback
    status_msg: String,
}

impl Mee6PlannerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_native_ui_font(&cc.egui_ctx);
        apply_apple_dark_theme(&cc.egui_ctx);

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
            cached_pixmap: None,
            preview_tex: None,
            dirty: true,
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

        if let Ok(fonts) = &self.fonts {
            let pm = render_infographic(&self.cached_plan, self.avatar.as_ref(), fonts, self.lang);
            let rgba = pixmap_to_straight_rgba(&pm);
            let color_img =
                ColorImage::from_rgba_unmultiplied([CANVAS_W as usize, CANVAS_H as usize], &rgba);
            self.preview_tex =
                Some(ctx.load_texture("infographic_preview", color_img, TextureOptions::LINEAR));
            self.cached_pixmap = Some(pm);
        }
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
            self.status_msg = "Aguarde a leitura OCR atual terminar...".into();
            return;
        }
        self.ocr_busy = true;
        self.status_msg = format!("Analisando '{source_label}' via Windows OCR...");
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
                    self.start_ocr(rgba, "área de transferência");
                    return;
                } else {
                    self.status_msg = "Imagem da área de transferência em formato inválido.".into();
                    return;
                }
            }

            // Fallback: user copied an image file path as text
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
        // Pure egui event detection (no Win32 keyboard hooks/polling):
        // egui-winit 0.29 consumes Ctrl+V key-down when clipboard holds an image,
        // so we trigger cleanly on Key::V release while Ctrl/Cmd is held (or Key::V press if forwarded).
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
            .set_title("Importar Print do /rank do MEE6")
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
                    self.status_msg = format!("Erro ao abrir imagem: {e}");
                }
            }
        }
    }

    fn pick_avatar_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Escolher Foto de Perfil (Avatar)")
            .add_filter("Imagens", &["png", "jpg", "jpeg", "webp", "bmp"])
            .pick_file()
        {
            match image::open(&path) {
                Ok(dyn_img) => {
                    let circ = make_circular_avatar(&dyn_img.to_rgba8(), 256);
                    self.set_avatar(ctx, Some(circ));
                    self.status_msg = "Avatar atualizado.".into();
                }
                Err(e) => {
                    self.status_msg = format!("Erro ao carregar avatar: {e}");
                }
            }
        }
    }

    fn save_png_dialog(&mut self) {
        let Some(pm) = &self.cached_pixmap else {
            self.status_msg = "Nenhum infográfico renderizado para salvar.".into();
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
            .set_title("Salvar Infográfico PNG (1920x1080)")
            .set_file_name(&default_name)
            .add_filter("PNG Image", &["png"])
            .save_file()
        {
            match pm.encode_png() {
                Ok(bytes) => match std::fs::write(&path, bytes) {
                    Ok(_) => {
                        self.status_msg = format!("PNG 1920x1080 salvo em: {}", path.display());
                    }
                    Err(e) => {
                        self.status_msg = format!("Erro ao gravar arquivo: {e}");
                    }
                },
                Err(e) => {
                    self.status_msg = format!("Erro ao codificar PNG: {e}");
                }
            }
        }
    }

    fn copy_image_to_clipboard(&mut self) {
        let Some(pm) = &self.cached_pixmap else {
            self.status_msg = "Nenhum infográfico renderizado para copiar.".into();
            return;
        };
        let rgba = pixmap_to_straight_rgba(pm);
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

        // Handle Ctrl+V reliably (even if a text box has focus, if clipboard holds an image)
        if self.detect_ctrl_v(ctx) {
            let text_focused = ctx.wants_keyboard_input();
            self.handle_paste_image(text_focused);
        }

        // Handle Drag & Drop image files (supports both local file path and raw bytes)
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
                        self.status_msg = format!("Não foi possível abrir o arquivo arrastado: {e}");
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
                        self.status_msg = format!("Imagem arrastada inválida: {e}");
                    }
                }
            }
        }

        self.rebuild_if_dirty(ctx);

        let accent = match self.cached_plan.mode {
            PlanMode::Progression => APPLE_BLUE,
            PlanMode::Regression => APPLE_RED,
            PlanMode::Reached => APPLE_GREEN,
        };

        // ---- Bottom Status Bar ----
        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                Frame::none()
                    .fill(Color32::from_rgb(11, 11, 13))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 14)))
                    .inner_margin(Margin::symmetric(18.0, 7.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 3.5, accent);
                    ui.add_space(4.0);
                    ui.label(RichText::new(&self.status_msg).size(12.0).color(TEXT_SECONDARY));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("CALCULADORA-XP/MEE6 by hansuke")
                                .size(11.5)
                                .color(TEXT_MUTED),
                        );
                    });
                });
            });

        // ---- Left Sidebar ----
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(326.0)
            .frame(
                Frame::none()
                    .fill(BG_SIDEBAR)
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 18)))
                    .inner_margin(Margin::same(14.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Brand Header + Compact Language Switcher
                        ui.horizontal(|ui| {
                            if let Some(logo) = &self.logo_tex {
                                ui.image((logo.id(), Vec2::splat(38.0)));
                            } else {
                                Frame::none()
                                    .fill(accent)
                                    .rounding(Rounding::same(11.0))
                                    .inner_margin(Margin::symmetric(10.0, 8.0))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new("XP")
                                                .size(15.0)
                                                .strong()
                                                .color(Color32::WHITE),
                                        );
                                    });
                            }
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("CALCULADORA-XP/MEE6")
                                        .size(14.5)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("by hansuke")
                                            .size(11.5)
                                            .strong()
                                            .color(accent),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        // Segmented Language Selector: PT | EN | ES
                                        Frame::none()
                                            .fill(BG_INPUT)
                                            .stroke(Stroke::new(
                                                1.0_f32,
                                                Color32::from_rgba_unmultiplied(255, 255, 255, 22),
                                            ))
                                            .rounding(Rounding::same(8.0))
                                            .inner_margin(Margin::same(2.0))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 2.0;
                                                    for option in Lang::ALL.iter().rev() {
                                                        let active = self.lang == *option;
                                                        let btn = egui::Button::new(
                                                            RichText::new(option.code())
                                                                .size(10.5)
                                                                .strong()
                                                                .color(if active {
                                                                    Color32::WHITE
                                                                } else {
                                                                    TEXT_SECONDARY
                                                                }),
                                                        )
                                                        .fill(if active {
                                                            APPLE_BLUE
                                                        } else {
                                                            Color32::TRANSPARENT
                                                        })
                                                        .stroke(Stroke::NONE)
                                                        .rounding(Rounding::same(6.0))
                                                        .min_size(Vec2::new(26.0, 22.0));
                                                        if ui.add(btn).clicked() && !active {
                                                            self.lang = *option;
                                                            self.status_msg =
                                                                self.lang.ui_ready_status().into();
                                                            self.dirty = true;
                                                        }
                                                    }
                                                });
                                            });
                                    });
                                });
                            });
                        });

                        ui.add_space(16.0);

                        // 1. Import Print Card
                        section_card(ui, self.lang.ui_sec_import(), |ui| {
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
                                        .color(TEXT_PRIMARY),
                                )
                                .fill(BG_INPUT)
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 36),
                                ))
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
                                .fill(Color32::from_rgba_unmultiplied(10, 132, 255, 42))
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    Color32::from_rgba_unmultiplied(10, 132, 255, 110),
                                ))
                                .rounding(Rounding::same(10.0))
                                .min_size(Vec2::new(cols[1].available_width(), 38.0));

                                if cols[1].add_enabled(!self.ocr_busy, btn_paste).clicked() {
                                    self.handle_paste_image(false);
                                }
                            });

                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                keycap_pill(ui, "Ctrl + V");
                                ui.label(
                                    RichText::new(self.lang.ui_hint_drag())
                                        .size(11.5)
                                        .color(TEXT_MUTED),
                                );
                            });
                        });

                        ui.add_space(12.0);

                        // 2. Profile Card
                        section_card(ui, self.lang.ui_sec_profile(), |ui| {
                            ui.horizontal(|ui| {
                                if let Some(tex) = &self.avatar_tex {
                                    ui.image((tex.id(), Vec2::splat(54.0)));
                                } else {
                                    let (rect, _) =
                                        ui.allocate_exact_size(Vec2::splat(54.0), egui::Sense::hover());
                                    ui.painter().circle_filled(rect.center(), 27.0, BG_INPUT);
                                    ui.painter().circle_stroke(
                                        rect.center(),
                                        27.0,
                                        Stroke::new(
                                            1.0_f32,
                                            Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                                        ),
                                    );
                                    let initials = extract_initials(&self.username);
                                    ui.painter().text(
                                        rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        initials,
                                        egui::FontId::proportional(17.0),
                                        TEXT_PRIMARY,
                                    );
                                }
                                ui.add_space(6.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(self.lang.ui_avatar_opt())
                                            .size(12.0)
                                            .color(TEXT_SECONDARY),
                                    );
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        if subtle_button(ui, self.lang.ui_btn_change()).clicked() {
                                            self.pick_avatar_dialog(ctx);
                                        }
                                        if subtle_button(ui, self.lang.ui_btn_remove()).clicked() {
                                            self.set_avatar(ctx, None);
                                            self.status_msg = self.lang.ui_ready_status().into();
                                        }
                                    });
                                });
                            });

                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(self.lang.ui_lbl_username())
                                    .size(12.0)
                                    .color(TEXT_SECONDARY),
                            );
                            ui.add_space(3.0);
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut self.username)
                                        .desired_width(ui.available_width())
                                        .margin(Margin::symmetric(10.0, 8.0))
                                        .hint_text("Ex: hansuke"),
                                )
                                .changed()
                            {
                                self.dirty = true;
                            }
                        });

                        ui.add_space(12.0);

                        // 3. Levels & XP Card
                        section_card(ui, self.lang.ui_sec_levels(), |ui| {
                            ui.columns(2, |cols| {
                                Frame::none()
                                    .fill(BG_INPUT)
                                    .rounding(Rounding::same(10.0))
                                    .inner_margin(Margin::symmetric(10.0, 8.0))
                                    .show(&mut cols[0], |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(self.lang.ui_lbl_current_lvl())
                                                .size(11.0)
                                                .color(TEXT_SECONDARY),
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
                                    .fill(BG_INPUT)
                                    .rounding(Rounding::same(10.0))
                                    .inner_margin(Margin::symmetric(10.0, 8.0))
                                    .show(&mut cols[1], |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(self.lang.ui_lbl_target_lvl())
                                                .size(11.0)
                                                .color(TEXT_SECONDARY),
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

                            ui.add_space(10.0);
                            let max_xp = xp_for_level(self.current_level);
                            let lvl_pct = if max_xp > 0 {
                                (self.current_level_xp as f32 / max_xp as f32).clamp(0.0, 1.0)
                            } else {
                                0.0
                            };

                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(self.lang.ui_lbl_current_xp())
                                        .size(12.0)
                                        .color(TEXT_SECONDARY),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{:.1}%", lvl_pct * 100.0))
                                            .size(11.5)
                                            .strong()
                                            .color(accent),
                                    );
                                });
                            });
                            ui.add_space(3.0);
                            if ui
                                .add_sized(
                                    Vec2::new(ui.available_width(), 30.0),
                                    egui::DragValue::new(&mut self.current_level_xp)
                                        .range(0..=max_xp)
                                        .speed(50.0)
                                        .suffix(" XP"),
                                )
                                .changed()
                            {
                                self.dirty = true;
                            }

                            // Mini live level progress bar
                            ui.add_space(6.0);
                            let (bar_rect, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 6.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                bar_rect,
                                Rounding::same(3.0),
                                Color32::from_rgb(38, 38, 44),
                            );
                            let mut fill_rect = bar_rect;
                            fill_rect.set_width((bar_rect.width() * lvl_pct).max(0.0));
                            if fill_rect.width() >= 2.0 {
                                ui.painter().rect_filled(fill_rect, Rounding::same(3.0), accent);
                            }

                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(self.lang.ui_max_level_xp(
                                    self.current_level,
                                    &self.lang.format_number(max_xp),
                                ))
                                .size(11.0)
                                .color(TEXT_MUTED),
                            );
                        });

                        ui.add_space(12.0);

                        // 4. Deadline Card
                        section_card(ui, self.lang.ui_sec_deadline(), |ui| {
                            if ui
                                .checkbox(
                                    &mut self.has_deadline,
                                    RichText::new(self.lang.ui_chk_deadline())
                                        .size(13.0)
                                        .color(TEXT_PRIMARY),
                                )
                                .changed()
                            {
                                self.dirty = true;
                            }

                            if self.has_deadline {
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new(self.lang.ui_lbl_date())
                                        .size(11.5)
                                        .color(TEXT_SECONDARY),
                                );
                                ui.add_space(3.0);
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

                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(self.lang.ui_lbl_time())
                                        .size(11.5)
                                        .color(TEXT_SECONDARY),
                                );
                                ui.add_space(3.0);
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
                                    ui.label(RichText::new(":").color(TEXT_MUTED));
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

                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    for (lbl, days) in [("+3d", 3), ("+7d", 7), ("+15d", 15), ("+30d", 30)] {
                                        if subtle_button(ui, lbl).clicked() {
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
                    });
            });

        // ---- Top Action Bar (responsive, zero overlap on compact windows) ----
        egui::TopBottomPanel::top("top_bar")
            .frame(
                Frame::none()
                    .fill(BG_SIDEBAR)
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 18)))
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
                        APPLE_BLUE,
                        Color32::from_rgba_unmultiplied(10, 132, 255, 32),
                    ),
                    PlanMode::Regression => (
                        self.lang.ui_badge_regression(
                            &self.lang.format_number(self.cached_plan.abs_xp_difference),
                        ),
                        APPLE_RED,
                        Color32::from_rgba_unmultiplied(255, 69, 58, 32),
                    ),
                    PlanMode::Reached => (
                        self.lang.ui_badge_reached().to_string(),
                        APPLE_GREEN,
                        Color32::from_rgba_unmultiplied(48, 209, 88, 32),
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
                            .fill(BG_PILL)
                            .rounding(Rounding::same(99.0))
                            .inner_margin(Margin::symmetric(10.0, 6.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(summary_txt).size(11.5).color(TEXT_SECONDARY));
                            });
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let save_btn = egui::Button::new(
                            RichText::new(save_label)
                                .size(12.5)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(APPLE_BLUE)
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
                                .color(TEXT_PRIMARY),
                        )
                        .fill(BG_INPUT)
                        .stroke(Stroke::new(
                            1.0_f32,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                        ))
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
            .frame(Frame::none().fill(BG_STUDIO).inner_margin(Margin::same(16.0)))
            .show(ctx, |ui| {
                Frame::none()
                    .fill(Color32::from_rgb(13, 13, 16))
                    .stroke(Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                    ))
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
                                        ui.label(
                                            RichText::new("Não foi possível carregar as fontes do sistema.")
                                                .color(APPLE_RED),
                                        );
                                    }
                                },
                            );

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(self.lang.ui_preview_caption())
                                        .size(11.5)
                                        .color(TEXT_MUTED),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new("1920 × 1080 px • 16:9 PNG")
                                            .size(11.5)
                                            .color(TEXT_MUTED),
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
                Stroke::new(2.0_f32, APPLE_BLUE),
            );
            painter.text(
                screen.center(),
                egui::Align2::CENTER_CENTER,
                self.lang.ui_drop_overlay(),
                egui::FontId::proportional(22.0),
                Color32::WHITE,
            );
        }
    }
}

fn section_card(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
        ))
        .rounding(Rounding::same(16.0))
        .inner_margin(Margin::same(15.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(10.5).strong().color(TEXT_SECONDARY));
            ui.add_space(9.0);
            add_contents(ui);
        });
}

fn subtle_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(11.5).color(TEXT_PRIMARY))
            .fill(BG_INPUT)
            .stroke(Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(255, 255, 255, 22),
            ))
            .rounding(Rounding::same(8.0))
            .min_size(Vec2::new(0.0, 26.0)),
    )
}

fn keycap_pill(ui: &mut egui::Ui, text: &str) {
    Frame::none()
        .fill(BG_PILL)
        .stroke(Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(255, 255, 255, 26),
        ))
        .rounding(Rounding::same(6.0))
        .inner_margin(Margin::symmetric(7.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).strong().color(TEXT_PRIMARY));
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

fn apply_apple_dark_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(10.0, 5.0);

    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_SIDEBAR;
    visuals.panel_fill = BG_STUDIO;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.inactive.bg_fill = BG_INPUT;
    visuals.widgets.inactive.weak_bg_fill = BG_INPUT;
    visuals.widgets.inactive.rounding = Rounding::same(9.0);
    visuals.widgets.inactive.bg_stroke =
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 20));
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 42, 50);
    visuals.widgets.hovered.rounding = Rounding::same(9.0);
    visuals.widgets.hovered.bg_stroke =
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 42));
    visuals.widgets.active.bg_fill = APPLE_BLUE;
    visuals.widgets.active.rounding = Rounding::same(9.0);
    visuals.selection.bg_fill = APPLE_BLUE;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

    style.visuals = visuals;
    ctx.set_style(style);
}
