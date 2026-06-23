//! Status bar component
//! Displays the status bar at the top of the application

use crate::gui::app::{AppState, AutoPRApp};
use eframe::egui;

pub struct StatusBar;

impl StatusBar {
    pub fn show(ui: &mut egui::Ui, app: &mut AutoPRApp) {
        ui.horizontal(|ui| {
            // Left side - Status indicator
            match app.state {
                AppState::Idle => {
                    // Only show "Ready" when there's no specific status message
                    if app.status_message.is_empty() {
                        ui.label(egui::RichText::new("✅ Ready").size(12.0)); // Reduced size
                    } else {
                        // Show the specific status message instead
                        ui.label(egui::RichText::new(&app.status_message).size(12.0)); // Reduced size
                    }
                }
                AppState::Discovering => {
                    ui.spinner();
                    ui.label(egui::RichText::new("🔍 Discovering...").size(12.0)); // Reduced size and text
                }
                AppState::Analyzing => {
                    ui.spinner();
                    ui.label(egui::RichText::new(&app.status_message).size(12.0)); // Reduced size
                }
            }

            // Middle - Clone directory info
            ui.with_layout(
                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                |ui| {
                    // Show repository count when available
                    if app.total_repositories > 0 {
                        ui.label(
                            egui::RichText::new(format!("📦 {} repos", app.total_repositories))
                                .weak()
                                .size(11.0), // Reduced size
                        );
                    }

                    // Show clone directory info with button to change it
                    let clone_dir = app.clone_config.get_clone_directory().to_string_lossy();
                    let display_dir = if clone_dir.len() > 30 {
                        format!("📂 ...{}", &clone_dir[clone_dir.len() - 27..])
                    } else {
                        format!("📂 {}", clone_dir)
                    };

                    ui.label(egui::RichText::new(display_dir).weak().size(11.0)); // Reduced size

                    if ui.button("⚙").clicked() {
                        // Show directory picker dialog when gear button is clicked
                        if let Some(path) = rfd::FileDialog::new()
                            .set_directory(app.clone_config.get_clone_directory())
                            .pick_folder()
                        {
                            app.clone_config.set_clone_directory(path);
                        }
                    }
                },
            );

            // Right side - Additional info
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Show last discovery time
                if !app.last_discovery.is_empty() && app.last_discovery != "Never" {
                    ui.label(egui::RichText::new(format!("🕒 {}", app.last_discovery)).weak().size(11.0)); // Reduced size
                }

                // Show temporary status messages (like test generation success/failure)
                // But only when not in Idle state or when it's a special message
                if !app.status_message.is_empty()
                    && (app.state != AppState::Idle)
                    && (app.status_message.contains("✅") || app.status_message.contains("❌"))
                {
                    ui.label(egui::RichText::new(&app.status_message).size(11.0)); // Reduced size
                }
            });
        });

        // Reduced visual separator
        ui.add_space(2.0);
        ui.separator();
        ui.add_space(2.0);
    }
}