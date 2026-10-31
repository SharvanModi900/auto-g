//! ForgeSight — Main Application Shell

use chrono::{DateTime, Utc};
use eframe::egui;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::analysis::time_machine::{self, TimelineData};
use crate::config::Config;
use crate::gui::components::churn_sidebar::ChurnSidebar;
use crate::gui::components::detail_panel::DetailPanel;
use crate::gui::components::module_bars::ModuleBars;
use crate::gui::components::time_scrubber::TimeScrubber;

/// Loading state for the application
#[derive(Debug, Clone, PartialEq)]
pub enum LoadState {
    /// No project loaded — show project picker
    Idle,
    /// Currently parsing git history
    Loading { message: String },
    /// Timeline data is ready
    Ready,
    /// Error occurred during loading
    Error(String),
}

/// Main application state
pub struct ForgeSightApp {
    /// Application configuration
    config: Config,

    /// Current loading state
    load_state: LoadState,

    /// Timeline data (when loaded)
    timeline: Option<TimelineData>,

    /// Current time position (0.0 to 1.0 representing position in date range)
    time_position: f32,

    /// Whether animation is playing
    is_playing: bool,

    /// Index of selected file in the timeline's files vec
    selected_file_idx: Option<usize>,

    /// Path to the currently loaded project
    project_path: Option<PathBuf>,

    /// Background loading result channel
    loading_result: Arc<Mutex<Option<Result<TimelineData, String>>>>,

    /// Whether a load is in progress
    load_in_progress: bool,
}

impl ForgeSightApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // Configure dark theme
        setup_dark_theme(_cc);

        let config = Config::load();

        // Check if we have a last project to auto-load
        let _has_last_project = config.last_project_path.is_some();

        Self {
            config,
            load_state: LoadState::Idle,
            timeline: None,
            time_position: 1.0, // Start at the end (most recent)
            is_playing: false,
            selected_file_idx: None,
            project_path: None,
            loading_result: Arc::new(Mutex::new(None)),
            load_in_progress: false,
        }
    }

    /// Open a project by path
    fn open_project(&mut self, path: PathBuf) {
        // Validate the path first
        match time_machine::validate_repo_path(&path) {
            Ok(_name) => {
                self.load_state = LoadState::Loading {
                    message: "Parsing git history...".to_string(),
                };
                self.project_path = Some(path.clone());
                self.selected_file_idx = None;
                self.time_position = 1.0;
                self.is_playing = false;
                self.timeline = None;
                self.load_in_progress = true;

                // Update config
                self.config.add_recent_project(path.to_string_lossy().to_string());
                let _ = self.config.save();

                // Start background loading
                let result_arc = self.loading_result.clone();
                let max_commits = self.config.max_commits;
                let path_clone = path.clone();

                std::thread::spawn(move || {
                    let result = time_machine::parse_timeline(&path_clone, max_commits)
                        .map_err(|e| e.to_string());
                    if let Ok(mut guard) = result_arc.lock() {
                        *guard = Some(result);
                    }
                });
            }
            Err(msg) => {
                self.load_state = LoadState::Error(msg);
            }
        }
    }

    /// Check if background loading has completed
    fn poll_loading_result(&mut self) {
        if !self.load_in_progress {
            return;
        }

        if let Ok(mut guard) = self.loading_result.lock() {
            if let Some(result) = guard.take() {
                self.load_in_progress = false;
                match result {
                    Ok(timeline) => {
                        self.timeline = Some(timeline);
                        self.load_state = LoadState::Ready;
                    }
                    Err(msg) => {
                        self.load_state = LoadState::Error(msg);
                    }
                }
            }
        }
    }

    /// Get the current time position as a DateTime
    fn current_time(&self) -> Option<DateTime<Utc>> {
        let timeline = self.timeline.as_ref()?;
        let (start, end) = timeline.date_range?;

        let range_secs = (end - start).num_seconds().max(1) as f64;
        let offset_secs = (self.time_position as f64 * range_secs) as i64;
        Some(start + chrono::Duration::seconds(offset_secs))
    }
}

impl eframe::App for ForgeSightApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Poll for background loading results
        self.poll_loading_result();

        // Advance animation if playing
        if self.is_playing && self.timeline.is_some() {
            self.time_position += 0.002;
            if self.time_position >= 1.0 {
                self.time_position = 1.0;
                self.is_playing = false;
            }
            ctx.request_repaint();
        }

        match self.load_state.clone() {
            LoadState::Idle => {
                self.show_project_picker(ctx);
            }
            LoadState::Loading { ref message } => {
                self.show_loading_screen(ctx, message);
            }
            LoadState::Ready => {
                self.show_timeline_view(ctx);
            }
            LoadState::Error(ref msg) => {
                self.show_error_screen(ctx, msg);
            }
        }
    }
}

impl ForgeSightApp {
    /// Show the project picker / welcome screen
    fn show_project_picker(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);

                // Title
                let heading = egui::RichText::new("ForgeSight")
                    .size(48.0)
                    .color(egui::Color32::from_rgb(255, 153, 51))
                    .strong();
                ui.label(heading);

                ui.add_space(8.0);

                let subtitle = egui::RichText::new("Codebase Time Machine")
                    .size(18.0)
                    .color(egui::Color32::from_rgb(140, 110, 80));
                ui.label(subtitle);

                ui.add_space(60.0);

                // Open project button
                let open_btn = egui::Button::new(
                    egui::RichText::new("  Open Rust Project  ")
                        .size(16.0)
                        .color(egui::Color32::WHITE),
                )
                .fill(egui::Color32::from_rgb(255, 153, 51))
                .rounding(8.0)
                .min_size(egui::vec2(260.0, 44.0));

