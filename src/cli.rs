//! Command-line interface for AutoPR
//! Uses clap to parse command-line arguments

use autoPR::config::{load_config, update_config_from_args};
use clap::Parser;

/// AutoPR - Autonomous Code Improvement & Test Generation System
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// GitHub repository URL to analyze
    #[arg(short, long)]
    pub repository: Option<String>,

    /// Configuration file path
    #[arg(short, long, default_value = "config.toml")]
    pub config: String,

    /// Run in dry-run mode (no actual PRs created)
    #[arg(long, default_value_t = false)]
    pub dry_run: bool,

    /// Run immediately instead of scheduling
    #[arg(long, default_value_t = false)]
    pub now: bool,

    /// Discover repositories instead of analyzing a specific one
    #[arg(long, default_value_t = false)]
    pub discover: bool,

    /// Language filter for repository discovery
    #[arg(long, default_value = "rust")]
    pub language: String,

    /// Minimum stars for repository discovery
    #[arg(long, default_value_t = 0)]
    pub min_stars: u32,

    /// Create a default configuration file
    #[arg(long, default_value_t = false)]
    pub init: bool,

    /// Set the clone directory for repositories
    #[arg(long)]
    pub clone_dir: Option<String>,

    /// GitHub token for authentication
    #[arg(long)]
    pub token: Option<String>,
}

/// Parse command-line arguments
pub fn parse_args() -> Args {
    Args::parse()
}

/// Run the AutoPR workflow
pub async fn run_autopr(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Starting AutoPR workflow...");

    // Handle initialization
    if args.init {
        autoPR::config::create_default_config(&args.config)?;
        println!("✅ Default configuration file created at: {}", args.config);
        return Ok(());
    }

    // Load configuration
    let mut config = autoPR::config::load_config(&args.config)?;
    println!("✅ Configuration loaded from: {}", args.config);

    // Update configuration from CLI arguments
    autoPR::config::update_config_from_args(&mut config, &args.repository);

    // Override with CLI-specific values
    if let Some(token) = &args.token {
        config.github_token = token.clone();
    }

    if let Some(clone_dir) = &args.clone_dir {
        config
            .clone_config
            .set_clone_directory(std::path::PathBuf::from(clone_dir));
    }

    if args.discover {
        // Repository discovery mode
        println!("🔍 Discovering repositories...");
        // This would call the discovery module
        println!("📋 Discovery completed (implementation would go here)");
    } else if !config.repository_url.is_empty() || args.repository.is_some() {
        // Repository analysis mode
        let repo_url = args.repository.as_ref().unwrap_or(&config.repository_url);
        println!("🔍 Analyzing repository: {}", repo_url);

        // The rest of the workflow would go here
        println!("🚧 Repository analysis workflow (implementation would go here)");
    } else {
        println!("⚠️  No repository specified. Use --repository <URL> to analyze a repository or --discover to find repositories.");
        println!("💡 Tip: You can also set repository_url in your config.toml file");
    }

    println!("\n✨ AutoPR workflow completed!");
    Ok(())
}

/// Extract owner and repository name from a GitHub URL
fn extract_owner_repo(url: &str) -> Result<(String, String), Box<dyn std::error::Error>> {
    if url.contains("github.com") {
        let parts: Vec<&str> = url.trim_end_matches(".git").split('/').collect();
        if parts.len() >= 2 {
            let owner = parts[parts.len() - 2].to_string();
            let repo = parts[parts.len() - 1].to_string();
            return Ok((owner, repo));
        }
    }
    Err("Invalid GitHub URL".into())
}
