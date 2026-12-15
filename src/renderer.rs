//! Pure-Rust 1920x1080 Apple Bento Grid PNG renderer using tiny-skia + ab_glyph.

use std::path::Path;

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use image::{imageops::FilterType, RgbaImage};
use tiny_skia::{
    Color, FillRule, IntSize, Paint, PathBuilder, Pixmap, PixmapPaint, PremultipliedColorU8,
    Stroke, Transform,
};

use crate::i18n::Lang;
use crate::math::{PlanMode, ScenarioResult, XPPlan};
use crate::theme::{ChartPalette, ChartTheme};

pub const CANVAS_W: u32 = 1920;
pub const CANVAS_H: u32 = 1080;

pub struct FontPack {
    pub regular: FontVec,
    pub semibold: FontVec,
    pub bold: FontVec,
}

impl FontPack {
    /// Load crisp sans-serif fonts (local Inter first, then Windows Segoe UI / Arial).
    pub fn load() -> Result<Self, String> {
        let regular_bytes = load_first_font_bytes(&[
            "Inter-Regular.ttf",
            "assets/Inter-Regular.ttf",
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\arial.ttf",
        ])?;
        let semibold_bytes = load_first_font_bytes(&[
            "Inter-SemiBold.ttf",
            "assets/Inter-SemiBold.ttf",
            r"C:\Windows\Fonts\seguisb.ttf",
            r"C:\Windows\Fonts\segoeuib.ttf",
            r"C:\Windows\Fonts\arialbd.ttf",
        ])
        .unwrap_or_else(|_| regular_bytes.clone());
        let bold_bytes = load_first_font_bytes(&[
            "Inter-Bold.ttf",
            "assets/Inter-Bold.ttf",
            r"C:\Windows\Fonts\segoeuib.ttf",
            r"C:\Windows\Fonts\arialbd.ttf",
        ])
        .unwrap_or_else(|_| semibold_bytes.clone());

        let regular = FontVec::try_from_vec(regular_bytes)
            .map_err(|_| "Falha ao carregar fonte regular.".to_string())?;
        let semibold = FontVec::try_from_vec(semibold_bytes)
            .map_err(|_| "Falha ao carregar fonte semibold.".to_string())?;
        let bold = FontVec::try_from_vec(bold_bytes)
            .map_err(|_| "Falha ao carregar fonte bold.".to_string())?;

        Ok(Self {
            regular,
            semibold,
            bold,
        })
    }
}

fn load_first_font_bytes(candidates: &[&str]) -> Result<Vec<u8>, String> {
    for path_str in candidates {
        let p = Path::new(path_str);
        if p.exists() {
            if let Ok(bytes) = std::fs::read(p) {
                if FontVec::try_from_vec(bytes.clone()).is_ok() {
                    return Ok(bytes);
                }
            }
        }
    }
    Err("Nenhuma fonte TrueType encontrada (verifique C:\\Windows\\Fonts\\segoeui.ttf).".into())
}

#[derive(Clone, Copy)]
struct RgbaColor(u8, u8, u8, u8);

impl RgbaColor {
    fn from_tuple(t: (u8, u8, u8, u8)) -> Self {
        Self(t.0, t.1, t.2, t.3)
    }

    fn to_skia(self) -> Color {
        Color::from_rgba8(self.0, self.1, self.2, self.3)
    }
}

