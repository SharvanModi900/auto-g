//! Test for the logging functionality

use autoPR::logging::audit::AuditTrail;
use autoPR::logging::logger::{LogLevel, Logger};
use autoPR::logging::safety::SafetyChecker;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing logging functionality...");

    // Test logger
    let logger = Logger::new();
    logger.info("Testing logger info message");
    logger.warn("Testing logger warning message");
    logger.error("Testing logger error message");
    logger.debug("Testing logger debug message");

    // Test audit trail
    let audit_trail = AuditTrail::new("audit.log".to_string());
    audit_trail.record_repository_discovery("test_user".to_string(), 10, true);
    audit_trail.record_repository_analysis("test_user".to_string(), "test/repo", true);
    audit_trail.record_test_generation("test_user".to_string(), "src/main.rs", true);

    // Test safety checks
    assert!(SafetyChecker::is_safe_repository_url(
        "https://github.com/user/repo"
    ));
    assert!(!SafetyChecker::is_safe_repository_url(
        "https://malicious-site.com/user/repo"
    ));

    assert!(SafetyChecker::is_safe_clone_directory("/tmp/autoPR_repos"));
    assert!(SafetyChecker::validate_analysis_params(10, 1000, 50).is_ok());
    assert!(SafetyChecker::validate_analysis_params(1000, 100, 50).is_err());

    assert!(SafetyChecker::validate_github_token(
        "ghp_abcdefghijklmnopqrstuvwxyz123456"
    ));
    assert!(!SafetyChecker::validate_github_token(""));

    println!("✅ All logging tests passed!");
    Ok(())
}
