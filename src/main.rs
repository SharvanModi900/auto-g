mod cli;

use autoPR::gui::app::AutoPRApp;
use cli::{parse_args, run_autopr};
use std::env;
use std::process;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = parse_args();

    // Check if we should run in GUI mode or CLI mode
    // Run CLI mode if any arguments are provided
    let should_run_cli = env::args().len() > 1;

    if should_run_cli {
        // Run CLI application
        if let Err(e) = run_autopr(args).await {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    } else {
        // Run GUI application
        let options = eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size([600.0, 400.0]) // Reduced window size as per user preference
                .with_min_inner_size([400.0, 300.0]) // Minimum size
                .with_icon(
                    eframe::icon_data::from_png_bytes(&include_bytes!("../assets/icon.png")[..])
                        .expect("Failed to load icon"),
                ),
            ..Default::default()
        };

        eframe::run_native(
            "AutoPR - Automated Pull Request Generator",
            options,
            Box::new(|cc| Ok(Box::new(AutoPRApp::new(cc)))),
        )?;
    }

    Ok(())
}
