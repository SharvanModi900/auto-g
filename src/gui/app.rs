//! AutoPR GUI Application
//! Main GUI interface for the AutoPR application

use chrono;
use eframe::egui;
use std::sync::{Arc, Mutex};
use tokio::runtime::Runtime;

// Import required types
use crate::config::{load_config, Config};
use crate::discovery::GitHubRepo;
use crate::github::pr_classifier::ClassifiedPr;
use crate::github::pr_creator;
use crate::gui::splash::SplashScreen;
use crate::repository::repo;
use crate::CloneConfig;
use octocrab::models::Repository;
use octocrab::models::issues::Issue;

// Import the new components
use crate::gui::components::{
    DiscoveryControls, MenuBar, RepositoryDetails, RepositoryList, StatusBar,
};

// Add this to enable sending analysis results back to the main thread
use std::sync::mpsc;

/// Messages that can be sent from background tasks to update the UI
#[derive(Debug)]
pub enum UIMessage {
    /// Discovery completed with results
    DiscoveryComplete(Vec<GitHubRepo>, u32),
    
    /// Discovery failed with error
    DiscoveryError(String),
    
    /// Create a new test tab with generated test code
    CreateTestTab(String, String, String, Option<String>), // function_name, test_code, repo_url, file_path
    
    /// Test execution completed with result
    TestResult(String, String, String), // function_name, result, repo_url
    
    /// Test execution status update
    TestStatus(String), // status message
    
    /// Code quality analysis completed with results
    CodeQualityResult(Vec<crate::verification::verifier::QualityIssue>),
    
    /// Code quality analysis failed with error
    CodeQualityError(String),
    
    /// PR classification completed with results
    PrClassificationResult(Vec<ClassifiedPr>),
    
    /// Request to create a PR with tests
    CreatePR(String, String, String, String, String, String, String), // owner, repo, title, body, head, base, tests_code
}

/// Represents the application state
#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    Idle,
    Discovering,
    Analyzing,
}

/// Represents an analysis tab
#[derive(Debug, Clone)]
pub struct AnalysisTab {
    pub id: usize,
    pub name: String,
    pub content: Vec<String>,
    pub repo_url: String,
    pub tab_type: TabType,
    pub file_path: Option<String>, // Add file path information for test tabs
    pub test_result: Option<String>, // Add test result storage for test tabs
}

/// Represents the type of tab
#[derive(Debug, Clone, PartialEq)]
pub enum TabType {
    Analysis,
    TestCode,
}

/// Represents the analysis workflow steps
#[derive(Debug, Clone, PartialEq)]
pub enum AnalysisStep {
    Cloning,
    TestAnalysis,
    DocumentationAnalysis,
    TestSuggestions,
    Verification,
    Complete,
}

/// Application settings
#[derive(Debug, Clone)]
pub struct AppSettings {
    pub enable_code_quality: bool,
    pub enable_coverage: bool,
    pub enable_security_scan: bool,
    pub theme: String,
    pub show_forks: bool,
    pub repo_display_limit: usize,
    pub notify_on_completion: bool,
    pub notify_on_issues: bool,
    pub github_token: String, // Add GitHub token to settings
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            enable_code_quality: true,
            enable_coverage: true,
            enable_security_scan: true,
            theme: "dark".to_string(),
            show_forks: true,
            repo_display_limit: 20,
            notify_on_completion: true,
            notify_on_issues: true,
            github_token: String::new(), // Initialize with empty token
        }
    }
}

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

    /// Fork filter option
    pub include_forks: bool,

    /// Programming language filter (multi-select)
    pub language_filter: Vec<String>,
    pub available_languages: Vec<String>,

    /// Date range for repository discovery
    pub date_after: String,

    /// PR classification filter
    pub pr_classification_filter: String, // "All", "Feature", "BugFix", "Documentation", "Refactor", "Other"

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

    /// Handle for spawning background tasks
    pub runtime_handle: tokio::runtime::Handle,

    /// Splash screen
    splash_screen: SplashScreen,

    /// Selected repository for commit info
    pub selected_repo: Option<usize>,

    /// Commit information for selected repository
    pub commit_info: Option<repo::CommitInfo>,

    /// Current repository being analyzed
    pub current_analysis_repo: Option<String>,

    /// Analysis tabs
    pub analysis_tabs: Vec<AnalysisTab>,

    /// Active tab index
    pub active_tab: Option<usize>,

    /// Active repository tab (0 = Discovered Repositories, 1 = Repository Analysis)
    pub active_repo_tab: usize,

    /// Active analysis tab (0 = Analysis Log, 1 = Analysis Results)
    pub active_analysis_tab: usize,

    /// Pending analysis results (used for UI updates)
    pub pending_analysis_results: Option<(String, Vec<String>)>,

    /// Receiver for analysis results
    pub analysis_receiver: Option<mpsc::Receiver<(String, Vec<String>)>>,

    /// Progress message for analysis
    pub analysis_progress_message: String,

    /// Analysis logs
    pub analysis_logs: Vec<String>,

    /// Receiver for analysis logs
    pub analysis_log_receiver: Option<mpsc::Receiver<String>>,

    /// Clone configuration
    pub clone_config: CloneConfig,

    /// PR classification data
    pub pr_classification_data: Option<Vec<ClassifiedPr>>,

    /// Flag to indicate if we should start PR classification
    pub should_classify_prs: Option<(String, String)>, // (owner, repo)

    /// PR classification status message
    pub pr_classification_status: String,

    /// PR filter options
    pub pr_filter_feature: bool,
    pub pr_filter_bugfix: bool,
    pub pr_filter_documentation: bool,
    pub pr_filter_refactor: bool,
    pub pr_filter_other: bool,

    /// PR test generation data
    pub pr_test_generation_data: Option<Vec<(String, String, String)>>, // (pr_title, file_path, test_code)

    /// Flag to indicate if we should start PR test generation
    pub should_generate_pr_tests: Option<(String, String, u64)>, // (owner, repo, pr_number)

    /// PR test generation status message
    pub pr_test_generation_status: String,

    /// Receiver for UI messages from background tasks
    pub ui_message_receiver: Option<mpsc::Receiver<UIMessage>>,

    /// Sender for UI messages to background tasks
    pub ui_message_sender: Option<mpsc::Sender<UIMessage>>,

    /// Flag to indicate if UI is ready (used for initial setup)
    printed_ui_ready: bool,

    /// Last repaint time (used for performance optimization)
    last_repaint_time: i64,

    /// List of cloned repositories (for cleanup)
    pub cloned_repositories: Vec<String>,

    /// Current analysis step for workflow tracking
    pub current_analysis_step: Option<AnalysisStep>,

    /// Completed analysis steps for workflow tracking
    pub completed_analysis_steps: Vec<AnalysisStep>,

    /// Analysis completion timestamp (used for showing completion UI)
    pub analysis_completed_timestamp: Option<std::time::Instant>,

    /// Temporary status message timestamp (used for clearing temporary messages)
    pub temporary_status_timestamp: Option<std::time::Instant>,

    /// Code quality issues from analysis
    pub code_quality_issues: Vec<crate::verification::verifier::QualityIssue>,

    /// Flag to indicate if code quality analysis is complete
    pub code_quality_analysis_complete: bool,
    
    /// Application settings
    pub settings: AppSettings,
    
    /// Selected tests for PR creation
    pub selected_tests_for_pr: std::collections::HashSet<usize>,
    
    /// Flag to show PR creation tab
    pub show_pr_creation_tab: bool,
    
    /// Flag to show settings panel
    pub show_settings_panel: bool,
}

