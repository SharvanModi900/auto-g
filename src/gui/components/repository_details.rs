//! Component for displaying repository analysis results and test generation interface

use crate::gui::app::{AnalysisStep, AutoPRApp};
use eframe::egui;

pub struct RepositoryDetails;

impl RepositoryDetails {
    pub fn show(ui: &mut egui::Ui, app: &mut AutoPRApp) {
        ui.vertical(|ui| {
            if let Some(selected_index) = app.selected_repo {
                if let Some(repo) = app.repositories.get(selected_index) {
                    let repo_url = repo.html_url.clone();

                    // Group Repository Details heading and stepper together in the same container
                    egui::containers::Frame::none()
                        .inner_margin(egui::Margin::symmetric(0.0, 8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.heading(egui::RichText::new("Repository Analysis").size(16.0));
                                ui.add_space(15.0); // Reduced space between heading and stepper

                                // Show analysis workflow stepper when there are completed steps or analysis in progress
                                Self::show_analysis_stepper_inline(ui, app);
                            });
                        });

                    // Create a horizontal split layout
                    let available_width = ui.available_width();
                    let left_width = available_width * 0.45; // Adjusted ratios for better balance
                    let right_width = available_width * 0.53; // Adjusted ratios for better balance

                    // Clone the data we need to avoid borrowing conflicts
                    let repo_clone = repo.clone();

                    ui.add_space(5.0); // Reduced space
                    ui.horizontal(|ui| {
                        // === LEFT: Repository Information ===
                        egui::Frame::none()
                            .inner_margin(egui::Margin::symmetric(0.0, 8.0))
                            .show(ui, |ui| {
                                ui.allocate_ui_with_layout(
                                    egui::Vec2::new(left_width, ui.available_height()),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        // Display repository information
                                        crate::gui::components::RepositoryInfo::show(
                                            ui,
                                            &repo_clone,
                                        );

                                        // Action buttons
                                        crate::gui::components::ActionButtons::show(
                                            ui, app, &repo_url,
                                        );

                                        // Show analysis status if repository is being analyzed (without logs/results)
                                        Self::show_analysis_status_without_logs(ui, app, &repo_url);
                                    },
                                );
                            });

                        // Reduced visual separator
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(10.0);

                        // === RIGHT: Analysis Tabs ===
                        egui::Frame::none()
                            .inner_margin(egui::Margin::symmetric(0.0, 8.0))
                            .show(ui, |ui| {
                                ui.allocate_ui_with_layout(
                                    egui::Vec2::new(right_width, ui.available_height()),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        // Show analysis tabs (Analysis Log and Analysis Results)
                                        Self::show_analysis_tabs(ui, app, &repo_url);
                                    },
                                );
                            });
                    });
                }
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label(egui::RichText::new("Select a repository to view analysis").weak());
                });
            }
        });
    }

    fn show_analysis_stepper_inline(ui: &mut egui::Ui, app: &AutoPRApp) {
        // Show stepper when analyzing or when there are completed steps
        let show_stepper = app.state == crate::gui::app::AppState::Analyzing
            || !app.completed_analysis_steps.is_empty();

        if show_stepper {
            egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(0.0, 2.0)) // Reduced margin
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let steps = [
                            (AnalysisStep::Cloning, "Clone"),
                            (AnalysisStep::TestAnalysis, "Tests"),
                            (AnalysisStep::DocumentationAnalysis, "Docs"),
                            (AnalysisStep::TestSuggestions, "Suggestions"),
                            (AnalysisStep::Verification, "Verify"),
                            (AnalysisStep::Complete, "Done"),
                        ];

                        for (step, label) in &steps {
                            // Check if this step is completed
                            let is_completed = app.completed_analysis_steps.contains(step);
                            // Check if this is the current step
                            let is_current = app.current_analysis_step.as_ref() == Some(step);

                            if is_completed {
                                ui.label(egui::RichText::new("✅").size(14.0)); // Reduced size
                            } else if is_current {
                                ui.spinner();
                            } else {
                                ui.label(egui::RichText::new("○").weak().size(14.0)); // Reduced size and added weak styling
                            }

                            ui.label(egui::RichText::new(*label).size(13.0)); // Reduced size

                            // Add separator except for the last step
                            if step != &AnalysisStep::Complete {
                                ui.add_space(2.0); // Reduced space
                                ui.label(egui::RichText::new("▶").weak().size(12.0)); // Reduced size and added weak styling
                                ui.add_space(2.0); // Reduced space
                            }
                        }
                    });
                });
        }
    }

    fn show_analysis_status_without_logs(ui: &mut egui::Ui, app: &AutoPRApp, repo_url: &str) {
        if app.state == crate::gui::app::AppState::Analyzing {
            if let Some(current_repo) = &app.current_analysis_repo {
                if current_repo == repo_url {
                    ui.add_space(5.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(&app.status_message);
                    });

                    // Show detailed analysis progress
                    if !app.analysis_progress_message.is_empty() {
                        ui.add_space(5.0);
                        ui.label(egui::RichText::new(&app.analysis_progress_message).weak());
                    }
                }
            }
        }
    }

    fn show_analysis_tabs(ui: &mut egui::Ui, app: &mut AutoPRApp, repo_url: &str) {
        // Tabbed interface for analysis content
        // Use app state to persist the active tab selection
        let active_analysis_tab = if app.analysis_results.is_empty() {
            0 // Default to Analysis Log tab if no results yet
        } else {
            app.active_analysis_tab // Use the stored tab selection
        };

        // Collect tab names - start with default tabs
        let mut tab_names = vec![
            "Log".to_string(), // Shortened name
            "Results".to_string(), // Shortened name
            "Quality".to_string(), // Shortened name
        ];

        // Add test tabs that belong to this repository
        let mut test_tab_indices = vec![];
        for (index, tab) in app.analysis_tabs.iter().enumerate() {
            if tab.repo_url == *repo_url {
                // Shorten tab names for better display
                let short_name = if tab.name.len() > 15 {
                    format!("{}...", &tab.name[..12])
                } else {
                    tab.name.clone()
                };
                tab_names.push(short_name);
                test_tab_indices.push(index);
            }
        }
        
        // Add PR Creation tab if there are test tabs
        let has_test_tabs = !test_tab_indices.is_empty();
        if has_test_tabs {
            app.show_pr_creation_tab = true;
            tab_names.push("PR".to_string()); // Shortened name
        } else {
            app.show_pr_creation_tab = false;
        }

        // Tab buttons
        ui.horizontal(|ui| {
            for (index, tab_name) in tab_names.iter().enumerate() {
                let is_active = if index < 3 {
                    // Default tabs (0 = Analysis Log, 1 = Analysis Results, 2 = Code Quality)
                    app.active_analysis_tab == index
                } else if index == tab_names.len() - 1 && app.show_pr_creation_tab {
                    // PR Creation tab (last tab)
                    app.active_analysis_tab == index
                } else {
                    // Test tabs - we need to check if this test tab is the active one
                    // The active_tab refers to the index in the global analysis_tabs array
                    // The test_tab_indices maps UI indices to global indices
                    let test_tab_ui_index = index - 3;
                    if let Some(active_tab_index) = app.active_tab {
                        if let Some(&global_tab_index) = test_tab_indices.get(test_tab_ui_index) {
                            active_tab_index == global_tab_index
                        } else {
                            false
                        }
                    } else {
                        // If no active_tab is set, check if this should be active based on active_analysis_tab
                        // This handles the case where we're coming back to a test tab
                        app.active_analysis_tab == index
                    }
                };

                if ui.selectable_label(is_active, tab_name).clicked() {
                    if index < 3 {
                        // Default tabs
                        app.active_analysis_tab = index;
                        // Clear active_tab when selecting default tabs
                        app.active_tab = None;
                    } else if index == tab_names.len() - 1 && app.show_pr_creation_tab {
                        // PR Creation tab
                        app.active_analysis_tab = index;
                        app.active_tab = None;
                    } else {
                        // Test tabs
                        let test_tab_ui_index = index - 3;
                        if let Some(&global_tab_index) = test_tab_indices.get(test_tab_ui_index) {
                            app.active_tab = Some(global_tab_index);
                            // Also set active_analysis_tab to the UI index for consistency
                            app.active_analysis_tab = index;
                        }
                    }
                }
            }
        });
        ui.separator();

        // Tab content
        if active_analysis_tab == 0 {
            // Analysis Log tab
            Self::show_analysis_log_content(ui, app, repo_url);
        } else if active_analysis_tab == 1 {
            // Analysis Results tab
            Self::show_analysis_results_content(ui, app, repo_url);
        } else if active_analysis_tab == 2 {
            // Code Quality tab
            Self::show_code_quality_content(ui, app);
        } else if active_analysis_tab == tab_names.len() - 1 && app.show_pr_creation_tab {
            // PR Creation tab
            Self::show_pr_creation_content(ui, app, repo_url, &test_tab_indices);
        } else {
            // Test tab content
            // For test tabs, active_analysis_tab should be 3 + test_tab_index
            // But we need to map this back to the actual tab index
            let ui_test_tab_index = active_analysis_tab - 3;

            if let Some(&actual_tab_index) = test_tab_indices.get(ui_test_tab_index) {
                if let Some(tab) = app.analysis_tabs.get(actual_tab_index) {
                    egui::containers::ScrollArea::vertical()
                        .max_height(250.0) // Reduced height for better balance
                        .auto_shrink([false; 2])
                        .show(ui, |ui| {
                            match tab.tab_type {
                                crate::gui::app::TabType::Analysis => {
                                    // Show analysis content as list
                                    for line in &tab.content {
                                        ui.label(line);
                                    }
                                }
                                crate::gui::app::TabType::TestCode => {
                                    // Get the local repo path before the closure to avoid borrowing conflicts
                                    let local_repo_path = app.get_current_repo_local_path();

                                    // Clone the necessary data to avoid borrowing issues
                                    let (tab_name, file_path, test_result, code, repo_url) = {
                                        if let Some(tab) = app.analysis_tabs.get(actual_tab_index) {
                                            (
                                                tab.name.clone(),
                                                tab.file_path.clone(),
                                                tab.test_result.clone(),
                                                tab.content.first().cloned(),
                                                tab.repo_url.clone(),
                                            )
                                        } else {
                                            (String::new(), None, None, None, String::new())
                                        }
                                    };

                                    // Show file path information at the top of the tab with better organization
                                    if let Some(ref file_path) = file_path {
                                        egui::Frame::none()
                                            .inner_margin(egui::Margin::symmetric(0.0, 5.0))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(egui::RichText::new("File: ").strong().size(12.0));
                                                    ui.label(egui::RichText::new(file_path).size(11.0));
                                                    if ui.button("Open").clicked() { // Shortened button text
                                                        // Try to open the file with the default application
                                                        #[cfg(not(target_arch = "wasm32"))]
                                                        {
                                                            if let Err(e) = open::that(file_path) {
                                                                eprintln!("Failed to open file: {}", e);
                                                            }
                                                        }
                                                    }

                                                    // Add a button to run the test
                                                    // Extract the function name from the tab name (format: "Test: function_name")
                                                    if let Some(function_name) = tab_name.strip_prefix("Test: ") {
                                                        if ui.button("Run").clicked() { // Shortened button text
                                                            // Set status message to indicate test is running
                                                            // We need to update the app status message outside the closure
                                                            // Let's do it through a message
                                                            let ui_message_sender = app.ui_message_sender.clone();

                                                            // Run the test in a background task
                                                            let func_name = function_name.to_string();
                                                            // Use the local repository path instead of the URL
                                                            let repo_path = local_repo_path.clone().unwrap_or_else(|| repo_url.clone());

                                                            // Spawn async task for test execution
                                                            let runtime_handle = app.runtime_handle.clone();
                                                            runtime_handle.spawn(async move {
                                                                // Send a status update message
                                                                if let Some(sender) = ui_message_sender.as_ref() {
                                                                    let _ = sender.send(crate::gui::app::UIMessage::TestStatus(
                                                                        format!("Running: {}", func_name),
                                                                    ));
                                                                }

                                                                match crate::verification::verifier::run_specific_test(&repo_path, &func_name) {
                                                                    Ok(result) => {
                                                                        println!("Test completed: {}", result);
                                                                        // Send the result to the UI
                                                                        if let Some(sender) = ui_message_sender {
                                                                            let _ = sender.send(crate::gui::app::UIMessage::TestResult(
                                                                                func_name.clone(),
                                                                                result,
                                                                                repo_path,
                                                                            ));
                                                                        }
                                                                    }
                                                                    Err(e) => {
                                                                        eprintln!("Test failed: {}", e);
                                                                        // Send the error to the UI
                                                                        if let Some(sender) = ui_message_sender {
                                                                            let error_result = format!("❌ {} failed: {}", func_name, e);
                                                                            let _ = sender.send(crate::gui::app::UIMessage::TestResult(
                                                                                func_name,
                                                                                error_result,
                                                                                repo_path,
                                                                            ));
                                                                        }
                                                                    }
                                                                }
                                                            });
                                                        }
                                                    }
                                                });
                                            });
                                        ui.separator();
                                    } else {
                                        // Even if no file path, still show the Run Test button
                                        if let Some(function_name) = tab_name.strip_prefix("Test: ") {
                                            egui::Frame::none()
                                                .inner_margin(egui::Margin::symmetric(0.0, 5.0))
                                                .show(ui, |ui| {
                                                    if ui.button("Run Test").clicked() { // Restored full button text for clarity
                                                        // Set status message to indicate test is running
                                                        // We need to update the app status message outside the closure
                                                        // Let's do it through a message
                                                        let ui_message_sender = app.ui_message_sender.clone();

                                                        // Run the test in a background task
                                                        let func_name = function_name.to_string();
                                                        // Use the local repository path instead of the URL
                                                        let repo_path = local_repo_path.clone().unwrap_or_else(|| repo_url.clone());

                                                        // Spawn async task for test execution
                                                        let runtime_handle = app.runtime_handle.clone();
                                                        runtime_handle.spawn(async move {
                                                            // Send a status update message
                                                            if let Some(sender) = ui_message_sender.as_ref() {
                                                                let _ = sender.send(crate::gui::app::UIMessage::TestStatus(
                                                                    format!("Running: {}", func_name),
                                                                ));
                                                            }

                                                            match crate::verification::verifier::run_specific_test(&repo_path, &func_name) {
                                                                Ok(result) => {
                                                                    println!("Test completed: {}", result);
                                                                    // Send the result to the UI
                                                                    if let Some(sender) = ui_message_sender {
                                                                        let _ = sender.send(crate::gui::app::UIMessage::TestResult(
                                                                            func_name.clone(),
                                                                            result,
                                                                            repo_path,
                                                                        ));
                                                                    }
                                                                }
                                                                Err(e) => {
                                                                    eprintln!("Test failed: {}", e);
                                                                    // Send the error to the UI
                                                                    if let Some(sender) = ui_message_sender {
                                                                        let error_result = format!("❌ {} failed: {}", func_name, e);
                                                                        let _ = sender.send(crate::gui::app::UIMessage::TestResult(
                                                                            func_name,
                                                                            error_result,
                                                                            repo_path,
                                                                        ));
                                                                    }
                                                                }
                                                            }
                                                        });
                                                    }
                                                });
                                            ui.separator();
                                        }
                                    }

                                    // Show test result if available with better organization
                                    if let Some(ref test_result) = test_result {
                                        egui::Frame::none()
                                            .inner_margin(egui::Margin::symmetric(0.0, 5.0))
                                            .show(ui, |ui| {
                                                ui.collapsing("Test Result", |ui| {
                                                    ui.text_edit_multiline(&mut test_result.clone());
                                                });
                                            });
                                        ui.add_space(8.0); // Reduced space
                                    }

                                    // Show the generated test code with better organization
                                    if let Some(ref code) = code {
                                        egui::Frame::none()
                                            .inner_margin(egui::Margin::symmetric(0.0, 5.0))
                                            .show(ui, |ui| {
                                                ui.label(egui::RichText::new("Generated Test:").strong().size(12.0));
                                                egui::containers::ScrollArea::vertical()
                                                    .max_height(300.0) // Reduced height
                                                    .auto_shrink([false; 2])
                                                    .show(ui, |ui| {
                                                        ui.text_edit_multiline(&mut code.clone());
                                                    });
                                            });
                                        
                                        // Add a button to create a PR with the generated tests
                                        ui.add_space(8.0); // Reduced space
                                        if ui.button("Create PR").clicked() { // Shortened button text
                                            // Extract function name from the tab name (format: "Test: function_name")
                                            if let Some(function_name) = tab_name.strip_prefix("Test: ") {
                                                // Extract owner and repo from the repo URL
                                                if let Some((owner, repo_name)) = AutoPRApp::extract_owner_repo_from_url(&repo_url) {
                                                    // Use "main" as the default base branch
                                                    let base_branch = "main".to_string();
                                                    
                                                    // Send a message to create a PR with the generated tests
                                                    if let Some(sender) = &app.ui_message_sender {
                                                        let _ = sender.send(crate::gui::app::UIMessage::CreatePR(
                                                            owner,
                                                            repo_name,
                                                            format!("Add tests for {}", function_name),
                                                            format!("This PR adds unit tests for the `{}` function.\n\n## Generated Tests\n``rust\n{}\n```", function_name, code),
                                                            "auto-pr-tests".to_string(), // head branch
                                                            base_branch, // base branch
                                                            code.clone(),
                                                        ));
                                                    }
                                                } else {

                                                }
                                            } else {

                                            }
                                        }
                                    } else {
                                        ui.label("No test code available.");
                                    }
                                }
                            }
                        });
                } else {
                    ui.label("Tab content not available");
                }
            } else {
                ui.label("Test tab not found");
            }
        }
    }

    fn show_analysis_log_content(ui: &mut egui::Ui, app: &AutoPRApp, repo_url: &str) {
        // Show real-time analysis logs when analyzing
        if app.state == crate::gui::app::AppState::Analyzing {
            if let Some(current_repo) = &app.current_analysis_repo {
                if current_repo == repo_url {
                    if !app.analysis_logs.is_empty() {
                        egui::containers::ScrollArea::vertical()
                            .max_height(300.0) // Same height for consistency
                            .auto_shrink([false; 2]) // Prevent auto-shrinking
                            .show(ui, |ui| {
                                // Group logs by timestamp for better organization
                                for log in &app.analysis_logs {
                                    ui.horizontal(|ui| {
                                        // Try to extract timestamp if present
                                        if let Some(timestamp_end) = log.find("] ") {
                                            let timestamp = &log[1..timestamp_end]; // Skip the [ character
                                            let message = &log[timestamp_end + 2..]; // Skip the ] character and space
                                            ui.label(egui::RichText::new(timestamp).weak().size(10.0));
                                            ui.add_space(5.0);
                                            ui.label(egui::RichText::new(message).size(11.0));
                                        } else {
                                            ui.label(egui::RichText::new(log).size(11.0));
                                        }
                                    });
                                }
                            });
                    } else {
                        ui.label(egui::RichText::new("Starting analysis...").weak().size(12.0));
                    }
                }
            }
        }
        // Show logs after analysis is complete as well
        else if !app.analysis_logs.is_empty() {
            egui::containers::ScrollArea::vertical()
                .max_height(300.0) // Same height for consistency
                .auto_shrink([false; 2]) // Prevent auto-shrinking
                .show(ui, |ui| {
                    // Group logs by timestamp for better organization
                    for log in &app.analysis_logs {
                        ui.horizontal(|ui| {
                            // Try to extract timestamp if present
                            if let Some(timestamp_end) = log.find("] ") {
                                let timestamp = &log[1..timestamp_end]; // Skip the [ character
                                let message = &log[timestamp_end + 2..]; // Skip the ] character and space
                                ui.label(egui::RichText::new(timestamp).weak().size(10.0));
                                ui.add_space(5.0);
                                ui.label(egui::RichText::new(message).size(11.0));
                            } else {
                                ui.label(egui::RichText::new(log).size(11.0));
                            }
                        });
                    }
                });
            ui.add_space(8.0);
            ui.label(egui::RichText::new("✅ Analysis completed").weak().size(12.0));
        } else if app.state == crate::gui::app::AppState::Idle
            && app.current_analysis_repo.is_none()
            && !app.analysis_results.is_empty()
        {
            // Show completion message when analysis is complete but no logs
            ui.label(egui::RichText::new("✅ Analysis completed successfully").weak().size(12.0));
            ui.add_space(5.0);
            ui.label(egui::RichText::new("Switch to 'Results' tab for details").weak().size(11.0)); // Shortened message
        } else {
            ui.label(egui::RichText::new("No analysis logs available").weak().size(12.0));
        }
    }

    fn show_analysis_results_content(ui: &mut egui::Ui, app: &mut AutoPRApp, repo_url: &str) {
        // Show analysis results when available
        if !app.analysis_results.is_empty() {
            egui::containers::ScrollArea::vertical()
                .max_height(300.0) // Same height for consistency
                .auto_shrink([false; 2]) // Prevent auto-shrinking
                .show(ui, |ui| {
                    // Create a copy of the results to avoid borrowing conflicts
                    let results = app.analysis_results.clone();

                    // Group related items together with clear visual separation
                    let mut current_section = String::new();
                    let mut section_content = Vec::new();

                    for result in &results {
                        // Check if this is a header line (starts with ===)
                        if result.starts_with("===") {
                            // Flush the previous section if it exists
                            if !current_section.is_empty() && !section_content.is_empty() {
                                Self::render_analysis_section(ui, &current_section, &section_content, app, repo_url);
                                ui.add_space(15.0); // Increased spacing between sections
                            }
                            
                            // Start new section
                            current_section = result.trim_start_matches("=").trim_end_matches("=").trim().to_string();
                            section_content.clear();
                            ui.separator();
                        }
                        // Check if this is a section header (starts with ---)
                        else if result.starts_with("---") {
                            // Flush the previous section if it exists
                            if !current_section.is_empty() && !section_content.is_empty() {
                                Self::render_analysis_section(ui, &current_section, &section_content, app, repo_url);
                                ui.add_space(15.0); // Increased spacing between sections
                            }
                            
                            // Start new subsection
                            current_section = result.trim_start_matches("-").trim_end_matches("-").trim().to_string();
                            section_content.clear();
                        }
                        else {
                            // Add content to current section
                            section_content.push(result.clone());
                        }
                    }
                    
                    // Flush the last section
                    if !current_section.is_empty() && !section_content.is_empty() {
                        Self::render_analysis_section(ui, &current_section, &section_content, app, repo_url);
                    }
                });
        } else {
            ui.label(egui::RichText::new("No analysis results available").weak().size(12.0));
        }
    }

    /// Render a section of analysis results with proper formatting
    fn render_analysis_section(ui: &mut egui::Ui, section_title: &str, content: &[String], app: &mut AutoPRApp, repo_url: &str) {
        // Create a visually distinct container for each section
        egui::Frame::none()
            .inner_margin(egui::Margin::symmetric(5.0, 5.0))
            .fill(egui::Color32::from_rgba_premultiplied(30, 30, 30, 10)) // Subtle background
            .rounding(egui::Rounding::same(4.0))
            .show(ui, |ui| {
                // Section header with clear visual distinction
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new(section_title).size(14.0).strong());
                    ui.add_space(5.0);
                });
                ui.add_space(5.0);
                
                // Process content items with better organization
                for result in content {
                    Self::render_analysis_item(ui, result, app, repo_url);
                    ui.add_space(3.0); // Consistent spacing between items
                }
            });
    }

    /// Render individual analysis items with proper formatting
    fn render_analysis_item(ui: &mut egui::Ui, result: &str, app: &mut AutoPRApp, repo_url: &str) {
        // Check if this is a file path or suggestion header
        if result.contains(".rs:")
            || result.starts_with("File:")
            || result.starts_with("Suggestions for")
        {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(result)
                        .strong()
                        .color(egui::Color32::from_rgb(0, 128, 0))
                        .size(12.0),
                );
                // Add a button to open the file if it's a file path
                if let Some(file_path) = Self::extract_file_path(result) {
                    if ui.button("Open").clicked() { // Shortened button text
                        // Try to open the file with the default application
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            if let Err(e) = open::that(&file_path) {
                                eprintln!("Failed to open file: {}", e);
                            }
                        }
                    }
                }
            });
        }
        // Check if this is a test suggestion
        else if result.contains("Consider writing a test for") {
            // Store function name for button click handling
            let mut function_name_opt = None;
            
            // Extract function name from the suggestion
            if let Some(fn_start) = result.find("`") {
                let fn_part = &result[fn_start + 1..];
                if let Some(fn_end) = fn_part.find("`") {
                    let function_name = fn_part[..fn_end].to_string();
                    if !function_name.is_empty() {
                        function_name_opt = Some(function_name);
                    }
                }
            }
            
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(result)
                        .monospace()
                        .color(egui::Color32::from_rgb(0, 128, 0))
                        .size(11.0),
                );
                
                if let Some(function_name) = function_name_opt {
                    ui.add_space(8.0);
                    if ui.button("Generate Test").clicked() { // Shortened button text
                        // Generate test for this specific function
                        Self::generate_test_for_function(
                            app,
                            &function_name,
                            repo_url,
                        );
                    }
                }
            });
        }
        // Check if this is a function definition that we can generate a test for
        else if result.contains("fn ") && !result.contains("fn main(") && !result.contains("fn new(") {
            // Store function name for button click handling
            let mut function_name_opt = None;
            
            // Extract function name for the button
            if let Some(fn_start) = result.find("fn ") {
                let fn_part = &result[fn_start + 3..];
                if let Some(paren_pos) = fn_part.find('(') {
                    let function_name = fn_part[..paren_pos].trim().to_string();
                    if !function_name.is_empty() {
                        function_name_opt = Some(function_name);
                    }
                }
            }
            
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(result)
                        .monospace()
                        .color(egui::Color32::from_rgb(0, 0, 128))
                        .size(11.0),
                );
                
                if let Some(function_name) = function_name_opt {
                    ui.add_space(8.0);
                    if ui.button("Generate Test").clicked() { // Shortened button text
                        // Generate test for this specific function
                        Self::generate_test_for_function(
                            app,
                            &function_name,
                            repo_url,
                        );
                    }
                }
            });
        }
        // Check if this is an error message
        else if result.contains("Error:")
            || result.contains("❌")
            || result.contains("FAIL")
        {
            ui.label(
                egui::RichText::new(result)
                    .color(egui::Color32::from_rgb(255, 0, 0))
                    .size(11.0),
            );
        }
        // Check if this looks like a file path in a list (e.g., lines starting with "  - " or "- ")
        else if (result.trim_start().starts_with("- ")
            || result.trim_start().starts_with("* "))
            && Self::is_file_path(result.trim_start()[2..].trim())
        {
            ui.horizontal(|ui| {
                // Extract the file path (remove the "- " prefix)
                let file_path = result.trim_start()[2..].trim().to_string();
                ui.label(
                    egui::RichText::new(&file_path)
                        .color(egui::Color32::from_rgb(0, 128, 0))
                        .size(11.0),
                );
                if ui.button("Open").clicked() { // Shortened button text
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        if let Err(e) = open::that(&file_path) {
                            eprintln!("Failed to open file: {}", e);
                        }
                    }
                }
            });
        }
        // Check if this is a file path (more comprehensive detection)
        else if Self::is_file_path(result) {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(result)
                        .color(egui::Color32::from_rgb(0, 128, 0))
                        .size(11.0),
                );
                if ui.button("Open").clicked() { // Shortened button text
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        if let Err(e) = open::that(result) {
                            eprintln!("Failed to open file: {}", e);
                        }
                    }
                }
            });
        }
        // Regular text - but make sure it's properly formatted
        else if !result.trim().is_empty() {
            ui.label(egui::RichText::new(result).size(11.0));
        }
    }

    /// Show code quality analysis results
    fn show_code_quality_content(ui: &mut egui::Ui, app: &mut AutoPRApp) {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("Code Quality Analysis").size(16.0));
                ui.add_space(10.0);

                // Add a button to run code quality analysis
                if ui.button("🔍 Analyze Code Quality").clicked() {
                    if let Some(repo_path) = app.get_current_repo_local_path() {
                        // Set status message to indicate analysis is running
                        app.status_message = "Running code quality analysis...".to_string();
                        app.temporary_status_timestamp = Some(std::time::Instant::now());

                        // Clone necessary data for background task
                        let runtime_handle = app.runtime_handle.clone();
                        let ui_message_sender = app.ui_message_sender.clone();

                        // Run analysis in background
                        runtime_handle.spawn(async move {
                            match crate::verification::verifier::analyze_code_quality(&repo_path) {
                                Ok(issues) => {
                                    // Send results to UI
                                    if let Some(sender) = ui_message_sender {
                                        let _ = sender.send(crate::gui::app::UIMessage::CodeQualityResult(issues));
                                    }
                                }
                                Err(e) => {
                                    eprintln!("Code quality analysis failed: {}", e);
                                    // Send error to UI
                                    if let Some(sender) = ui_message_sender {
                                        let error_result = format!("❌ Code quality analysis failed: {}", e);
                                        let _ = sender.send(crate::gui::app::UIMessage::CodeQualityError(error_result));
                                    }
                                }
                            }
                        });
                    } else {
                        app.status_message = "❌ No repository selected for analysis".to_string();
                        app.temporary_status_timestamp = Some(std::time::Instant::now());
                    }
                }
            });

            ui.separator();

            // Display code quality results if available
            if !app.code_quality_issues.is_empty() {
                egui::containers::ScrollArea::vertical()
                    .max_height(300.0)
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        // Create a table to display the issues with better organization
                        egui::Grid::new("code_quality_issues")
                            .striped(true)
                            .num_columns(5)
                            .spacing([15.0, 8.0]) // Reduced spacing
                            .show(ui, |ui| {
                                // Table header with reduced size
                                ui.label(egui::RichText::new("Severity").strong().size(11.0));
                                ui.label(egui::RichText::new("Type").strong().size(11.0));
                                ui.label(egui::RichText::new("File").strong().size(11.0));
                                ui.label(egui::RichText::new("Line").strong().size(11.0));
                                ui.label(egui::RichText::new("Message").strong().size(11.0));
                                ui.end_row();

                                // Table rows
                                for issue in &app.code_quality_issues {
                                    // Severity with color coding and reduced size
                                    let severity_text = match issue.severity {
                                        crate::verification::verifier::Severity::Low => {
                                            egui::RichText::new(issue.severity.as_str()).color(egui::Color32::from_rgb(0, 128, 0)).size(10.0) // Green
                                        }
                                        crate::verification::verifier::Severity::Medium => {
                                            egui::RichText::new(issue.severity.as_str()).color(egui::Color32::from_rgb(255, 165, 0)).size(10.0) // Orange
                                        }
                                        crate::verification::verifier::Severity::High => {
                                            egui::RichText::new(issue.severity.as_str()).color(egui::Color32::from_rgb(255, 0, 0)).size(10.0) // Red
                                        }
                                        crate::verification::verifier::Severity::Critical => {
                                            egui::RichText::new(issue.severity.as_str()).color(egui::Color32::from_rgb(128, 0, 128)).size(10.0) // Purple
                                        }
                                    };
                                    ui.label(severity_text);

                                    // Issue type with shortened names
                                    let type_text = match issue.issue_type {
                                        crate::verification::verifier::IssueType::Formatting => "Format",
                                        crate::verification::verifier::IssueType::Lint => "Lint",
                                        crate::verification::verifier::IssueType::Complexity => "Complex",
                                        crate::verification::verifier::IssueType::Documentation => "Docs",
                                        crate::verification::verifier::IssueType::TODO => "TODO",
                                        crate::verification::verifier::IssueType::FIXME => "FIXME",
                                        crate::verification::verifier::IssueType::Performance => "Perf",
                                        crate::verification::verifier::IssueType::Structure => "Struct",
                                        crate::verification::verifier::IssueType::Declaration => "Decl",
                                    };
                                    ui.label(egui::RichText::new(type_text).size(10.0));

                                    // File path (shortened for display) with reduced size
                                    let file_display = if issue.file_path.len() > 25 { // Reduced length
                                        format!("...{}", &issue.file_path[issue.file_path.len() - 22..])
                                    } else {
                                        issue.file_path.clone()
                                    };
                                    ui.label(egui::RichText::new(file_display).size(10.0));

                                    // Line number with reduced size
                                    if let Some(line) = issue.line_number {
                                        ui.label(egui::RichText::new(line.to_string()).size(10.0));
                                    } else {
                                        ui.label(egui::RichText::new("N/A").weak().size(10.0));
                                    }

                                    // Message with reduced size and truncation
                                    let message_display = if issue.message.len() > 50 { // Reduced length
                                        format!("{}...", &issue.message[..47])
                                    } else {
                                        issue.message.clone()
                                    };
                                    ui.label(egui::RichText::new(message_display).size(10.0));
                                    ui.end_row();

                                    // Show suggestion if available
                                    if let Some(ref suggestion) = issue.suggestion {
                                        // Span across all columns for the suggestion with reduced size
                                        ui.label(""); // Empty cell for severity
                                        ui.label(""); // Empty cell for type
                                        ui.label(egui::RichText::new("Suggestion:").strong().size(10.0));
                                        // Truncate long suggestions
                                        let suggestion_display = if suggestion.len() > 50 { // Reduced length
                                            format!("{}...", &suggestion[..47])
                                        } else {
                                            suggestion.clone()
                                        };
                                        ui.label(egui::RichText::new(suggestion_display).size(10.0));
                                        ui.label(""); // Empty cell for message
                                        ui.end_row();
                                    }
                                }
                            });
                    });
            } else if app.code_quality_analysis_complete {
                ui.label(egui::RichText::new("✅ No code quality issues found.").weak().size(12.0));
            } else {
                ui.label(egui::RichText::new("Code quality analysis results will be displayed here.").weak().size(12.0));
                ui.add_space(10.0);
                ui.label(egui::RichText::new("Click the 'Analyze Code Quality' button to run formatting, clippy, and TODO/FIXME checks.").weak().size(11.0));
            }
        });
    }

    /// Show PR creation interface
    fn show_pr_creation_content(ui: &mut egui::Ui, app: &mut AutoPRApp, repo_url: &str, test_tab_indices: &[usize]) {
        ui.vertical(|ui| {
            ui.heading(egui::RichText::new("Create Pull Request").size(16.0)); // Reduced size
            ui.separator();
            
            if test_tab_indices.is_empty() {
                ui.label(egui::RichText::new("No test tabs available for PR creation.").weak().size(12.0));
                return;
            }
            
            ui.label(egui::RichText::new("Select tests to include:").size(13.0)); // Reduced size
            ui.add_space(10.0);
            
            // Show list of test tabs with checkboxes
            egui::containers::ScrollArea::vertical()
                .max_height(300.0)
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    for (_ui_index, &tab_index) in test_tab_indices.iter().enumerate() {
                        if let Some(tab) = app.analysis_tabs.get(tab_index) {
                            if tab.tab_type == crate::gui::app::TabType::TestCode {
                                ui.horizontal(|ui| {
                                    let mut is_selected = app.selected_tests_for_pr.contains(&tab_index);
                                    if ui.checkbox(&mut is_selected, &tab.name).clicked() {
                                        if is_selected {
                                            app.selected_tests_for_pr.insert(tab_index);
                                        } else {
                                            app.selected_tests_for_pr.remove(&tab_index);
                                        }
                                    }
                                    
                                    // Show a preview of the test code
                                    if let Some(ref code) = tab.content.first() {
                                        if ui.button("👁").on_hover_text("Preview").clicked() { // Shortened tooltip
                                            // In a real implementation, we might show a popup with the code
                                            // For now, we'll just show it in the status message
                                            app.status_message = format!("Preview: {}...", 
                                                if code.len() > 50 { &code[..50] } else { code }); // Reduced preview length
                                            app.temporary_status_timestamp = Some(std::time::Instant::now());
                                        }
                                    }
                                });
                            }
                        }
                    }
                });
            
            ui.add_space(10.0);
            ui.separator();
            
            // Show selected tests count
            ui.label(egui::RichText::new(format!("Selected tests: {}", app.selected_tests_for_pr.len())).size(12.0));
            
            // Create PR button
            if !app.selected_tests_for_pr.is_empty() {
                if ui.button("Create Pull Request").clicked() {
                    // Extract owner and repo from the repo URL
                    if let Some((owner, repo_name)) = AutoPRApp::extract_owner_repo_from_url(repo_url) {
                        // Collect selected test codes
                        let mut all_test_code = String::new();
                        let mut function_names = Vec::new();
                        
                        for &tab_index in &app.selected_tests_for_pr {
                            if let Some(tab) = app.analysis_tabs.get(tab_index) {
                                if let Some(ref code) = tab.content.first() {
                                    all_test_code.push_str(&format!("// Tests for {}\n{}\n\n", tab.name, code));
                                }
                                if let Some(function_name) = tab.name.strip_prefix("Test: ") {
                                    function_names.push(function_name.to_string());
                                }
                            }
                        }
                        
                        // Send a message to create a PR with the selected tests
                        if let Some(sender) = &app.ui_message_sender {
                            let function_list = function_names.join(", ");
                            // Use "main" as the default base branch
                            let base_branch = "main".to_string();
                            
                            let _ = sender.send(crate::gui::app::UIMessage::CreatePR(
                                owner,
                                repo_name,
                                format!("Add tests for {}", function_list),
                                format!("This PR adds unit tests for the following functions: {}.\n\n## Generated Tests\n``rust\n{}\n```", 
                                    function_list, all_test_code),
                                "auto-pr-tests".to_string(), // head branch
                                base_branch, // base branch
                                all_test_code,
                            ));
                        }

                        // Clear selections after creating PR
                        app.selected_tests_for_pr.clear();
                        app.status_message = "Creating PR with selected tests...".to_string();
                        app.temporary_status_timestamp = Some(std::time::Instant::now());
                    } else {
                        app.status_message = "❌ Failed to extract repository owner/name".to_string();
                        app.temporary_status_timestamp = Some(std::time::Instant::now());
                    }
                }
            } else {
                ui.label(egui::RichText::new("Select at least one test to create a pull request.").weak().size(12.0));
            }
            
            ui.add_space(10.0);
            ui.label(egui::RichText::new("Tip: Select multiple tests to include them in a single PR.").weak().size(11.0));
        });
    }

    /// Extract file path from a result string
    fn extract_file_path(result: &str) -> Option<String> {
        // Look for patterns like "\\?\C:\Users\..." or "C:\Users\..."
        if let Some(start) = result.find("\\\\?\\") {
            // Extract from \\?\ prefix
            let path_start = start + 4; // Skip \\?\
            if let Some(end) = result[path_start..].find(": ") {
                return Some(result[start..(path_start + end)].to_string());
            }
        } else if let Some(start) = result.find("C:\\") {
            // Extract from regular Windows path
            if let Some(end) = result[start..].find(": ") {
                return Some(result[start..(start + end)].to_string());
            }
        }

        // Check if the entire string is a file path (for lines that contain just a file path)
        if Self::is_file_path(result.trim()) {
            return Some(result.trim().to_string());
        }

        None
    }

    /// Parse function information from a test suggestion
    fn parse_test_suggestion(suggestion: &str) -> Option<(String, String, Option<String>)> {
        // Parse suggestion in format: "Consider writing a test for `function_name` with X parameter(s) returning ReturnType"
        let suggestion_text = suggestion.trim_start();

        // Extract function name (between backticks)
        if let Some(start) = suggestion_text.find('`') {
            if let Some(end) = suggestion_text[start + 1..].find('`') {
                let function_name = suggestion_text[start + 1..start + 1 + end].to_string();

                // Extract parameters count (after "with " and before "returning" or end of string)
                let parameters = if let Some(with_pos) = suggestion_text.find(" with ") {
                    let params_part = &suggestion_text[with_pos + 6..]; // 6 = length of " with "
                    if let Some(return_pos) = params_part.find(" returning ") {
                        params_part[..return_pos].to_string()
                    } else {
                        params_part.to_string()
                    }
                } else {
                    "generic parameters".to_string()
                };

                // Extract return type (after "returning ")
                let return_type = if let Some(return_pos) = suggestion_text.find(" returning ") {
                    let return_text = suggestion_text[return_pos + 11..].trim(); // 11 = length of " returning "
                    Some(return_text.to_string())
                } else {
                    None
                };

                return Some((function_name, parameters, return_type));
            }
        }

        None
    }

    /// Generate test code for a function based on parsed suggestion
    fn generate_test_code(
        function_name: &str,
        parameters: &str,
        return_type: Option<&str>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // First, try to find and analyze the actual function implementation
        if let Some(repo_path) = crate::gui::app::AutoPRApp::get_current_repo_path() {
            // Try to find the function in the repository files
            match Self::find_function_implementation(&repo_path, function_name) {
                Ok(Some((file_content, function_body, file_path))) => {
                    // We found the function, generate a more intelligent test based on the actual implementation
                    // Store the file path in the app state so we can display it in the tab
                    return Self::generate_intelligent_test_code(
                        function_name,
                        &file_content,
                        &function_body,
                        Some(file_path),
                    );
                }
                Ok(None) => {
                    // Function not found, fall back to template-based generation
                    println!(
                        "Function '{}' not found in repository, using template-based generation",
                        function_name
                    );
                }
                Err(e) => {
                    // Error occurred, fall back to template-based generation
                    eprintln!("Error finding function implementation: {}, using template-based generation", e);
                }
            }
        }

        // Fallback to template-based generation if we can't find the actual implementation
        Self::generate_template_test_code(function_name, parameters, return_type)
    }

    /// Find function implementation in the repository
    fn find_function_implementation(
        repo_path: &str,
        function_name: &str,
    ) -> Result<Option<(String, String, String)>, Box<dyn std::error::Error>> {
        // This is a simplified implementation - in a real application, you'd want to
        // parse the Rust code properly using a library like syn
        use std::fs;
        use std::path::Path;

        let repo_path_obj = Path::new(repo_path);

        // Walk through the repository directory
        for entry in walkdir::WalkDir::new(repo_path_obj) {
            let entry = entry?;
            let path = entry.path();

            // Only look at .rs files
            if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                let file_content = fs::read_to_string(path)?;
                
                // Simple check for function definition
                if file_content.contains(&format!("fn {}", function_name)) {
                    // Extract the function body (this is a simplified approach)
                    if let Some(function_body) = Self::extract_function_body(&file_content, function_name) {
                        return Ok(Some((
                            file_content,
                            function_body,
                            path.to_string_lossy().to_string(),
                        )));
                    }
                }
            }
        }

        Ok(None)
    }

    /// Extract function body from file content
    fn extract_function_body(file_content: &str, function_name: &str) -> Option<String> {
        // This is a very simplified implementation - a real implementation would use
        // a proper Rust parser like syn
        let function_start = format!("fn {}", function_name);
        if let Some(start_pos) = file_content.find(&function_start) {
            // Find the opening brace
            if let Some(open_brace_pos) = file_content[start_pos..].find('{') {
                let content_after_open_brace = &file_content[start_pos + open_brace_pos + 1..];
                
                // Count braces to find the matching closing brace
                let mut brace_count = 1;
                let mut pos = 0;
                
                for ch in content_after_open_brace.chars() {
                    if ch == '{' {
                        brace_count += 1;
                    } else if ch == '}' {
                        brace_count -= 1;
                        if brace_count == 0 {
                            // Found the matching closing brace
                            return Some(content_after_open_brace[..pos].to_string());
                        }
                    }
                    pos += ch.len_utf8();
                }
            }
        }
        
        None
    }

    /// Generate intelligent test code based on function implementation
    fn generate_intelligent_test_code(
        function_name: &str,
        file_content: &str,
        function_body: &str,
        file_path: Option<String>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // This is a simplified implementation - a real implementation would analyze
        // the function body to generate more intelligent tests
        
        let test_code = format!(
            r#"#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn test_{}() {{
        // TODO: Add assertions based on function behavior
        // Function body analysis:
        // - Function content: {}
        // - File path: {}
        
        // Example assertion (replace with actual test logic):
        // assert_eq!({}(), expected_value);
        todo!("Implement test for {}");
    }}
}}"#,
            Self::to_snake_case(function_name),
            if function_body.len() > 100 {
                format!("{}...", &function_body[..100])
            } else {
                function_body.to_string()
            },
            file_path.unwrap_or_else(|| "unknown".to_string()),
            function_name,
            function_name
        );

        Ok(test_code)
    }

    /// Generate template-based test code
    fn generate_template_test_code(
        function_name: &str,
        parameters: &str,
        return_type: Option<&str>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let return_value = if let Some(return_type) = return_type {
            Self::get_default_value_for_type(return_type)
        } else {
            "todo!()".to_string()
        };

        let test_code = format!(
            r#"#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn test_{}() {{
        let result = {}({});
        assert_eq!(result, {});
    }}
}}"#,
            Self::to_snake_case(function_name),
            function_name,
            parameters,
            return_value
        );

        Ok(test_code)
    }

    /// Get default value for a type
    fn get_default_value_for_type(type_name: &str) -> String {
        match type_name {
            "i32" | "i64" | "u32" | "u64" | "isize" | "usize" => "0".to_string(),
            "f32" | "f64" => "0.0".to_string(),
            "bool" => "true".to_string(),
            "String" | "&str" => "\"\".to_string()".to_string(),
            "Vec" => "vec![]".to_string(),
            "Option" => "None".to_string(),
            "Result" => "Ok(())".to_string(),
            _ => "todo!()".to_string(),
        }
    }

    /// Convert to snake case
    fn to_snake_case(s: &str) -> String {
        let mut result = String::new();
        for (i, ch) in s.char_indices() {
            if ch.is_uppercase() {
                if i > 0 {
                    result.push('_');
                }
                result.push(ch.to_lowercase().next().unwrap());
            } else {
                result.push(ch);
            }
        }
        result
    }

    /// Generate a test for a specific function and add it as a new tab
    fn generate_test_for_function(app: &mut AutoPRApp, function_name: &str, repo_url: &str) {
        // Set status message to indicate test generation is running
        app.status_message = format!("Generating test for function: {}", function_name);
        app.temporary_status_timestamp = Some(std::time::Instant::now());

        // Clone necessary data for background task
        let runtime_handle = app.runtime_handle.clone();
        let ui_message_sender = app.ui_message_sender.clone();
        let func_name = function_name.to_string();
        let repo_url_clone = repo_url.to_string();

        // Run test generation in background
        runtime_handle.spawn(async move {
            let result = crate::generation::advanced_generator::AdvancedGenerator::new()
                .map(|generator| {
                    // For now, we'll use a simple template-based approach
                    // In a real implementation, we would analyze the actual function
                    format!(r#"#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn test_{}() {{
        // TODO: Implement test for function '{}'
        todo!("Implement test for function '{}'");
    }}
}}"#, Self::to_snake_case(&func_name), func_name, func_name)
                });

            match result {
                Ok(test_code) => {
                    // Send the generated test to the UI
                    if let Some(sender) = ui_message_sender {
                        let _ = sender.send(crate::gui::app::UIMessage::CreateTestTab(
                            func_name,
                            test_code,
                            repo_url_clone,
                            None, // file_path - we don't have this information yet
                        ));
                    }
                }
                Err(e) => {
                    eprintln!("Test generation failed: {}", e);
                    // Send error to UI
                    if let Some(sender) = ui_message_sender {
                        let error_result = format!("❌ Test generation failed for '{}': {}", func_name, e);
                        let _ = sender.send(crate::gui::app::UIMessage::TestStatus(error_result));
                    }
                }
            }
        });
    }

    /// Check if a string looks like a file path
    fn is_file_path(text: &str) -> bool {
        // Simple heuristic to detect file paths
        if text.contains(".rs:") || text.contains(".rs)") || text.contains(".rs,") {
            true
        } else if text.starts_with("C:\\") || text.starts_with("/home/") || text.starts_with("/Users/") {
            text.contains('.') && (text.ends_with(".rs") || text.ends_with(".toml") || text.ends_with(".md") 
                || text.ends_with(".txt") || text.ends_with(".yml") || text.ends_with(".yaml"))
        } else {
            false
        }
    }

    /// Find the file path for a function in the repository
    fn find_function_file_path(repo_path: &str, function_name: &str) -> Option<String> {
        // This is a simplified implementation - in a real application, you'd want to
        // parse the Rust code properly using a library like syn
        use std::fs;
        use std::path::Path;

        let repo_path_obj = Path::new(repo_path);

        // Walk through the repository directory
        for entry in walkdir::WalkDir::new(repo_path_obj) {
            let entry = entry.ok()?;
            let path = entry.path();

            // Only look at .rs files
            if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                let file_content = fs::read_to_string(path).ok()?;
                
                // Simple check for function definition
                if file_content.contains(&format!("fn {}", function_name)) {
                    return Some(path.to_string_lossy().to_string());
                }
            }
        }

        None
    }
}