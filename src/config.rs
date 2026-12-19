//! Persistência automática de configurações da Dynamic Island em %APPDATA%.

use std::fs;
use std::path::PathBuf;

use crate::i18n::Lang;
use crate::island_theme::{IslandPosition, IslandShape, IslandTheme, SpectrumStyle};
use crate::math::Milestone;
use crate::sound::AlertSound;
use crate::spring::AnimStyle;
use crate::theme::{ChartLayout, ChartTheme, ExportFormat};

#[derive(Debug, Clone)]
pub struct IslandConfig {
    pub lang: Lang,
    pub island_theme: IslandTheme,
    pub island_shape: IslandShape,
    pub island_position: IslandPosition,
    pub anim_style: AnimStyle,
    pub spectrum_style: SpectrumStyle,
    pub chart_theme: ChartTheme,
    pub chart_layout: ChartLayout,
    pub export_format: ExportFormat,
    pub alert_sound: AlertSound,
    pub confirm_message: bool,
    pub sound_enabled: bool,
    pub auto_add_xp: bool,
    pub hover_expand: bool,
    pub free_position: Option<(i32, i32)>,
    pub run_on_startup: bool,
    pub island_opacity: f32,
    pub discord_guild_id: String,
    pub progress: crate::progress::Progress,
    pub rank_cache: crate::mee6_api::RankCache,
    pub rank_hint: Option<usize>,
    pub discord_user_query: String,
    pub auto_sync_discord: bool,
    pub username: String,
    pub current_level: u32,
    pub current_xp: u64,
    pub target_level: u32,
    pub schedule_mode: u8,
    pub deadline_day: u32,
    pub deadline_month: u32,
    pub deadline_year: i32,
    pub deadline_hour: u32,
    pub deadline_minute: u32,
    pub daily_hours: f32,
    pub milestones: Vec<Milestone>,
}

impl Default for IslandConfig {
    fn default() -> Self {
        Self {
            lang: Lang::Pt,
            island_theme: IslandTheme::Obsidian,
            island_shape: IslandShape::Pill,
            island_position: IslandPosition::TopCenter,
            anim_style: AnimStyle::Smooth,
            spectrum_style: SpectrumStyle::Bars,
            chart_theme: ChartTheme::Obsidian,
            chart_layout: ChartLayout::UltraRings,
            export_format: ExportFormat::Wide16x9,
            alert_sound: AlertSound::AppleChime,
            confirm_message: true,
            sound_enabled: true,
            auto_add_xp: true,
            hover_expand: true,
            free_position: None,
            run_on_startup: true,
            island_opacity: 0.96,
            discord_guild_id: String::new(),
            progress: Default::default(),
            rank_cache: Default::default(),
            rank_hint: None,
            discord_user_query: String::new(),
            auto_sync_discord: true,
            username: "hansuke".to_string(),
            current_level: 10,
            current_xp: 750,
            target_level: 30,
            schedule_mode: 0,
            deadline_day: 31,
            deadline_month: 12,
            deadline_year: 2026,
            deadline_hour: 23,
            deadline_minute: 59,
            daily_hours: 2.0,
            milestones: vec![
                Milestone {
                    level: 20,
                    name: "Ativo".to_string(),
                },
                Milestone {
                    level: 30,
                    name: "Veterano".to_string(),
                },
            ],
        }
    }
}

pub(crate) fn config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|base| {
        PathBuf::from(base)
            .join("MEE6-Dynamic-Island-by-hansuke")
            .join("settings.ini")
    })
}

pub fn load_config() -> IslandConfig {
    let Some(path) = config_path() else {
        return IslandConfig::default();
    };
    match fs::read_to_string(&path) {
        Ok(text) => parse_ini(&text),
        Err(_) => IslandConfig::default(),
    }
}

pub fn save_config(cfg: &IslandConfig) -> std::io::Result<()> {
    use std::io::Write;
    let path = config_path().ok_or(std::io::ErrorKind::NotFound)?;
    let parent = path.parent().ok_or(std::io::ErrorKind::NotFound)?;
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(serialize_ini(cfg).as_bytes())?;
    file.persist(path)?;
    Ok(())
}

fn lang_id(l: Lang) -> &'static str {
    match l {
        Lang::Pt => "pt",
        Lang::En => "en",
        Lang::Es => "es",
    }
}

fn lang_from_id(s: &str) -> Option<Lang> {
    match s.trim().to_ascii_lowercase().as_str() {
        "pt" => Some(Lang::Pt),
        "en" => Some(Lang::En),
        "es" => Some(Lang::Es),
        _ => None,
    }
}

