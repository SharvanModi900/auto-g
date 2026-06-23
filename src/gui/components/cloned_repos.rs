//! Component for displaying cloned repositories in a tab

use crate::gui::app::AutoPRApp;
use eframe::egui;
use std::path::PathBuf;

pub struct ClonedReposPanel;

impl ClonedReposPanel {
    pub fn show(ui: &mut egui::Ui, app: &mut AutoPRApp) {
        egui::Frame::none()
            .inner_margin(egui::Margin::symmetric(0.0, 8.0))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.heading(egui::RichText::new("Cloned Repositories").size(16.0));
                    
                    // Reduced visual separator
                    ui.add_space(5.0);
                    ui.separator();
                    ui.add_space(5.0);
            
                    // Get the clone directory from the app's clone config
                    let clone_dir = app.clone_config.get_clone_directory();
            
                    // Check if the directory exists
                    if !clone_dir.exists() {
                        ui.label(egui::RichText::new("No cloned repositories found. Clone directory doesn't exist.").weak().size(12.0));
                        if ui.button("Create Clone Directory").clicked() {
                            match app.clone_config.ensure_directory_exists() {
                                Ok(_) => {
                                    app.status_message = "✅ Clone directory created successfully!".to_string();
                                    app.temporary_status_timestamp = Some(std::time::Instant::now());
                                }
                                Err(e) => {
                                    app.status_message = format!("❌ Error creating directory: {}", e);
                                    app.temporary_status_timestamp = Some(std::time::Instant::now());
                                }
                            }
                        }
                        return;
                    }
            
                    // Read the directory contents
                    match std::fs::read_dir(clone_dir) {
                        Ok(entries) => {
                            let mut repo_dirs: Vec<PathBuf> = entries
                                .filter_map(|entry| entry.ok())
                                .filter(|entry| entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false))
                                .map(|entry| entry.path())
                                .collect();
                    
                            // Sort by name
                            repo_dirs.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
                    
                            if repo_dirs.is_empty() {
                                ui.label(egui::RichText::new("No cloned repositories found.").weak().size(12.0));
                                ui.label(egui::RichText::new("Analyze a repository to clone it locally.").weak().size(11.0));
                            } else {
                                // Show the number of repositories with better styling
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(format!("Found {} cloned repositories:", repo_dirs.len())).strong().size(12.0));
                                    ui.add_space(10.0);
                                    
                                    // Add a delete all button with modern styling
                                    if ui.button(egui::RichText::new("🗑️ Delete All").color(egui::Color32::RED).size(11.0)).clicked() {
                                        // We'll handle deletion confirmation in a separate section
                                        app.status_message = "⚠️ Confirm deletion by clicking 'Delete All' again".to_string();
                                        app.temporary_status_timestamp = Some(std::time::Instant::now());
                                        app.cloned_repositories.clear(); // Clear any previous confirmations
                                        app.cloned_repositories.push("DELETE_ALL_CONFIRM".to_string());
                                    }
                                });
                                
