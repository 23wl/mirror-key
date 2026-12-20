#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod hook;
mod icon;
mod keyboard_view;
mod model;
mod theme;
mod tray;

use eframe::egui;
use std::sync::Arc;

fn main() -> eframe::Result {
    let icon = egui::IconData {
        rgba: icon::rgba(64),
        width: 64,
        height: 64,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Mirror Key")
            .with_inner_size([1200.0, 760.0])
            .with_min_inner_size([1040.0, 680.0])
            .with_icon(Arc::new(icon)),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "Mirror Key",
        options,
        Box::new(|cc| Ok(Box::new(app::MirrorApp::new(cc)))),
    )
}