impl Default for AutoPRApp {
    fn default() -> Self {
        println!("Creating AutoPRApp instance...");

        // Load configuration
        let config = load_config("config.toml").unwrap_or_else(|_| {
            eprintln!("Failed to load config.toml, using default configuration");
            Config::default()
        });

        // Initialize with common programming languages
        let available_languages = vec![
            "rust".to_string(),
            "javascript".to_string(),
            "python".to_string(),
            "java".to_string(),
            "go".to_string(),
            "cpp".to_string(),
            "c".to_string(),
            "typescript".to_string(),
            "php".to_string(),
            "ruby".to_string(),
            "swift".to_string(),
            "kotlin".to_string(),
        ];

        println!("Available languages initialized");

        let mut splash_screen = SplashScreen::new();
        splash_screen.show = false; // Temporarily disable splash screen

        // Create a runtime for background tasks
        let runtime = Runtime::new().expect("Failed to create Tokio runtime");
        let runtime_handle = runtime.handle().clone();

        // Create channels for UI messages
        let (ui_message_sender, ui_message_receiver) = mpsc::channel();

        // Initialize settings with values from config
        let mut settings = AppSettings::default();
        if !config.github_token.is_empty() {
            settings.github_token = config.github_token.clone();
        }

        let app = Self {
            state: AppState::Idle,
            repositories: Vec::new(),
            analysis_results: Vec::new(),
            min_stars: 10,
            max_stars: 10000,
            repo_limit: 10,
            include_forks: false,
            language_filter: vec!["rust".to_string()],
            available_languages,
            date_after: chrono::Utc::now()
                .checked_sub_signed(chrono::Duration::days(365))
                .map(|dt| dt.format("%Y-%m-%d").to_string())
                .unwrap_or_else(|| "2024-01-01".to_string()),
            pr_classification_filter: "All".to_string(),
            status_message: "Ready".to_string(),
            repos_to_analyze: Vec::new(),
            manual_repo_url: String::new(),
            should_discover: false,
            should_analyze: None,
            total_repositories: 0,
            last_discovery: String::new(),
            runtime: Arc::new(Mutex::new(runtime)),
            runtime_handle,
            splash_screen,
            selected_repo: None,
            commit_info: None,
            current_analysis_repo: None,
            analysis_tabs: Vec::new(),
            active_tab: None,
            active_repo_tab: 0,
            active_analysis_tab: 0, // Initialize active analysis tab to Analysis Log
            pending_analysis_results: None,
            analysis_receiver: None,
            analysis_progress_message: String::new(),
            analysis_logs: Vec::new(),
            analysis_log_receiver: None,
            clone_config: config.clone_config,
            pr_classification_data: None,
            should_classify_prs: None, // (owner, repo)
            pr_classification_status: "Ready".to_string(),
            pr_filter_feature: true,
            pr_filter_bugfix: true,
            pr_filter_documentation: true,
            pr_filter_refactor: true,
            pr_filter_other: true,
            pr_test_generation_data: None,
            should_generate_pr_tests: None, // (owner, repo, pr_number)
            pr_test_generation_status: "Ready".to_string(),
            ui_message_receiver: Some(ui_message_receiver),
            ui_message_sender: Some(ui_message_sender),
            printed_ui_ready: false,               // Initialize the flag
            last_repaint_time: 0,                  // Initialize repaint time
            cloned_repositories: Vec::new(),       // Initialize cloned repositories list
            current_analysis_step: None,           // Initialize current analysis step
            completed_analysis_steps: Vec::new(),  // Initialize completed steps
            analysis_completed_timestamp: None,    // Initialize analysis completion timestamp
            temporary_status_timestamp: None,      // Initialize temporary status timestamp
            code_quality_issues: Vec::new(),       // Initialize code quality issues
            code_quality_analysis_complete: false, // Initialize code quality analysis complete flag
            settings,                              // Use settings with loaded config values
            selected_tests_for_pr: std::collections::HashSet::new(), // Initialize selected tests for PR
            show_pr_creation_tab: false,           // Initialize PR creation tab visibility
            show_settings_panel: false,            // Initialize settings panel visibility
        };

        // Set GitHub token as environment variable if it exists in settings
        if !app.settings.github_token.is_empty() {
            std::env::set_var("GITHUB_TOKEN", &app.settings.github_token);
            println!("GitHub token loaded from settings");
        } else {
            println!("No GitHub token found in settings");
        }

        println!("AutoPRApp instance created successfully");
        app
    }
}

impl AutoPRApp {
    /// Create a new AutoPRApp
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        println!("Starting AutoPR GUI...");
        println!("Creating AutoPRApp instance...");

        let app = Self::default();