                                // Check if we need to show deletion confirmation
                                if app.cloned_repositories.contains(&"DELETE_ALL_CONFIRM".to_string()) {
                                    ui.add_space(5.0);
                                    egui::Frame::none()
                                        .inner_margin(egui::Margin::symmetric(0.0, 6.0))
                                        .fill(egui::Color32::from_rgba_premultiplied(255, 255, 0, 20)) // Light yellow background
                                        .rounding(egui::Rounding::same(4.0))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.label(egui::RichText::new("⚠️ Confirm Deletion").color(egui::Color32::YELLOW).strong().size(12.0));
                                                ui.label(egui::RichText::new("This will permanently delete all cloned repositories. Are you sure?").weak().size(11.0));
                                                ui.add_space(5.0);
                                                ui.horizontal(|ui| {
                                                    if ui.button(egui::RichText::new("Cancel").size(11.0)).clicked() {
                                                        app.cloned_repositories.clear();
                                                        app.status_message = "Deletion cancelled".to_string();
                                                        app.temporary_status_timestamp = Some(std::time::Instant::now());
                                                    }
                                                    if ui.button(egui::RichText::new("🗑️ Yes, Delete All").color(egui::Color32::RED).size(11.0)).clicked() {
                                                        match Self::delete_all_repositories(&clone_dir) {
                                                            Ok(_) => {
                                                                app.cloned_repositories.clear();
                                                                app.status_message = format!("✅ {} repositories deleted successfully", repo_dirs.len());
                                                                app.temporary_status_timestamp = Some(std::time::Instant::now());
                                                            }
                                                            Err(e) => {
                                                                app.cloned_repositories.clear();
                                                                app.status_message = format!("❌ Error deleting repositories: {}", e);
                                                                app.temporary_status_timestamp = Some(std::time::Instant::now());
                                                            }
                                                        }
                                                    }
                                                });
                                            });
                                        });
                                }
                                
                                ui.add_space(10.0);
                        
                                // Create a scrollable area with better height management
                                egui::containers::ScrollArea::vertical()
                                    .max_height(400.0) // Increased height for better browsing
                                    .auto_shrink([false; 2])
                                    .show(ui, |ui| {
                                        egui::Grid::new("cloned_repos_grid")
                                            .num_columns(4) // Increased to 4 columns
                                            .spacing([20.0, 8.0]) // Reduced spacing
                                            .striped(true)
                                            .show(ui, |ui| {
                                                // Table headers with better styling
                                                ui.label(egui::RichText::new("Repository Name").strong().size(12.0));
                                                ui.label(egui::RichText::new("Actions").strong().size(12.0));
                                                ui.label(egui::RichText::new("Path").strong().size(12.0));
                                                ui.label(egui::RichText::new("Delete").strong().size(12.0));
                                                ui.end_row();
                                        
                                                for repo_dir in repo_dirs {
                                                    if let Some(repo_name) = repo_dir.file_name().and_then(|name| name.to_str()) {
                                                        // Repository name
                                                        ui.label(egui::RichText::new(repo_name).color(egui::Color32::from_rgb(100, 180, 255)).size(11.0));
                                                
                                                        // Action buttons
                                                        ui.horizontal(|ui| {
                                                            if ui.button(egui::RichText::new("📂 Open").size(11.0)).clicked() {
                                                                // Try to open the folder in the system file explorer
                                                                #[cfg(not(target_arch = "wasm32"))]
                                                                {
                                                                    if let Err(e) = open::that(&repo_dir) {
                                                                        eprintln!("Error opening folder: {}", e);
                                                                        app.status_message = format!("Error opening folder: {}", e);
                                                                        app.temporary_status_timestamp = Some(std::time::Instant::now());
                                                                    } else {
                                                                        app.status_message = format!("Opened folder for {}", repo_name);
                                                                        app.temporary_status_timestamp = Some(std::time::Instant::now());
                                                                    }
                                                                }
                                                            }
                                                    
                                                            if ui.button(egui::RichText::new("📋 Details").size(11.0)).clicked() {
                                                                // Try to get commit info for this repository
                                                                match crate::repository::repo::get_repo_commit_info(&repo_dir.to_string_lossy()) {
                                                                    Ok(commit_info) => {
                                                                        app.commit_info = Some(commit_info);
                                                                        // Switch to the Repository Analysis tab
                                                                        app.active_repo_tab = 2; // Repository Analysis tab
                                                                    }
                                                                    Err(e) => {
                                                                        eprintln!("Error getting commit info for {}: {}", repo_name, e);
                                                                        app.status_message = format!("Error getting commit info: {}", e);
                                                                        app.temporary_status_timestamp = Some(std::time::Instant::now());
                                                                    }
                                                                }
                                                            }
                                                        });
                                                
                                                        // Repository path (truncated for display)
                                                        let path_str = repo_dir.to_string_lossy();
                                                        let display_path = if path_str.len() > 30 {
                                                            format!("...{}", &path_str[path_str.len() - 27..])
                                                        } else {
                                                            path_str.to_string()
                                                        };
                                                        ui.label(egui::RichText::new(display_path).weak().size(10.0));
                                                
                                                        // Delete button for each repository
                                                        if ui.button(egui::RichText::new("🗑️").color(egui::Color32::RED).size(11.0)).on_hover_text("Delete repository").clicked() {
                                                            // Show confirmation message
                                                            app.status_message = format!("⚠️ Confirm deletion of '{}' by clicking 'Delete' again", repo_name);
                                                            app.temporary_status_timestamp = Some(std::time::Instant::now());
                                                            app.cloned_repositories.clear();
                                                            app.cloned_repositories.push(format!("DELETE_CONFIRM:{}", repo_name));
                                                        }
                                                        
                                                        ui.end_row();
                                                        
                                                        // Check if we need to show individual deletion confirmation
                                                        if app.cloned_repositories.contains(&format!("DELETE_CONFIRM:{}", repo_name)) {
                                                            ui.horizontal(|ui| {
                                                                ui.label(egui::RichText::new("Confirm delete?").weak().size(10.0));
                                                                if ui.button(egui::RichText::new("Yes").color(egui::Color32::RED).size(10.0)).clicked() {
                                                                    match Self::delete_repository(&repo_dir) {
                                                                        Ok(_) => {
                                                                            app.cloned_repositories.clear();
                                                                            app.status_message = format!("✅ Repository '{}' deleted successfully", repo_name);
                                                                            app.temporary_status_timestamp = Some(std::time::Instant::now());
                                                                        }
                                                                        Err(e) => {
                                                                            app.cloned_repositories.clear();
                                                                            app.status_message = format!("❌ Error deleting repository '{}': {}", repo_name, e);
                                                                            app.temporary_status_timestamp = Some(std::time::Instant::now());
                                                                        }
                                                                    }
                                                                }
                                                                if ui.button(egui::RichText::new("No").size(10.0)).clicked() {
                                                                    app.cloned_repositories.clear();
                                                                    app.status_message = format!("Deletion of '{}' cancelled", repo_name);
                                                                    app.temporary_status_timestamp = Some(std::time::Instant::now());
                                                                }
                                                            });
                                                            ui.end_row();
                                                        }
                                                    }
                                                }
                                            });
                                    });
                            }
                        }
                        Err(e) => {
                            ui.colored_label(egui::Color32::RED, format!("Error reading clone directory: {}", e));
                        }
                    }
            
                    ui.add_space(10.0);
                    
                    // Reduced visual separator
                    ui.add_space(5.0);
                    ui.separator();
                    ui.add_space(5.0);
                    
                    ui.label(egui::RichText::new("Clone Directory:").strong().size(12.0));
                    ui.label(egui::RichText::new(clone_dir.to_string_lossy().to_string()).weak().size(11.0));
                });
            });
    }

    /// Delete a specific repository directory
    fn delete_repository(repo_path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
        std::fs::remove_dir_all(repo_path)?;
        Ok(())
    }

    /// Delete all repositories in the clone directory
    fn delete_all_repositories(
        clone_dir: &std::path::Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        for entry in std::fs::read_dir(clone_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                std::fs::remove_dir_all(&path)?;
            }
        }
        Ok(())
    }
}