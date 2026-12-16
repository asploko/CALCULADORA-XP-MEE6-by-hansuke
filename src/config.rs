//! Zero-dependency persistent settings storage in `%APPDATA%\CALCULADORA-XP-MEE6-by-hansuke\settings.ini`.

use std::fs;
use std::path::PathBuf;

use crate::i18n::Lang;
use crate::math::Milestone;
use crate::sound::AlertSound;
use crate::theme::{AppTheme, ChartLayout, ChartTheme, ExportFormat};

#[derive(Debug, Clone)]
pub struct SavedConfig {
    pub lang: Lang,
    pub app_theme: AppTheme,
    pub chart_theme: ChartTheme,
    pub separate_png_theme: bool,
    pub chart_layout: ChartLayout,
    pub export_format: ExportFormat,
    pub alert_sound: AlertSound,
    pub reminder_sound: bool,
    pub auto_add_xp: bool,
    pub username: String,
    pub current_level: u32,
    pub current_level_xp: u64,
    pub target_level: u32,
    pub daily_hours: f32,
    pub milestones: Vec<Milestone>,
}

impl Default for SavedConfig {
    fn default() -> Self {
        Self {
            lang: Lang::Pt,
            app_theme: AppTheme::Obsidian,
            chart_theme: ChartTheme::Obsidian,
            separate_png_theme: false,
            chart_layout: ChartLayout::UltraRings,
            export_format: ExportFormat::Wide16x9,
            alert_sound: AlertSound::AppleChime,
            reminder_sound: true,
            auto_add_xp: false,
            username: "Player".to_string(),
            current_level: 45,
            current_level_xp: 7780,
            target_level: 60,
            daily_hours: 2.0,
            milestones: Vec::new(),
        }
    }
}

fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))?;
    Some(base.join("CALCULADORA-XP-MEE6-by-hansuke").join("settings.ini"))
}

pub fn load_config() -> SavedConfig {
    let Some(path) = config_path() else {
        return SavedConfig::default();
    };
    let Ok(text) = fs::read_to_string(path) else {
        return SavedConfig::default();
    };
    parse_config(&text)
}

pub fn save_config(cfg: &SavedConfig) {
    let Some(path) = config_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, serialize_config(cfg));
}

pub fn serialize_config(cfg: &SavedConfig) -> String {
    let mut lines = Vec::with_capacity(20);
    lines.push(format!(
        "lang={}",
        match cfg.lang {
            Lang::Pt => "pt",
            Lang::En => "en",
            Lang::Es => "es",
        }
    ));
    lines.push(format!("app_theme={}", app_theme_to_str(cfg.app_theme)));
    lines.push(format!("chart_theme={}", chart_theme_to_str(cfg.chart_theme)));
    lines.push(format!("separate_png_theme={}", cfg.separate_png_theme));
    lines.push(format!(
        "chart_layout={}",
        match cfg.chart_layout {
            ChartLayout::UltraRings => "ultra_rings",
            ChartLayout::KeynotePoster => "keynote",
            ChartLayout::BentoGrid => "bento",
        }
    ));
    lines.push(format!(
        "export_format={}",
        match cfg.export_format {
            ExportFormat::Wide16x9 => "16x9",
            ExportFormat::Square1x1 => "1x1",
        }
    ));
    lines.push(format!(
        "alert_sound={}",
        match cfg.alert_sound {
            AlertSound::AppleChime => "apple_chime",
            AlertSound::LoudHorn => "loud_horn",
            AlertSound::ZenBell => "zen_bell",
            AlertSound::LevelUp => "level_up",
            AlertSound::SubtlePing => "subtle_ping",
        }
    ));
    lines.push(format!("reminder_sound={}", cfg.reminder_sound));
    lines.push(format!("auto_add_xp={}", cfg.auto_add_xp));
    lines.push(format!("username={}", cfg.username.replace(['\r', '\n'], "")));
    lines.push(format!("current_level={}", cfg.current_level));
    lines.push(format!("current_level_xp={}", cfg.current_level_xp));
    lines.push(format!("target_level={}", cfg.target_level));
    lines.push(format!("daily_hours={:.2}", cfg.daily_hours));
    for m in &cfg.milestones {
        let safe_name = m.name.replace(['\r', '\n', '|'], " ");
        lines.push(format!("milestone={}|{}", m.level, safe_name.trim()));
    }
    lines.join("\n")
}