/// Render the full 1920x1080 Apple Bento Grid infographic into a `tiny_skia::Pixmap`.
pub fn render_infographic(
    plan: &XPPlan,
    avatar: Option<&RgbaImage>,
    fonts: &FontPack,
    lang: Lang,
    theme: ChartTheme,
) -> Pixmap {
    let pal: ChartPalette = theme.palette();
    let bg_color = RgbaColor::from_tuple(pal.bg);
    let card_bg = RgbaColor::from_tuple(pal.card);
    let tile_bg = RgbaColor::from_tuple(pal.tile);
    let tile_today_bg = RgbaColor::from_tuple(pal.tile_today);
    let track_bg = RgbaColor::from_tuple(pal.track);
    let avatar_bg = RgbaColor::from_tuple(pal.avatar_bg);
    let hairline = RgbaColor::from_tuple(pal.hairline);
    let hairline_strong = RgbaColor::from_tuple(pal.hairline_strong);
    let white = RgbaColor::from_tuple(pal.text_primary);
    let text_soft = RgbaColor::from_tuple(pal.text_soft);
    let silver = RgbaColor::from_tuple(pal.text_secondary);
    let muted = RgbaColor::from_tuple(pal.text_muted);
    let apple_blue = RgbaColor::from_tuple(pal.blue);
    let apple_red = RgbaColor::from_tuple(pal.red);
    let apple_green = RgbaColor::from_tuple(pal.green);
    let apple_orange = RgbaColor::from_tuple(pal.orange);

    let mut pm = Pixmap::new(CANVAS_W, CANVAS_H).expect("1920x1080 pixmap allocation");
    pm.fill(bg_color.to_skia());

    let is_regression = plan.mode == PlanMode::Regression;
    let is_reached = plan.mode == PlanMode::Reached;
    let accent = if is_regression {
        apple_red
    } else if is_reached {
        apple_green
    } else {
        apple_blue
    };

    // ---- 1. Header (y = 50..176) ----
    let (eyebrow, title, diff_label, diff_val, verb_msgs) = if is_regression {
        (
            lang.eyebrow_regression(),
            lang.title_regression(plan.target_level),
            lang.diff_label_regression(),
            format!("-{} XP", lang.format_number(plan.abs_xp_difference)),
            lang.verb_msgs_regression(),
        )
    } else if is_reached {
        (
            lang.eyebrow_reached(),
            lang.title_reached(plan.target_level),
            lang.diff_label_reached(),
            "0 XP".to_string(),
            lang.verb_msgs_progression(),
        )
    } else {
        (
            lang.eyebrow_progression(),
            lang.title_progression(plan.target_level),
            lang.diff_label_progression(),
            format!("+{} XP", lang.format_number(plan.abs_xp_difference)),
            lang.verb_msgs_progression(),
        )
    };

    draw_text(&mut pm, &fonts.bold, 15.0, 68.0, 68.0, eyebrow, accent, 1.4);
    draw_text(&mut pm, &fonts.bold, 54.0, 66.0, 128.0, &title, white, -0.8);
    draw_text(
        &mut pm,
        &fonts.regular,
        20.0,
        68.0,
        162.0,
        &plan.subtitle_text,
        silver,
        0.0,
    );

    // Subtle right header pill with mini logo
    let badge_text = "CALCULADORA-XP/MEE6 by hansuke";
    let logo_sz: u32 = 24;
    let text_w = measure_text(&fonts.semibold, 13.5, badge_text, 0.0);
    let badge_w = 14.0 + logo_sz as f32 + 10.0 + text_w + 18.0;
    let badge_h = 40.0;
    let badge_x = 1856.0 - badge_w;
    let badge_y = 124.0;
    fill_rounded_rect(&mut pm, badge_x, badge_y, badge_w, badge_h, 20.0, card_bg);
    stroke_rounded_rect(&mut pm, badge_x, badge_y, badge_w, badge_h, 20.0, hairline, 1.0);
    draw_embedded_logo(&mut pm, badge_x + 12.0, badge_y + 8.0, logo_sz);
    draw_text(
        &mut pm,
        &fonts.semibold,
        13.5,
        badge_x + 12.0 + logo_sz as f32 + 10.0,
        badge_y + 25.0,
        badge_text,
        silver,
        0.0,
    );

    // ---- 2. Top Bento Row (Profile + Hero) ----
    let top_y = 196.0;
    let top_h = if plan.has_deadline { 340.0 } else { 596.0 };
    let left_x = 64.0;
    let left_w = 956.0;
    let right_x = left_x + left_w + 24.0;
    let right_w = 1856.0 - right_x;

    draw_bento_card(&mut pm, left_x, top_y, left_w, top_h, card_bg, hairline);
    draw_bento_card(&mut pm, right_x, top_y, right_w, top_h, card_bg, hairline);

    // -- Profile Card Content --
    let avatar_size: u32 = if plan.has_deadline { 88 } else { 108 };
    let av_x = left_x + 36.0;
    let av_y = top_y + 34.0;
    draw_avatar(
        &mut pm,
        avatar,
        &plan.username,
        av_x,
        av_y,
        avatar_size,
        fonts,
        avatar_bg,
        hairline_strong,
        white,
    );

    let id_x = av_x + avatar_size as f32 + 24.0;
    let id_max_w = (left_x + left_w - 36.0) - id_x;
    let display_name = truncate_text(&fonts.bold, 36.0, &plan.username, id_max_w);
    draw_text(
        &mut pm,
        &fonts.bold,
        36.0,
        id_x,
        av_y + 36.0,
        &display_name,
        white,
        -0.5,
    );

    let flow_y = av_y + 68.0;
    let lvl_a = format!("{} {}", lang.level_word(), plan.current_level);
    let lvl_b = format!("{} {}", lang.level_word(), plan.target_level);
    let w_a = draw_text(&mut pm, &fonts.semibold, 21.0, id_x, flow_y, &lvl_a, white, 0.0);
    let w_arr = draw_text(
        &mut pm,
        &fonts.bold,
        21.0,
        id_x + w_a + 12.0,
        flow_y,
        "→",
        accent,
        0.0,
    );
    draw_text(
        &mut pm,
        &fonts.semibold,
        21.0,
        id_x + w_a + 12.0 + w_arr + 12.0,
        flow_y,
        &lvl_b,
        white,
        0.0,
    );

    let lvl_sub = lang.xp_in_level(
        &lang.format_number(plan.current_level_xp),
        &lang.format_number(plan.current_level_max_xp),
        plan.current_level,
    );
    draw_text(
        &mut pm,
        &fonts.regular,
        15.0,
        id_x,
        flow_y + 26.0,
        &lvl_sub,
        muted,
        0.0,
    );

    // Progress Bar Section (anchored to bottom of Profile Card)
    let prog_bottom = top_y + top_h - 34.0;
    let bar_x = left_x + 36.0;
    let bar_w = left_w - 72.0;
    let bar_y = prog_bottom - 42.0;

    let lbl_w = draw_text(
        &mut pm,
        &fonts.regular,
        16.0,
        bar_x,
        bar_y - 16.0,
        diff_label,
        silver,
        0.0,
    );
    draw_text(
        &mut pm,
        &fonts.bold,
        28.0,
        bar_x + lbl_w + 12.0,
        bar_y - 15.0,
        &diff_val,
        white,
        -0.3,
    );
    let pct_text = format!("{:.1}%", plan.progress_percent);
    draw_text_right(
        &mut pm,
        &fonts.semibold,
        18.0,
        bar_x + bar_w,
        bar_y - 16.0,
        &pct_text,
        accent,
    );

    // Track + Fill
    fill_rounded_rect(&mut pm, bar_x, bar_y, bar_w, 11.0, 5.5, track_bg);
    let fill_w = (bar_w * (plan.progress_ratio as f32)).clamp(0.0, bar_w);
    if fill_w >= 4.0 {
        fill_rounded_rect(&mut pm, bar_x, bar_y, fill_w, 11.0, 5.5, accent);
    }

    draw_text(
        &mut pm,
        &fonts.regular,
        15.0,
        bar_x,
        prog_bottom,
        lang.current_target_xp(),
        silver,
        0.0,
    );
    let xp_ratio = format!(
        "{} / {} XP",
        lang.format_number(plan.current_total_xp),
        lang.format_number(plan.target_total_xp)
    );
    draw_text_right(
        &mut pm,
        &fonts.semibold,
        15.0,
        bar_x + bar_w,
        prog_bottom,
        &xp_ratio,
        text_soft,
    );

    // -- Hero Card Content --
    let hx = right_x + 36.0;
    let (hero_eyebrow, hero_value, hero_sub) = if plan.has_deadline {
        let daily_str = plan
            .medium
            .daily_time_str
            .clone()
            .unwrap_or_else(|| plan.medium.total_time_str.clone());
        let d_msgs = plan.medium.daily_messages.unwrap_or(0.0).round() as u64;
        (
            lang.hero_daily_eyebrow(),
            daily_str,
            format!(
                "{} {} • {} {}",
                lang.format_number(plan.medium.total_messages),
                verb_msgs,
                lang.format_number(d_msgs),
                lang.per_day_compact()
            ),
        )
    } else {
        (
            lang.hero_total_eyebrow(),
            plan.medium.total_time_str.clone(),
            format!(
                "{} {}",
                lang.format_number(plan.medium.total_messages),
                verb_msgs
            ),
        )
    };

    draw_text(
        &mut pm,
        &fonts.bold,
        13.5,
        hx,
        top_y + 44.0,
        hero_eyebrow,
        silver,
        1.2,
    );

    let hero_font_size = if plan.has_deadline { 82.0 } else { 100.0 };
    let hero_mid_y = top_y + top_h * 0.50;
    draw_text(
        &mut pm,
        &fonts.bold,
        hero_font_size,
        hx,
        hero_mid_y + 8.0,
        &hero_value,
        white,
        -2.2,
    );
    draw_text(
        &mut pm,
        &fonts.semibold,
        21.0,
        hx,
        hero_mid_y + 48.0,
        &hero_sub,
        text_soft,
        0.0,
    );

    let foot_line_y = top_y + top_h - 62.0;
    draw_line(
        &mut pm,
        hx,
        foot_line_y,
        right_x + right_w - 36.0,
        foot_line_y,
        hairline,
        1.0,
    );
    draw_text(
        &mut pm,
        &fonts.regular,
        15.0,
        hx,
        top_y + top_h - 32.0,
        lang.hero_footnote(),
        silver,
        0.0,
    );

    // ---- 3. Daily Schedule Card (only when deadline is set) ----
    if plan.has_deadline && !plan.daily_schedule.is_empty() {
        let sched_y = 560.0;
        let sched_h = 232.0;
        let sched_x = 64.0;
        let sched_w = 1792.0;
        draw_bento_card(&mut pm, sched_x, sched_y, sched_w, sched_h, card_bg, hairline);

        draw_text(
            &mut pm,
            &fonts.bold,
            13.5,
            sched_x + 36.0,
            sched_y + 38.0,
            lang.schedule_header(),
            silver,
            1.2,
        );
        let rem_label = lang.days_remaining_label(plan.days_remaining);
        draw_text_right(
            &mut pm,
            &fonts.semibold,
            14.5,
            sched_x + sched_w - 36.0,
            sched_y + 38.0,
            &rem_label,
            silver,
        );

        let total_tiles = plan.daily_schedule.len() + usize::from(plan.overflow_days > 0);
        let cols = total_tiles.min(7).max(1);
        let rows = total_tiles.div_ceil(cols);
        let grid_x = sched_x + 36.0;
        let grid_y = sched_y + 58.0;
        let grid_w = sched_w - 72.0;
        let grid_h = sched_h - 82.0;
        let gap = 12.0;
        let tile_w = (grid_w - gap * (cols as f32 - 1.0)) / cols as f32;
        let tile_h = (grid_h - gap * (rows as f32 - 1.0)) / rows as f32;

        for (i, item) in plan.daily_schedule.iter().enumerate() {
            let col = i % cols;
            let row = i / cols;
            let tx = grid_x + col as f32 * (tile_w + gap);
            let ty = grid_y + row as f32 * (tile_h + gap);

            let bg = if item.is_today { tile_today_bg } else { tile_bg };
            let border = if item.is_today {
                hairline_strong
            } else {
                hairline
            };
            fill_rounded_rect(&mut pm, tx, ty, tile_w, tile_h, 13.0, bg);
            stroke_rounded_rect(&mut pm, tx, ty, tile_w, tile_h, 13.0, border, 1.0);

            let pad_x = 16.0;
            let top_text_y = ty + (if rows == 1 { 34.0 } else { 25.0 });
            let dw = draw_text(
                &mut pm,
                &fonts.bold,
                if rows == 1 { 18.0 } else { 15.0 },
                tx + pad_x,
                top_text_y,
                &item.day_number,
                white,
                0.0,
            );
            draw_text(
                &mut pm,
                &fonts.semibold,
                if rows == 1 { 13.0 } else { 11.5 },
                tx + pad_x + dw + 7.0,
                top_text_y,
                item.weekday_abbr,
                silver,
                0.5,
            );
            // Small accent indicator dot
            fill_circle(&mut pm, tx + tile_w - 18.0, top_text_y - 5.0, 4.0, accent);

            let hrs_y = ty + tile_h - (if rows == 1 { 46.0 } else { 26.0 });
            draw_text(
                &mut pm,
                &fonts.semibold,
                if rows == 1 { 24.0 } else { 18.0 },
                tx + pad_x,
                hrs_y,
                &item.hours_str,
                white,
                -0.3,
            );
            if rows == 1 {
                let msgs_str = format!("{} msgs", lang.format_number(item.messages));
                draw_text(
                    &mut pm,
                    &fonts.regular,
                    14.0,
                    tx + pad_x,
                    ty + tile_h - 18.0,
                    &msgs_str,
                    silver,
                    0.0,
                );
            }
        }

        if plan.overflow_days > 0 {
            let i = plan.daily_schedule.len();
            let col = i % cols;
            let row = i / cols;
            let tx = grid_x + col as f32 * (tile_w + gap);
            let ty = grid_y + row as f32 * (tile_h + gap);

            fill_rounded_rect(&mut pm, tx, ty, tile_w, tile_h, 13.0, tile_bg);
            stroke_rounded_rect(&mut pm, tx, ty, tile_w, tile_h, 13.0, hairline, 1.0);
            let top_text_y = ty + (if rows == 1 { 34.0 } else { 25.0 });
            let more = lang.more_days_label(plan.overflow_days);
            draw_text(&mut pm, &fonts.bold, 15.0, tx + 16.0, top_text_y, &more, white, 0.0);
            draw_text(
                &mut pm,
                &fonts.regular,
                14.0,
                tx + 16.0,
                ty + tile_h - 22.0,
                lang.same_pace(),
                silver,
                0.0,
            );
        }
    }

    // ---- 4. Bottom Card — XP Gain Scenarios ----
    let bot_y = 816.0;
    let bot_h = 212.0;
    let bot_x = 64.0;
    let bot_w = 1792.0;
    draw_bento_card(&mut pm, bot_x, bot_y, bot_w, bot_h, card_bg, hairline);

    draw_text(
        &mut pm,
        &fonts.bold,
        13.5,
        bot_x + 36.0,
        bot_y + 38.0,
        lang.scenarios_header(),
        silver,
        1.2,
    );

    let inner_x = bot_x + 36.0;
    let inner_w = bot_w - 72.0;
    let col_w = inner_w / 3.0;
    let med_color = if is_regression { apple_red } else { apple_blue };
    let pa = pal.pill_alpha;

    draw_scenario_col(
        &mut pm,
        fonts,
        &plan.optimistic,
        apple_green,
        RgbaColor(apple_green.0, apple_green.1, apple_green.2, pa),
        white,
        silver,
        inner_x,
        bot_y + 58.0,
        is_regression,
        plan.has_deadline,
        lang,
    );
    draw_line(
        &mut pm,
        inner_x + col_w - 16.0,
        bot_y + 62.0,
        inner_x + col_w - 16.0,
        bot_y + bot_h - 28.0,
        hairline,
        1.0,
    );

    draw_scenario_col(
        &mut pm,
        fonts,
        &plan.medium,
        med_color,
        RgbaColor(med_color.0, med_color.1, med_color.2, pa),
        white,
        silver,
        inner_x + col_w + 16.0,
        bot_y + 58.0,
        is_regression,
        plan.has_deadline,
        lang,
    );
    draw_line(
        &mut pm,
        inner_x + col_w * 2.0 - 16.0,
        bot_y + 62.0,
        inner_x + col_w * 2.0 - 16.0,
        bot_y + bot_h - 28.0,
        hairline,
        1.0,
    );

    draw_scenario_col(
        &mut pm,
        fonts,
        &plan.conservative,
        apple_orange,
        RgbaColor(apple_orange.0, apple_orange.1, apple_orange.2, pa),
        white,
        silver,
        inner_x + col_w * 2.0 + 16.0,
        bot_y + 58.0,
        is_regression,
        plan.has_deadline,
        lang,
    );

    pm
}

