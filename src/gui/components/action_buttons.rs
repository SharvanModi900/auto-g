use crate::gui::app::AutoPRApp;
use eframe::egui;
use std::thread;

pub struct ActionButtons;

impl ActionButtons {
    pub fn show(ui: &mut egui::Ui, app: &mut AutoPRApp, repo_url: &str) {
        ui.add_space(5.0);

        // Check if this specific repository is currently being analyzed
        let is_currently_analyzing = app.state == crate::gui::app::AppState::Analyzing
            && app.current_analysis_repo.as_ref() == Some(&repo_url.to_string());

        if is_currently_analyzing {
            ui.horizontal(|ui| {
                ui.spinner();
                // Show more detailed progress information
                if app.analysis_progress_message.contains("Cloning")
                    && app.analysis_progress_message.contains("objects")
                {
                    ui.label("Cloning repository...");
                    // Try to extract progress percentage if possible
                    if let Some(start) = app.analysis_progress_message.find("Cloning: ") {
                        if let Some(end) = app.analysis_progress_message.find(" objects") {
                            let progress_part = &app.analysis_progress_message[start + 9..end];
                            if let Some(slash_pos) = progress_part.find('/') {
                                let received: f32 =
                                    progress_part[..slash_pos].parse().unwrap_or(0.0);
                                let total: f32 =
                                    progress_part[slash_pos + 1..].parse().unwrap_or(1.0);
                                if total > 0.0 {
                                    let progress = received / total;
                                    ui.add(egui::ProgressBar::new(progress).show_percentage());
                                }
                            }
                        }
                    }
                } else {
                    ui.label(&app.analysis_progress_message);
                }
            });

            // Show the last few log messages for real-time feedback
            if !app.analysis_logs.is_empty() {
                let recent_logs: Vec<&String> = app.analysis_logs.iter().rev().take(3).collect();
                ui.horizontal(|ui| {
                    ui.label("Latest:");
                    if let Some(last_log) = recent_logs.first() {
                        ui.label(*last_log);
                    } else {
                        ui.label("Starting analysis...");
                    }
                });
            }
        } else {
            // Check if analysis was recently completed for this repository
            let analysis_just_completed = app.status_message == "Analysis complete" 
                || app.status_message == "✅ Analysis Complete!";

            if analysis_just_completed {
                ui.label("✅ Analysis Complete!");
            }

            if ui.button("Analyze").clicked() { // Shortened button text
                let (analysis_sender, log_sender) = app.setup_analysis(repo_url);

                // Clone the values for the thread
                let repo = repo_url.to_string();
                let clone_config = app.clone_config.clone();

                // Spawn background thread to perform actual analysis
                thread::spawn(move || {
                    match crate::analysis::repository_analyzer::analyze_repository(
                        &repo,
                        &clone_config,
                        log_sender.clone(),
                    ) {
                        Ok(results) => {
                            // Send the analysis results back to the main thread
                            let _ = analysis_sender.send((repo.clone(), results));
                        }
                        Err(e) => {
                            let _ = log_sender.send(format!("❌ Analysis failed: {}", e));
                            // Send error result
                            let _ = analysis_sender
                                .send((repo.clone(), vec![format!("❌ Analysis failed: {}", e)]));
                        }
                    }
                });
            }

            // Show info message when analysis is complete and we have results
            if app.status_message == "Analysis complete" 
                || app.status_message == "✅ Analysis Complete!"
                || (!app.analysis_results.is_empty() && app.current_analysis_repo.is_none()) {
                // Check if there are test suggestions or functions in the analysis results
                let has_test_suggestions = app.analysis_results.iter().any(|line| {
                    line.contains("Consider writing a test for") || line.contains("test for `")
                });
                
                // Also check if we have any functions that might need tests even if not explicitly suggested
                let has_functions = app.analysis_results.iter().any(|line| {
                    line.contains("fn ") && !line.contains("fn main(") && !line.contains("fn new(")
                });
                
                if has_test_suggestions || has_functions {
                    ui.label(egui::RichText::new("✅ Analysis complete. 'Generate Test' buttons in Results tab.").size(11.0)); // Shortened text and reduced size
                } else if !app.analysis_results.is_empty() {
                    ui.label(egui::RichText::new("✅ Analysis complete. Check Results tab for details.").size(11.0)); // Shortened text and reduced size
                }
            }

            // Show "Generate Test" button when analysis is complete and we have results with test suggestions
            if app.status_message == "Analysis complete" 
                || app.status_message == "✅ Analysis Complete!"
                || (!app.analysis_results.is_empty() && app.current_analysis_repo.is_none()) {
                // Check if there are test suggestions in the analysis results
                let has_test_suggestions = app.analysis_results.iter().any(|line| {
                    line.contains("Consider writing a test for") || line.contains("test for `")
                });
                
                // Also check if we have any functions that might need tests even if not explicitly suggested
                let has_functions = app.analysis_results.iter().any(|line| {
                    line.contains("fn ") && !line.contains("fn main(") && !line.contains("fn new(")
                });
                
                if has_test_suggestions || has_functions {
                    ui.label(egui::RichText::new("✅ Analysis complete. 'Generate Test' buttons in Results tab.").size(11.0)); // Shortened text and reduced size
                } else if !app.analysis_results.is_empty() {
                    ui.label(egui::RichText::new("✅ Analysis complete. Check Results tab for details.").size(11.0)); // Shortened text and reduced size
                }
            }
        }

        if ui.button("PR Tests").clicked() { // Shortened button text
            if let Some((owner, repo_name)) = AutoPRApp::extract_owner_repo_from_url(repo_url) {
                app.generate_pr_tests(owner, repo_name, 1);
                app.status_message = "Generating PR tests...".to_string();
            }
        }
        
        ui.add_space(5.0);
    }


}