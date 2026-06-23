//! Splash screen for AutoPR GUI
//! Shows a loading screen while the application initializes

use eframe::egui;
use std::time::{Duration, Instant};

/// Splash screen for AutoPR
pub struct SplashScreen {
    /// Whether the splash screen should be shown
    pub show: bool,

    /// Loading message
    pub message: String,

    /// Start time for the splash screen
    start_time: Option<Instant>,
}

impl Default for SplashScreen {
    fn default() -> Self {
        Self {
            show: true,
            message: "Loading AutoPR...".to_string(),
            start_time: None,
        }
    }
}

impl SplashScreen {
    /// Create a new splash screen
    pub fn new() -> Self {
        Self::default()
    }

    /// Update the splash screen
    pub fn update(&mut self, ctx: &egui::Context) {
        if !self.show {
            return;
        }

        // Set start time if not already set
        if self.start_time.is_none() {
            self.start_time = Some(Instant::now());
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.centered_and_justified(|ui| {
                ui.vertical(|ui| {
                    // Creative header
                    ui.horizontal(|ui| {
                        ui.heading("AutoPR");
                        ui.label("™");
                    });

                    // Futuristic design elements
                    ui.separator();

                    // Creative illustration using egui shapes
                    let (response, painter) =
                        ui.allocate_painter(egui::Vec2::new(200.0, 100.0), egui::Sense::hover());
                    let rect = response.rect;

                    // Draw a futuristic circuit pattern
                    let color = egui::Color32::from_rgb(0, 195, 255); // Bright blue
                    let center = rect.center();

                    // Draw concentric circles
                    for i in 1..6 {
                        let radius = i as f32 * 10.0;
                        painter.circle_stroke(center, radius, egui::Stroke::new(1.0, color));
                    }

                    // Draw connecting lines
                    painter.line_segment(
                        [
                            center - egui::Vec2::new(50.0, 0.0),
                            center + egui::Vec2::new(50.0, 0.0),
                        ],
                        egui::Stroke::new(2.0, color),
                    );
                    painter.line_segment(
                        [
                            center - egui::Vec2::new(0.0, 50.0),
                            center + egui::Vec2::new(0.0, 50.0),
                        ],
                        egui::Stroke::new(2.0, color),
                    );
                    painter.line_segment(
                        [
                            center - egui::Vec2::new(35.0, 35.0),
                            center + egui::Vec2::new(35.0, 35.0),
                        ],
                        egui::Stroke::new(1.5, color),
                    );
                    painter.line_segment(
                        [
                            center - egui::Vec2::new(35.0, -35.0),
                            center + egui::Vec2::new(35.0, -35.0),
                        ],
                        egui::Stroke::new(1.5, color),
                    );

                    // Draw dots at intersections
                    let positions: [(f32, f32); 13] = [
                        (-50.0, 0.0),
                        (50.0, 0.0),
                        (0.0, -50.0),
                        (0.0, 50.0),
                        (-35.0, -35.0),
                        (-35.0, 35.0),
                        (35.0, -35.0),
                        (35.0, 35.0),
                        (0.0, 0.0),
                        (-25.0, 0.0),
                        (25.0, 0.0),
                        (0.0, -25.0),
                        (0.0, 25.0),
                    ];

                    for (x, y) in positions.iter() {
                        painter.circle_filled(center + egui::Vec2::new(*x, *y), 3.0, color);
                    }

                    ui.add_space(10.0);

                    // Application description
                    ui.label(
                        egui::RichText::new("Autonomous Code Improvement & Test Generation System")
                            .size(16.0)
                            .color(egui::Color32::from_rgb(0, 195, 255)),
                    );

                    ui.separator();

                    // Loading message with spinner
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(
                            egui::RichText::new(&self.message)
                                .size(14.0)
                                .color(egui::Color32::LIGHT_BLUE),
                        );
                    });

                    // Progress indicator
                    let progress = if let Some(start_time) = self.start_time {
                        (start_time.elapsed().as_millis() as f32 / 1500.0).min(1.0)
                    } else {
                        0.0
                    };

                    // Draw progress bar
                    let progress_bar_rect = ui.available_rect_before_wrap();
                    let progress_width = progress_bar_rect.width() * progress;
                    let progress_rect = egui::Rect::from_min_size(
                        progress_bar_rect.min,
                        egui::Vec2::new(progress_width, 4.0),
                    );

                    ui.painter().rect_filled(
                        progress_rect,
                        egui::Rounding::ZERO,
                        egui::Color32::from_rgb(0, 195, 255),
                    );

                    ui.add_space(10.0);

                    // Version info
                    ui.label(
                        egui::RichText::new("Version 0.1.0")
                            .size(12.0)
                            .color(egui::Color32::GRAY),
                    );

                    // Copyright
                    ui.label(
                        egui::RichText::new("© 2025 AutoPR Team")
                            .size(10.0)
                            .color(egui::Color32::DARK_GRAY),
                    );
                });
            });
        });
    }

    /// Hide the splash screen
    pub fn hide(&mut self) {
        self.show = false;
        self.start_time = None;
    }

    /// Set loading message
    pub fn set_message(&mut self, message: &str) {
        self.message = message.to_string();
    }

    /// Check if splash screen should be hidden based on elapsed time
    pub fn should_hide(&self) -> bool {
        if let Some(start_time) = self.start_time {
            start_time.elapsed() >= Duration::from_millis(1500)
        } else {
            false
        }
    }
}
