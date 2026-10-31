//! Time Scrubber — Bottom bar with timeline slider and playback controls

use eframe::egui;

use crate::analysis::time_machine::TimelineData;

/// Time scrubber component for the bottom of the timeline view
pub struct TimeScrubber<'a> {
    time_position: &'a mut f32,
    is_playing: &'a mut bool,
    timeline: Option<&'a TimelineData>,
}

impl<'a> TimeScrubber<'a> {
    pub fn new(time_position: &'a mut f32, is_playing: &'a mut bool) -> Self {
        Self {
            time_position,
            is_playing,
            timeline: None,
        }
    }

    pub fn timeline_data(mut self, timeline: &'a TimelineData) -> Self {
        self.timeline = Some(timeline);
        self
    }

    pub fn show(self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("time_scrubber")
            .exact_height(60.0)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    // Slider row
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);

                        // Play/Pause button
                        let play_icon = if *self.is_playing { "⏸" } else { "▶" };
                        let play_btn = egui::Button::new(
                            egui::RichText::new(play_icon).size(14.0),
                        )
                        .fill(egui::Color32::from_rgb(255, 243, 224))
                        .min_size(egui::vec2(32.0, 28.0));

                        if ui.add(play_btn).clicked() {
                            *self.is_playing = !*self.is_playing;
                            if *self.is_playing && *self.time_position >= 1.0 {
                                *self.time_position = 0.0;
                            }
                        }

                        // Rewind button
                        let rewind_btn = egui::Button::new(
                            egui::RichText::new("⏮").size(12.0),
                        )
                        .fill(egui::Color32::from_rgb(255, 243, 224))
                        .min_size(egui::vec2(28.0, 28.0));

                        if ui.add(rewind_btn).clicked() {
                            *self.time_position = 0.0;
                            *self.is_playing = false;
                        }

                        ui.add_space(8.0);

                        // Timeline slider
                        let slider = egui::Slider::new(self.time_position, 0.0..=1.0)
                            .show_value(false)
                            .step_by(0.001);

                        ui.add(slider);

                        ui.add_space(8.0);

                        // Fast forward to end
                        let end_btn = egui::Button::new(
                            egui::RichText::new("⏭").size(12.0),
                        )
                        .fill(egui::Color32::from_rgb(255, 243, 224))
                        .min_size(egui::vec2(28.0, 28.0));

                        if ui.add(end_btn).clicked() {
                            *self.time_position = 1.0;
                            *self.is_playing = false;
                        }

                        ui.add_space(8.0);
                    });

                    ui.add_space(2.0);

                    // Date labels row
                    ui.horizontal(|ui| {
                        ui.add_space(80.0); // offset for play buttons

                        if let Some(timeline) = self.timeline {
                            if let Some((start, end)) = timeline.date_range {
                                // Start date
                                let start_label = egui::RichText::new(
                                    start.format("%b %Y").to_string(),
                                )
                                .size(11.0)
                                .color(egui::Color32::from_rgb(140, 110, 80));
                                ui.label(start_label);

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.add_space(8.0);

                                        // End date
                                        let end_label = egui::RichText::new(
                                            end.format("%b %Y").to_string(),
                                        )
                                        .size(11.0)
                                        .color(egui::Color32::from_rgb(140, 110, 80));
                                        ui.label(end_label);

                                        // Current position date
                                        let range_secs =
                                            (end - start).num_seconds().max(1) as f64;
                                        let offset_secs =
                                            (*self.time_position as f64 * range_secs) as i64;
                                        let current = start
                                            + chrono::Duration::seconds(offset_secs);

                                        let current_label = egui::RichText::new(
                                            current.format("%b %d, %Y").to_string(),
                                        )
                                        .size(11.0)
                                        .color(egui::Color32::from_rgb(255, 153, 51));
                                        ui.label(current_label);
                                    },
                                );
                            }
                        }
                    });
                });
            });
    }
}
