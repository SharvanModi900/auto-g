use crate::gui::app::AutoPRApp;
use eframe::egui;
use crate::gui::components::SettingsPanel; // Add this import

pub struct MenuBar;

impl MenuBar {
    pub fn show(ui: &mut egui::Ui, app: &mut AutoPRApp) {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("Refresh").clicked() {
                    app.refresh_and_clear();
                    ui.close_menu();
                }
                if ui.button("Export").clicked() { // Shortened button text
                    // Export analysis results
                    ui.close_menu();
                }
                if ui.button("Exit").clicked() {
                    std::process::exit(0);
                }
            });
            
            ui.menu_button("Edit", |ui| {
                if ui.button("Settings").clicked() {
                    // Show settings panel
                    app.show_settings_panel = true;
                    ui.close_menu();
                }
            });
            
            ui.menu_button("View", |ui| {
                // Add theme toggle with visual icons as per user preference
                let current_theme = if ui.style().visuals.dark_mode {
                    "☀️ Light Theme"
                } else {
                    "🌙 Dark Theme"
                };
                
                if ui.button(current_theme).clicked() {
                    let visuals = if ui.style().visuals.dark_mode {
                        egui::Visuals::light()
                    } else {
                        egui::Visuals::dark()
                    };
                    ui.ctx().set_visuals(visuals);
                    ui.close_menu();
                }
                
                // Add other view options here
            });
            
            ui.menu_button("Tools", |ui| {
                if ui.button("Quality").clicked() { // Shortened button text
                    // Trigger code quality analysis
                    ui.close_menu();
                }
                if ui.button("Coverage").clicked() { // Shortened button text
                    // Trigger test coverage analysis
                    ui.close_menu();
                }
                if ui.button("Security").clicked() { // Shortened button text
                    // Trigger security scan
                    ui.close_menu();
                }
                if ui.button("Profile").clicked() { // Shortened button text
                    // Trigger performance profiling
                    ui.close_menu();
                }
            });
            
            ui.menu_button("Help", |ui| {
                if ui.button("About").clicked() {
                    // Show about dialog
                    ui.close_menu();
                }
                if ui.button("Documentation").clicked() {
                    // Open documentation
                    let _ = webbrowser::open("https://github.com/your-repo/wiki");
                    ui.close_menu();
                }
            });
        });
    }
}
