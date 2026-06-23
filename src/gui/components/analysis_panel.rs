//! Analysis panel component
//! Displays the repository discovery controls and filters

use crate::gui::app::AutoPRApp;
use eframe::egui;

pub struct AnalysisPanel;

impl AnalysisPanel {
    pub fn show(ui: &mut egui::Ui, app: &mut AutoPRApp) {
        ui.horizontal(|ui| {
            ui.label("Min:"); // Shortened label
            ui.add(
                egui::DragValue::new(&mut app.min_stars)
                    .speed(1)
                    .range(0..=100000),
            );
            ui.label("Max:"); // Shortened label
            ui.add(
                egui::DragValue::new(&mut app.max_stars)
                    .speed(10)
                    .range(0..=100000),
            );

            ui.label("Lim:"); // Shortened label
            ui.add(
                egui::DragValue::new(&mut app.repo_limit)
                    .speed(1)
                    .range(1..=100),
            );

            ui.checkbox(&mut app.include_forks, "Forks"); // Shortened label

            // Compact date filter for repository discovery
            ui.label("Date:");
            ui.add_sized(
                [50.0, 18.0],
                egui::TextEdit::singleline(&mut app.date_after),
            );

            ui.label("Lang:"); // Shortened label
            // Multi-select language filter

            let button_response = ui.button(format!("{} languages", app.language_filter.len()));
            if button_response.clicked() {
                ui.memory_mut(|mem| mem.toggle_popup(egui::Id::new("language_popup")));
            }

            egui::popup::popup_below_widget(
                ui,
                egui::Id::new("language_popup"),
                &button_response,
                egui::popup::PopupCloseBehavior::CloseOnClickOutside,
                |ui: &mut egui::Ui| {
                    ui.set_min_width(150.0);
                    for language in &app.available_languages {
                        let is_selected = app.language_filter.contains(language);
                        if ui.selectable_label(is_selected, language).clicked() {
                            if is_selected {
                                // Remove language if already selected
                                app.language_filter.retain(|x| x != language);
                            } else {
                                // Add language if not already selected
                                app.language_filter.push(language.clone());
                            }
                        }
                    }
                },
            );

            if ui.button("Discover").clicked() { // Shortened button text
                println!("Discover Repositories button clicked");
                app.discover_repositories();
            }
        });

        ui.separator();
    }
}
