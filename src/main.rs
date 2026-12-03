#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod window;

use eframe::egui;

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("icon.png is not a valid PNG");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 550.0])
            .with_title("Ferrisdesk")
            .with_app_id("ferrisdesk")
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        "Ferrisdesk",
        options,
        Box::new(|cc| Ok(Box::new(window::MainWindow::new(cc)))),
    )
}