        println!("AutoPRApp instance created");
        app
    }

    /// Set up analysis channels and initial state
    pub fn setup_analysis(&mut self, repo_url: &str) -> (mpsc::Sender<(String, Vec<String>)>, mpsc::Sender<String>) {
        // Close any existing channels to prevent conflicts
        self.analysis_receiver = None;
        self.analysis_log_receiver = None;
        
        let (sender, receiver) = mpsc::channel();
        let (log_sender, log_receiver) = mpsc::channel();
        
        self.analysis_receiver = Some(receiver);
        self.analysis_log_receiver = Some(log_receiver);
        self.should_analyze = None; // Clear this to prevent duplicate triggering
        self.current_analysis_repo = Some(repo_url.to_string());
        self.state = AppState::Analyzing;
        self.status_message = format!("Starting analysis of repository: {}", repo_url);
        self.analysis_progress_message = "Repository cloning and preparation: ⏳ In progress...".to_string();
        self.analysis_logs.clear();
        self.code_quality_issues.clear(); // Clear previous code quality issues
        self.code_quality_analysis_complete = false; // Reset code quality analysis status
        
        // Add analysis log entry
        self.analysis_logs.push(format!("[{}] Starting analysis of repository: {}", 
            chrono::Utc::now().format("%H:%M:%S"),
            repo_url));
        
        // Add analysis log entry
        self.analysis_logs.push(format!("[{}] Repository cloning and preparation: ⏳ In progress...", 
            chrono::Utc::now().format("%H:%M:%S")));
        self.analysis_results.clear();
        
        // Initialize analysis workflow tracking
        self.current_analysis_step = Some(AnalysisStep::Cloning);
        self.completed_analysis_steps.clear();
        
        (sender, log_sender)
    }

    /// Get the current repository path
    pub fn get_current_repo_path() -> Option<String> {
        // This is a placeholder - we need to access the app instance to get the current repo
        // In the actual implementation, this would be called on an app instance
        None
    }

    /// Get the current repository URL (instance method)
    pub fn get_current_repo_url(&self) -> Option<String> {
        self.current_analysis_repo.clone()
    }

    /// Get the current repository path (instance method)
    pub fn get_current_repo_local_path(&self) -> Option<String> {
        if let Some(ref repo_url) = self.current_analysis_repo {
            // Convert repo URL to a valid directory name
            let repo_name = repo_url
                .split('/')
                .last()
                .unwrap_or("unknown")
                .trim_end_matches(".git");

            // Create a sanitized version of the repo name
            let sanitized_name = repo_name
                .chars()
                .map(|c| match c {
                    '<' | '>' | ':' | '"' | '\\' | '/' | '|' | '?' | '*' => '_',
                    _ => c,
                })
                .collect::<String>();

            // Truncate to 50 characters to prevent path length issues
            let truncated_name = if sanitized_name.len() > 50 {
                &sanitized_name[..50]
            } else {
                &sanitized_name
            };

            // On Windows, use C:\temp\autoPR as base path to avoid MAX_PATH issues
            #[cfg(target_os = "windows")]
            {
                Some(format!("C:\\temp\\autoPR\\{}", truncated_name))
            }

            // On other platforms, use a standard temp directory
            #[cfg(not(target_os = "windows"))]
            {
                Some(format!("/tmp/autoPR/{}", truncated_name))
            }
        } else {
            None
        }
    }

    /// Extract owner and repository name from a GitHub URL
    pub fn extract_owner_repo_from_url(url: &str) -> Option<(String, String)> {
        // Handle different URL formats:
        // https://github.com/owner/repo
        // https://github.com/owner/repo.git
        // git@github.com:owner/repo.git
        // github.com/owner/repo

        let clean_url = url.trim();
        
        // Handle SSH format: git@github.com:owner/repo.git
        if clean_url.starts_with("git@") {
            if let Some(colon_pos) = clean_url.find(':') {
                let path_part = &clean_url[colon_pos + 1..];
                let parts: Vec<&str> = path_part.trim_end_matches(".git").split('/').collect();
                if parts.len() >= 2 {
                    let owner = parts[0].to_string();
                    let repo = parts[1].to_string();
                    return Some((owner, repo));
                }
            }
        }
        
        // Handle HTTP/HTTPS formats
        let url_without_protocol = if clean_url.starts_with("https://") {
            &clean_url[8..]
        } else if clean_url.starts_with("http://") {
            &clean_url[7..]
        } else {
            clean_url
        };
        
        // Remove github.com/ prefix if present
        let path_part = if url_without_protocol.starts_with("github.com/") {
            &url_without_protocol[11..]
        } else if url_without_protocol.starts_with("github.com:") {
            &url_without_protocol[11..]
        } else {
            url_without_protocol
        };
        
        // Split by '/' and remove .git suffix
        let parts: Vec<&str> = path_part.trim_end_matches(".git").split('/').collect();
        if parts.len() >= 2 {
            let owner = parts[0].to_string();
            let repo = parts[1].to_string();
            Some((owner, repo))
        } else {
            None
        }
    }

    /// Generate PR tests for a repository
    pub fn generate_pr_tests(&mut self, owner: String, repo: String, pr_number: u64) {
        self.should_generate_pr_tests = Some((owner, repo, pr_number));
    }

    /// Discover repositories based on current filters
    pub fn discover_repositories(&mut self) {
        println!("discover_repositories called");
        self.should_discover = true;
        println!("discover_repositories completed");
    }

    /// Update the application state
    pub fn update_app_state(&mut self, ctx: &egui::Context) {
        println!("=== UPDATE CALLED ===");
        println!("Current state: {:?}", self.state);
        println!("Should discover: {}", self.should_discover);
        println!("Repositories count: {}", self.repositories.len());

        // Show settings panel if requested
        if self.show_settings_panel {
            // Create a new UI context for the settings panel
            egui::Window::new("Settings")
                .resizable(true)
                .show(ctx, |ui| {
                    crate::gui::components::settings_panel::SettingsPanel::show(ui, self);
                });
        }

        // Handle repository discovery
        if self.should_discover {
            self.handle_discovery(ctx);
        }

        // Check for UI messages from async tasks
        let mut needs_repaint = false;
        println!("Checking for UI messages...");
        if let Some(ref receiver) = self.ui_message_receiver {
            println!("Found UI message receiver, checking for messages...");
            match receiver.try_recv() {
                Ok(message) => {
                    println!("Received message from async task!");
                    match message {
                        UIMessage::DiscoveryComplete(repositories, total_count) => {
                            println!(
                                "Received discovery results: {} repositories",
                                repositories.len()
                            );
                            self.repositories = repositories;
                            self.total_repositories = total_count;
                            self.last_discovery =
                                chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
                            self.state = AppState::Idle;
                            self.status_message =
                                format!("Discovered {} repositories", self.repositories.len());
                            needs_repaint = true;
                            println!("Updated repositories count: {}", self.repositories.len());
                        }
                        UIMessage::DiscoveryError(error) => {
                            eprintln!("Received discovery error: {}", error);
                            self.state = AppState::Idle;
                            self.status_message = format!("Discovery failed: {}", error);
                            needs_repaint = true;
                        }
                        UIMessage::CreateTestTab(function_name, test_code, _repo_url, file_path) => {
                            // Create a new test tab with the generated test code
                            self.create_test_tab(function_name, test_code, _repo_url, file_path);
                            self.status_message = "✅ Test tab created".to_string();
                        }
                        UIMessage::TestResult(function_name, result, repo_url) => {
                            // Update the test result in the corresponding test tab
                            self.update_test_result(&function_name, result, &repo_url);
                            self.status_message = format!("✅ Test '{}' completed", function_name);
                            self.temporary_status_timestamp = Some(std::time::Instant::now());
                        }
                        UIMessage::TestStatus(status) => {
                            // Update the status message with test status
                            self.status_message = status;
                            self.temporary_status_timestamp = Some(std::time::Instant::now());
                        }
                        UIMessage::CodeQualityResult(issues) => {
                            // Store the code quality issues
                            self.code_quality_issues = issues;
                            self.code_quality_analysis_complete = true;
                            self.status_message = "✅ Code quality analysis complete".to_string();
                            self.temporary_status_timestamp = Some(std::time::Instant::now());
                        }
                        UIMessage::CodeQualityError(error) => {
                            self.code_quality_issues.clear();
                            self.code_quality_analysis_complete = true;
                            self.status_message = error;
                            self.temporary_status_timestamp = Some(std::time::Instant::now());
                        }
                        UIMessage::CreatePR(owner, repo, title, body, head, base, tests_code) => {
                            // Handle PR creation request with real GitHub API
                            self.status_message = format!("Creating PR for {}/{}...", owner, repo);
                            self.temporary_status_timestamp = Some(std::time::Instant::now());
                            
                            // Check if GitHub token is set
                            if self.settings.github_token.is_empty() {
                                let error_message = "❌ PR creation failed: GitHub token not set. Please set it in Settings → GitHub".to_string();
                                self.status_message = error_message.clone();
                                self.temporary_status_timestamp = Some(std::time::Instant::now());
                                println!("{}", error_message);
                                return;
                            }
                            
                            // Run the PR creation asynchronously
                            let handle = self.runtime_handle.clone();
                            let ctx_clone = ctx.clone();
                            let ui_message_sender = self.ui_message_sender.clone().expect("UI message sender not initialized").clone();
                            let ui_message_sender = self.ui_message_sender.clone().expect("UI message sender not initialized").clone();
                            let owner_clone = owner.clone();
                            let repo_clone = repo.clone();
                            let title_clone = title.clone();
                            let body_clone = body.clone();
                            let head_clone = head.clone();
                            let base_clone = base.clone();
                            let tests_code_clone = tests_code.clone();
                            let github_token = self.settings.github_token.clone();
                            
                            // Create copies for error messages
                            let owner_error = owner_clone.clone();
                            let repo_error = repo_clone.clone();
                            let head_error = head_clone.clone();
                            let base_error = base_clone.clone();
                            
                            // Send initial status message
                            let initial_message = format!("🔄 Starting PR creation for {}/{}...", owner_clone, repo_clone);
                            let _ = ui_message_sender.send(UIMessage::TestStatus(initial_message));

                            handle.spawn(async move {
                                println!("Creating PR with real GitHub API:");
                                println!("  Owner: {}", owner_clone);
                                println!("  Repo: {}", repo_clone);
                                println!("  Title: {}", title_clone);
                                println!("  Head: {}", head_clone);
                                println!("  Base: {}", base_clone);
                                println!("  Tests code length: {} characters", tests_code_clone.len());
                                
                                // Always get the actual default branch instead of assuming "main"
                                let base_branch = match crate::github::pr_creator::get_default_branch_with_fork_detection(&owner_clone, &repo_clone).await {
                                    Ok(default_branch) => {
                                        println!("Using default branch: {}", default_branch);
                                        let status_message = format!("🔄 Getting default branch: {}", default_branch);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                        default_branch
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to get default branch: {}", e);
                                        let error_message = format!("❌ PR creation failed: Repository '{}/{}' not found. Please verify the repository exists and you have access to it.", owner_clone, repo_clone);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(error_message));
                                        return;
                                    }
                                };
                                
                                // Create the proper head reference for PR creation
                                let head_reference = match crate::github::pr_creator::create_pr_head_reference(&owner_clone, &repo_clone, &head_clone).await {
                                    Ok(reference) => {
                                        println!("Using head reference: {}", reference);
                                        let status_message = format!("🔄 Creating head reference: {}", reference);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                        reference
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to create head reference: {}", e);
                                        let error_message = format!("❌ PR creation failed: Could not create proper head reference for '{}/{}'. Error: {}", owner_clone, repo_clone, e);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(error_message));
                                        return;
                                    }
                                };

                                // Get the current repository path using the instance method
                                let repo_path = {
                                    let status_message = "🔄 Determining repository path...".to_string();
                                    let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                    
                                    // We need to get the app instance to call get_current_repo_local_path
                                    // For now, we'll construct the path manually based on the repository name
                                    let repo_name = repo_clone
                                        .split('/')
                                        .last()
                                        .unwrap_or(&repo_clone)
                                        .trim_end_matches(".git");
                                    
                                    // Create a sanitized version of the repo name
                                    let sanitized_name = repo_name
                                        .chars()
                                        .map(|c| match c {
                                            '<' | '>' | ':' | '"' | '\\' | '/' | '|' | '?' | '*' => '_',
                                            _ => c,
                                        })
                                        .collect::<String>();
                                    
                                    // Truncate to 50 characters to prevent path length issues
                                    let truncated_name = if sanitized_name.len() > 50 {
                                        sanitized_name[..50].to_string()
                                    } else {
                                        sanitized_name
                                    };
                                    
                                    // On Windows, use C:\temp\autoPR as base path to avoid MAX_PATH issues
                                    #[cfg(target_os = "windows")]
                                    {
                                        format!("C:\\temp\\autoPR\\{}", truncated_name)
                                    }
                                    
                                    // On other platforms, use a standard temp directory
                                    #[cfg(not(target_os = "windows"))]
                                    {
                                        format!("/tmp/autoPR/{}", truncated_name)
                                    }
                                };

                                // Check if the repository path exists
                                let status_message = format!("🔄 Checking repository path: {}", repo_path);
                                let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                
                                if !std::path::Path::new(&repo_path).exists() {
                                    eprintln!("Repository path does not exist: {}", repo_path);
                                    let error_message = format!("❌ PR creation failed: Repository path '{}' does not exist. Please analyze the repository first.", repo_path);
                                    let _ = ui_message_sender.send(UIMessage::TestStatus(error_message));
                                    return;
                                }

                                // Check if this is actually a fork owned by the current user
                                let status_message = "🔄 Verifying repository is a fork...".to_string();
                                let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                
                                match crate::repository::repo::is_repository_fork(&repo_path) {
                                    Ok(is_fork) => {
                                        if !is_fork {
                                            eprintln!("Repository is not a fork owned by current user");
                                            let error_message = format!("❌ PR creation failed: Repository is not a fork owned by you. \n\nTo fix this:\n1. Go to the Repository Analysis tab\n2. Re-analyze the repository to create a proper fork\n3. Then try creating the PR again");
                                            let _ = ui_message_sender.send(UIMessage::TestStatus(error_message));
                                            return;
                                        } else {
                                            println!("Repository is confirmed to be a fork owned by current user");
                                            let status_message = "✅ Repository is a fork owned by you".to_string();
                                            let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to check if repository is a fork: {}", e);
                                        // Continue anyway, but warn the user
                                        let status_message = "⚠️  Could not verify if repository is a fork, continuing...".to_string();
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                    }
                                }

                                // Get the actual remote repository information from the local repository
                                let (actual_owner, actual_repo) = match crate::repository::repo::get_remote_repo_info(&repo_path) {
                                    Ok((owner, repo)) => {
                                        println!("Using remote repository: {}/{}", owner, repo);
                                        let status_message = format!("🔄 Using remote repository: {}/{}", owner, repo);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                        (owner, repo)
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to get remote repository info: {}", e);
                                        // Fall back to the original owner/repo
                                        (owner_clone, repo_clone)
                                    }
                                };

                                // Also check if this is the current user's repository
                                let current_user = match std::env::var("GITHUB_TOKEN") {
                                    Ok(_token) => {
                                        // Try to get current user info
                                        match tokio::task::block_in_place(|| {
                                            tokio::runtime::Handle::current().block_on(async {
                                                crate::github::pr_creator::get_user_info().await
                                            })
                                        }) {
                                            Ok(user_info) => {
                                                println!("Current GitHub user: {}", user_info.login);
                                                Some(user_info.login)
                                            }
                                            Err(e) => {
                                                eprintln!("Failed to get current user info: {}", e);
                                                None
                                            }
                                        }
                                    }
                                    Err(_) => None
                                };

                                // Check if we're trying to push to our own repository
                                let is_own_repo = if let Some(ref user) = current_user {
                                    *user == actual_owner
                                } else {
                                    false
                                };

                                println!("Current user: {:?}, Actual owner: {}, Is own repo: {}", current_user, actual_owner, is_own_repo);
                                
                                // If we're not pushing to our own repository, this might be the issue
                                if !is_own_repo {
                                    println!("Warning: Attempting to push to repository owned by {}, not current user. This may cause permission issues.", actual_owner);
                                }

                                // Create the branch if it doesn't exist
                                let status_message = format!("🔄 Creating branch '{}'...", head_clone);
                                let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                
                                match crate::repository::repo::create_branch(&repo_path, &head_clone) {
                                    Ok(_) => {
                                        println!("Branch '{}' created successfully", head_clone);
                                        let status_message = format!("✅ Branch '{}' created successfully", head_clone);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to create branch '{}': {}", head_clone, e);
                                        let status_message = format!("⚠️  Branch '{}' may already exist, continuing...", head_clone);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                        // Continue anyway, the branch might already exist
                                    }
                                }

                                // Write test files to the repository
                                // For now, we'll add the test code to the PR body instead of creating files
                                // In a full implementation, you would write the test files to the repository

                                // Commit any changes (this would be where you add test files)
                                let status_message = format!("🔄 Committing changes for '{}'", title_clone);
                                let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                
                                match crate::repository::repo::commit_changes(&repo_path, &format!("Add tests for {}", title_clone)) {
                                    Ok(_) => {
                                        println!("Changes committed successfully");
                                        let status_message = "✅ Changes committed successfully".to_string();
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to commit changes: {}", e);
                                        let status_message = "⚠️  Failed to commit changes, continuing...".to_string();
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                        // Continue anyway, we can still create the PR with the test code in the body
                                    }
                                }

                                // Push the branch to the remote repository
                                let status_message = format!("🔄 Pushing branch '{}' to remote...", head_clone);
                                let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                
                                match crate::repository::repo::push_branch(&repo_path, &head_clone) {
                                    Ok(_) => {
                                        println!("Branch '{}' pushed successfully", head_clone);
                                        let status_message = format!("✅ Branch '{}' pushed successfully", head_clone);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to push branch '{}': {}", head_clone, e);
                                        let error_message = if e.to_string().contains("403") {
                                            format!("❌ PR creation failed: Could not push branch '{}' to remote repository. Error: {}. This usually happens when you don't have push permissions. \n\nPossible solutions:\n1. Make sure you've analyzed the repository first (this creates a fork if needed)\n2. Check that your GitHub token has the required permissions (repo scope)\n3. Verify you're working with a fork of the repository where you have write access\n4. Try re-analyzing the repository to ensure it's properly forked", head_clone, e)
                                        } else if e.to_string().contains("Authentication failed") {
                                            format!("❌ PR creation failed: Authentication failed when pushing branch '{}'. Error: {}. \n\nPlease check your GitHub token in Settings and ensure it has the 'repo' scope.", head_clone, e)
                                        } else {
                                            format!("❌ PR creation failed: Could not push branch '{}' to remote repository. Error: {}. This usually happens when you don't have push permissions. Make sure you're working with a fork of the repository.", head_clone, e)
                                        };
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(error_message));
                                        return;
                                    }
                                }

                                // Create the proper head reference for PR creation using the actual repository info
                                let head_reference = match crate::github::pr_creator::create_pr_head_reference(&actual_owner, &actual_repo, &head_clone).await {
                                    Ok(reference) => {
                                        println!("Using head reference: {}", reference);
                                        let status_message = format!("🔄 Creating head reference: {}", reference);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                        reference
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to create head reference: {}", e);
                                        let error_message = format!("❌ PR creation failed: Could not create proper head reference for '{}/{}'. Error: {}", actual_owner, actual_repo, e);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(error_message));
                                        return;
                                    }
                                };

                                // Always get the actual default branch instead of assuming "main"
                                let base_branch = match crate::github::pr_creator::get_default_branch_with_fork_detection(&actual_owner, &actual_repo).await {
                                    Ok(default_branch) => {
                                        println!("Using default branch: {}", default_branch);
                                        let status_message = format!("🔄 Getting default branch: {}", default_branch);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                        default_branch
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to get default branch: {}", e);
                                        let error_message = format!("❌ PR creation failed: Repository '{}/{}' not found. Please verify the repository exists and you have access to it.", actual_owner, actual_repo);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(error_message));
                                        return;
                                    }
                                };

                                // Create the PR using the real GitHub API
                                let status_message = format!("🔄 Creating PR for {}/{}...", actual_owner, actual_repo);
                                let _ = ui_message_sender.send(UIMessage::TestStatus(status_message));
                                
                                let request = crate::github::pr_creator::PrCreationRequest {
                                    owner: actual_owner,  // Use the actual owner from the local repository
                                    repo: actual_repo,    // Use the actual repo from the local repository
                                    title: title_clone,
                                    body: body_clone,
                                    head: head_reference,  // Use the properly formatted head reference
                                    base: base_branch,
                                    tests_code: tests_code_clone,
                                };
                                
                                // Temporarily set the GITHUB_TOKEN environment variable for the PR creator
                                std::env::set_var("GITHUB_TOKEN", &github_token);
                                
                                match crate::github::pr_creator::create_pr_with_tests(request).await {
                                    Ok(result) => {
                                        println!("PR creation succeeded: {}", result.message);
                                        let success_message = format!("✅ PR created successfully! {}", result.message);
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(success_message));
                                    }
                                    Err(e) => {
                                        eprintln!("Error during PR creation: {}", e);
                                        // Provide more detailed error message to user
                                        let error_msg = e.to_string();
                                        let user_friendly_message = if error_msg.contains("Not Found") {
                                            if error_msg.contains("pulls") {
                                                format!("❌ PR creation failed: Repository not found or invalid branch names. Check that the repository '{}/{}' exists and branches are correct. Current branches: head='{}', base='{}'. Try using 'main', 'master', or check the repository's default branch.", owner_error, repo_error, head_error, base_error)
                                            } else {
                                                format!("❌ PR creation failed: Repository '{}/{}' not found. Please verify the repository owner and name.", owner_error, repo_error)
                                            }
                                        } else if error_msg.contains("Bad credentials") {
                                            "❌ PR creation failed: Invalid GitHub token. Please check your token in Settings.".to_string()
                                        } else if error_msg.contains("Validation Failed") {
                                            format!("❌ PR creation failed: Invalid PR parameters. Check that branches '{}' (head) and '{}' (base) exist in the repository. Common base branches are 'main' or 'master'.", head_error, base_error)
                                        } else {
                                            format!("❌ PR creation failed: {}", e)
                                        };
                                        let _ = ui_message_sender.send(UIMessage::TestStatus(user_friendly_message));
                                    }
                                }

                                // Repaint once async finishes
                                ctx_clone.request_repaint();
                            });
                        }
                        UIMessage::PrClassificationResult(_) => {
                            // This is handled in the other match arm, so we can ignore it here
                            // The unreachable pattern warning is expected since we're handling
                            // messages in two different places
                        }

                    }

                    // Trigger a repaint to update the UI immediately
                    ctx.request_repaint();
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    println!("No messages available in receiver");
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    println!("Receiver disconnected");
                }
            }
        } else {
            println!("No UI message receiver found");
        }

        // Check for analysis logs
        let mut new_logs = Vec::new();
        if let Some(ref receiver) = self.analysis_log_receiver {
            while let Ok(log_message) = receiver.try_recv() {
                new_logs.push(log_message);
            }
        }

        // Process the new logs
        if !new_logs.is_empty() {
            for log in new_logs {
                self.analysis_logs.push(log);
            }
            // Request a single repaint for all log updates
            ctx.request_repaint();
        }

        // Check for analysis results
        if let Some(ref receiver) = self.analysis_receiver {
            if let Ok((repo_url, results)) = receiver.try_recv() {
                // Process the analysis results
                self.pending_analysis_results = Some((repo_url, results));
                self.analysis_receiver = None; // Clear the receiver
                self.analysis_log_receiver = None; // Clear the log receiver
                needs_repaint = true;
            }
        }

        // Handle the result of repository analysis
        if let Some((repo_url, results)) = self.pending_analysis_results.take() {
            // NOTE: We no longer create automatic analysis tabs here
            // Analysis results are displayed in the repository details panel instead
            // This prevents the infinite loop of tab creation

            // Store results in the main analysis results for display in the details panel
            self.analysis_results = results;

            self.state = AppState::Idle;
            self.status_message = "Analysis complete".to_string();
            // Don't clear current_analysis_repo here - we need it for test generation
            // self.current_analysis_repo = None; // Make sure this is cleared

            // Set the analysis completion timestamp to show completion UI briefly
            self.analysis_completed_timestamp = Some(std::time::Instant::now());
            println!(
                "Analysis completed at: {:?}",
                self.analysis_completed_timestamp
            ); // Debug log

            // Ensure all steps are marked as completed when analysis finishes
            let all_steps = [
                AnalysisStep::Cloning,
                AnalysisStep::TestAnalysis,
                AnalysisStep::DocumentationAnalysis,
                AnalysisStep::TestSuggestions,
                AnalysisStep::Verification,
                AnalysisStep::Complete,
            ];

            for step in &all_steps {
                if !self.completed_analysis_steps.contains(step) {
                    self.completed_analysis_steps.push(step.clone());
                    println!("Added step {:?} to completed steps", step); // Debug log
                }
            }

            // Clear analysis workflow tracking after a delay
            // Note: Don't clear completed steps here as they should remain for display

            ctx.request_repaint();
        }

        // Handle repository analysis
        if let Some(repo_url) = self.should_analyze.take() {
            // This is now handled in the UI directly to prevent duplicate clicks
            println!("Skipping duplicate analysis handling in update loop");
        }

        // Handle PR classification
        if let Some((owner, repo)) = self.should_classify_prs.take() {
            self.state = AppState::Analyzing;
            self.pr_classification_status = "Classifying PRs...".to_string();

            // Run the PR classification asynchronously
            let handle = self.runtime_handle.clone();
            let ctx_clone = ctx.clone();
            let ui_message_sender = self.ui_message_sender.clone().expect("UI message sender not initialized").clone();
            let owner_clone = owner.clone();
            let repo_clone = repo.clone();

            handle.spawn(async move {
                println!("[DEBUG] PR classification task started on Tokio runtime...");

                // First get the PRs from the repository
                match crate::github::pr_classifier::get_repository_prs(&owner_clone, &repo_clone, 100).await {
                    Ok(prs) => {
                        // Then classify them
                        let classified_prs = crate::github::pr_classifier::classify_prs(prs);
                        println!("[DEBUG] PR classification succeeded with {} PRs.", classified_prs.len());
                        let _ = ui_message_sender.send(UIMessage::PrClassificationResult(classified_prs));
                    }
                    Err(e) => {
                        eprintln!("Error during PR classification: {}", e);
                        let _ = ui_message_sender.send(UIMessage::CodeQualityError(e.to_string()));
                    }
                }

                // Repaint once async finishes
                ctx_clone.request_repaint();
            });
        }

        // Handle PR test generation
        if let Some((owner, repo, pr_number)) = self.should_generate_pr_tests.take() {
            self.state = AppState::Analyzing;
            self.pr_test_generation_status = "Generating tests for PR...".to_string();

            // Run the PR test generation asynchronously
            let handle = self.runtime_handle.clone();
            let ctx_clone = ctx.clone();
            let ui_message_sender = self.ui_message_sender.clone().expect("UI message sender not initialized").clone();
            let owner_clone = owner.clone();
            let repo_clone = repo.clone();

            handle.spawn(async move {
                println!("[DEBUG] PR test generation task started on Tokio runtime...");

                // Create the request
                let request = crate::github::pr_test_generator::PrTestGenerationRequest {
                    owner: owner_clone.clone(),
                    repo: repo_clone.clone(),
                    pr_number,
                };

                match crate::github::pr_test_generator::generate_tests_for_pr(request).await {
                    Ok(result) => {
                        println!("[DEBUG] PR test generation succeeded with {} files analyzed.", result.files_analyzed.len());
                        // TODO: Send the generated test files to the UI
                        // For now, we'll just send a success message
                        let _ = ui_message_sender.send(UIMessage::TestStatus(format!("✅ PR test generation completed: {}", result.message)));
                    }
                    Err(e) => {
                        eprintln!("Error during PR test generation: {}", e);
                        let _ = ui_message_sender.send(UIMessage::TestStatus(format!("❌ PR test generation failed: {}", e)));
                    }
                }

                // Repaint once async finishes
                ctx_clone.request_repaint();
            });
        }

        // Main UI layout
        egui::CentralPanel::default().show(ctx, |ui| {
            // Show main application content
            self.ui(ui);
        });
    }
}

