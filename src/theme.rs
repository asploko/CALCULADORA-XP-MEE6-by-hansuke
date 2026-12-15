//! Curated Apple-editorial themes (Watch Ultra, Studio Green, Obsidian, Light)
//! and infographic layout modes for CALCULADORA-XP/MEE6 by hansuke.

use eframe::egui::Color32;

use crate::i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartLayout {
    /// Fusion of Option 2 (Apple Fitness Rings) + Option 5 (Keynote Giant Typography)
    UltraRings,
    /// Pure Option 5 (Editorial Apple Keynote Poster)
    KeynotePoster,
    /// Classic Apple Bento Grid (with full daily schedule grid when deadline is active)
    BentoGrid,
}

impl ChartLayout {
    pub const ALL: [ChartLayout; 3] = [
        ChartLayout::UltraRings,
        ChartLayout::KeynotePoster,
        ChartLayout::BentoGrid,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (ChartLayout::UltraRings, Lang::Pt) => "Ultra + Anéis",
            (ChartLayout::UltraRings, Lang::En) => "Ultra Rings",
            (ChartLayout::UltraRings, Lang::Es) => "Ultra Anillos",
            (ChartLayout::KeynotePoster, _) => "Keynote",
            (ChartLayout::BentoGrid, _) => "Bento Grid",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTheme {
    WatchUltra,
    StudioGreen,
    Obsidian,
    Light,
}

impl AppTheme {
    pub const ALL: [AppTheme; 4] = [
        AppTheme::WatchUltra,
        AppTheme::StudioGreen,
        AppTheme::Obsidian,
        AppTheme::Light,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (AppTheme::WatchUltra, _) => "Watch Ultra",
            (AppTheme::StudioGreen, _) => "Studio Green",
            (AppTheme::Obsidian, _) => "Obsidian",
            (AppTheme::Light, Lang::Pt) => "Claro",
            (AppTheme::Light, Lang::En) => "Light",
            (AppTheme::Light, Lang::Es) => "Claro",
        }
    }

    pub fn swatch(self) -> Color32 {
        match self {
            AppTheme::WatchUltra => Color32::from_rgb(255, 90, 31),
            AppTheme::StudioGreen => Color32::from_rgb(52, 199, 89),
            AppTheme::Obsidian => Color32::from_rgb(10, 132, 255),
            AppTheme::Light => Color32::from_rgb(220, 220, 226),
        }
    }

    pub fn matching_chart_theme(self) -> ChartTheme {
        match self {
            AppTheme::WatchUltra => ChartTheme::WatchUltra,
            AppTheme::StudioGreen => ChartTheme::StudioGreen,
            AppTheme::Obsidian => ChartTheme::Obsidian,
            AppTheme::Light => ChartTheme::Light,
        }
    }

    pub fn is_light(self) -> bool {
        matches!(self, AppTheme::Light)
    }

    pub fn palette(self) -> AppPalette {
        match self {
            AppTheme::WatchUltra => AppPalette {
                studio: Color32::from_rgb(5, 6, 7),
                sidebar: Color32::from_rgb(13, 15, 18),
                status_bar: Color32::from_rgb(10, 11, 14),
                preview_frame: Color32::from_rgb(14, 16, 19),
                card: Color32::from_rgb(20, 23, 27),
                input: Color32::from_rgb(28, 31, 37),
                input_hover: Color32::from_rgb(38, 42, 50),
                pill: Color32::from_rgb(30, 34, 40),
                track: Color32::from_rgb(40, 44, 52),
                border: Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                border_strong: Color32::from_rgba_unmultiplied(255, 255, 255, 38),
                text_primary: Color32::from_rgb(248, 249, 250),
                text_secondary: Color32::from_rgb(154, 160, 170),
                text_muted: Color32::from_rgb(108, 114, 124),
                accent: Color32::from_rgb(255, 90, 31),   // International Orange
                red: Color32::from_rgb(255, 69, 58),
                green: Color32::from_rgb(50, 215, 75),
            },
            AppTheme::StudioGreen => AppPalette {
                studio: Color32::from_rgb(6, 10, 8),
                sidebar: Color32::from_rgb(11, 18, 15),
                status_bar: Color32::from_rgb(9, 14, 12),
                preview_frame: Color32::from_rgb(13, 21, 17),
                card: Color32::from_rgb(18, 28, 23),
                input: Color32::from_rgb(25, 38, 32),
                input_hover: Color32::from_rgb(33, 50, 42),
                pill: Color32::from_rgb(27, 42, 35),
                track: Color32::from_rgb(34, 52, 43),
                border: Color32::from_rgba_unmultiplied(180, 235, 205, 24),
                border_strong: Color32::from_rgba_unmultiplied(180, 235, 205, 44),
                text_primary: Color32::from_rgb(246, 252, 248),
                text_secondary: Color32::from_rgb(144, 168, 155),
                text_muted: Color32::from_rgb(102, 126, 114),
                accent: Color32::from_rgb(52, 199, 89),   // Apple Emerald
                red: Color32::from_rgb(255, 69, 58),
                green: Color32::from_rgb(99, 230, 190),
            },
            AppTheme::Obsidian => AppPalette {
                studio: Color32::from_rgb(7, 7, 9),
                sidebar: Color32::from_rgb(14, 14, 17),
                status_bar: Color32::from_rgb(11, 11, 13),
                preview_frame: Color32::from_rgb(13, 13, 16),
                card: Color32::from_rgb(22, 22, 26),
                input: Color32::from_rgb(30, 30, 36),
                input_hover: Color32::from_rgb(42, 42, 50),
                pill: Color32::from_rgb(34, 34, 40),
                track: Color32::from_rgb(38, 38, 44),
                border: Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                border_strong: Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                text_primary: Color32::from_rgb(245, 245, 247),
                text_secondary: Color32::from_rgb(152, 152, 157),
                text_muted: Color32::from_rgb(108, 108, 114),
                accent: Color32::from_rgb(10, 132, 255),
                red: Color32::from_rgb(255, 69, 58),
                green: Color32::from_rgb(48, 209, 88),
            },
            AppTheme::Light => AppPalette {
                studio: Color32::from_rgb(235, 235, 240),
                sidebar: Color32::from_rgb(245, 245, 247),
                status_bar: Color32::from_rgb(242, 242, 247),
                preview_frame: Color32::from_rgb(255, 255, 255),
                card: Color32::from_rgb(255, 255, 255),
                input: Color32::from_rgb(242, 242, 247),
                input_hover: Color32::from_rgb(229, 229, 234),
                pill: Color32::from_rgb(235, 235, 240),
                track: Color32::from_rgb(224, 224, 230),
                border: Color32::from_rgba_unmultiplied(0, 0, 0, 20),
                border_strong: Color32::from_rgba_unmultiplied(0, 0, 0, 38),
                text_primary: Color32::from_rgb(29, 29, 31),
                text_secondary: Color32::from_rgb(99, 99, 102),
                text_muted: Color32::from_rgb(134, 134, 139),
                accent: Color32::from_rgb(0, 113, 227),
                red: Color32::from_rgb(255, 59, 48),
                green: Color32::from_rgb(40, 205, 65),
            },
        }
    }
}

#[derive(Clone, Copy)]
pub struct AppPalette {
    pub studio: Color32,
    pub sidebar: Color32,
    pub status_bar: Color32,
    pub preview_frame: Color32,
    pub card: Color32,
    pub input: Color32,
    pub input_hover: Color32,
    pub pill: Color32,
    pub track: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub red: Color32,
    pub green: Color32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartTheme {
    WatchUltra,
    StudioGreen,
    Obsidian,
    Light,
}

impl ChartTheme {
    pub const ALL: [ChartTheme; 4] = [
        ChartTheme::WatchUltra,
        ChartTheme::StudioGreen,
        ChartTheme::Obsidian,
        ChartTheme::Light,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (ChartTheme::WatchUltra, _) => "Watch Ultra",
            (ChartTheme::StudioGreen, _) => "Studio Green",
            (ChartTheme::Obsidian, _) => "Obsidian",
            (ChartTheme::Light, Lang::Pt) => "Claro",
            (ChartTheme::Light, Lang::En) => "Light",
            (ChartTheme::Light, Lang::Es) => "Claro",
        }
    }

