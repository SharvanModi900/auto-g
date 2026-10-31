//! Churn Sidebar — Left panel showing files ranked by change frequency (churn)

use chrono::{DateTime, Utc};
use eframe::egui;

use crate::analysis::time_machine::TimelineData;

/// Churn sidebar component showing files ranked by churn heat
pub struct ChurnSidebar<'a> {
    selected_file_idx: &'a mut Option<usize>,
    timeline: Option<&'a TimelineData>,
    max_churn: u64,
    current_time: Option<DateTime<Utc>>,
}

impl<'a> ChurnSidebar<'a> {
    pub fn new(selected_file_idx: &'a mut Option<usize>) -> Self {
        Self {
            selected_file_idx,
            timeline: None,
            max_churn: 1,
            current_time: None,
        }
    }

    pub fn timeline_data(mut self, timeline: &'a TimelineData) -> Self {
        self.timeline = Some(timeline);
        self
    }

    pub fn max_churn(mut self, max_churn: u64) -> Self {
        self.max_churn = max_churn;
        self
    }

    pub fn current_time(mut self, current_time: Option<DateTime<Utc>>) -> Self {
        self.current_time = current_time;
        self
    }

    pub fn show(self, ctx: &egui::Context) {
        egui::SidePanel::left("churn_sidebar")
            .exact_width(220.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);

                // Header
                let header = egui::RichText::new("CHURN RANKING")
                    .size(11.0)
                    .color(egui::Color32::from_rgb(180, 120, 60))
                    .strong();
                ui.label(header);

                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                if let Some(timeline) = self.timeline {
                    let files = timeline.files_by_churn();

                    egui::ScrollArea::vertical()
                        .auto_shrink([false; 2])
                        .show(ui, |ui| {
                            for (display_idx, file) in files.iter().enumerate() {
                                // Find the actual index in the files vec
                                let actual_idx = timeline
                                    .files
                                    .iter()
                                    .position(|f| f.path == file.path);

                                // Get churn at current time (or total)
                                let churn = if let Some(ref ct) = self.current_time {
                                    file.churn_at_time(ct) as u64
                                } else {
                                    file.total_churn
                                };

                                let heat = file.churn_heat(self.max_churn);

                                // Color based on heat: blue (cold) -> orange -> red (hot)
                                let bar_color = churn_heat_color(heat);

                                let is_selected =
                                    actual_idx == *self.selected_file_idx;

                                // File entry
                                let bg_color = if is_selected {
                                    egui::Color32::from_rgb(255, 243, 224)
                                } else {
                                    egui::Color32::TRANSPARENT
                                };

                                let response = ui
                                    .scope(|ui| {
                                        ui.horizontal(|ui| {
                                            // Heat indicator bar
                                            let (rect, _) = ui.allocate_exact_size(
                                                egui::vec2(4.0, 20.0),
                                                egui::Sense::hover(),
                                            );
                                            if ui.is_rect_visible(rect) {
                                                ui.painter().rect_filled(
                                                    rect,
                                                    2.0,
                                                    bar_color,
                                                );
                                            }

                                            ui.add_space(4.0);

                                            // File name (shortened)
                                            let short_name =
                                                shorten_path(&file.path);
                                            let name_color = if is_selected {
                                                egui::Color32::from_rgb(180, 90, 20)
                                            } else {
                                                egui::Color32::from_rgb(80, 60, 40)
                                            };
                                            let name_text = egui::RichText::new(
                                                short_name,
                                            )
                                            .size(12.0)
                                            .color(name_color);
                                            ui.label(name_text);

                                            ui.with_layout(
                                                egui::Layout::right_to_left(
                                                    egui::Align::Center,
                                                ),
                                                |ui| {
                                                    let count_text =
                                                        egui::RichText::new(format!(
                                                            "{}",
                                                            churn
                                                        ))
                                                        .size(11.0)
                                                        .color(
                                                            egui::Color32::from_rgb(
                                                                160, 130, 100,
                                                            ),
                                                        );
                                                    ui.label(count_text);
                                                },
                                            );
                                        })
                                    })
                                    .response;

                                // Make the whole row clickable
                                let row_rect = response.rect;
                                let full_rect = egui::Rect::from_x_y_ranges(
                                    egui::Rangef::new(ui.clip_rect().left(), ui.clip_rect().right()),
                                    egui::Rangef::new(row_rect.top(), row_rect.bottom()),
                                );

                                if ui
                                    .interact(full_rect, egui::Id::new(display_idx), egui::Sense::click())
                                    .clicked()
                                {
                                    *self.selected_file_idx = actual_idx;
                                }

                                // Draw selection background
                                if is_selected {
                                    ui.painter().rect_filled(
                                        full_rect,
                                        0.0,
                                        bg_color,
                                    );
                                }
                            }
                        });
                }
            });
    }
}

/// Convert churn heat (0.0-1.0) to a color from blue to orange to red
fn churn_heat_color(heat: f32) -> egui::Color32 {
    if heat < 0.33 {
        // Blue to saffron
        let t = heat / 0.33;
        egui::Color32::from_rgb(
            (200.0 + t * 55.0) as u8,
            (210.0 - t * 60.0) as u8,
            (230.0 - t * 180.0) as u8,
        )
    } else if heat < 0.66 {
        // Saffron to orange
        let t = (heat - 0.33) / 0.33;
        egui::Color32::from_rgb(
            (255.0 - t * 20.0) as u8,
            (150.0 - t * 30.0) as u8,
            (50.0 + t * 20.0) as u8,
        )
    } else {
        // Orange to red
        let t = (heat - 0.66) / 0.34;
        egui::Color32::from_rgb(
            (235.0 + t * 20.0) as u8,
            (120.0 - t * 60.0) as u8,
            (70.0 - t * 40.0) as u8,
        )
    }
}

/// Shorten a file path for display (show only last 2 components)
fn shorten_path(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() <= 2 {
        path.to_string()
    } else {
        format!(".../{}", parts[parts.len() - 2..].join("/"))
    }
}
