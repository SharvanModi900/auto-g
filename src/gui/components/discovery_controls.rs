//! Discovery controls component
//! Displays the repository discovery controls and filters

use crate::gui::app::AutoPRApp;
use eframe::egui;

pub struct DiscoveryControls;

impl DiscoveryControls {
    pub fn show(ui: &mut egui::Ui, app: &mut AutoPRApp) {
        // Modern styled container for discovery controls
        egui::Frame::none()
            .inner_margin(egui::Margin::symmetric(0.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Min:");
                    ui.add(
                        egui::DragValue::new(&mut app.min_stars)
                            .speed(1)
                            .range(0..=100000),
                    );
                    ui.add_space(5.0);
                    ui.label("Max:");
                    ui.add(
                        egui::DragValue::new(&mut app.max_stars)
                            .speed(10)
                            .range(0..=100000),
                    );

                    ui.add_space(10.0);
                    ui.label("Lim:");
                    ui.add(
                        egui::DragValue::new(&mut app.repo_limit)
                            .speed(1)
                            .range(1..=100),
                    );

                    ui.add_space(10.0);
                    ui.checkbox(&mut app.include_forks, "Forks");

                    // Compact date filter for repository discovery
                    ui.add_space(10.0);
                    ui.label("Date:");
                    let mut date_text = app.date_after.clone();
                    if date_text.is_empty() {
                        date_text = "YYYY-MM-DD".to_string();
                    }
                    let response =
                        ui.add_sized([80.0, 20.0], egui::TextEdit::singleline(&mut date_text)); // Reduced width
                    if response.changed() && date_text != "YYYY-MM-DD" {
                        app.date_after = date_text;
                    }

                    ui.add_space(10.0);
                    ui.label("Lang:");
                    // Multi-select language filter with modern styling

                    let button_response = ui.button(
                        egui::RichText::new(format!("{} langs", app.language_filter.len()))
                            .strong(),
                    ); // Shortened text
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
                            egui::Frame::none()
                                .inner_margin(egui::Margin::symmetric(5.0, 5.0))
                                .show(ui, |ui| {
                                    for language in &app.available_languages {
                                        let is_selected = app.language_filter.contains(language);
                                        // Highlight Rust as the primary language
                                        let label_text = if language == "rust" {
                                            egui::RichText::new(language)
                                                .color(egui::Color32::from_rgb(220, 120, 0))
                                                .strong()
                                        } else {
                                            egui::RichText::new(language).color(if is_selected {
                                                egui::Color32::WHITE
                                            } else {
                                                egui::Color32::GRAY
                                            })
                                        };

                                        if ui.selectable_label(is_selected, label_text).clicked() {
                                            if is_selected {
                                                // Remove language if already selected
                                                app.language_filter.retain(|x| x != language);
                                            } else {
                                                // Add language if not already selected
                                                app.language_filter.push(language.clone());
                                            }
                                        }
                                    }
                                });
                        },
                    );

                    ui.add_space(10.0);
                    if ui
                        .button(egui::RichText::new("Discover").strong()) // Shortened button text
                        .clicked()
                    {
                        println!("Discover Repositories button clicked");
                        app.discover_repositories();
                    }
                });
            });

        // Reduced visual separator
        ui.add_space(5.0);
        ui.separator();
        ui.add_space(5.0);
    }
}