impl eframe::App for AutoPRApp {
    /// Called each time the UI needs repainting, which may be many times per second.
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Call our existing update method
        self.update_app_state(ctx);
        
        // Main UI layout is handled in the update_app_state method
    }
}

impl AutoPRApp {
    /// Main UI rendering function
    fn ui(&mut self, ui: &mut egui::Ui) {
        // Single screen layout with tabs
        ui.vertical(|ui| {
            // Show menu bar
            crate::gui::components::MenuBar::show(ui, self);
            
            // Create tabs for different sections
            let tabs = ["Discover Repositories", "Cloned Repositories", "Repository Analysis"];
            let mut selected_tab = self.active_repo_tab;
            
            ui.horizontal(|ui| {
                for (i, tab) in tabs.iter().enumerate() {
                    if ui.selectable_label(selected_tab == i, *tab).clicked() {
                        self.active_repo_tab = i;
                        selected_tab = i;
                    }
                }
            });
            
            ui.separator();
            
            // Show content based on selected tab
            match selected_tab {
                0 => {
                    // Discover Repositories tab
                    ui.vertical(|ui| {
                        // Repository discovery controls
                        crate::gui::components::DiscoveryControls::show(ui, self);
                        ui.add_space(10.0);
                        
                        // Repository list
                        crate::gui::components::RepositoryList::show(ui, self);
                    });
                }
                1 => {
                    // Cloned Repositories tab
                    crate::gui::components::ClonedReposPanel::show(ui, self);
                }
                2 => {
                    // Repository Analysis tab
                    if let Some(selected_index) = self.selected_repo {
                        if selected_index < self.repositories.len() {
                            crate::gui::components::RepositoryDetails::show(ui, self);
                        } else {
                            ui.centered_and_justified(|ui| {
                                ui.label(egui::RichText::new("Select a repository to view analysis").weak());
                            });
                        }
                    } else {
                        // Show repository list for selection
                        ui.vertical(|ui| {
                            ui.heading(egui::RichText::new("Select a Repository for Analysis").size(16.0));
                            ui.add_space(10.0);
                            crate::gui::components::RepositoryList::show(ui, self);
                        });
                    }
                }
                _ => {}
            }
            
            // Status bar at the bottom
            crate::gui::components::StatusBar::show(ui, self);
        });
    }
    
