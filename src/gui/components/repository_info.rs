//! Repository info component
//! Displays the basic information for a selected repository

use crate::discovery::GitHubRepo;
use eframe::egui;

pub struct RepositoryInfo;

impl RepositoryInfo {
    pub fn show(ui: &mut egui::Ui, repo: &GitHubRepo) {
        // Display repository details
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Name:").strong());
            ui.label(&repo.full_name);
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("URL:").strong());
            ui.hyperlink(&repo.html_url);
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Stars:").strong());
            ui.label(format!("⭐ {}", repo.stargazers_count));
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Forks:").strong());
            ui.label(repo.forks_count.to_string());
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Issues:").strong()); // Shortened label
            ui.label(repo.open_issues_count.to_string());
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("PRs:").strong());
            if let Some(pr_count) = repo.pr_count {
                ui.label(pr_count.to_string());
            } else {
                ui.label("Loading...");
            }
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Language:").strong());
            if let Some(lang) = &repo.language {
                ui.label(lang);
            } else {
                ui.label("Unknown");
            }
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Created:").strong());
            ui.label(&repo.created_at);
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Updated:").strong());
            ui.label(&repo.updated_at);
        });

        if let Some(description) = &repo.description {
            if !description.is_empty() {
                ui.add_space(5.0);
                ui.label(egui::RichText::new("Desc:").strong()); // Shortened label
                ui.label(description);
            }
        }
        
        ui.add_space(5.0);
    }
}