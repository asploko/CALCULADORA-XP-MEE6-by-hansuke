//! Curated Apple-editorial themes for both the desktop App UI and the 1920x1080 PNG infographic.

use eframe::egui::Color32;

use crate::i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTheme {
    Dark,
    Light,
    Midnight,
    Graphite,
}

impl AppTheme {
    pub const ALL: [AppTheme; 4] = [
        AppTheme::Dark,
        AppTheme::Light,
        AppTheme::Midnight,
        AppTheme::Graphite,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (AppTheme::Dark, Lang::Pt) => "Escuro",
            (AppTheme::Dark, Lang::En) => "Dark",
            (AppTheme::Dark, Lang::Es) => "Oscuro",
            (AppTheme::Light, Lang::Pt) => "Claro",
            (AppTheme::Light, Lang::En) => "Light",
            (AppTheme::Light, Lang::Es) => "Claro",
            (AppTheme::Midnight, _) => "Midnight",
            (AppTheme::Graphite, Lang::Pt) => "Grafite",
            (AppTheme::Graphite, Lang::En) => "Graphite",
            (AppTheme::Graphite, Lang::Es) => "Grafito",
        }
    }

    pub fn is_light(self) -> bool {
        matches!(self, AppTheme::Light)
    }

    pub fn palette(self) -> AppPalette {
        match self {
            AppTheme::Dark => AppPalette {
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
                blue: Color32::from_rgb(10, 132, 255),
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
                blue: Color32::from_rgb(0, 122, 255),
                red: Color32::from_rgb(255, 59, 48),
                green: Color32::from_rgb(40, 205, 65),
            },
            AppTheme::Midnight => AppPalette {
                studio: Color32::from_rgb(5, 8, 18),
                sidebar: Color32::from_rgb(10, 15, 30),
                status_bar: Color32::from_rgb(8, 12, 24),
                preview_frame: Color32::from_rgb(11, 17, 34),
                card: Color32::from_rgb(16, 24, 44),
                input: Color32::from_rgb(23, 34, 60),
                input_hover: Color32::from_rgb(31, 46, 78),
                pill: Color32::from_rgb(24, 36, 62),
                track: Color32::from_rgb(30, 44, 74),
                border: Color32::from_rgba_unmultiplied(148, 185, 255, 24),
                border_strong: Color32::from_rgba_unmultiplied(148, 185, 255, 44),
                text_primary: Color32::from_rgb(242, 246, 255),
                text_secondary: Color32::from_rgb(148, 163, 194),
                text_muted: Color32::from_rgb(102, 118, 148),
                blue: Color32::from_rgb(56, 152, 255),
                red: Color32::from_rgb(255, 79, 68),
                green: Color32::from_rgb(48, 209, 88),
            },
            AppTheme::Graphite => AppPalette {
                studio: Color32::from_rgb(16, 17, 20),
                sidebar: Color32::from_rgb(22, 24, 29),
                status_bar: Color32::from_rgb(19, 20, 24),
                preview_frame: Color32::from_rgb(24, 26, 32),
                card: Color32::from_rgb(31, 34, 41),
                input: Color32::from_rgb(40, 44, 53),
                input_hover: Color32::from_rgb(50, 55, 66),
                pill: Color32::from_rgb(42, 46, 56),
                track: Color32::from_rgb(48, 52, 62),
                border: Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                border_strong: Color32::from_rgba_unmultiplied(255, 255, 255, 38),
                text_primary: Color32::from_rgb(244, 244, 246),
                text_secondary: Color32::from_rgb(162, 166, 176),
                text_muted: Color32::from_rgb(118, 122, 132),
                blue: Color32::from_rgb(10, 132, 255),
                red: Color32::from_rgb(255, 69, 58),
                green: Color32::from_rgb(48, 209, 88),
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
    pub blue: Color32,
    pub red: Color32,
    pub green: Color32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartTheme {
    Obsidian,
    Snow,
    Midnight,
    Graphite,
}

impl ChartTheme {
    pub const ALL: [ChartTheme; 4] = [
        ChartTheme::Obsidian,
        ChartTheme::Snow,
        ChartTheme::Midnight,
        ChartTheme::Graphite,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (ChartTheme::Obsidian, _) => "Obsidian",
            (ChartTheme::Snow, Lang::Pt) => "Claro",
            (ChartTheme::Snow, Lang::En) => "Light",
            (ChartTheme::Snow, Lang::Es) => "Claro",
            (ChartTheme::Midnight, _) => "Midnight",
            (ChartTheme::Graphite, Lang::Pt) => "Grafite",
            (ChartTheme::Graphite, Lang::En) => "Graphite",
            (ChartTheme::Graphite, Lang::Es) => "Grafito",
        }
    }

    pub fn palette(self) -> ChartPalette {
        match self {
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
                blue: (10, 132, 255, 255),
                red: (255, 69, 58, 255),
                green: (48, 209, 88, 255),
                orange: (255, 159, 10, 255),
                pill_alpha: 36,
            },
            ChartTheme::Snow => ChartPalette {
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
                blue: (0, 122, 255, 255),
                red: (255, 59, 48, 255),
                green: (36, 178, 62, 255),
                orange: (235, 138, 0, 255),
                pill_alpha: 28,
            },
            ChartTheme::Midnight => ChartPalette {
                bg: (5, 8, 18, 255),
                card: (13, 20, 38, 255),
                tile: (20, 30, 54, 255),
                tile_today: (25, 38, 68, 255),
                track: (30, 44, 74, 255),
                avatar_bg: (22, 34, 60, 255),
                hairline: (148, 185, 255, 26),
                hairline_strong: (148, 185, 255, 52),
                text_primary: (255, 255, 255, 255),
                text_soft: (224, 234, 255, 255),
                text_secondary: (144, 162, 196, 255),
                text_muted: (102, 118, 150, 255),
                blue: (56, 152, 255, 255),
                red: (255, 79, 68, 255),
                green: (48, 209, 88, 255),
                orange: (255, 159, 10, 255),
                pill_alpha: 38,
            },
            ChartTheme::Graphite => ChartPalette {
                bg: (18, 19, 22, 255),
                card: (28, 30, 35, 255),
                tile: (36, 39, 46, 255),
                tile_today: (44, 48, 56, 255),
                track: (52, 56, 66, 255),
                avatar_bg: (40, 44, 52, 255),
                hairline: (255, 255, 255, 22),
                hairline_strong: (255, 255, 255, 42),
                text_primary: (255, 255, 255, 255),
                text_soft: (232, 234, 238, 255),
                text_secondary: (158, 162, 172, 255),
                text_muted: (116, 120, 130, 255),
                blue: (10, 132, 255, 255),
                red: (255, 69, 58, 255),
                green: (48, 209, 88, 255),
                orange: (255, 159, 10, 255),
                pill_alpha: 38,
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
    pub blue: (u8, u8, u8, u8),
    pub red: (u8, u8, u8, u8),
    pub green: (u8, u8, u8, u8),
    pub orange: (u8, u8, u8, u8),
    pub pill_alpha: u8,
}