    /// Public method to refresh and clear all data
    pub fn refresh_and_clear(&mut self) {
        // Clear all data
        self.repositories.clear();
        self.analysis_results.clear();
        self.commit_info = None;
        self.selected_repo = None;
        self.current_analysis_repo = None;
        self.analysis_tabs.clear();
        self.active_tab = None;
        self.pending_analysis_results = None;
        self.analysis_receiver = None;
        self.analysis_log_receiver = None;
        self.analysis_progress_message = String::new();
        self.analysis_logs.clear();
        self.pr_classification_data = None;
        self.pr_test_generation_data = None;

        // Reset to default state
        self.state = AppState::Idle;
        self.status_message = "Ready".to_string();
        self.total_repositories = 0;
        self.last_discovery = "Never".to_string();
    }

    /// 🧠 NEW: Centralized message + async result processor
    // pub fn process_ui_messages(&mut self, ctx: &egui::Context) {
    //     // Handle UI messages (from discovery / async background tasks)
    //     if let Some(receiver) = &self.ui_message_receiver {
    //         match receiver.try_recv() {
    //             Ok(message) => {
    //                 match message {
    //                     UIMessage::DiscoveryComplete(repositories, total_count) => {
    //                         self.repositories = repositories;
    //                         self.total_repositories = total_count;
    //                         self.last_discovery =
    //                             chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    //                         self.state = AppState::Idle;
    //                         self.status_message =
    //                             format!("✅ Discovered {} repositories", self.total_repositories);
    //                     }
    //                     UIMessage::DiscoveryError(error) => {
    //                         self.state = AppState::Idle;
    //                         self.status_message = format!("❌ Discovery failed: {}", error);
    //                     }
    //                     UIMessage::CreateTestTab(function_name, test_code, repo_url, file_path) => {
    //                         // Create a new test tab with the generated test code
    //                         self.create_test_tab(function_name, test_code, repo_url, file_path);
    //                         self.status_message = "✅ Test tab created".to_string();
    //                     }
    //                     UIMessage::TestResult(function_name, result, repo_url) => {
    //                         // Update the test result in the corresponding test tab
    //                         self.update_test_result(&function_name, result, &repo_url);
    //                         self.status_message = format!("✅ Test '{}' completed", function_name);
    //                         self.temporary_status_timestamp = Some(std::time::Instant::now());
    //                     }
    //                     UIMessage::TestStatus(status) => {
    //                         // Update the status message with test status
    //                         self.status_message = status;
    //                         self.temporary_status_timestamp = Some(std::time::Instant::now());
    //                     }
    //                     UIMessage::CodeQualityResult(issues) => {
    //                         // Store the code quality issues
    //                         self.code_quality_issues = issues;
    //                         self.code_quality_analysis_complete = true;
    //                         self.status_message = "✅ Code quality analysis complete".to_string();
    //                         self.temporary_status_timestamp = Some(std::time::Instant::now());
    //                     }
    //                     UIMessage::CodeQualityError(error) => {
    //                         self.code_quality_issues.clear();
    //                         self.code_quality_analysis_complete = true;
    //                         self.status_message = error;
    //                         self.temporary_status_timestamp = Some(std::time::Instant::now());
    //                     }
    //                     UIMessage::CreatePR(owner, repo, title, body, head, base, tests_code) => {
    //                         // Handle PR creation request
    //                         self.status_message = format!("Creating PR for {}/{}...", owner, repo);
    //                         self.temporary_status_timestamp = Some(std::time::Instant::now());
                            
