//! GUI entry point for AutoPR
//! Launches the graphical interface for the AutoPR application

use autoPR::gui::AutoPRApp;

fn main() -> eframe::Result {
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`)

    // Try to load the icon, but handle errors gracefully
    let icon = match eframe::icon_data::from_png_bytes(&include_bytes!("../assets/icon.png")[..]) {
        Ok(icon) => icon,
        Err(e) => {
            eprintln!("Warning: Failed to load icon: {}", e);
            // Use default icon if loading fails
            Default::default()
        }
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([400.0, 300.0])
            .with_icon(icon)
            .with_decorations(true) // Enable window decorations (minimize, maximize, close)
            .with_resizable(true)   // Allow resizing
            .with_transparent(false), // Opaque background
        ..Default::default()
    };

    eframe::run_native(
        "AutoPR - Autonomous Code Improvement & Test Generation System",
        options,
        Box::new(|cc| Ok(Box::new(AutoPRApp::new(cc)))),
    )
}