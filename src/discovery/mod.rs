//! Repository discovery module
//! Automatically finds public repositories on GitHub that lack proper tests or documentation

pub mod github_discovery;

pub use github_discovery::{
    discover_repos_with_missing_tests, discover_repos_with_stats, DiscoveryResult, GitHubRepo,
    GitHubSearchResult,
};