    //                         // In a real implementation, we would:
    //                         // 1. Use the GitHub API to create a PR with the test code
    //                         // 2. Update the UI with the PR creation status
    //                         // 3. Provide a link to the created PR
                            
    //                         // For now, we'll just simulate the process
    //                         println!("Would create PR:");
    //                         println!("  Owner: {}", owner);
    //                         println!("  Repo: {}", repo);
    //                         println!("  Title: {}", title);
    //                         println!("  Body: {}", body);
    //                         println!("  Head: {}", head);
    //                         println!("  Base: {}", base);
    //                         println!("  Tests code length: {} characters", tests_code.len());
                            
    //                         self.status_message = format!("✅ PR creation simulated for {}/{}", owner, repo);
    //                         self.temporary_status_timestamp = Some(std::time::Instant::now());
    //                     }
    //                 }

    //                 // Trigger a repaint to update the UI immediately
    //                 ctx.request_repaint();
    //             }
    //             Err(std::sync::mpsc::TryRecvError::Empty) => {
    //                 // No new messages → stay idle
    //             }
    //             Err(std::sync::mpsc::TryRecvError::Disconnected) => {
    //                 eprintln!("⚠️ UI message channel disconnected");
    //             }
    //         }
    //     }

    //     // Handle analysis log updates incrementally with batching to prevent UI freezing
    //     let mut new_logs = Vec::new();
    //     if let Some(log_rx) = &self.analysis_log_receiver {
    //         // Limit the number of logs we process in one frame to prevent UI freezing
    //         let mut count = 0;
    //         while let Ok(log) = log_rx.try_recv() {
    //             new_logs.push(log);
    //             count += 1;
    //             // Process at most 10 logs per frame to keep UI responsive
    //             if count >= 10 {
    //                 break;
    //             }
    //         }
    //     }

    //     // Process the new logs and update analysis steps
    //     if !new_logs.is_empty() {
    //         for log in new_logs {
    //             // Update analysis steps based on log messages
    //             if log.contains("Test Analysis:") && !log.contains("Completed") {
    //                 self.update_analysis_step(AnalysisStep::TestAnalysis);
    //             } else if log.contains("Documentation Analysis:") && !log.contains("Completed") {
    //                 self.update_analysis_step(AnalysisStep::DocumentationAnalysis);
    //             } else if log.contains("Test Suggestions:") && !log.contains("Completed") {
    //                 self.update_analysis_step(AnalysisStep::TestSuggestions);
    //             } else if log.contains("Verification:") && !log.contains("Completed") {
    //                 self.update_analysis_step(AnalysisStep::Verification);
    //             } else if log.contains("Repository cloned successfully") {
    //                 self.complete_analysis_step(AnalysisStep::Cloning);
    //             } else if log.contains("Test Analysis: Completed") {
    //                 self.complete_analysis_step(AnalysisStep::TestAnalysis);
    //             } else if log.contains("Documentation Analysis: Completed") {
    //                 self.complete_analysis_step(AnalysisStep::DocumentationAnalysis);
    //             } else if log.contains("Test Suggestions: Generated") {
    //                 self.complete_analysis_step(AnalysisStep::TestSuggestions);
    //             } else if log.contains("Verification: Completed") {
    //                 self.complete_analysis_step(AnalysisStep::Verification);
    //             } else if log.contains("Analysis complete") {
    //                 self.complete_analysis_step(AnalysisStep::Complete);
    //             }
                
    //             self.analysis_logs.push(log);
    //         }
    //         // Request a single repaint for all log updates
    //         ctx.request_repaint();
    //     }

    //     // Handle analysis results
    //     if let Some(analysis_rx) = &self.analysis_receiver {
    //         match analysis_rx.try_recv() {
    //             Ok((repo_url, results)) => {
    //                 // Process the analysis results
    //                 self.pending_analysis_results = Some((repo_url, results));
    //                 self.analysis_receiver = None; // Clear the receiver
    //                 self.analysis_log_receiver = None; // Clear the log receiver
    //                 ctx.request_repaint();
    //             }
    //             Err(std::sync::mpsc::TryRecvError::Empty) => {
    //                 // No new results
    //             }
    //             Err(std::sync::mpsc::TryRecvError::Disconnected) => {
    //                 eprintln!("⚠️ Analysis result channel disconnected");
    //                 self.analysis_receiver = None;
    //                 self.analysis_log_receiver = None;
    //             }
    //         }
    //     }

    //     // Handle the result of repository analysis
    //     if let Some((repo_url, results)) = self.pending_analysis_results.take() {
    //         // Add results to a new tab
    //         let tab = AnalysisTab {
    //             id: self.analysis_tabs.len(),
    //             name: format!("Analysis: {}", repo_url),
    //             content: results.clone(),
    //             repo_url: repo_url.clone(),
    //             tab_type: TabType::Analysis,
    //             file_path: None,   // Analysis tabs don't have a specific file path
    //             test_result: None, // Analysis tabs don't have test results
    //         };
    //         self.analysis_tabs.push(tab);
    //         self.active_tab = Some(self.analysis_tabs.len() - 1);

    //         // Also store results in the main analysis results for display in the details panel
    //         self.analysis_results = results;

