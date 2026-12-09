#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod window;

use eframe::egui;

fn main() -> eframe::Result {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let log = std::env::temp_dir().join("ferrisdesk_crash.log");
        let _ = std::fs::write(log, info.to_string());
        default_hook(info);
    }));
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
