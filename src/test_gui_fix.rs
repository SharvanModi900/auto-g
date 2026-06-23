//! Test the GUI fix for the infinite loop issue

use autoPR::gui::app::AutoPRApp;
use eframe::egui;

fn main() {
    println!("Testing GUI fix for infinite loop issue...");
    
    // Set up the eframe application with smaller window size
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 400.0]), // Smaller window as per user preference
        ..Default::default()
    };
    
    println!("Native options created, starting eframe application...");
    
    // Run the application
    eframe::run_native(
        "AutoPR - Automated Code Improvement Tool",
        native_options,
        Box::new(|cc| {
            println!("Creating AutoPRApp instance...");
            Ok(Box::new(AutoPRApp::new(cc)))
        }),
    )
    .expect("Failed to start eframe application");
    
    println!("AutoPR GUI started successfully!");
}