use crate::gui::app::{AppState, AutoPRApp};
use eframe::egui;

pub struct RepositoryList;

impl RepositoryList {
    pub fn show(ui: &mut egui::Ui, app: &mut AutoPRApp) {
        ui.vertical(|ui| {
            // Header section with modern styling
            egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(0.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading(egui::RichText::new("Discovered Repositories").size(16.0));
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new(format!("Total: {}", app.total_repositories)).weak().size(12.0));
                        ui.add_space(10.0);
                        if !app.last_discovery.is_empty() && app.last_discovery != "Never" {
                            ui.label(egui::RichText::new(format!("🕒 {}", app.last_discovery)).weak().size(12.0));
                        }
                        
                        // Add a refresh button to the right
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("🔄 Refresh").clicked() {
                                app.refresh_and_clear();
                            }
                        });
                    });
                });

            ui.add_space(8.0);

            // Show loading animation when analysis is in progress with modern styling
            if app.state == AppState::Analyzing {
                egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(0.0, 8.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(egui::RichText::new("Repository analysis in progress...").strong().size(12.0));
                            if let Some(repo) = &app.current_analysis_repo {
                                ui.label(egui::RichText::new(format!("Analyzing: {}", repo)).size(12.0));
                            }
                        });
                    });
                ui.add_space(10.0);
            }

            // More compact container with modern styling - increased height for better browsing experience
            let container_height = 400.0;

            // Show only the repository table without the split view, taking full width
            egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(0.0, 0.0))
                .show(ui, |ui| {
                    ui.set_height(container_height);
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(ui.available_width(), container_height),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_source("repository_table_scroll")
                                .auto_shrink([false; 2])
                                .show(ui, |ui| {
                                    // Only show repository table when not analyzing
                                    if app.state != AppState::Analyzing {
                                        crate::gui::components::repository_table::RepositoryTable::show(ui, app);
                                    }
                                });
                        },
                    );
                });
        });
    }
}