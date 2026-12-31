#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod window;

use eframe::egui;
use ferrisdesk::app_dir::AppDir;
use ferrisdesk::logging;

fn main() -> eframe::Result {
    prepare_app_dir();
    log::info!(
        "Ferrisdesk {} started ({})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS
    );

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
    let result = eframe::run_native(
        "Ferrisdesk",
        options,
        Box::new(|cc| Ok(Box::new(window::MainWindow::new(cc)))),
    );
    match &result {
        Ok(()) => log::info!("Ferrisdesk closed"),
        Err(e) => log::error!("Window failed: {}", e),
    }
    log::logger().flush();
    result
}

fn prepare_app_dir() {
    logging::install_panic_hook();
    let Some(dir) = AppDir::from_home() else {
        return;
    };
    if let Err(e) = dir.create() {
        eprintln!("ferrisdesk: {}: {}", dir.root().display(), e);
        return;
    }
    if let Err(e) = logging::init(&dir) {
        eprintln!("ferrisdesk: {}", e);
    }
}
