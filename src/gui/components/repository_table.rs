//! Repository table component
//! Displays the table of discovered repositories

use crate::gui::app::AutoPRApp;
use eframe::egui;

pub struct RepositoryTable;

impl RepositoryTable {
    pub fn show(ui: &mut egui::Ui, app: &mut AutoPRApp) {
        // Add filter controls
        Self::show_filters(ui, app);
        
        // Scrollable area for repositories with table layout
        egui::containers::ScrollArea::vertical()
            .max_height(300.0) // Reduced height for better compactness
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                // Ensure the table takes the full available width
                ui.set_min_width(ui.available_width());
                ui.set_width(ui.available_width());

                // Create a table for repositories with modern styling
                egui_extras::TableBuilder::new(ui)
                    .striped(true)
                    .resizable(true)
                    .column(egui_extras::Column::auto()) // Selection column
                    .column(egui_extras::Column::initial(120.0).range(100.0..=200.0)) // Name column - increased width
                    .column(egui_extras::Column::auto()) // Stars column
                    .column(egui_extras::Column::auto()) // Forks column
                    .column(egui_extras::Column::auto()) // Issues column
                    .column(egui_extras::Column::auto()) // PRs column
                    .column(egui_extras::Column::remainder()) // URL column - takes remaining space
                    .column(egui_extras::Column::auto()) // Action buttons column
                    .header(22.0, |mut header| {
                        // Slightly larger header for better readability
                        header.col(|ui| {
                            ui.strong("");
                        });
                        header.col(|ui| {
                            ui.strong("Repository");
                        });
                        header.col(|ui| {
                            ui.strong("Stars");
                        });
                        header.col(|ui| {
                            ui.strong("Forks");
                        });
                        header.col(|ui| {
                            ui.strong("Issues");
                        });
                        header.col(|ui| {
                            ui.strong("PRs");
                        });
                        header.col(|ui| {
                            ui.strong("URL");
                        });
                        header.col(|ui| {
                            ui.strong("Actions");
                        });
                    })
                    .body(|mut body| {
                        // Filter repositories based on current filters
                        let filtered_repos: Vec<(usize, &crate::discovery::GitHubRepo)> = app
                            .repositories
                            .iter()
                            .enumerate()
                            .filter(|(_, repo)| Self::matches_filters(repo, app))
                            .collect();
                        
                        let filtered_count = filtered_repos.len();

                        for (i, repo) in &filtered_repos {
                            body.row(20.0, |mut row| { // Reduced row height for better compactness
                                // Slightly larger row height for better readability
                                row.col(|ui| {
                                    // Use a more visually appealing selection indicator
                                    let is_selected = app.selected_repo == Some(*i);
                                    if ui.selectable_label(is_selected, "").clicked() {
                                        app.selected_repo = Some(*i);
                                    }
                                });
                                row.col(|ui| {
                                    ui.label(
                                        egui::RichText::new(&repo.full_name)
                                            .color(egui::Color32::from_rgb(100, 180, 255)),
                                    );
                                });
                                row.col(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "⭐ {}",
                                            repo.stargazers_count
                                        ))
                                        .color(egui::Color32::from_rgb(255, 215, 0)),
                                    );
                                });
                                row.col(|ui| {
                                    ui.label(egui::RichText::new(repo.forks_count.to_string()).size(12.0)); // Reduced size
                                });
                                row.col(|ui| {
                                    ui.label(egui::RichText::new(repo.open_issues_count.to_string()).size(12.0)); // Reduced size
                                });
                                row.col(|ui| {
                                    // Display actual PR count if available, otherwise use placeholder
                                    if let Some(pr_count) = repo.pr_count {
                                        ui.label(egui::RichText::new(pr_count.to_string()).size(12.0)); // Reduced size
                                    } else {
                                        // Fallback to forks count if PR count not available
                                        ui.label(egui::RichText::new(repo.forks_count.to_string()).size(12.0)); // Reduced size
                                    }
                                });
                                row.col(|ui| {
                                    // Display repository URL without truncation to use full space
                                    ui.label(egui::RichText::new(&repo.html_url).weak().size(11.0));
                                });
                                row.col(|ui| {
                                    ui.horizontal(|ui| {
                                        // Dedicated browser button with modern styling
                                        if ui.button("🌐").clicked() { // Shortened button text
                                            // Open the repository URL in the default browser
                                            let _ = webbrowser::open(&repo.html_url);
                                        }
                                        
                                        // Add a delete button for each repository
                                        if ui.button("🗑").clicked() { // Shortened button text
                                            // Store the repository index and name to avoid borrowing issues
                                            let _repo_index = *i;
                                            let repo_name = repo.full_name.clone();
                                            
                                            // We'll handle the deletion in the next frame to avoid borrowing issues
                                            app.status_message = format!("Delete functionality for {} not yet implemented", repo_name);
                                            app.temporary_status_timestamp = Some(std::time::Instant::now());
                                        }
                                    });
                                });
                            });
                        }
                        
                        // If no repositories match filters, show a message
                        if filtered_count == 0 && !app.repositories.is_empty() {
                            body.row(30.0, |mut row| {
                                row.col(|ui| {
                                    ui.centered_and_justified(|ui| {
                                        ui.label(egui::RichText::new("No repositories match current filters").weak().italics());
                                    });
                                });
                            });
                        }
                    });

                // Filter repositories based on current filters (again for filtered_count)
                let filtered_repos: Vec<(usize, &crate::discovery::GitHubRepo)> = app
                    .repositories
                    .iter()
                    .enumerate()
                    .filter(|(_, repo)| Self::matches_filters(repo, app))
                    .collect();
                
                let filtered_count = filtered_repos.len();

                // Show message when no repositories are found with modern styling
                if app.repositories.is_empty() {
                    if !app.status_message.is_empty() {
                        ui.centered_and_justified(|ui| {
                            ui.label(egui::RichText::new(&app.status_message).weak().italics());
                        });
                    } else {
                        ui.centered_and_justified(|ui| {
                            ui.label(egui::RichText::new("No repositories found").weak().italics());
                        });
                    }
                } else {
                    // Add bulk actions at the bottom
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(5.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("Showing {} of {} repositories", filtered_count, app.repositories.len())).weak());
                        ui.add_space(10.0);
                            
                        if ui.button("🗑 Delete All").clicked() { // Shortened button text
                            // TODO: Implement bulk delete functionality
                            app.status_message = format!("Bulk delete functionality for {} repositories not yet implemented", filtered_count);
                            app.temporary_status_timestamp = Some(std::time::Instant::now());
                        }
                    });
                }
            });
    }

    fn show_filters(ui: &mut egui::Ui, app: &mut AutoPRApp) {
        // Add filter controls at the top
        ui.horizontal(|ui| {
            ui.label("Filter:");
            
            // Minimum stars filter
            ui.add_space(10.0);
            ui.label("Min Stars:");
            ui.add(egui::DragValue::new(&mut app.min_stars).speed(10));
            
            // Maximum stars filter
            ui.add_space(10.0);
            ui.label("Max Stars:");
            ui.add(egui::DragValue::new(&mut app.max_stars).speed(100));
            
            // Language filter dropdown (similar to discovery controls)
            ui.add_space(10.0);
            ui.label("Language:");
            let button_response = ui.button(
                egui::RichText::new(format!("{} languages", app.language_filter.len()))
                    .strong(),
            );
            if button_response.clicked() {
                ui.memory_mut(|mem| mem.toggle_popup(egui::Id::new("table_language_popup")));
            }

            egui::popup::popup_below_widget(
                ui,
                egui::Id::new("table_language_popup"),
                &button_response,
                egui::popup::PopupCloseBehavior::CloseOnClickOutside,
                |ui: &mut egui::Ui| {
                    ui.set_min_width(150.0);
                    egui::Frame::none()
                        .inner_margin(egui::Margin::symmetric(5.0, 5.0))
                        .show(ui, |ui| {
                            for language in &app.available_languages {
                                let is_selected = app.language_filter.contains(language);
                                // Highlight Rust as the primary language
                                let label_text = if language == "rust" {
                                    egui::RichText::new(language)
                                        .color(egui::Color32::from_rgb(220, 120, 0))
                                        .strong()
                                } else {
                                    egui::RichText::new(language).color(if is_selected {
                                        egui::Color32::WHITE
                                    } else {
                                        egui::Color32::GRAY
                                    })
                                };

                                if ui.selectable_label(is_selected, label_text).clicked() {
                                    if is_selected {
                                        // Remove language if already selected
                                        app.language_filter.retain(|x| x != language);
                                    } else {
                                        // Add language if not already selected
                                        app.language_filter.push(language.clone());
                                    }
                                }
                            }
                        });
                },
            );
            
            // Clear filters button
            ui.add_space(10.0);
            if ui.button("Clear Filters").clicked() {
                app.language_filter.clear();
                app.language_filter.push("rust".to_string()); // Reset to default
                app.min_stars = 10; // Reset to default
                app.max_stars = 10000; // Reset to default
            }
        });
        ui.add_space(5.0);
    }

    pub fn matches_filters(repo: &crate::discovery::GitHubRepo, app: &AutoPRApp) -> bool {
        // Language filter - only apply if filter is not empty and not set to "all"
        if !app.language_filter.is_empty() 
            && !app.language_filter.contains(&"all".to_string()) {
            // Check if repository language matches filter
            let mut language_match = false;
            
            // If repository has no language, check if "unknown" is in filter
            if repo.language.is_none() {
                if app.language_filter.contains(&"unknown".to_string()) {
                    language_match = true;
                }
            } else {
                // Check if repository language matches any selected language
                if let Some(repo_lang) = &repo.language {
                    for filter_lang in &app.language_filter {
                        if filter_lang == "all" || repo_lang.eq_ignore_ascii_case(filter_lang) {
                            language_match = true;
                            break;
                        }
                    }
                }
            }
            
            // Special case: if only "rust" is selected (default), show all repositories
            if app.language_filter.len() == 1 && app.language_filter.contains(&"rust".to_string()) {
                language_match = true;
            }
            
            if !language_match {
                return false;
            }
        }
        
        // Minimum stars filter
        if repo.stargazers_count < app.min_stars {
            return false;
        }
        
        // Maximum stars filter
        if repo.stargazers_count > app.max_stars {
            return false;
        }
        
        true
    }
}