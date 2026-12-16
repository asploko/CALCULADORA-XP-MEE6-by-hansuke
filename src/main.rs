#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod i18n;
mod math;
mod ocr;
mod renderer;
mod sound;
mod theme;
mod update_check;

use std::sync::Arc;

use eframe::egui;

const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(LOGO_PNG).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("CALCULADORA-XP/MEE6 by hansuke")
        .with_inner_size([1040.0, 640.0])
        .with_min_inner_size([840.0, 540.0])
        .with_drag_and_drop(true);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "CALCULADORA-XP/MEE6 by hansuke",
        options,
        Box::new(|cc| Ok(Box::new(app::Mee6PlannerApp::new(cc)))),
    )
}