fn chart_theme_id(t: ChartTheme) -> &'static str {
    match t {
        ChartTheme::Obsidian => "obsidian",
        ChartTheme::WatchUltra => "watch_ultra",
        ChartTheme::DesertTitanium => "desert_titanium",
        ChartTheme::VisionOs => "vision_os",
        ChartTheme::Midnight => "midnight",
        ChartTheme::Light => "light",
    }
}

fn chart_theme_from_id(s: &str) -> Option<ChartTheme> {
    match s.trim().to_ascii_lowercase().as_str() {
        "obsidian" => Some(ChartTheme::Obsidian),
        "watch_ultra" => Some(ChartTheme::WatchUltra),
        "desert_titanium" => Some(ChartTheme::DesertTitanium),
        "vision_os" => Some(ChartTheme::VisionOs),
        "midnight" => Some(ChartTheme::Midnight),
        "light" => Some(ChartTheme::Light),
        _ => None,
    }
}

fn chart_layout_id(l: ChartLayout) -> &'static str {
    match l {
        ChartLayout::UltraRings => "ultra_rings",
        ChartLayout::KeynotePoster => "keynote",
        ChartLayout::BentoGrid => "bento",
    }
}

fn chart_layout_from_id(s: &str) -> Option<ChartLayout> {
    match s.trim().to_ascii_lowercase().as_str() {
        "ultra_rings" => Some(ChartLayout::UltraRings),
        "keynote" => Some(ChartLayout::KeynotePoster),
        "bento" => Some(ChartLayout::BentoGrid),
        _ => None,
    }
}

fn export_format_id(f: ExportFormat) -> &'static str {
    match f {
        ExportFormat::Wide16x9 => "16x9",
        ExportFormat::Square1x1 => "1x1",
    }
}

fn export_format_from_id(s: &str) -> Option<ExportFormat> {
    match s.trim().to_ascii_lowercase().as_str() {
        "16x9" => Some(ExportFormat::Wide16x9),
        "1x1" => Some(ExportFormat::Square1x1),
        _ => None,
    }
}

fn alert_sound_id(s: AlertSound) -> &'static str {
    match s {
        AlertSound::AppleChime => "apple_chime",
        AlertSound::LoudHorn => "loud_horn",
        AlertSound::ZenBell => "zen_bell",
        AlertSound::LevelUp => "level_up",
        AlertSound::SubtlePing => "subtle_ping",
    }
}

fn alert_sound_from_id(s: &str) -> Option<AlertSound> {
    match s.trim().to_ascii_lowercase().as_str() {
        "apple_chime" => Some(AlertSound::AppleChime),
        "loud_horn" => Some(AlertSound::LoudHorn),
        "zen_bell" => Some(AlertSound::ZenBell),
        "level_up" => Some(AlertSound::LevelUp),
        "subtle_ping" => Some(AlertSound::SubtlePing),
        _ => None,
    }
}