#[allow(clippy::too_many_arguments)]
fn draw_scenario_col(
    pm: &mut Pixmap,
    fonts: &FontPack,
    sc: &ScenarioResult,
    fg: RgbaColor,
    pill_bg: RgbaColor,
    primary_text: RgbaColor,
    secondary_text: RgbaColor,
    x: f32,
    y: f32,
    is_regression: bool,
    has_deadline: bool,
    lang: Lang,
) {
    let sign = if is_regression { "-" } else { "" };
    let pill_label = format!("{} • {}{} XP/msg", sc.label, sign, sc.xp_per_msg);
    let label_w = measure_text(&fonts.semibold, 15.0, &pill_label, 0.0);
    let pill_w = label_w + 42.0;
    let pill_h = 32.0;

    fill_rounded_rect(pm, x, y, pill_w, pill_h, 16.0, pill_bg);
    fill_circle(pm, x + 16.0, y + pill_h * 0.5, 4.0, fg);
    draw_text(pm, &fonts.semibold, 15.0, x + 28.0, y + 21.5, &pill_label, fg, 0.0);

    let msgs_fmt = lang.format_number(sc.total_messages);
    let (primary, meta) = if has_deadline {
        let daily_str = sc
            .daily_time_str
            .clone()
            .unwrap_or_else(|| sc.total_time_str.clone());
        let daily_msgs = lang.format_number(sc.daily_messages.unwrap_or(0.0).round() as u64);
        (
            daily_str,
            format!(
                "Total: {} • {} {} • {} msgs",
                sc.total_time_str,
                daily_msgs,
                lang.per_day_compact(),
                msgs_fmt
            ),
        )
    } else {
        (
            sc.total_time_str.clone(),
            format!(
                "{} {} • {} min",
                msgs_fmt,
                if is_regression {
                    lang.verb_msgs_regression()
                } else {
                    lang.verb_msgs_progression()
                },
                lang.format_number(sc.total_minutes)
            ),
        )
    };

    draw_text(pm, &fonts.bold, 42.0, x, y + 86.0, &primary, primary_text, -1.0);
    draw_text(pm, &fonts.regular, 15.5, x, y + 116.0, &meta, secondary_text, 0.0);
}

