//! Detail Panel — Right side panel showing file details when selected

use eframe::egui;

use crate::analysis::time_machine::{FileTimeline, TimelineData};

/// Detail panel component for showing selected file information
pub struct DetailPanel<'a> {
    file: &'a FileTimeline,
    timeline: Option<&'a TimelineData>,
}

impl<'a> DetailPanel<'a> {
    pub fn new(file: &'a FileTimeline) -> Self {
        Self {
            file,
            timeline: None,
        }
    }

    pub fn timeline_data(mut self, timeline: &'a TimelineData) -> Self {
        self.timeline = Some(timeline);
        self
    }

    pub fn show(self, ctx: &egui::Context) {
        egui::SidePanel::right("detail_panel")
            .exact_width(260.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);

                // Header
                let header = egui::RichText::new("FILE DETAILS")
                    .size(11.0)
                    .color(egui::Color32::from_rgb(180, 120, 60))
                    .strong();
                ui.label(header);

                ui.add_space(4.0);
                ui.separator();
                ui.add_space(8.0);

                // File path
                let path_text = egui::RichText::new(&self.file.path)
                    .size(13.0)
                    .color(egui::Color32::from_rgb(255, 153, 51))
                    .strong();
                ui.label(path_text);

                ui.add_space(12.0);

                // Stats grid
                self.show_stat_row(ui, "Lines (current)", &self.file.current_lines.to_string());
                self.show_stat_row(ui, "Total added", &format!("+{}", self.file.total_additions));
                self.show_stat_row(ui, "Total removed", &format!("-{}", self.file.total_deletions));
                self.show_stat_row(ui, "Commits", &self.file.commit_count.to_string());
                self.show_stat_row(ui, "Contributors", &self.file.contributors.len().to_string());

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                // Contributors list
                let contrib_header = egui::RichText::new("CONTRIBUTORS")
                    .size(10.0)
                    .color(egui::Color32::from_rgb(180, 120, 60))
                    .strong();
                ui.label(contrib_header);

                ui.add_space(4.0);

                for contributor in &self.file.contributors {
                    let contrib_text = egui::RichText::new(format!("  {}", contributor))
                        .size(12.0)
                        .color(egui::Color32::from_rgb(80, 60, 40));
                    ui.label(contrib_text);
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                // Sparkline: change frequency over time
                let spark_header = egui::RichText::new("CHANGE FREQUENCY")
                    .size(10.0)
                    .color(egui::Color32::from_rgb(180, 120, 60))
                    .strong();
                ui.label(spark_header);

                ui.add_space(4.0);

                self.draw_sparkline(ui);

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                // Recent commits touching this file
                let commits_header = egui::RichText::new("RECENT COMMITS")
                    .size(10.0)
                    .color(egui::Color32::from_rgb(180, 120, 60))
                    .strong();
                ui.label(commits_header);

                ui.add_space(4.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        // Show last 10 events (most recent first)
                        let events = &self.file.events;
                        let recent: Vec<_> = events.iter().rev().take(10).collect();

                        for event in recent {
                            ui.horizontal(|ui| {
                                // Timestamp
                                let time_text = egui::RichText::new(
                                    event.timestamp.format("%b %d").to_string(),
                                )
                                .size(10.0)
                                .color(egui::Color32::from_rgb(160, 130, 100));
                                ui.label(time_text);

                                ui.add_space(4.0);

                                // Short hash
                                let hash_text = egui::RichText::new(
                                    &event.commit_hash[..event.commit_hash.len().min(7)],
                                )
                                .size(10.0)
                                .color(egui::Color32::from_rgb(255, 153, 51));
                                ui.label(hash_text);

                                ui.add_space(4.0);

                                // Additions/deletions
                                let change_text = egui::RichText::new(format!(
                                    "+{} -{}",
                                    event.additions, event.deletions
                                ))
                                .size(10.0)
                                .color(egui::Color32::from_rgb(140, 110, 80));
                                ui.label(change_text);
                            });
                        }
                    });
            });
    }

    fn show_stat_row(&self, ui: &mut egui::Ui, label: &str, value: &str) {
        ui.horizontal(|ui| {
            let label_text = egui::RichText::new(label)
                .size(12.0)
                .color(egui::Color32::from_rgb(140, 110, 80));
            ui.label(label_text);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let value_text = egui::RichText::new(value)
                    .size(12.0)
                    .color(egui::Color32::from_rgb(80, 60, 40))
                    .strong();
                ui.label(value_text);
            });
        });
    }

    /// Draw a simple sparkline of change frequency
    fn draw_sparkline(&self, ui: &mut egui::Ui) {
        let events = &self.file.events;
        if events.len() < 2 {
            let no_data = egui::RichText::new("Not enough data")
                .size(11.0)
                .color(egui::Color32::from_rgb(180, 160, 140));
            ui.label(no_data);
            return;
        }

        // Bucket events into time windows for the sparkline
        let bucket_count = 30.min(events.len());
        let chunk_size = (events.len() + bucket_count - 1) / bucket_count;
        let buckets: Vec<f32> = events
            .chunks(chunk_size)
            .map(|chunk| chunk.len() as f32)
            .collect();

        let max_bucket = buckets.iter().cloned().fold(1.0f32, f32::max);

        // Draw the sparkline using custom painting
        let sparkline_height = 50.0;
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), sparkline_height), egui::Sense::hover());

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();

            // Draw bars
            let bar_width = rect.width() / buckets.len() as f32;
            for (i, &count) in buckets.iter().enumerate() {
                let bar_height = (count / max_bucket) * sparkline_height;
                let x = rect.left() + i as f32 * bar_width;
                let bar_rect = egui::Rect::from_min_size(
                    egui::pos2(x + 1.0, rect.bottom() - bar_height),
                    egui::vec2(bar_width - 2.0, bar_height),
                );

                // Gradient color based on intensity
                let intensity = count / max_bucket;
                let color = if intensity > 0.7 {
                    egui::Color32::from_rgb(255, 153, 51)
                } else if intensity > 0.4 {
                    egui::Color32::from_rgb(255, 183, 100)
                } else {
                    egui::Color32::from_rgb(255, 213, 160)
                };

                painter.rect_filled(bar_rect, 1.0, color);
            }
        }
    }
}
