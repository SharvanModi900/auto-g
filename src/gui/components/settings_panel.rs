//! Settings panel component
//! Displays user configurable settings

use eframe::egui;
use crate::gui::app::AutoPRApp;

pub struct SettingsPanel;

impl SettingsPanel {
    pub fn show(ui: &mut egui::Ui, app: &mut AutoPRApp) {
        egui::Window::new("Settings")
            .resizable(true)
            .show(ui.ctx(), |ui| {
                ui.heading("Application Settings");
                ui.separator();
                
                ui.collapsing("Analysis", |ui| { // Shortened header
                    ui.label("Code Quality Analysis");
                    ui.checkbox(&mut app.settings.enable_code_quality, "Enable code quality analysis");
                    
                    ui.label("Test Coverage");
                    ui.checkbox(&mut app.settings.enable_coverage, "Enable test coverage analysis");
                    
                    ui.label("Security Scanning");
                    ui.checkbox(&mut app.settings.enable_security_scan, "Enable security scanning");
                });
                
                ui.collapsing("GitHub", |ui| { // Shortened header
                    ui.label("GitHub Personal Access Token");
                    ui.horizontal(|ui| {
                        ui.label("Token:");
                        ui.text_edit_singleline(&mut app.settings.github_token);
                    });
                    ui.label(egui::RichText::new("Note: Token is required for PR creation. Generate one at GitHub → Settings → Developer settings → Personal access tokens").weak());
                    ui.hyperlink_to("Generate GitHub Token", "https://github.com/settings/tokens");
                    
                    // Show current token status
                    if app.settings.github_token.is_empty() {
                        ui.label(egui::RichText::new("⚠️ Token not set - PR creation will not work").color(egui::Color32::YELLOW));
                    } else {
                        ui.label(egui::RichText::new("✅ Token is set").color(egui::Color32::GREEN));
                    }
                });
                
                ui.collapsing("UI", |ui| { // Shortened header
                    ui.label("Theme");
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut app.settings.theme, "dark".to_string(), "Dark");
                        ui.radio_value(&mut app.settings.theme, "light".to_string(), "Light");
                    });
                    
                    ui.label("Repository Display");
                    ui.checkbox(&mut app.settings.show_forks, "Show forked repositories");
                    ui.add(egui::Slider::new(&mut app.settings.repo_display_limit, 1..=100).text("Repositories per page"));
                });
                
                ui.collapsing("Notifications", |ui| { // Shortened header
                    ui.checkbox(&mut app.settings.notify_on_completion, "Notify on analysis completion");
                    ui.checkbox(&mut app.settings.notify_on_issues, "Notify on critical issues");
                });
                
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        // Save settings to config file
                        match crate::config::load_config("config.toml") {
                            Ok(mut config) => {
                                // Update config with current settings
                                config.github_token = app.settings.github_token.clone();
                                
                                // Save config to file
                                if let Err(e) = crate::config::save_config(&config, "config.toml") {
                                    eprintln!("Failed to save config: {}", e);
                                    app.status_message = "Failed to save settings".to_string();
                                } else {
                                    app.status_message = "Settings saved".to_string();
                                }
                            }
                            Err(e) => {
                                eprintln!("Failed to load config: {}", e);
                                app.status_message = "Failed to save settings".to_string();
                            }
                        }
                        
                        // Update GitHub token in environment
                        if !app.settings.github_token.is_empty() {
                            std::env::set_var("GITHUB_TOKEN", &app.settings.github_token);
                            if app.status_message == "Settings saved" {
                                app.status_message = "Settings saved and GitHub token updated".to_string();
                            }
                        }
                        
                        app.temporary_status_timestamp = Some(std::time::Instant::now());
                    }
                    if ui.button("Cancel").clicked() {
                        // Close without saving
                    }
                });
            });
    }
}