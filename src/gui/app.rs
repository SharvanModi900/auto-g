//! AutoPR GUI Application
//! Main GUI interface for the AutoPR application

use eframe::egui;
use std::sync::{Arc, Mutex};
use tokio::runtime::Runtime;
use chrono;

use crate::discovery::github_discovery::{GitHubRepo, discover_repos_with_stats, DiscoveryResult};
use crate::repository::repo;
use crate::analysis::analyzer;
use crate::gui::splash::SplashScreen;

/// Main AutoPR GUI application
pub struct AutoPRApp {
    /// Application state
    pub state: AppState,
    
    /// Discovered repositories
    pub repositories: Vec<GitHubRepo>,
    
    /// Analysis results
    pub analysis_results: Vec<String>,
    
    /// UI input fields
    pub min_stars: u32,
    pub max_stars: u32,
    pub repo_limit: u32,
    
    /// Date range for repository discovery
    pub date_after: String,
    
    /// Status message
    pub status_message: String,
    
    /// Repositories to analyze
    pub repos_to_analyze: Vec<usize>,
    
    /// Manual repository URL
    pub manual_repo_url: String,
    
    /// Flag to indicate if we should start discovering repositories
    pub should_discover: bool,
    
    /// Flag to indicate if we should start analyzing a repository
    pub should_analyze: Option<String>,
    
    /// Total repositories found
    pub total_repositories: u32,
    
    /// Last discovery timestamp
    pub last_discovery: String,
    
    /// Async runtime for background tasks
    runtime: Arc<Mutex<Runtime>>,
    
    /// Splash screen
    splash_screen: SplashScreen,
    
    /// Selected repository for commit info
    pub selected_repo: Option<usize>,
    
    /// Commit information for selected repository
    pub commit_info: Option<repo::CommitInfo>,
    
    /// Current repository being analyzed
    pub current_analysis_repo: Option<String>,
}

/// Application state
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppState {
    Idle,
    Discovering,
    Analyzing,
}

impl Default for AutoPRApp {
    fn default() -> Self {
        Self {
            state: AppState::Idle,
            repositories: Vec::new(),
            analysis_results: Vec::new(),
            min_stars: 0,
            max_stars: 1000,
            repo_limit: 5,
            date_after: "2020-01-01".to_string(),
            status_message: "Ready".to_string(),
            repos_to_analyze: Vec::new(),
            manual_repo_url: String::new(),
            should_discover: false,
            should_analyze: None,
            total_repositories: 0,
            last_discovery: "Never".to_string(),
            runtime: Arc::new(Mutex::new(Runtime::new().expect("Failed to create Tokio runtime"))),
            splash_screen: SplashScreen::new(),
            selected_repo: None,
            commit_info: None,
            current_analysis_repo: None,
        }
    }
}

impl AutoPRApp {
    /// Create a new AutoPRApp
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
    
    /// Discover repositories
    pub fn discover_repositories(&mut self) {
        self.should_discover = true;
        // Clear existing data when starting a new discovery
        self.repositories.clear();
        self.analysis_results.clear();
        self.commit_info = None;
        self.selected_repo = None;
        self.current_analysis_repo = None;
        self.status_message = "Discovering repositories...".to_string();
    }
    
    /// Analyze a repository
    pub fn analyze_repository(&mut self, repo_url: &str) {
        self.should_analyze = Some(repo_url.to_string());
        self.current_analysis_repo = Some(repo_url.to_string());
    }
    
    /// Show commit information for a repository
    fn show_commit_info(&mut self, repo_index: usize) {
        self.selected_repo = Some(repo_index);
        self.commit_info = None;
        self.status_message = "Fetching commit information...".to_string();
        
        // Clone the repository URL to avoid borrowing issues
        if let Some(repo) = self.repositories.get(repo_index) {
            let repo_url = repo.html_url.clone();
            
            // Run the commit info fetching synchronously
            let rt = self.runtime.lock().unwrap();
            let commit_info = rt.block_on(async {
                // Prepare repository for analysis (clone if remote)
                match repo::prepare_repo_for_analysis(&repo_url) {
                    Ok(analysis_path) => {
                        // Get commit information
                        match repo::get_repo_commit_info(&analysis_path) {
                            Ok(info) => Some(info),
                            Err(e) => {
                                eprintln!("Error getting commit info: {}", e);
                                None
                            }
                        }
                    },
                    Err(e) => {
                        eprintln!("Error preparing repository: {}", e);
                        None
                    }
                }
            });
            
            self.commit_info = commit_info;
            if self.commit_info.is_some() {
                self.status_message = "Commit information fetched successfully".to_string();
            } else {
                self.status_message = "Failed to fetch commit information".to_string();
            }
        }
    }
}

