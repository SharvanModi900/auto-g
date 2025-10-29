//! Command-line interface for AutoPR
//! Uses clap to parse command-line arguments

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
}

/// Parse command-line arguments
pub fn parse_args() -> Args {
    Args::parse()
}