                if ui.add(open_btn).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_title("Select a Rust Project")
                        .pick_folder()
                    {
                        self.open_project(path);
                    }
                }

                // Recent projects
                if !self.config.recent_projects.is_empty() {
                    ui.add_space(40.0);

                    let recent_label = egui::RichText::new("Recent Projects")
                        .size(14.0)
                        .color(egui::Color32::from_rgb(140, 110, 80));
                    ui.label(recent_label);

                    ui.add_space(8.0);

                    for recent in self.config.recent_projects.clone() {
                        let display_name = PathBuf::from(&recent)
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| recent.clone());

                        let path_display = egui::RichText::new(format!(
                            "  {}  ",
                            display_name
                        ))
                        .size(13.0)
                        .color(egui::Color32::from_rgb(80, 60, 40));

                        let btn = egui::Button::new(path_display)
                            .fill(egui::Color32::from_rgb(255, 243, 224))
                            .rounding(6.0)
                            .min_size(egui::vec2(260.0, 32.0));

                        if ui.add(btn).clicked() {
                            let path = PathBuf::from(&recent);
                            if path.exists() {
                                self.open_project(path);
                            } else {
                                self.load_state = LoadState::Error(
                                    format!("Project path no longer exists: {}", recent),
                                );
                            }
                        }
                    }
                }

                ui.add_space(40.0);

                let hint = egui::RichText::new("Select a local folder containing a .git repository")
                    .size(12.0)
                    .color(egui::Color32::from_rgb(160, 130, 100));
                ui.label(hint);
            });
        });
    }

    /// Show loading screen with spinner
    fn show_loading_screen(&self, ctx: &egui::Context, message: &str) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(200.0);

                ui.spinner();
                ui.add_space(16.0);

                let msg = egui::RichText::new(message)
                    .size(16.0)
                    .color(egui::Color32::from_rgb(140, 110, 80));
                ui.label(msg);
            });
        });
    }

    /// Show error screen
    fn show_error_screen(&mut self, ctx: &egui::Context, msg: &str) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(200.0);

                let err = egui::RichText::new(format!("Error: {}", msg))
                    .size(14.0)
                    .color(egui::Color32::from_rgb(255, 100, 100));
                ui.label(err);

                ui.add_space(20.0);

                if ui
                    .button("  Back  ")
                    .clicked()
                {
                    self.load_state = LoadState::Idle;
                }
            });
        });
    }

    /// Show the main timeline view
    fn show_timeline_view(&mut self, ctx: &egui::Context) {
        // Top bar with project name and open button
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(8.0);

                let logo = egui::RichText::new("ForgeSight")
                    .size(16.0)
                    .color(egui::Color32::from_rgb(255, 153, 51))
                    .strong();
                ui.label(logo);

                ui.separator();

                if let Some(ref path) = self.project_path {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let proj_label = egui::RichText::new(format!("{}", name))
                        .size(13.0)
                        .color(egui::Color32::from_rgb(80, 60, 40));
                    ui.label(proj_label);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(8.0);

                    if ui.button("Open Project").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_title("Select a Rust Project")
                            .pick_folder()
                        {
                            self.open_project(path);
                        }
                    }

                    // Stats
                    if let Some(ref timeline) = self.timeline {
                        let stats = egui::RichText::new(format!(
                            "{} commits  |  {} files",
                            timeline.total_commits, timeline.total_files
                        ))
                        .size(12.0)
                        .color(egui::Color32::from_rgb(140, 110, 80));
                        ui.label(stats);
                    }
                });
            });
        });

        // Bottom panel: time scrubber
        if self.timeline.is_some() {
            TimeScrubber::new(&mut self.time_position, &mut self.is_playing)
                .timeline_data(self.timeline.as_ref().unwrap())
                .show(ctx);
        }

        // Left sidebar: churn ranking
        if self.timeline.is_some() {
            let max_churn = self.timeline.as_ref().unwrap().max_churn();
            let current_time = self.current_time();
            ChurnSidebar::new(&mut self.selected_file_idx)
                .timeline_data(self.timeline.as_ref().unwrap())
                .max_churn(max_churn)
                .current_time(current_time)
                .show(ctx);
        }

        // Right panel: detail panel (when a file is selected)
        if let (Some(timeline), Some(selected_idx)) = (&self.timeline, self.selected_file_idx) {
            if selected_idx < timeline.files.len() {
                DetailPanel::new(&timeline.files[selected_idx])
                    .timeline_data(timeline)
                    .show(ctx);
            }
        }

        // Central panel: module evolution bars
        if self.timeline.is_some() {
            let current_time = self.current_time();
            ModuleBars::new(&mut self.selected_file_idx)
                .timeline_data(self.timeline.as_ref().unwrap())
                .current_time(current_time)
                .show(ctx);
        }
    }
}

/// Set up the light saffron theme
fn setup_dark_theme(cc: &eframe::CreationContext<'_>) {
    let mut visuals = egui::Visuals::light();

    // Background colors — warm cream
    visuals.panel_fill = egui::Color32::from_rgb(255, 251, 245); // #FFFBF5
    visuals.window_fill = egui::Color32::from_rgb(255, 255, 255); // white cards
    visuals.extreme_bg_color = egui::Color32::from_rgb(245, 238, 228);

    // Widget colors
    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(255, 255, 255);
    visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(80, 60, 40);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(255, 243, 224);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(255, 233, 203);

    // Selection — saffron
    visuals.selection.bg_fill = egui::Color32::from_rgb(255, 153, 51); // #FF9933
    visuals.selection.stroke.color = egui::Color32::from_rgb(255, 255, 255);

    // Panel stroke — warm beige borders
    visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(80, 60, 40);

    cc.egui_ctx.set_visuals(visuals);
}
