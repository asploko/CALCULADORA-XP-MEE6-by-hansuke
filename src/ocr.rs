//! Native Windows OCR (Windows.Media.Ocr) + MEE6 /rank parser + circular avatar extractor.

use image::{imageops::FilterType, Rgba, RgbaImage};

use crate::math::xp_for_level;

#[derive(Debug, Clone)]
pub struct OcrBox {
    pub text: String,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl OcrBox {
    pub fn cx(&self) -> f32 {
        (self.x1 + self.x2) * 0.5
    }

    pub fn cy(&self) -> f32 {
        (self.y1 + self.y2) * 0.5
    }

    pub fn height(&self) -> f32 {
        (self.y2 - self.y1).max(1.0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct RankOcrResult {
    pub username: Option<String>,
    pub level: Option<u32>,
    pub current_xp: Option<u64>,
    pub max_xp: Option<u64>,
    pub avatar: Option<RgbaImage>,
    pub warnings: Vec<String>,
}

/// Parse an XP token such as `7.78K`, `23.8K`, `7,78k`, `1.25M`, `12,340`, or `850`.
pub fn parse_xp_value(raw: &str) -> Option<u64> {
    let mut s = raw
        .trim()
        .replace(' ', "")
        .replace('O', "0")
        .replace('o', "0");

    // Strip trailing "xp" safely (never slice inside multi-byte UTF-8 characters)
    if s.to_ascii_lowercase().ends_with("xp") {
        s.truncate(s.len() - 2);
    }
    // Fix common Windows OCR misreads of thin sans-serif 'K' ("1<", "|<", "I<", "l<", "!<")
    for k_misread in ["1<", "|<", "I<", "l<", "!<", "k<", "K<"] {
        if s.ends_with(k_misread) {
            s.truncate(s.len() - k_misread.len());
            s.push('K');
            break;
        }
    }
    if s.is_empty() {
        return None;
    }

    let last = s.chars().last()?;
    let mult: Option<f64> = match last.to_ascii_lowercase() {
        'k' => Some(1_000.0),
        'm' => Some(1_000_000.0),
        'b' => Some(1_000_000_000.0),
        _ => None,
    };

    let mut num_str = if mult.is_some() {
        s.pop();
        s
    } else {
        s
    };

    if num_str.is_empty()
        || !num_str
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
    {
        return None;
    }

    if let Some(m) = mult {
        num_str = num_str.replace(',', ".");
        // Keep only the last dot as decimal point if multiple exist
        if num_str.matches('.').count() > 1 {
            let parts: Vec<&str> = num_str.split('.').collect();
            let prefix = parts[..parts.len() - 1].concat();
            num_str = format!("{}.{}", prefix, parts[parts.len() - 1]);
        }
        let v: f64 = num_str.parse().ok()?;
        return Some((v * m).round().max(0.0) as u64);
    }

    // No suffix: detect thousand separators vs decimals
    if num_str.contains(',') && !num_str.contains('.') {
        let parts: Vec<&str> = num_str.split(',').collect();
        if parts.len() > 1 && parts[1..].iter().all(|p| p.len() == 3) {
            num_str = parts.concat();
        } else {
            num_str = num_str.replace(',', ".");
        }
    } else if num_str.contains('.') && !num_str.contains(',') {
        let parts: Vec<&str> = num_str.split('.').collect();
        if parts.len() > 1 && parts[0].len() <= 3 && parts[1..].iter().all(|p| p.len() == 3) {
            num_str = parts.concat();
        }
    } else {
        num_str = num_str.replace(',', "");
    }

    let v: f64 = num_str.parse().ok()?;
    Some(v.round().max(0.0) as u64)
}

/// Extract `(current_xp, max_xp)` from a string containing `A / B`.
fn extract_xp_pair_from_text(text: &str) -> Option<(u64, u64)> {
    let slash_idx = text.find('/')?;
    let left_part = text[..slash_idx].trim();
    let right_part = text[slash_idx + 1..].trim();

    // Take last token on left and first token(s) on right
    let left_tok = left_part.split_whitespace().last()?;
    let right_tokens: Vec<&str> = right_part.split_whitespace().collect();
    if right_tokens.is_empty() {
        return None;
    }

    let cur = parse_xp_value(left_tok)?;
    let mx = parse_xp_value(right_tokens[0]).or_else(|| {
        if right_tokens.len() >= 2 {
            parse_xp_value(&format!("{}{}", right_tokens[0], right_tokens[1]))
        } else {
            None
        }
    })?;

    if mx >= 100 {
        Some((cur, mx))
    } else {
        None
    }
}

fn is_level_keyword(word: &str) -> bool {
    let low = word.trim().to_lowercase();
    matches!(
        low.as_str(),
        "level" | "lvl" | "nível" | "nivel" | "level:" | "nível:" | "vel" | "lvel" | "el" | "le"
    )
}

fn parse_level_inline(text: &str) -> Option<u32> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    for (i, tok) in tokens.iter().enumerate() {
        let cleaned = tok.trim_matches(|c: char| c == ':' || c == '#');
        if is_level_keyword(cleaned) {
            if let Some(next) = tokens.get(i + 1) {
                let digits = next
                    .trim_matches(|c: char| c == ':' || c == '#')
                    .replace('O', "0")
                    .replace('o', "0");
                if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                    if let Ok(lvl) = digits.parse::<u32>() {
                        return Some(lvl);
                    }
                }
            }
        }
        // Handle glued "LEVEL45", "EL29", "VEL29", "LVL29"
        let low = cleaned.to_lowercase();
        for prefix in ["level", "lvl", "nível", "nivel", "lvel", "vel", "el"] {
            if let Some(rest) = low.strip_prefix(prefix) {
                let digits = rest.replace('o', "0");
                if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
                    if let Ok(lvl) = digits.parse::<u32>() {
                        return Some(lvl);
                    }
                }
            }
        }
    }
    None
}

fn group_boxes_by_row(boxes: &[OcrBox], image_height: u32) -> Vec<String> {
    if boxes.is_empty() {
        return Vec::new();
    }
    let mut sorted: Vec<&OcrBox> = boxes.iter().collect();
    sorted.sort_by(|a, b| {
        a.cy()
            .total_cmp(&b.cy())
            .then_with(|| a.x1.total_cmp(&b.x1))
    });

    let row_tol = (image_height as f32 * 0.07).max(12.0);
    let mut rows: Vec<Vec<&OcrBox>> = Vec::new();

    for b in sorted {
        if let Some(last_row) = rows.last_mut() {
            if (b.cy() - last_row[0].cy()).abs() <= row_tol {
                last_row.push(b);
                continue;
            }
        }
        rows.push(vec![b]);
    }

    rows.into_iter()
        .map(|mut row| {
            row.sort_by(|a, b| a.x1.total_cmp(&b.x1));
            row.into_iter()
                .map(|b| b.text.trim())
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

/// Extract `(username, level, current_xp, max_xp)` from OCR bounding boxes.
pub fn parse_rank_boxes(
    boxes: &[OcrBox],
    image_width: u32,
    image_height: u32,
) -> (Option<String>, Option<u32>, Option<u64>, Option<u64>) {
    let mut level: Option<u32> = None;
    let mut current_xp: Option<u64> = None;
    let mut max_xp: Option<u64> = None;

    // 1. Extract XP pair from single boxes or grouped horizontal lines
    for b in boxes {
        if let Some((cur, mx)) = extract_xp_pair_from_text(&b.text) {
            current_xp = Some(cur);
            max_xp = Some(mx);
            break;
        }
    }
    if current_xp.is_none() {
        for line in group_boxes_by_row(boxes, image_height) {
            if let Some((cur, mx)) = extract_xp_pair_from_text(&line) {
                current_xp = Some(cur);
                max_xp = Some(mx);
                break;
            }
        }
    }

    // 2. Extract LEVEL (inline or adjacent box)
    for b in boxes {
        if let Some(lvl) = parse_level_inline(&b.text) {
            level = Some(lvl);
            break;
        }
    }
    if level.is_none() {
        for (idx, b) in boxes.iter().enumerate() {
            if is_level_keyword(&b.text) {
                let mut best: Option<(f32, u32)> = None;
                for (jdx, other) in boxes.iter().enumerate() {
                    if jdx == idx {
                        continue;
                    }
                    let cleaned = other.text.trim().replace('O', "0").replace('o', "0");
                    if !cleaned.is_empty()
                        && cleaned.chars().all(|c| c.is_ascii_digit())
                        && other.cx() >= b.x1
                    {
                        let dy = (other.cy() - b.cy()).abs();
                        let dx = (other.x1 - b.x2).max(0.0);
                        if dy <= b.height().max(other.height()) * 1.4 {
                            if let Ok(val) = cleaned.parse::<u32>() {
                                let score = dx + dy * 2.0;
                                if best.map_or(true, |(bs, _)| score < bs) {
                                    best = Some((score, val));
                                }
                            }
                        }
                    }
                }
                if let Some((_, lvl)) = best {
                    level = Some(lvl);
                    break;
                }
            }
        }
    }

    // 2b. Infer level from max_xp if level was missed
    if level.is_none() {
        if let Some(mx) = max_xp {
            let mut best_lvl = 0u32;
            let mut best_diff = xp_for_level(0).abs_diff(mx);
            for cand in 1..500u32 {
                let diff = xp_for_level(cand).abs_diff(mx);
                if diff < best_diff {
                    best_diff = diff;
                    best_lvl = cand;
                }
            }
            if best_diff <= (mx / 30).max(50) {
                level = Some(best_lvl);
            }
        }
    }

    // 3. Extract username (right of avatar, not RANK/LEVEL/XP/numbers)
    let username = extract_username(boxes, image_width, image_height);
    (username, level, current_xp, max_xp)
}

fn extract_username(boxes: &[OcrBox], w: u32, h: u32) -> Option<String> {
    let mut candidates: Vec<(f32, String)> = Vec::new();
    let wf = w.max(1) as f32;
    let hf = h.max(1) as f32;

    for b in boxes {
        let text = b.text.trim();
        if text.is_empty() {
            continue;
        }
        let low = text.to_lowercase();
        if matches!(
            low.as_str(),
            "rank" | "level" | "lvl" | "nível" | "nivel" | "xp" | "/" | "le" | "el" | "vel"
        ) {
            continue;
        }
        if low.contains("rank") || low.contains("level") || low.contains("nível") {
            continue;
        }
        if extract_xp_pair_from_text(text).is_some() || parse_level_inline(text).is_some() {
            continue;
        }
        if parse_xp_value(text).is_some() {
            continue;
        }
        if text.starts_with('#') && text[1..].chars().all(|c| c.is_ascii_digit()) {
            continue;
        }

        let rel_x = b.cx() / wf;
        let rel_y = b.cy() / hf;
        if rel_x < 0.20 {
            continue;
        }

        let dist_x = (rel_x - 0.40).abs();
        let dist_y = (rel_y - 0.56).abs();
        let size_bonus = ((b.height() / hf) * 0.8).min(0.25);
        let score = dist_x + dist_y * 1.4 - size_bonus;
        candidates.push((score, text.to_string()));
    }

    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    candidates.into_iter().next().map(|(_, name)| name)
}

/// Center-crop any RGBA image to a square and apply a smooth anti-aliased circular mask.
pub fn make_circular_avatar(src: &RgbaImage, output_size: u32) -> RgbaImage {
    let (w, h) = src.dimensions();
    let side = w.min(h).max(1);
    let left = (w - side) / 2;
    let top = (h - side) / 2;

    let cropped = image::imageops::crop_imm(src, left, top, side, side).to_image();
    let mut resized =
        image::imageops::resize(&cropped, output_size, output_size, FilterType::Lanczos3);

    let center = (output_size as f32 - 1.0) * 0.5;
    let radius = output_size as f32 * 0.5 - 0.5;

    for (x, y, px) in resized.enumerate_pixels_mut() {
        let dx = x as f32 - center;
        let dy = y as f32 - center;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist >= radius + 0.75 {
            *px = Rgba([0, 0, 0, 0]);
        } else if dist > radius - 0.75 {
            let cov = ((radius + 0.75 - dist) / 1.5).clamp(0.0, 1.0);
            px.0[3] = (px.0[3] as f32 * cov).round() as u8;
        }
    }
    resized
}

/// Detect and crop the circular avatar on the left side of a MEE6 `/rank` screenshot.
/// Filters out BOTH the inner card background (`#090A0B`) AND the outer Discord chat border
/// (`#23272A`), then anchors the circle on the clean top/bottom/left edges so the avatar
/// fills 100% of the output circle with zero dark margin.
pub fn extract_mee6_avatar(card: &RgbaImage, output_size: u32) -> RgbaImage {
    let (w, h) = card.dimensions();
    let mut cx = (w as f32 * 0.133).round() as i32;
    let mut cy = (h as f32 * 0.500).round() as i32;
    let mut r = (h as f32 * 0.280).round().max(16.0) as i32;

    if w >= 120 && h >= 60 {
        // Sample BOTH the inner card background and the outer screenshot margin
        let in_x = ((w as f32 * 0.27).round() as u32).min(w - 1);
        let in_y = ((h as f32 * 0.20).round() as u32).min(h - 1);
        let inner_bg = card.get_pixel(in_x, in_y).0;

        let out_x = ((w as f32 * 0.01).round() as u32).min(w - 1);
        let out_y = ((h as f32 * 0.02).round() as u32).min(h - 1);
        let outer_bg = card.get_pixel(out_x, out_y).0;

        let roi_x1 = (w as f32 * 0.02).floor() as u32;
        let roi_x2 = ((w as f32 * 0.28).ceil() as u32).min(w);
        let roi_y1 = (h as f32 * 0.08).floor() as u32;
        let roi_y2 = ((h as f32 * 0.92).ceil() as u32).min(h);
        let roi_w = roi_x2.saturating_sub(roi_x1) as usize;
        let roi_h = roi_y2.saturating_sub(roi_y1) as usize;

        if roi_w > 10 && roi_h > 10 {
            let mut row_counts = vec![0u32; roi_h];
            let mut col_counts = vec![0u32; roi_w];
            let thresh2 = 32 * 32;

            for ry in 0..roi_h {
                let y = roi_y1 + ry as u32;
                for rx in 0..roi_w {
                    let x = roi_x1 + rx as u32;
                    let p = card.get_pixel(x, y).0;

                    let di_r = p[0] as i32 - inner_bg[0] as i32;
                    let di_g = p[1] as i32 - inner_bg[1] as i32;
                    let di_b = p[2] as i32 - inner_bg[2] as i32;
                    let d_in = di_r * di_r + di_g * di_g + di_b * di_b;

                    let do_r = p[0] as i32 - outer_bg[0] as i32;
                    let do_g = p[1] as i32 - outer_bg[1] as i32;
                    let do_b = p[2] as i32 - outer_bg[2] as i32;
                    let d_out = do_r * do_r + do_g * do_g + do_b * do_b;

                    if d_in > thresh2 && d_out > thresh2 {
                        row_counts[ry] += 1;
                        col_counts[rx] += 1;
                    }
                }
            }

            let min_px = 6u32;
            let first_y = row_counts.iter().position(|&c| c >= min_px);
            let last_y = row_counts.iter().rposition(|&c| c >= min_px);
            let first_x = col_counts.iter().position(|&c| c >= min_px);
            let last_x = col_counts.iter().rposition(|&c| c >= min_px);

            if let (Some(fy), Some(ly), Some(fx), Some(lx)) = (first_y, last_y, first_x, last_x) {
                let span_y = (ly - fy) as u32;
                let span_x = (lx - fx) as u32;
                if span_y >= (h as f32 * 0.35) as u32
                    && span_y <= (h as f32 * 0.85) as u32
                    && span_x >= (span_y as f32 * 0.75) as u32
                    && span_x <= (span_y as f32 * 1.30) as u32
                {
                    let min_x = roi_x1 + fx as u32;
                    let min_y = roi_y1 + fy as u32;
                    let max_y = roi_y1 + ly as u32;
                    let det_r = (max_y - min_y) as f32 * 0.5;
                    cy = ((min_y + max_y) as f32 * 0.5).round() as i32;
                    cx = (min_x as f32 + det_r).round() as i32;
                    r = (det_r * 0.985).round().max(16.0) as i32;
                }
            }
        }
    }

    let x1 = (cx - r).max(0) as u32;
    let y1 = (cy - r).max(0) as u32;
    let x2 = (cx + r).min(w as i32) as u32;
    let y2 = (cy + r).min(h as i32) as u32;

    let cw = x2.saturating_sub(x1).max(1);
    let ch = y2.saturating_sub(y1).max(1);
    let patch = image::imageops::crop_imm(card, x1, y1, cw, ch).to_image();
    make_circular_avatar(&patch, output_size)
}

/// Run native Windows OCR + avatar extraction on a MEE6 `/rank` screenshot.
pub fn analyze_rank_image(image: &RgbaImage) -> RankOcrResult {
    let mut result = RankOcrResult {
        avatar: Some(extract_mee6_avatar(image, 256)),
        ..Default::default()
    };

    let (w, h) = image.dimensions();
    match run_platform_ocr(image) {
        Ok(boxes) => {
            let (username, level, current_xp, max_xp) = parse_rank_boxes(&boxes, w, h);
            result.username = username;
            result.level = level;
            result.current_xp = current_xp;
            result.max_xp = max_xp;
            if level.is_none() {
                result
                    .warnings
                    .push("Nível atual não detectado — preencha manualmente.".into());
            }
            if current_xp.is_none() {
                result
                    .warnings
                    .push("XP atual não detectado — preencha manualmente.".into());
            }
        }
        Err(err) => {
            result.warnings.push(err);
        }
    }

    result
}

/// Preprocess dark MEE6 cards into crisp dark-text-on-white images for Windows OCR.
fn preprocess_for_ocr(image: &RgbaImage) -> (RgbaImage, f32) {
    let (orig_w, orig_h) = image.dimensions();
    let scale = if orig_w < 1200 { 2.0f32 } else { 1.0f32 };
    let resized = if scale > 1.0 {
        image::imageops::resize(
            image,
            (orig_w as f32 * scale) as u32,
            (orig_h as f32 * scale) as u32,
            FilterType::Lanczos3,
        )
    } else {
        image.clone()
    };

    // Sample right 65% of the card (text area) to check if background is dark
    let (w, h) = resized.dimensions();
    let x_start = (w as f32 * 0.30) as u32;
    let mut lum_sum: u64 = 0;
    let mut count: u64 = 0;
    for y in (0..h).step_by(4) {
        for x in (x_start..w).step_by(4) {
            let p = resized.get_pixel(x, y).0;
            let lum = (p[0] as u64 * 299 + p[1] as u64 * 587 + p[2] as u64 * 114) / 1000;
            lum_sum += lum;
            count += 1;
        }
    }
    let avg_lum = if count > 0 { lum_sum / count } else { 0 };

    if avg_lum < 128 {
        // Invert & boost contrast so dim gray/cyan text becomes crisp dark ink on white
        let mut out = RgbaImage::new(w, h);
        for (x, y, px) in resized.enumerate_pixels() {
            let [r, g, b, _] = px.0;
            // Use max channel so colored cyan/blue text ("LEVEL 29") stays bright before inversion
            let max_ch = r.max(g).max(b) as f32;
            let lum = (r as f32 * 0.299 + g as f32 * 0.587 + b as f32 * 0.114).max(max_ch * 0.85);
            // Boost dim text (like #7F8384 "/ 5.75K XP") and push dark bg (< 32) to pure white
            let stretched = ((lum - 24.0) / 150.0).clamp(0.0, 1.0);
            let inv = ((1.0 - stretched) * 255.0).round() as u8;
            out.put_pixel(x, y, Rgba([inv, inv, inv, 255]));
        }
        (out, scale)
    } else {
        (resized, scale)
    }
}

#[cfg(target_os = "windows")]
fn run_platform_ocr(image: &RgbaImage) -> Result<Vec<OcrBox>, String> {
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;

    let (target, scale) = preprocess_for_ocr(image);
    let (w, h) = target.dimensions();
    let writer = DataWriter::new().map_err(|e| format!("Erro DataWriter: {e}"))?;
    writer
        .WriteBytes(target.as_raw())
        .map_err(|e| format!("Erro ao copiar bytes da imagem: {e}"))?;
    let buffer = writer
        .DetachBuffer()
        .map_err(|e| format!("Erro DetachBuffer: {e}"))?;

    let bitmap =
        SoftwareBitmap::CreateCopyFromBuffer(&buffer, BitmapPixelFormat::Rgba8, w as i32, h as i32)
            .map_err(|e| format!("Erro SoftwareBitmap: {e}"))?;

    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| format!("Windows OCR indisponível neste sistema: {e}"))?;

    let ocr_res = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("Erro ao iniciar OCR: {e}"))?
        .get()
        .map_err(|e| format!("Erro ao aguardar OCR: {e}"))?;

    let lines = ocr_res
        .Lines()
        .map_err(|e| format!("Erro ao ler linhas OCR: {e}"))?;
    let mut boxes = Vec::new();
    for line in lines {
        if let Ok(words) = line.Words() {
            for word in words {
                if let (Ok(txt), Ok(rect)) = (word.Text(), word.BoundingRect()) {
                    boxes.push(OcrBox {
                        text: txt.to_string(),
                        x1: rect.X / scale,
                        y1: rect.Y / scale,
                        x2: (rect.X + rect.Width) / scale,
                        y2: (rect.Y + rect.Height) / scale,
                    });
                }
            }
        }
    }
    Ok(boxes)
}

#[cfg(not(target_os = "windows"))]
fn run_platform_ocr(_image: &RgbaImage) -> Result<Vec<OcrBox>, String> {
    Err("OCR nativo disponível apenas no Windows 10/11.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_xp_suffixes() {
        assert_eq!(parse_xp_value("7.78K"), Some(7780));
        assert_eq!(parse_xp_value("23.8K"), Some(23800));
        assert_eq!(parse_xp_value("7,78k"), Some(7780));
        assert_eq!(parse_xp_value("1.25M"), Some(1_250_000));
        assert_eq!(parse_xp_value("12,340"), Some(12340));
        assert_eq!(parse_xp_value("850"), Some(850));
    }

    #[test]
    fn test_parse_rank_boxes() {
        let boxes = vec![
            OcrBox {
                text: "RANK".into(),
                x1: 520.0,
                y1: 30.0,
                x2: 590.0,
                y2: 60.0,
            },
            OcrBox {
                text: "#12".into(),
                x1: 600.0,
                y1: 30.0,
                x2: 650.0,
                y2: 60.0,
            },
            OcrBox {
                text: "LEVEL".into(),
                x1: 700.0,
                y1: 30.0,
                x2: 790.0,
                y2: 60.0,
            },
            OcrBox {
                text: "45".into(),
                x1: 800.0,
                y1: 30.0,
                x2: 860.0,
                y2: 60.0,
            },
            OcrBox {
                text: "marcos_dev".into(),
                x1: 280.0,
                y1: 145.0,
                x2: 510.0,
                y2: 185.0,
            },
            OcrBox {
                text: "7.78K".into(),
                x1: 650.0,
                y1: 150.0,
                x2: 730.0,
                y2: 180.0,
            },
            OcrBox {
                text: "/".into(),
                x1: 735.0,
                y1: 150.0,
                x2: 750.0,
                y2: 180.0,
            },
            OcrBox {
                text: "23.8K".into(),
                x1: 755.0,
                y1: 150.0,
                x2: 840.0,
                y2: 180.0,
            },
            OcrBox {
                text: "XP".into(),
                x1: 845.0,
                y1: 150.0,
                x2: 890.0,
                y2: 180.0,
            },
        ];
        let (user, lvl, cur, mx) = parse_rank_boxes(&boxes, 934, 282);
        assert_eq!(user.as_deref(), Some("marcos_dev"));
        assert_eq!(lvl, Some(45));
        assert_eq!(cur, Some(7780));
        assert_eq!(mx, Some(23800));
    }

    #[test]
    fn test_circular_avatar_alpha() {
        let src = RgbaImage::from_pixel(200, 200, Rgba([10, 132, 255, 255]));
        let circ = make_circular_avatar(&src, 128);
        assert_eq!(circ.get_pixel(0, 0).0[3], 0);
        assert_eq!(circ.get_pixel(64, 64).0[3], 255);
    }

    #[test]
    fn test_parse_xp_utf8_never_panics() {
        // Regression test: multi-byte UTF-8 strings from OCR must never panic
        for s in [
            "NÍVEL", "João", "é", "a•", "•", "🔥", "—", "café", "7.78KXP",
        ] {
            let _ = parse_xp_value(s);
        }
        assert_eq!(parse_xp_value("7.78KXP"), Some(7780));
        assert_eq!(parse_xp_value("NÍVEL"), None);
        assert_eq!(parse_xp_value("João"), None);
    }

    #[test]
    fn test_parse_windows_ocr_mee6_quirks() {
        // Real Windows OCR boxes from a dark MEE6 /rank screenshot
        let boxes = vec![
            OcrBox {
                text: "RANK".into(),
                x1: 467.0,
                y1: 81.5,
                x2: 526.5,
                y2: 100.5,
            },
            OcrBox {
                text: "#2326".into(),
                x1: 536.0,
                y1: 55.0,
                x2: 724.0,
                y2: 100.0,
            },
            OcrBox {
                text: "LE".into(),
                x1: 746.0,
                y1: 82.0,
                x2: 766.0,
                y2: 100.0,
            },
            OcrBox {
                text: "EL29".into(),
                x1: 785.0,
                y1: 55.0,
                x2: 880.5,
                y2: 100.0,
            },
            OcrBox {
                text: "cazcudo".into(),
                x1: 279.0,
                y1: 137.0,
                x2: 431.5,
                y2: 166.5,
            },
            OcrBox {
                text: "5.591<".into(),
                x1: 699.5,
                y1: 146.5,
                x2: 763.0,
                y2: 166.5,
            },
            OcrBox {
                text: "/".into(),
                x1: 771.0,
                y1: 142.0,
                x2: 780.0,
                y2: 170.0,
            },
            OcrBox {
                text: "5.751<".into(),
                x1: 788.5,
                y1: 147.0,
                x2: 849.0,
                y2: 166.0,
            },
        ];
        let (user, lvl, cur, mx) = parse_rank_boxes(&boxes, 934, 282);
        assert_eq!(user.as_deref(), Some("cazcudo"));
        assert_eq!(lvl, Some(29));
        assert_eq!(cur, Some(5590));
        assert_eq!(mx, Some(5750));
    }
}