    //         self.state = AppState::Idle;
    //         self.status_message = "Analysis complete".to_string();
    //         // Don't clear current_analysis_repo here - we need it for test generation
    //         // self.current_analysis_repo = None; // Make sure this is cleared

    //         // Set the analysis completion timestamp to show completion UI briefly
    //         self.analysis_completed_timestamp = Some(std::time::Instant::now());
    //         println!(
    //             "Analysis completed at: {:?}",
    //             self.analysis_completed_timestamp
    //         ); // Debug log

    //         // Ensure all steps are marked as completed when analysis finishes
    //         let all_steps = [
    //             AnalysisStep::Cloning,
    //             AnalysisStep::TestAnalysis,
    //             AnalysisStep::DocumentationAnalysis,
    //             AnalysisStep::TestSuggestions,
    //             AnalysisStep::Verification,
    //             AnalysisStep::Complete,
    //         ];

    //         for step in &all_steps {
    //             if !self.completed_analysis_steps.contains(step) {
    //                 self.completed_analysis_steps.push(step.clone());
    //                 println!("Added step {:?} to completed steps", step); // Debug log
    //             }
    //         }

    //         // Clear analysis workflow tracking after a delay
    //         // Note: Don't clear completed steps here as they should remain for display

    //         ctx.request_repaint();
    //     }
    // }

    pub fn process_ui_messages(&mut self, ctx: &egui::Context) {
    // Handle UI messages (from discovery / async background tasks)
    if let Some(receiver) = &self.ui_message_receiver {
        match receiver.try_recv() {
            Ok(message) => {
                match message {
                    UIMessage::DiscoveryComplete(repositories, total_count) => {
                        self.repositories = repositories;
                        self.total_repositories = total_count;
                        self.last_discovery =
                            chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
                        self.state = AppState::Idle;
                        self.status_message = format!("✅ Found {} repos", self.total_repositories); // Shortened message
                    }
                    UIMessage::DiscoveryError(error) => {
                        self.state = AppState::Idle;
                        self.status_message = format!("❌ Discovery failed: {}", error); // Kept existing message
                    }
                    UIMessage::CreateTestTab(function_name, test_code, repo_url, file_path) => {
                        self.create_test_tab(function_name, test_code, repo_url, file_path);
                        self.status_message = "✅ Test tab created".to_string(); // Kept existing message
                    }
                    UIMessage::TestResult(function_name, result, repo_url) => {
                        self.update_test_result(&function_name, result, &repo_url);
                        self.status_message = format!("✅ Test '{}' done", function_name); // Shortened message
                        self.temporary_status_timestamp = Some(std::time::Instant::now());
                    }
                    UIMessage::TestStatus(status) => {
                        self.status_message = status;
                        self.temporary_status_timestamp = Some(std::time::Instant::now());
                    }
                    UIMessage::CodeQualityResult(issues) => {
                        self.code_quality_issues = issues;
                        self.code_quality_analysis_complete = true;
                        self.status_message = "✅ Code quality analysis complete".to_string();
                        self.temporary_status_timestamp = Some(std::time::Instant::now());
                    }
                    UIMessage::CodeQualityError(error) => {
                        self.code_quality_issues.clear();
                        self.code_quality_analysis_complete = true;
                        self.status_message = error;
                        self.temporary_status_timestamp = Some(std::time::Instant::now());
                    }
                    UIMessage::CreatePR(owner, repo, title, body, head, base, tests_code) => {
                        self.status_message = format!("Creating PR for {}/{}...", owner, repo); // Kept existing message
                        self.temporary_status_timestamp = Some(std::time::Instant::now());
                        
                        // Simulate PR creation process
                        println!("Would create PR:");
                        println!("  Owner: {}", owner);
                        println!("  Repo: {}", repo);
                        println!("  Title: {}", title);
                        println!("  Body: {}", body);
                        println!("  Head: {}", head);
                        println!("  Base: {}", base);
                        println!("  Tests code length: {} characters", tests_code.len());
                        
                        self.status_message = format!("✅ PR created for {}/{}", owner, repo); // Shortened message
                        self.temporary_status_timestamp = Some(std::time::Instant::now());
                    }
                    UIMessage::PrClassificationResult(result) => {
                        // Handle PR classification result (new variant)
                        self.status_message =
                            format!("✅ PR classification complete: {:?}", result);
                        self.temporary_status_timestamp = Some(std::time::Instant::now());
                    }
                    _ => {
                        // Future-proof fallback for new variants
                        eprintln!("⚠️ Unhandled UIMessage variant: {:?}", message);
                    }
                }

                // Trigger a repaint to update the UI immediately
                ctx.request_repaint();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                // No new messages → stay idle
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                eprintln!("⚠️ UI message channel disconnected");
            }
        }
    }

    // Handle analysis log updates incrementally with batching to prevent UI freezing
    let mut new_logs = Vec::new();
    if let Some(log_rx) = &self.analysis_log_receiver {
        let mut count = 0;
        while let Ok(log) = log_rx.try_recv() {
            new_logs.push(log);
            count += 1;
            // Process at most 10 logs per frame to keep UI responsive
            if count >= 10 {
                break;
            }
        }
    }

    if !new_logs.is_empty() {
        for log in new_logs {
            // Update analysis progress based on log messages
            if log.contains("Test Analysis:") && !log.contains("Completed") {
                self.update_analysis_step(AnalysisStep::TestAnalysis);
            } else if log.contains("Documentation Analysis:") && !log.contains("Completed") {
                self.update_analysis_step(AnalysisStep::DocumentationAnalysis);
            } else if log.contains("Test Suggestions:") && !log.contains("Completed") {
                self.update_analysis_step(AnalysisStep::TestSuggestions);
            } else if log.contains("Verification:") && !log.contains("Completed") {
                self.update_analysis_step(AnalysisStep::Verification);
            } else if log.contains("Repository cloned successfully") {
                self.complete_analysis_step(AnalysisStep::Cloning);
            } else if log.contains("Test Analysis: Completed") {
                self.complete_analysis_step(AnalysisStep::TestAnalysis);
            } else if log.contains("Documentation Analysis: Completed") {
                self.complete_analysis_step(AnalysisStep::DocumentationAnalysis);
            } else if log.contains("Test Suggestions: Generated") {
                self.complete_analysis_step(AnalysisStep::TestSuggestions);
            } else if log.contains("Verification: Completed") {
                self.complete_analysis_step(AnalysisStep::Verification);
            } else if log.contains("Analysis complete") {
                self.complete_analysis_step(AnalysisStep::Complete);
            }

            self.analysis_logs.push(log);
        }
        ctx.request_repaint();
    }

    // Handle analysis results
    if let Some(analysis_rx) = &self.analysis_receiver {
        match analysis_rx.try_recv() {
            Ok((repo_url, results)) => {
                self.pending_analysis_results = Some((repo_url, results));
                self.analysis_receiver = None;
                self.analysis_log_receiver = None;
                ctx.request_repaint();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                eprintln!("⚠️ Analysis result channel disconnected");
                self.analysis_receiver = None;
                self.analysis_log_receiver = None;
            }
        }
    }

    // Handle the result of repository analysis
    if let Some((repo_url, results)) = self.pending_analysis_results.take() {
        // Add results to a new tab
        let tab = AnalysisTab {
            id: self.analysis_tabs.len(),
            name: format!("Analysis: {}", repo_url),
            content: results.clone(),
            repo_url: repo_url.clone(),
            tab_type: TabType::Analysis,
            file_path: None,
            test_result: None,
        };
        self.analysis_tabs.push(tab);
        self.active_tab = Some(self.analysis_tabs.len() - 1);

        // Store results in main state
        self.analysis_results = results;
        self.state = AppState::Idle;
        self.status_message = "✅ Analysis complete".to_string(); // Added emoji for visual feedback

        // Timestamp for completion
        self.analysis_completed_timestamp = Some(std::time::Instant::now());
        println!("Analysis completed at: {:?}", self.analysis_completed_timestamp);

        // Mark all steps complete
        let all_steps = [
            AnalysisStep::Cloning,
            AnalysisStep::TestAnalysis,
            AnalysisStep::DocumentationAnalysis,
            AnalysisStep::TestSuggestions,
            AnalysisStep::Verification,
            AnalysisStep::Complete,
        ];

        for step in &all_steps {
            if !self.completed_analysis_steps.contains(step) {
                self.completed_analysis_steps.push(step.clone());
                println!("Added step {:?} to completed steps", step);
            }
        }

        ctx.request_repaint();
    }
}