fn draw_embedded_logo(pm: &mut Pixmap, x: f32, y: f32, size: u32) {
    const LOGO_BYTES: &[u8] = include_bytes!("../assets/logo.png");
    if let Ok(dyn_img) = image::load_from_memory(LOGO_BYTES) {
        let resized = image::imageops::resize(&dyn_img.to_rgba8(), size, size, FilterType::Lanczos3);
        let mut premul = Vec::with_capacity((size * size * 4) as usize);
        for px in resized.pixels() {
            let a = px.0[3] as u32;
            premul.push(((px.0[0] as u32 * a + 127) / 255) as u8);
            premul.push(((px.0[1] as u32 * a + 127) / 255) as u8);
            premul.push(((px.0[2] as u32 * a + 127) / 255) as u8);
            premul.push(px.0[3]);
        }
        if let Some(logo_pm) =
            IntSize::from_wh(size, size).and_then(|sz| Pixmap::from_vec(premul, sz))
        {
            pm.draw_pixmap(
                x.round() as i32,
                y.round() as i32,
                logo_pm.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_avatar(
    pm: &mut Pixmap,
    avatar: Option<&RgbaImage>,
    username: &str,
    x: f32,
    y: f32,
    size: u32,
    fonts: &FontPack,
    avatar_bg: RgbaColor,
    ring_color: RgbaColor,
    initials_color: RgbaColor,
) {
    let r = size as f32 * 0.5;
    let cx = x + r;
    let cy = y + r;

    if let Some(img) = avatar {
        let resized = if img.width() != size || img.height() != size {
            image::imageops::resize(img, size, size, FilterType::Lanczos3)
        } else {
            img.clone()
        };
        // Convert straight RGBA to premultiplied RGBA for tiny-skia
        let mut premul = Vec::with_capacity((size * size * 4) as usize);
        for px in resized.pixels() {
            let a = px.0[3] as u32;
            premul.push(((px.0[0] as u32 * a + 127) / 255) as u8);
            premul.push(((px.0[1] as u32 * a + 127) / 255) as u8);
            premul.push(((px.0[2] as u32 * a + 127) / 255) as u8);
            premul.push(px.0[3]);
        }
        if let Some(av_pm) = IntSize::from_wh(size, size).and_then(|sz| Pixmap::from_vec(premul, sz))
        {
            pm.draw_pixmap(
                x.round() as i32,
                y.round() as i32,
                av_pm.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
        stroke_circle(pm, cx, cy, r, ring_color, 1.5);
    } else {
        fill_circle(pm, cx, cy, r, avatar_bg);
        stroke_circle(pm, cx, cy, r, ring_color, 1.5);
        let initials = extract_initials(username);
        draw_text_centered(
            pm,
            &fonts.bold,
            size as f32 * 0.36,
            cx,
            cy + size as f32 * 0.12,
            &initials,
            initials_color,
        );
    }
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

/// Convert a tiny-skia premultiplied Pixmap to straight RGBA bytes (for egui & clipboard).
pub fn pixmap_to_straight_rgba(pm: &Pixmap) -> Vec<u8> {
    let mut out = Vec::with_capacity(pm.data().len());
    for px in pm.pixels() {
        let c = px.demultiply();
        out.push(c.red());
        out.push(c.green());
        out.push(c.blue());
        out.push(c.alpha());
    }
    out
}

// ---- Vector Primitives ----

fn draw_bento_card(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    card_bg: RgbaColor,
    hairline: RgbaColor,
) {
    fill_rounded_rect(pm, x, y, w, h, 20.0, card_bg);
    stroke_rounded_rect(pm, x, y, w, h, 20.0, hairline, 1.0);
}

fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Option<tiny_skia::Path> {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    const K: f32 = 0.552_284_8;
    let c = r * K;

    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + c, y, x + w, y + r - c, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + c, x + w - r + c, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - c, y + h, x, y + h - r + c, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - c, x + r - c, y, x + r, y);
    pb.close();
    pb.finish()
}

fn fill_rounded_rect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, color: RgbaColor) {
    if let Some(path) = rounded_rect_path(x, y, w, h, r) {
        let mut paint = Paint::default();
        paint.set_color(color.to_skia());
        paint.anti_alias = true;
        pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn stroke_rounded_rect(
    pm: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    color: RgbaColor,
    width: f32,
) {
    if let Some(path) = rounded_rect_path(x + 0.5, y + 0.5, w - 1.0, h - 1.0, r) {
        let mut paint = Paint::default();
        paint.set_color(color.to_skia());
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            ..Stroke::default()
        };
        pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn fill_circle(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, color: RgbaColor) {
    if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
        let mut paint = Paint::default();
        paint.set_color(color.to_skia());
        paint.anti_alias = true;
        pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn stroke_circle(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, color: RgbaColor, width: f32) {
    if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
        let mut paint = Paint::default();
        paint.set_color(color.to_skia());
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            ..Stroke::default()
        };
        pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn draw_line(pm: &mut Pixmap, x1: f32, y1: f32, x2: f32, y2: f32, color: RgbaColor, width: f32) {
    let mut pb = PathBuilder::new();
    pb.move_to(x1, y1);
    pb.line_to(x2, y2);
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color(color.to_skia());
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            ..Stroke::default()
        };
        pm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

// ---- Anti-Aliased Typography (ab_glyph) ----

fn measure_text(font: &FontVec, px: f32, text: &str, tracking: f32) -> f32 {
    let scaled = font.as_scaled(PxScale::from(px));
    let mut width = 0.0f32;
    let mut prev_id = None;
    for ch in text.chars() {
        let gid = scaled.glyph_id(ch);
        if let Some(prev) = prev_id {
            width += scaled.kern(prev, gid) + tracking;
        }
        width += scaled.h_advance(gid);
        prev_id = Some(gid);
    }
    width
}

fn truncate_text(font: &FontVec, px: f32, text: &str, max_w: f32) -> String {
    if measure_text(font, px, text, -0.5) <= max_w {
        return text.to_string();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let mut test = out.clone();
        test.push(ch);
        test.push('…');
        if measure_text(font, px, &test, -0.5) > max_w {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

#[allow(clippy::too_many_arguments)]
fn draw_text(
    pm: &mut Pixmap,
    font: &FontVec,
    px: f32,
    x: f32,
    baseline_y: f32,
    text: &str,
    color: RgbaColor,
    tracking: f32,
) -> f32 {
    let scaled = font.as_scaled(PxScale::from(px));
    let pm_w = pm.width() as i32;
    let pm_h = pm.height() as i32;
    let pixels = pm.pixels_mut();

    let mut pen_x = x;
    let mut prev_id = None;

    for ch in text.chars() {
        let gid = scaled.glyph_id(ch);
        if let Some(prev) = prev_id {
            pen_x += scaled.kern(prev, gid) + tracking;
        }
        let glyph = gid.with_scale_and_position(PxScale::from(px), ab_glyph::point(pen_x, baseline_y));
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            let min_x = bounds.min.x.floor() as i32;
            let min_y = bounds.min.y.floor() as i32;
            outlined.draw(|gx, gy, cov| {
                let alpha = (cov * (color.3 as f32 / 255.0)).clamp(0.0, 1.0);
                if alpha <= 0.002 {
                    return;
                }
                let px_x = min_x + gx as i32;
                let px_y = min_y + gy as i32;
                if px_x < 0 || px_y < 0 || px_x >= pm_w || px_y >= pm_h {
                    return;
                }
                let idx = (px_y * pm_w + px_x) as usize;
                let dst = pixels[idx];
                let inv = 1.0 - alpha;
                let out_r = (color.0 as f32 * alpha + dst.red() as f32 * inv).round().clamp(0.0, 255.0) as u8;
                let out_g = (color.1 as f32 * alpha + dst.green() as f32 * inv).round().clamp(0.0, 255.0) as u8;
                let out_b = (color.2 as f32 * alpha + dst.blue() as f32 * inv).round().clamp(0.0, 255.0) as u8;
                if let Some(blended) = PremultipliedColorU8::from_rgba(out_r, out_g, out_b, 255) {
                    pixels[idx] = blended;
                }
            });
        }
        pen_x += scaled.h_advance(gid);
        prev_id = Some(gid);
    }
    pen_x - x
}

fn draw_text_right(
    pm: &mut Pixmap,
    font: &FontVec,
    px: f32,
    right_x: f32,
    baseline_y: f32,
    text: &str,
    color: RgbaColor,
) {
    let w = measure_text(font, px, text, 0.0);
    draw_text(pm, font, px, right_x - w, baseline_y, text, color, 0.0);
}

fn draw_text_centered(
    pm: &mut Pixmap,
    font: &FontVec,
    px: f32,
    center_x: f32,
    baseline_y: f32,
    text: &str,
    color: RgbaColor,
) {
    let w = measure_text(font, px, text, 0.0);
    draw_text(pm, font, px, center_x - w * 0.5, baseline_y, text, color, 0.0);
}