impl eframe::App for AutoPRApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Show splash screen if needed
        if self.splash_screen.show {
            self.splash_screen.update(ctx);
            
            // Check if splash screen should be hidden
            if self.splash_screen.should_hide() {
                self.splash_screen.hide();
            }
            
            // Request repaint to keep checking
            ctx.request_repaint();
            return;
        }
        
        // Handle repository discovery
        if self.should_discover {
            self.should_discover = false;
            self.state = AppState::Discovering;
            // Clear existing data when starting a new discovery
            self.repositories.clear();
            self.analysis_results.clear();
            self.commit_info = None;
            self.selected_repo = None;
            self.current_analysis_repo = None;
            self.status_message = "Discovering repositories...".to_string();
            
            let min_stars = self.min_stars;
            let max_stars = self.max_stars;
            let limit = self.repo_limit;
            let date_after = self.date_after.clone();
            
            // Run the discovery synchronously
            let rt = self.runtime.lock().unwrap();
            let discovery_result = rt.block_on(async {
                discover_repos_with_stats(min_stars, max_stars, limit, &date_after).await.unwrap_or_else(|e| {
                    eprintln!("Error discovering repositories: {}", e);
                    DiscoveryResult { repositories: Vec::new(), total_count: 0 }
                })
            });
            
            // Update statistics
            self.total_repositories = discovery_result.total_count;
            self.last_discovery = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            
            self.repositories = discovery_result.repositories;
            self.state = AppState::Idle;
            self.status_message = format!("Discovered {} repositories out of {} total", self.repositories.len(), self.total_repositories);
            
            // Request repaint to update the UI
            ctx.request_repaint();
        }
        
        // Handle repository analysis
        if let Some(repo_url) = self.should_analyze.take() {
            self.state = AppState::Analyzing;
            self.status_message = format!("Analyzing repository: {}", repo_url);
            self.analysis_results.clear();
            
            // Run the analysis synchronously
            let rt = self.runtime.lock().unwrap();
            let results = rt.block_on(async {
                // Prepare repository for analysis (clone if remote)
                match repo::prepare_repo_for_analysis(&repo_url) {
                    Ok(analysis_path) => {
                        // Analyze for missing tests
                        match analyzer::find_missing_tests(&analysis_path) {
                            Ok(missing_tests) => missing_tests,
                            Err(e) => {
                                eprintln!("Error analyzing repository: {}", e);
                                Vec::new()
                            }
                        }
                    },
                    Err(e) => {
                        eprintln!("Error preparing repository: {}", e);
                        Vec::new()
                    }
                }
            });
            
            self.analysis_results = results;
            self.state = AppState::Idle;
            self.status_message = format!("Analysis complete. Found {} files with missing tests", self.analysis_results.len());
            
            // Request repaint to update the UI
            ctx.request_repaint();
        }
        
        egui::CentralPanel::default().show(ctx, |ui| {
           // ui.heading("AutoPR - Autonomous Code Improvement & Test Generation System");
            
            ui.separator();
            
            // Repository discovery controls
            ui.horizontal(|ui| {
                ui.label("Min Stars:");
                ui.add(egui::DragValue::new(&mut self.min_stars).speed(1));
                
                ui.label("Max Stars:");
                ui.add(egui::DragValue::new(&mut self.max_stars).speed(1));
                
                ui.label("Limit:");
                ui.add(egui::DragValue::new(&mut self.repo_limit).speed(1));
                
                ui.label("Date After:");
                ui.text_edit_singleline(&mut self.date_after);
                
                if ui.button("Discover Repositories").clicked() {
                    self.discover_repositories();
                }
            });
            
            ui.separator();
            
            // Status display
            ui.horizontal(|ui| {
                ui.label("Status:");
                ui.colored_label(egui::Color32::GREEN, &self.status_message);
                
                // Show spinner when discovering
                if self.state == AppState::Discovering {
                    ui.spinner();
                }
            });
            
            // Statistics display
            ui.horizontal(|ui| {
                ui.label("Total Repositories Found:");
                ui.colored_label(egui::Color32::BLUE, &self.total_repositories.to_string());
                ui.label("Last Discovery:");
                ui.colored_label(egui::Color32::BLUE, &self.last_discovery);
            });
            
            ui.separator();
            
            // Repository list
            if !self.repositories.is_empty() {
                ui.heading("Discovered Repositories");
                ui.label(format!("Showing repositories from after: {}", self.date_after));
                
                egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                    // Create a list of buttons to handle
                    let mut analyze_buttons = Vec::new();
                    let mut info_buttons = Vec::new();
                    
                    for (i, repo) in self.repositories.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(&repo.full_name);
                            ui.label(format!("({} stars)", repo.stargazers_count));
                            ui.hyperlink_to("View on GitHub", &repo.html_url);
                            
                            if ui.button("Analyze").clicked() {
                                analyze_buttons.push(i);
                            }
                            
                            if ui.button("Commit Info").clicked() {
                                info_buttons.push(i);
                            }
                        });
                    }
                    
                    // Handle button clicks outside the loop
                    for i in analyze_buttons {
                        self.repos_to_analyze.push(i);
                    }
                    
                    for i in info_buttons {
                        self.show_commit_info(i);
                    }
                });
            } else if self.state == AppState::Discovering {
                // Show loading message when discovering
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Discovering repositories, please wait...");
                });
            }
            
            // Display commit information if available
            if let Some(ref commit_info) = self.commit_info {
                ui.separator();
                ui.heading("Commit Information");
                egui::Grid::new("commit_info_grid").num_columns(2).spacing([40.0, 4.0]).striped(true).show(ui, |ui| {
                    ui.label("Base Commit:");
                    ui.label(&commit_info.base_commit[..8]); // Show first 8 characters
                    ui.end_row();
                    
                    ui.label("Head Commit:");
                    ui.label(&commit_info.head_commit[..8]); // Show first 8 characters
                    ui.end_row();
                    
                    ui.label("Commit Hash:");
                    ui.label(&commit_info.commit_hash[..8]); // Show first 8 characters
                    ui.end_row();
                });
            }
            
            // Handle repository analysis
            // We need to collect the URLs first to avoid borrowing issues
            let urls_to_analyze: Vec<String> = self.repos_to_analyze
                .drain(..)
                .filter_map(|i| self.repositories.get(i))
                .map(|repo| repo.html_url.clone())
                .collect();
                
            for url in urls_to_analyze {
                self.analyze_repository(&url);
            }
            
            // Analysis results
            if !self.analysis_results.is_empty() {
                ui.separator();
                // Show which repository is being analyzed
                if let Some(ref repo_url) = self.current_analysis_repo {
                    ui.heading(format!("Analysis Results for: {}", repo_url));
                } else {
                    ui.heading("Analysis Results");
                }
                
                // Improved scroll area with better sizing
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for result in &self.analysis_results {
                            ui.label(result);
                            ui.separator();
                        }
                    });
            } else if self.state == AppState::Analyzing {
                // Show loading message when analyzing
                ui.separator();
                if let Some(ref repo_url) = self.current_analysis_repo {
                    ui.heading(format!("Analyzing repository: {}", repo_url));
                } else {
                    ui.heading("Analyzing repository");
                }
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Please wait while the analysis is in progress...");
                });
            }
            
            // Manual repository analysis
            ui.separator();
            ui.heading("Manual Repository Analysis");
            
            ui.text_edit_singleline(&mut self.manual_repo_url);
            
            let manual_url = self.manual_repo_url.clone();
            if ui.button("Analyze Repository").clicked() && !manual_url.is_empty() {
                self.analyze_repository(&manual_url);
                self.manual_repo_url.clear();
            }
        });
        
        // Request repaint to keep UI responsive
        ctx.request_repaint();
    }
}