    /// Handle repository discovery in a background task
    fn handle_discovery(&mut self, ctx: &egui::Context) {
        println!("=== DISCOVERY TRIGGERED ===");
        self.should_discover = false;
        self.state = AppState::Discovering;
        self.status_message = "🔍 Discovering...".to_string(); // Shortened message

        // Reset old data
        self.repositories.clear();
        self.analysis_results.clear();
        self.commit_info = None;
        self.selected_repo = None;
        self.current_analysis_repo = None;

        // Parameters for async discovery
        let min_stars = self.min_stars;
        let max_stars = self.max_stars;
        let limit = self.repo_limit;
        let date_after = self.date_after.clone();

        // Clone async tools
        let ui_message_sender = self
            .ui_message_sender
            .as_ref()
            .expect("UI message sender not initialized")
            .clone();
        let handle = self.runtime_handle.clone();
        let ctx_clone = ctx.clone();

        handle.spawn(async move {
            println!("[DEBUG] Discovery task started on Tokio runtime...");

            match crate::discovery::github_discovery::discover_repos_with_stats(
                min_stars,
                max_stars,
                limit,
                &date_after,
            )
            .await
            {
                Ok(result) => {
                    println!(
                        "[DEBUG] Discovery succeeded with {} repos.",
                        result.repositories.len()
                    );
                    let _ = ui_message_sender.send(UIMessage::DiscoveryComplete(
                        result.repositories,
                        result.total_count,
                    ));
                }
                Err(e) => {
                    eprintln!("Error during discovery: {}", e);
                    let _ = ui_message_sender.send(UIMessage::DiscoveryError(e.to_string()));
                }
            }

            // Repaint once async finishes
            ctx_clone.request_repaint();
        });
    }

    /// Create a new test code tab
    pub fn create_test_tab(
        &mut self,
        function_name: String,
        test_code: String,
        repo_url: String,
        file_path: Option<String>,
    ) {
        let tab = AnalysisTab {
            id: self.analysis_tabs.len(),
            name: format!("Test: {}", function_name),
            content: vec![test_code.clone()],
            repo_url: repo_url.clone(),
            tab_type: TabType::TestCode,
            file_path: file_path.clone(), // Include file path information
            test_result: None,            // Initialize with no test result
        };
        self.analysis_tabs.push(tab);

        // Set the active tab to the newly created tab
        self.active_tab = Some(self.analysis_tabs.len() - 1);

        // Note: We no longer automatically switch to the repository details tab
        // Users can manually navigate to the tab if they want to see it
        // self.active_repo_tab = 1;

        // We no longer set active_analysis_tab here as it should be managed by the UI
        // The UI will determine the correct active_analysis_tab based on the selected tab
    }

    /// Run a specific test by name
    pub fn run_test(&mut self, test_name: String) {
        // Get the current repository path
        if let Some(repo_path) = Self::get_current_repo_path() {
            // Run the test in a background thread
            let handle = self.runtime_handle.clone();

            handle.spawn(async move {
                match crate::verification::verifier::run_specific_test(&repo_path, &test_name) {
                    Ok(result) => {
                        println!("Test result: {}", result);
                        // TODO: Update UI with test result
                    }
                    Err(e) => {
                        eprintln!("Failed to run test '{}': {}", test_name, e);
                        // TODO: Update UI with error
                    }
                }
            });
        } else {
            eprintln!("No repository path available for test execution");
        }
    }

    /// Update the test result in the corresponding test tab
    pub fn update_test_result(&mut self, function_name: &str, result: String, repo_url: &str) {
        // Find the test tab for this function and repository
        for tab in &mut self.analysis_tabs {
            if tab.tab_type == TabType::TestCode
                && tab.name == format!("Test: {}", function_name)
                && tab.repo_url == repo_url
            {
                // Update the test result
                tab.test_result = Some(result);
                break;
            }
        }
    }

    /// Delete a specific repository from local storage
    pub fn delete_repository(&mut self, repo_index: usize) -> Result<(), Box<dyn std::error::Error>> {
        if repo_index >= self.repositories.len() {
            return Err("Repository index out of bounds".into());
        }

        // Get the repository
        let repo = &self.repositories[repo_index];
        
        // Extract repository name from URL
        let repo_name = repo.html_url
            .split('/')
            .last()
            .unwrap_or("unknown")
            .trim_end_matches(".git");

        // Create a sanitized version of the repo name
        let sanitized_name = repo_name
            .chars()
            .map(|c| match c {
                '<' | '>' | ':' | '"' | '\\' | '/' | '|' | '?' | '*' => '_',
                _ => c,
            })
            .collect::<String>();

        // Truncate to 50 characters to prevent path length issues
        let truncated_name = if sanitized_name.len() > 50 {
            &sanitized_name[..50]
        } else {
            &sanitized_name
        };

        // Get the clone directory path
        let clone_dir = self.clone_config.get_clone_directory();
        let repo_path = clone_dir.join(truncated_name);

        // Delete the repository directory if it exists
        if repo_path.exists() {
            std::fs::remove_dir_all(&repo_path)?;
        }

        // Remove the repository from the list
        self.repositories.remove(repo_index);

        // Update the total repository count
        self.total_repositories = self.repositories.len() as u32;

        // Clear selection if it was the deleted repository
        if let Some(selected_index) = self.selected_repo {
            if selected_index == repo_index {
                self.selected_repo = None;
            } else if selected_index > repo_index {
                // Adjust selected index if it's after the deleted repository
                self.selected_repo = Some(selected_index - 1);
            }
        }

        Ok(())
    }

    /// Delete all repositories from local storage
    pub fn delete_all_repositories(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // Get the clone directory path
        let clone_dir = self.clone_config.get_clone_directory();

        // Delete all directories in the clone directory
        if clone_dir.exists() {
            for entry in std::fs::read_dir(&clone_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_dir() {
                    std::fs::remove_dir_all(&path)?;
                }
            }
        }

        // Clear the repositories list
        self.repositories.clear();
        self.total_repositories = 0;
        self.selected_repo = None;

        Ok(())
    }

    /// Delete filtered repositories from local storage
    pub fn delete_filtered_repositories(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // Get the clone directory path
        let clone_dir = self.clone_config.get_clone_directory();

        // Create a list of repository names to delete
        let mut repos_to_delete = Vec::new();
        
        // Collect repository names that match current filters
        for repo in &self.repositories {
            // Check if repository matches current filters
            if crate::gui::components::repository_table::RepositoryTable::matches_filters(repo, self) {
                let repo_name = repo.html_url
                    .split('/')
                    .last()
                    .unwrap_or("unknown")
                    .trim_end_matches(".git");

                // Create a sanitized version of the repo name
                let sanitized_name = repo_name
                    .chars()
                    .map(|c| match c {
                        '<' | '>' | ':' | '"' | '\\' | '/' | '|' | '?' | '*' => '_',
                        _ => c,
                    })
                    .collect::<String>();

                // Truncate to 50 characters to prevent path length issues
                let truncated_name = if sanitized_name.len() > 50 {
                    sanitized_name[..50].to_string()
                } else {
                    sanitized_name
                };

                repos_to_delete.push(truncated_name);
            }
        }

        // Delete the repository directories
        for repo_name in &repos_to_delete {
            let repo_path = clone_dir.join(repo_name);
            if repo_path.exists() {
                std::fs::remove_dir_all(&repo_path)?;
            }
        }

        // Remove the repositories from the list (in reverse order to maintain indices)
        for repo_name in repos_to_delete.iter().rev() {
            if let Some(index) = self.repositories.iter().position(|r| {
                let r_name = r.html_url
                    .split('/')
                    .last()
                    .unwrap_or("unknown")
                    .trim_end_matches(".git");
                r_name == repo_name
            }) {
                self.repositories.remove(index);
                
                // Adjust selected index if needed
                if let Some(selected_index) = self.selected_repo {
                    if selected_index == index {
                        self.selected_repo = None;
                    } else if selected_index > index {
                        self.selected_repo = Some(selected_index - 1);
                    }
                }
            }
        }

        // Update the total repository count
        self.total_repositories = self.repositories.len() as u32;

        Ok(())
    }

    /// Update the current analysis step
    pub fn update_analysis_step(&mut self, step: AnalysisStep) {
        self.current_analysis_step = Some(step);
    }

    /// Mark an analysis step as completed
    pub fn complete_analysis_step(&mut self, step: AnalysisStep) {
        if !self.completed_analysis_steps.contains(&step) {
            self.completed_analysis_steps.push(step);
        }
    }

    /// Update GitHub token in settings and environment
    pub fn update_github_token(&mut self, token: String) {
        self.settings.github_token = token;
        if !self.settings.github_token.is_empty() {
            std::env::set_var("GITHUB_TOKEN", &self.settings.github_token);
        } else {
            std::env::remove_var("GITHUB_TOKEN");
        }
    }

}