    pub fn swatch(self) -> Color32 {
        match self {
            ChartTheme::WatchUltra => Color32::from_rgb(255, 90, 31),
            ChartTheme::StudioGreen => Color32::from_rgb(52, 199, 89),
            ChartTheme::Obsidian => Color32::from_rgb(10, 132, 255),
            ChartTheme::Light => Color32::from_rgb(220, 220, 226),
        }
    }

    pub fn palette(self) -> ChartPalette {
        match self {
            ChartTheme::WatchUltra => ChartPalette {
                bg: (0, 0, 0, 255),
                card: (18, 20, 23, 255),
                tile: (26, 29, 34, 255),
                tile_today: (34, 38, 44, 255),
                track: (40, 44, 50, 255),
                avatar_bg: (28, 31, 36, 255),
                hairline: (255, 255, 255, 22),
                hairline_strong: (255, 255, 255, 42),
                text_primary: (255, 255, 255, 255),
                text_soft: (230, 234, 240, 255),
                text_secondary: (146, 152, 162, 255),
                text_muted: (102, 108, 118, 255),
                primary_accent: (255, 90, 31, 255),   // International Orange
                secondary_accent: (50, 215, 75, 255), // Technical Green
                tertiary_accent: (100, 210, 255, 255), // Ice Cyan
                red: (255, 69, 58, 255),
                green: (50, 215, 75, 255),
                orange: (255, 179, 64, 255),
                pill_alpha: 38,
            },
            ChartTheme::StudioGreen => ChartPalette {
                bg: (8, 13, 11, 255),
                card: (17, 26, 22, 255),
                tile: (24, 36, 31, 255),
                tile_today: (30, 46, 39, 255),
                track: (32, 48, 40, 255),
                avatar_bg: (24, 38, 32, 255),
                hairline: (180, 225, 200, 28),
                hairline_strong: (180, 225, 200, 52),
                text_primary: (248, 252, 250, 255),
                text_soft: (224, 240, 232, 255),
                text_secondary: (140, 162, 150, 255),
                text_muted: (98, 120, 108, 255),
                primary_accent: (52, 199, 89, 255),    // Apple Emerald
                secondary_accent: (99, 230, 190, 255), // Soft Mint
                tertiary_accent: (99, 230, 190, 255),
                red: (255, 69, 58, 255),
                green: (52, 199, 89, 255),
                orange: (255, 179, 64, 255),
                pill_alpha: 38,
            },
            ChartTheme::Obsidian => ChartPalette {
                bg: (0, 0, 0, 255),
                card: (17, 17, 17, 255),
                tile: (24, 24, 26, 255),
                tile_today: (28, 28, 31, 255),
                track: (36, 36, 38, 255),
                avatar_bg: (28, 28, 30, 255),
                hairline: (255, 255, 255, 20),
                hairline_strong: (255, 255, 255, 38),
                text_primary: (255, 255, 255, 255),
                text_soft: (229, 229, 234, 255),
                text_secondary: (142, 142, 147, 255),
                text_muted: (99, 99, 102, 255),
                primary_accent: (10, 132, 255, 255),
                secondary_accent: (48, 209, 88, 255),
                tertiary_accent: (100, 210, 255, 255),
                red: (255, 69, 58, 255),
                green: (48, 209, 88, 255),
                orange: (255, 159, 10, 255),
                pill_alpha: 36,
            },
            ChartTheme::Light => ChartPalette {
                bg: (245, 245, 247, 255),
                card: (255, 255, 255, 255),
                tile: (245, 245, 247, 255),
                tile_today: (236, 243, 255, 255),
                track: (229, 229, 234, 255),
                avatar_bg: (235, 235, 240, 255),
                hairline: (0, 0, 0, 20),
                hairline_strong: (0, 0, 0, 40),
                text_primary: (29, 29, 31, 255),
                text_soft: (58, 58, 60, 255),
                text_secondary: (110, 110, 115, 255),
                text_muted: (142, 142, 147, 255),
                primary_accent: (0, 113, 227, 255),
                secondary_accent: (36, 178, 62, 255),
                tertiary_accent: (0, 113, 227, 255),
                red: (255, 59, 48, 255),
                green: (36, 178, 62, 255),
                orange: (235, 138, 0, 255),
                pill_alpha: 28,
            },
        }
    }
}

#[derive(Clone, Copy)]
pub struct ChartPalette {
    pub bg: (u8, u8, u8, u8),
    pub card: (u8, u8, u8, u8),
    pub tile: (u8, u8, u8, u8),
    pub tile_today: (u8, u8, u8, u8),
    pub track: (u8, u8, u8, u8),
    pub avatar_bg: (u8, u8, u8, u8),
    pub hairline: (u8, u8, u8, u8),
    pub hairline_strong: (u8, u8, u8, u8),
    pub text_primary: (u8, u8, u8, u8),
    pub text_soft: (u8, u8, u8, u8),
    pub text_secondary: (u8, u8, u8, u8),
    pub text_muted: (u8, u8, u8, u8),
    pub primary_accent: (u8, u8, u8, u8),
    pub secondary_accent: (u8, u8, u8, u8),
    pub tertiary_accent: (u8, u8, u8, u8),
    pub red: (u8, u8, u8, u8),
    pub green: (u8, u8, u8, u8),
    pub orange: (u8, u8, u8, u8),
    pub pill_alpha: u8,
}
