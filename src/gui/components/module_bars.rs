//! Module Bars — Central panel showing horizontal bars for file evolution

use chrono::{DateTime, Utc};
use eframe::egui;

use crate::analysis::time_machine::TimelineData;

/// Module evolution bars component
pub struct ModuleBars<'a> {
    selected_file_idx: &'a mut Option<usize>,
    timeline: Option<&'a TimelineData>,
    current_time: Option<DateTime<Utc>>,
}

impl<'a> ModuleBars<'a> {
    pub fn new(selected_file_idx: &'a mut Option<usize>) -> Self {
        Self {
            selected_file_idx,
            timeline: None,
            current_time: None,
        }
    }

    pub fn timeline_data(mut self, timeline: &'a TimelineData) -> Self {
        self.timeline = Some(timeline);
        self
    }

    pub fn current_time(mut self, current_time: Option<DateTime<Utc>>) -> Self {
        self.current_time = current_time;
        self
    }

    pub fn show(self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(4.0);

            // Header
            ui.horizontal(|ui| {
                let header = egui::RichText::new("MODULE EVOLUTION")
                    .size(11.0)
                    .color(egui::Color32::from_rgb(180, 120, 60))
                    .strong();
                ui.label(header);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(ref ct) = self.current_time {
                        let time_label = egui::RichText::new(
                            ct.format("as of %b %d, %Y").to_string(),
                        )
                        .size(11.0)
                        .color(egui::Color32::from_rgb(255, 153, 51));
                        ui.label(time_label);
                    }
                });
            });

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            if let Some(timeline) = self.timeline {
                // Find max lines for scaling
                let max_lines = timeline
                    .files
                    .iter()
                    .map(|f| {
                        if let Some(ref ct) = self.current_time {
                            f.lines_at_time(ct)
                        } else {
                            f.current_lines
                        }
                    })
                    .max()
                    .unwrap_or(1)
                    .max(1);

                // Show files sorted by size (largest first)
                let mut files_with_sizes: Vec<(usize, u64)> = timeline
                    .files
                    .iter()
                    .enumerate()
                    .map(|(idx, f)| {
                        let lines = if let Some(ref ct) = self.current_time {
                            f.lines_at_time(ct)
                        } else {
                            f.current_lines
                        };
                        (idx, lines)
                    })
                    .collect();

                files_with_sizes.sort_by(|a, b| b.1.cmp(&a.1));

                // Show top files (limit to visible area)
                let available_height = ui.available_height();
                let row_height = 24.0;
                let max_visible = (available_height / row_height) as usize;
                let visible_files = &files_with_sizes[..files_with_sizes.len().min(max_visible)];

                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        for (idx, lines) in visible_files {
                            let file = &timeline.files[*idx];
                            let is_selected = *self.selected_file_idx == Some(*idx);

                            // Row background
                            let row_response = ui.allocate_ui(
                                egui::vec2(ui.available_width(), row_height),
                                |ui| {
                                    ui.horizontal(|ui| {
                                        ui.add_space(4.0);

                                        // File name
                                        let name_color = if is_selected {
                                            egui::Color32::from_rgb(180, 90, 20)
                                        } else {
                                            egui::Color32::from_rgb(80, 60, 40)
                                        };
                                        let short_name = shorten_path(&file.path);
                                        let name = egui::RichText::new(short_name)
                                            .size(12.0)
                                            .color(name_color);

                                        let name_response = ui.label(name);

                                        // Make row clickable
                                        if name_response.clicked() {
                                            *self.selected_file_idx = Some(*idx);
                                        }

                                        ui.add_space(8.0);

                                        // Bar area
                                        let bar_area_width = ui.available_width() - 60.0;
                                        let bar_width = if *lines > 0 {
                                            (*lines as f32 / max_lines as f32)
                                                * bar_area_width
                                        } else {
                                            2.0
                                        };

                                        // Draw the bar
                                        let (bar_rect, _) = ui.allocate_exact_size(
                                            egui::vec2(bar_width.max(2.0), 14.0),
                                            egui::Sense::hover(),
                                        );

                                        if ui.is_rect_visible(bar_rect) {
                                            // Bar gradient: cyan to blue
                                            let bar_color = if is_selected {
                                                egui::Color32::from_rgb(255, 153, 51)
                                            } else {
                                                egui::Color32::from_rgb(255, 183, 100)
                                            };

                                            let rounding = 3.0;
                                            ui.painter().rect_filled(
                                                bar_rect,
                                                rounding,
                                                bar_color,
                                            );
                                        }

                                        ui.add_space(4.0);

                                        // Line count
                                        let count_text = egui::RichText::new(
                                            format!("{} lines", lines),
                                        )
                                        .size(11.0)
                                        .color(egui::Color32::from_rgb(160, 130, 100));
                                        ui.label(count_text);
                                    });
                                },
                            );

                            // Highlight selected row
                            if is_selected {
                                let rect = row_response.response.rect;
                                ui.painter().rect_filled(
                                    rect,
                                    0.0,
                                    egui::Color32::from_rgb(255, 243, 224),
                                );
                            }
                        }
                    });
            }
        });
    }
}

/// Shorten a file path for display
fn shorten_path(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() <= 3 {
        path.to_string()
    } else {
        format!(".../{}", parts[parts.len() - 3..].join("/"))
    }
}