pub fn parse_config(text: &str) -> SavedConfig {
    let mut cfg = SavedConfig::default();
    for raw_line in text.lines() {
        let Some((k, v)) = raw_line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "lang" => {
                cfg.lang = match val {
                    "en" => Lang::En,
                    "es" => Lang::Es,
                    _ => Lang::Pt,
                };
            }
            "app_theme" => cfg.app_theme = str_to_app_theme(val),
            "chart_theme" => cfg.chart_theme = str_to_chart_theme(val),
            "separate_png_theme" => cfg.separate_png_theme = val == "true",
            "chart_layout" => {
                cfg.chart_layout = match val {
                    "keynote" => ChartLayout::KeynotePoster,
                    "bento" => ChartLayout::BentoGrid,
                    _ => ChartLayout::UltraRings,
                };
            }
            "export_format" => {
                cfg.export_format = match val {
                    "1x1" => ExportFormat::Square1x1,
                    _ => ExportFormat::Wide16x9,
                };
            }
            "alert_sound" => {
                cfg.alert_sound = match val {
                    "loud_horn" => AlertSound::LoudHorn,
                    "zen_bell" => AlertSound::ZenBell,
                    "level_up" => AlertSound::LevelUp,
                    "subtle_ping" => AlertSound::SubtlePing,
                    _ => AlertSound::AppleChime,
                };
            }
            "reminder_sound" => cfg.reminder_sound = val != "false",
            "auto_add_xp" => cfg.auto_add_xp = val == "true",
            "username" => {
                if !val.is_empty() {
                    cfg.username = val.to_string();
                }
            }
            "current_level" => {
                if let Ok(n) = val.parse::<u32>() {
                    cfg.current_level = n.min(999);
                }
            }
            "current_level_xp" => {
                if let Ok(n) = val.parse::<u64>() {
                    cfg.current_level_xp = n;
                }
            }
            "target_level" => {
                if let Ok(n) = val.parse::<u32>() {
                    cfg.target_level = n.min(999);
                }
            }
            "daily_hours" => {
                if let Ok(h) = val.parse::<f32>() {
                    cfg.daily_hours = h.clamp(0.25, 24.0);
                }
            }
            "milestone" => {
                if let Some((lvl_s, name)) = val.split_once('|') {
                    if let Ok(lvl) = lvl_s.trim().parse::<u32>() {
                        if cfg.milestones.len() < 6 {
                            cfg.milestones.push(Milestone {
                                level: lvl.min(999),
                                name: name.trim().to_string(),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    cfg
}

fn app_theme_to_str(t: AppTheme) -> &'static str {
    match t {
        AppTheme::Obsidian => "obsidian",
        AppTheme::WatchUltra => "watch_ultra",
        AppTheme::DesertTitanium => "desert_titanium",
        AppTheme::VisionOs => "vision_os",
        AppTheme::Midnight => "midnight",
        AppTheme::Light => "light",
    }
}

fn str_to_app_theme(s: &str) -> AppTheme {
    match s {
        "watch_ultra" => AppTheme::WatchUltra,
        "desert_titanium" => AppTheme::DesertTitanium,
        "vision_os" => AppTheme::VisionOs,
        "midnight" => AppTheme::Midnight,
        "light" => AppTheme::Light,
        _ => AppTheme::Obsidian,
    }
}

fn chart_theme_to_str(t: ChartTheme) -> &'static str {
    match t {
        ChartTheme::Obsidian => "obsidian",
        ChartTheme::WatchUltra => "watch_ultra",
        ChartTheme::DesertTitanium => "desert_titanium",
        ChartTheme::VisionOs => "vision_os",
        ChartTheme::Midnight => "midnight",
        ChartTheme::Light => "light",
    }
}

fn str_to_chart_theme(s: &str) -> ChartTheme {
    match s {
        "watch_ultra" => ChartTheme::WatchUltra,
        "desert_titanium" => ChartTheme::DesertTitanium,
        "vision_os" => ChartTheme::VisionOs,
        "midnight" => ChartTheme::Midnight,
        "light" => ChartTheme::Light,
        _ => ChartTheme::Obsidian,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_roundtrip() {
        let mut cfg = SavedConfig::default();
        cfg.lang = Lang::En;
        cfg.app_theme = AppTheme::WatchUltra;
        cfg.export_format = ExportFormat::Square1x1;
        cfg.alert_sound = AlertSound::LoudHorn;
        cfg.auto_add_xp = true;
        cfg.milestones.push(Milestone {
            level: 50,
            name: "Ouro".into(),
        });
        let raw = serialize_config(&cfg);
        let parsed = parse_config(&raw);
        assert_eq!(parsed.lang, Lang::En);
        assert_eq!(parsed.app_theme, AppTheme::WatchUltra);
        assert_eq!(parsed.export_format, ExportFormat::Square1x1);
        assert_eq!(parsed.alert_sound, AlertSound::LoudHorn);
        assert!(parsed.auto_add_xp);
        assert_eq!(parsed.milestones.len(), 1);
        assert_eq!(parsed.milestones[0].level, 50);
    }
}
