use forgesight::gui::app::ForgeSightApp;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([900.0, 600.0])
            .with_icon(
                eframe::icon_data::from_png_bytes(&include_bytes!("../assets/icon.png")[..])
                    .expect("Failed to load icon"),
            ),
        ..Default::default()
    };

    eframe::run_native(
        "ForgeSight — Codebase Time Machine",
        options,
        Box::new(|cc| Ok(Box::new(ForgeSightApp::new(cc)))),
    )?;

    Ok(())
}