fn serialize_ini(cfg: &IslandConfig) -> String {
    let mut out = String::with_capacity(512);
    out.push_str(&format!("lang={}\n", lang_id(cfg.lang)));
    out.push_str(&format!("island_theme={}\n", cfg.island_theme.id()));
    out.push_str(&format!("island_shape={}\n", cfg.island_shape.id()));
    out.push_str(&format!("island_position={}\n", cfg.island_position.id()));
    out.push_str(&format!("anim_style={}\n", cfg.anim_style.id()));
    out.push_str(&format!("spectrum_style={}\n", cfg.spectrum_style.id()));
    out.push_str(&format!(
        "chart_theme={}\n",
        chart_theme_id(cfg.chart_theme)
    ));
    out.push_str(&format!(
        "chart_layout={}\n",
        chart_layout_id(cfg.chart_layout)
    ));
    out.push_str(&format!(
        "export_format={}\n",
        export_format_id(cfg.export_format)
    ));
    out.push_str(&format!(
        "alert_sound={}\n",
        alert_sound_id(cfg.alert_sound)
    ));
    out.push_str(&format!("confirm_message={}\n", cfg.confirm_message));
    out.push_str(&format!("sound_enabled={}\n", cfg.sound_enabled));
    out.push_str(&format!("auto_add_xp={}\n", cfg.auto_add_xp));
    out.push_str(&format!("hover_expand={}\n", cfg.hover_expand));
    if let Some((x, y)) = cfg.free_position {
        out.push_str(&format!("free_position={x},{y}\n"));
    }
    out.push_str(&format!("run_on_startup={}\n", cfg.run_on_startup));
    out.push_str(&format!("island_opacity={:.2}\n", cfg.island_opacity));
    out.push_str(&format!(
        "discord_guild_id={}\n",
        cfg.discord_guild_id.replace(['\r', '\n'], "")
    ));
    if let Ok(json) = serde_json::to_string(&cfg.progress) {
        out.push_str(&format!("progress={json}\n"));
    }
    cfg.rank_cache.save(&mut out);
    if let Some(rank) = cfg.rank_hint {
        out.push_str(&format!("rank_hint={rank}\n"));
    }
    out.push_str(&format!(
        "discord_user_query={}\n",
        cfg.discord_user_query.replace(['\r', '\n'], "")
    ));
    out.push_str(&format!("auto_sync_discord={}\n", cfg.auto_sync_discord));
    out.push_str(&format!(
        "username={}\n",
        cfg.username.replace(['\r', '\n'], " ")
    ));
    out.push_str(&format!("current_level={}\n", cfg.current_level));
    out.push_str(&format!("current_xp={}\n", cfg.current_xp));
    out.push_str(&format!("target_level={}\n", cfg.target_level));
    out.push_str(&format!("schedule_mode={}\n", cfg.schedule_mode));
    out.push_str(&format!("deadline_day={}\n", cfg.deadline_day));
    out.push_str(&format!("deadline_month={}\n", cfg.deadline_month));
    out.push_str(&format!("deadline_year={}\n", cfg.deadline_year));
    out.push_str(&format!("deadline_hour={}\n", cfg.deadline_hour));
    out.push_str(&format!("deadline_minute={}\n", cfg.deadline_minute));
    out.push_str(&format!("daily_hours={:.2}\n", cfg.daily_hours));
    let ms = cfg
        .milestones
        .iter()
        .map(|m| {
            format!(
                "{}:{}",
                m.level,
                m.name.replace([';', ':', '\r', '\n'], " ")
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    out.push_str(&format!("milestones={ms}\n"));
    out
}

fn parse_ini(text: &str) -> IslandConfig {
    let mut cfg = IslandConfig::default();
    let mut has_ms_key = false;
    for raw in text.lines() {
        let Some((k, v)) = raw.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim();
        match k {
            "lang" => {
                if let Some(x) = lang_from_id(v) {
                    cfg.lang = x;
                }
            }
            "island_theme" => {
                if let Some(x) = IslandTheme::from_id(v) {
                    cfg.island_theme = x;
                }
            }
            "island_shape" => {
                if let Some(x) = IslandShape::from_id(v) {
                    cfg.island_shape = x;
                }
            }
            "island_position" => {
                if let Some(x) = IslandPosition::from_id(v) {
                    cfg.island_position = x;
                }
            }
            "anim_style" => {
                if let Some(x) = AnimStyle::from_id(v) {
                    cfg.anim_style = x;
                }
            }
            "spectrum_style" => {
                if let Some(x) = SpectrumStyle::from_id(v) {
                    cfg.spectrum_style = x;
                }
            }
            "chart_theme" => {
                if let Some(x) = chart_theme_from_id(v) {
                    cfg.chart_theme = x;
                }
            }
            "chart_layout" => {
                if let Some(x) = chart_layout_from_id(v) {
                    cfg.chart_layout = x;
                }
            }
            "export_format" => {
                if let Some(x) = export_format_from_id(v) {
                    cfg.export_format = x;
                }
            }
            "alert_sound" => {
                if let Some(x) = alert_sound_from_id(v) {
                    cfg.alert_sound = x;
                }
            }
            "confirm_message" => cfg.confirm_message = v == "true",
            "sound_enabled" => {
                if let Ok(b) = v.parse::<bool>() {
                    cfg.sound_enabled = b;
                }
            }
            "auto_add_xp" => {
                if let Ok(b) = v.parse::<bool>() {
                    cfg.auto_add_xp = b;
                }
            }
            "hover_expand" => {
                if let Ok(b) = v.parse::<bool>() {
                    cfg.hover_expand = b;
                }
            }
            "free_position" => {
                cfg.free_position = v
                    .split_once(',')
                    .and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))
            }
            "run_on_startup" => {
                if let Ok(b) = v.parse::<bool>() {
                    cfg.run_on_startup = b;
                }
            }
            "island_opacity" => {
                if let Ok(f) = v.parse::<f32>() {
                    cfg.island_opacity = f.clamp(0.70, 1.0);
                }
            }
            "discord_guild_id" => cfg.discord_guild_id = v.to_string(),
            "progress" => cfg.progress = serde_json::from_str(v).unwrap_or_default(),
            "rank_cache" => cfg.rank_cache.load(v),
            "rank_hint" => cfg.rank_hint = crate::mee6_api::rank_hint(v),
            "discord_user_query" => cfg.discord_user_query = v.to_string(),
            "auto_sync_discord" => {
                if let Ok(b) = v.parse::<bool>() {
                    cfg.auto_sync_discord = b;
                }
            }
            "username" => {
                if !v.is_empty() {
                    cfg.username = v.to_string();
                }
            }
            "current_level" => {
                if let Ok(n) = v.parse::<u32>() {
                    cfg.current_level = n.min(999);
                }
            }
            "current_xp" => {
                if let Ok(n) = v.parse::<u64>() {
                    cfg.current_xp = n;
                }
            }
            "target_level" => {
                if let Ok(n) = v.parse::<u32>() {
                    cfg.target_level = n.min(999);
                }
            }
            "schedule_mode" => {
                if let Ok(n) = v.parse::<u8>() {
                    cfg.schedule_mode = n.min(2);
                }
            }
            "deadline_day" => {
                if let Ok(n) = v.parse::<u32>() {
                    cfg.deadline_day = n.clamp(1, 31);
                }
            }
            "deadline_month" => {
                if let Ok(n) = v.parse::<u32>() {
                    cfg.deadline_month = n.clamp(1, 12);
                }
            }
            "deadline_year" => {
                if let Ok(n) = v.parse::<i32>() {
                    cfg.deadline_year = n.clamp(2024, 2100);
                }
            }
            "deadline_hour" => {
                if let Ok(n) = v.parse::<u32>() {
                    cfg.deadline_hour = n.min(23);
                }
            }
            "deadline_minute" => {
                if let Ok(n) = v.parse::<u32>() {
                    cfg.deadline_minute = n.min(59);
                }
            }
            "daily_hours" => {
                if let Ok(f) = v.parse::<f32>() {
                    cfg.daily_hours = f.clamp(0.25, 24.0);
                }
            }
            "milestones" => {
                has_ms_key = true;
                cfg.milestones.clear();
                for entry in v.split(';').filter(|s| !s.trim().is_empty()) {
                    if let Some((lvl_s, name)) = entry.split_once(':') {
                        if let Ok(lvl) = lvl_s.trim().parse::<u32>() {
                            let clean = name.trim();
                            if !clean.is_empty() {
                                cfg.milestones.push(Milestone {
                                    level: lvl.min(999),
                                    name: clean.to_string(),
                                });
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if !has_ms_key && cfg.milestones.is_empty() {
        cfg.milestones = IslandConfig::default().milestones;
    }
    cfg.progress.active = cfg.progress.active.filter(|&i| {
        cfg.progress.profiles.get(i).is_some_and(|p| {
            crate::mee6_api::extract_guild_id(&cfg.discord_guild_id).as_deref()
                == Some(p.guild.as_str())
        })
    });
    cfg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_progress_defaults_and_invalid_selection() {
        let old = parse_ini("target_level=20");
        assert_eq!(old.progress.size, 1);
        assert!(!old.progress.game);
        assert!(parse_ini(r#"progress={"active":55}"#)
            .progress
            .active
            .is_none());
    }

    #[test]
    fn test_island_config_roundtrip() {
        let mut cfg = IslandConfig::default();
        cfg.island_theme = IslandTheme::Nord;
        cfg.island_shape = IslandShape::Notch;
        cfg.anim_style = AnimStyle::Snappy;
        cfg.progress.size = 2;
        cfg.progress.game = true;
        cfg.progress.month = true;
        cfg.rank_cache
            .remember("123456789012345678", "@Example", 510123);
        cfg.confirm_message = true;
        cfg.rank_hint = Some(510123);
        cfg.free_position = Some((315, 180));
        let parsed = parse_ini(&serialize_ini(&cfg));
        assert_eq!(parsed.island_theme, IslandTheme::Nord);
        assert_eq!(parsed.island_shape, IslandShape::Notch);
        assert_eq!(parsed.anim_style, AnimStyle::Snappy);
        assert_eq!(parsed.progress.size, 2);
        assert!(parsed.progress.game && parsed.progress.month);
        assert_eq!(
            parsed.rank_cache.lookup("123456789012345678", "example"),
            Some(510123)
        );
        assert!(parsed.confirm_message);
        assert!(parse_ini("").confirm_message);
        assert!(!parse_ini("confirm_message=false").confirm_message);
        assert_eq!(parsed.rank_hint, cfg.rank_hint);
        assert_eq!(parsed.free_position, cfg.free_position);
    }
}
