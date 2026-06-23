//! Tests for AutoPR GUI Application State Management
//! This file contains unit tests for the GUI application state management functionality

#[cfg(test)]
mod tests {
    use crate::gui::app::{AutoPRApp, AppState};
    
    #[test]
    fn test_default_state_initialization() {
        // Arrange & Act
        let app = AutoPRApp::default();
        
        // Assert
        assert_eq!(app.state, AppState::Idle);
        assert_eq!(app.repositories.len(), 0);
        assert_eq!(app.analysis_results.len(), 0);
        assert_eq!(app.min_stars, 0);
        assert_eq!(app.max_stars, 1000);
        assert_eq!(app.repo_limit, 5);
        assert_eq!(app.date_after, "2020-01-01");
        assert_eq!(app.status_message, "Ready");
        assert_eq!(app.repos_to_analyze.len(), 0);
        assert_eq!(app.manual_repo_url, "");
        assert_eq!(app.should_discover, false);
        assert_eq!(app.should_analyze, None);
        assert_eq!(app.total_repositories, 0);
        assert_eq!(app.last_discovery, "Never");
        assert_eq!(app.selected_repo, None);
        assert_eq!(app.commit_info, None);
        assert_eq!(app.current_analysis_repo, None);
    }
    
    #[test]
    fn test_state_transitions() {
        // Arrange
        let mut app = AutoPRApp::default();
        
        // Act & Assert - Initial state
        assert_eq!(app.state, AppState::Idle);
        
        // Act - Transition to discovering
        app.state = AppState::Discovering;
        assert_eq!(app.state, AppState::Discovering);
        
        // Act - Transition to analyzing
        app.state = AppState::Analyzing;
        assert_eq!(app.state, AppState::Analyzing);
        
        // Act - Transition back to idle
        app.state = AppState::Idle;
        assert_eq!(app.state, AppState::Idle);
    }
    
    #[test]
    fn test_discover_repositories_state_reset() {
        // Arrange
        let mut app = AutoPRApp::default();
        app.repositories.push(crate::discovery::github_discovery::GitHubRepo {
            id: 1,
            name: "test".to_string(),
            full_name: "test/repo".to_string(),
            html_url: "https://github.com/test/repo".to_string(),
            description: Some("Test repo".to_string()),
            language: Some("Rust".to_string()),
            stargazers_count: 100,
            forks_count: 50,
            open_issues_count: 5,
            created_at: "2020-01-01T00:00:00Z".to_string(),
            updated_at: "2020-01-01T00:00:00Z".to_string(),
            fork: false,
        });
        app.analysis_results.push("test result".to_string());
        app.commit_info = Some(crate::repository::repo::CommitInfo {
            base_commit: "abc123".to_string(),
            head_commit: "def456".to_string(),
            commit_hash: "def456".to_string(),
            commit_message: "Test commit".to_string(),
            author_name: "Test Author".to_string(),
            author_email: "test@example.com".to_string(),
            commit_time: "1234567890".to_string(),
        });
        app.selected_repo = Some(0);
        app.current_analysis_repo = Some("https://github.com/test/repo".to_string());
        app.total_repositories = 100;
        app.last_discovery = "2020-01-01 12:00:00".to_string();
        app.status_message = "Test status".to_string();
        
        // Act
        app.discover_repositories();
        
        // Assert
        assert_eq!(app.repositories.len(), 0);
        assert_eq!(app.analysis_results.len(), 0);
        assert_eq!(app.commit_info, None);
        assert_eq!(app.selected_repo, None);
        assert_eq!(app.current_analysis_repo, None);
        assert_eq!(app.status_message, "Discovering repositories...");
        assert_eq!(app.should_discover, true);
    }
    
    #[test]
    fn test_analyze_repository_state_update() {
        // Arrange
        let mut app = AutoPRApp::default();
        let test_url = "https://github.com/test/repo";
        
        // Act
        app.analyze_repository(test_url);
        
        // Assert
        assert_eq!(app.should_analyze, Some(test_url.to_string()));
        assert_eq!(app.current_analysis_repo, Some(test_url.to_string()));
    }
}