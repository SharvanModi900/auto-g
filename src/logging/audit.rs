//! Audit module
//! Provides audit trail functionality for tracking system actions

use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::Write;

/// Audit event types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuditEventType {
    RepositoryDiscovery,
    RepositoryAnalysis,
    TestGeneration,
    DocumentationGeneration,
    PrCreation,
    ConfigurationChange,
    SystemStartup,
    SystemShutdown,
}

/// Audit event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub timestamp: String,
    pub event_type: AuditEventType,
    pub user: String,
    pub details: String,
    pub success: bool,
}

/// Audit trail manager
pub struct AuditTrail {
    audit_file: String,
}

impl AuditTrail {
    /// Create a new audit trail manager
    pub fn new(audit_file: String) -> Self {
        Self { audit_file }
    }

    /// Record an audit event
    pub fn record_event(
        &self,
        event_type: AuditEventType,
        user: String,
        details: String,
        success: bool,
    ) {
        let event = AuditEvent {
            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            event_type,
            user,
            details,
            success,
        };

        // Serialize the event to JSON
        if let Ok(json) = serde_json::to_string(&event) {
            // Write to audit file
            if let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.audit_file)
            {
                let _ = writeln!(file, "{}", json);
            }
        }
    }

    /// Record repository discovery event
    pub fn record_repository_discovery(
        &self,
        user: String,
        repository_count: usize,
        success: bool,
    ) {
        let details = format!("Discovered {} repositories", repository_count);
        self.record_event(AuditEventType::RepositoryDiscovery, user, details, success);
    }

    /// Record repository analysis event
    pub fn record_repository_analysis(&self, user: String, repository: &str, success: bool) {
        let details = format!("Analyzed repository: {}", repository);
        self.record_event(AuditEventType::RepositoryAnalysis, user, details, success);
    }

    /// Record test generation event
    pub fn record_test_generation(&self, user: String, module: &str, success: bool) {
        let details = format!("Generated tests for module: {}", module);
        self.record_event(AuditEventType::TestGeneration, user, details, success);
    }

    /// Record documentation generation event
    pub fn record_documentation_generation(&self, user: String, module: &str, success: bool) {
        let details = format!("Generated documentation for module: {}", module);
        self.record_event(
            AuditEventType::DocumentationGeneration,
            user,
            details,
            success,
        );
    }

    /// Record PR creation event
    pub fn record_pr_creation(
        &self,
        user: String,
        repository: &str,
        pr_number: u64,
        success: bool,
    ) {
        let details = format!("Created PR #{} for repository: {}", pr_number, repository);
        self.record_event(AuditEventType::PrCreation, user, details, success);
    }

    /// Record configuration change event
    pub fn record_configuration_change(
        &self,
        user: String,
        setting: &str,
        old_value: &str,
        new_value: &str,
        success: bool,
    ) {
        let details = format!(
            "Changed {} from '{}' to '{}'",
            setting, old_value, new_value
        );
        self.record_event(AuditEventType::ConfigurationChange, user, details, success);
    }
}
