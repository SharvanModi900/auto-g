//! Time Machine — Git history parser and timeline data builder
//! Walks commit history to build a structured timeline of how files evolved

use chrono::{DateTime, Utc};
use git2::{DiffOptions, Repository};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// A single file change within a commit
#[derive(Debug, Clone)]
pub struct FileChange {
    pub path: String,
    pub additions: u64,
    pub deletions: u64,
}

/// A snapshot of a single commit
#[derive(Debug, Clone)]
pub struct CommitSnapshot {
    pub hash: String,
    pub short_hash: String,
    pub message: String,
    pub author: String,
    pub timestamp: DateTime<Utc>,
    pub file_changes: Vec<FileChange>,
}

/// A single event in a file's timeline
#[derive(Debug, Clone)]
pub struct FileEvent {
    pub timestamp: DateTime<Utc>,
    pub commit_hash: String,
    pub additions: u64,
    pub deletions: u64,
    pub author: String,
}

/// Timeline data for a single file across all commits
#[derive(Debug, Clone)]
pub struct FileTimeline {
    pub path: String,
    pub events: Vec<FileEvent>,
    pub total_additions: u64,
    pub total_deletions: u64,
    pub total_churn: u64,
    pub commit_count: usize,
    pub contributors: Vec<String>,
    pub current_lines: u64,
}

impl FileTimeline {
    /// Get the churn heat (0.0 to 1.0) relative to a max churn value
    pub fn churn_heat(&self, max_churn: u64) -> f32 {
        if max_churn == 0 {
            return 0.0;
        }
        (self.total_churn as f32 / max_churn as f32).min(1.0)
    }

    /// Get the line count at a specific point in time
    pub fn lines_at_time(&self, up_to: &DateTime<Utc>) -> u64 {
        let mut lines: i64 = 0;
        for event in &self.events {
            if &event.timestamp > up_to {
                break;
            }
            lines += event.additions as i64;
            lines -= event.deletions as i64;
        }
        lines.max(0) as u64
    }

    /// Get churn (number of commits) up to a specific point in time
    pub fn churn_at_time(&self, up_to: &DateTime<Utc>) -> usize {
        self.events
            .iter()
            .filter(|e| &e.timestamp <= up_to)
            .count()
    }
}

/// The complete timeline data for a repository
#[derive(Debug, Clone)]
pub struct TimelineData {
    pub commits: Vec<CommitSnapshot>,
    pub files: Vec<FileTimeline>,
    pub date_range: Option<(DateTime<Utc>, DateTime<Utc>)>,
    pub total_commits: usize,
    pub total_files: usize,
    pub repo_name: String,
}

impl TimelineData {
    /// Get the maximum churn value across all files (for heat normalization)
    pub fn max_churn(&self) -> u64 {
        self.files.iter().map(|f| f.total_churn).max().unwrap_or(1)
    }

    /// Get files sorted by churn (highest first)
    pub fn files_by_churn(&self) -> Vec<&FileTimeline> {
        let mut files: Vec<&FileTimeline> = self.files.iter().collect();
        files.sort_by(|a, b| b.total_churn.cmp(&a.total_churn));
        files
    }

    /// Get files sorted by current line count (largest first)
    pub fn files_by_size(&self) -> Vec<&FileTimeline> {
        let mut files: Vec<&FileTimeline> = self.files.iter().collect();
        files.sort_by(|a, b| b.current_lines.cmp(&a.current_lines));
        files
    }
}

/// Errors that can occur during timeline parsing
#[derive(Debug)]
pub enum TimelineError {
    GitError(String),
    NotARepository,
    NoCommits,
}

impl std::fmt::Display for TimelineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TimelineError::GitError(msg) => write!(f, "Git error: {}", msg),
            TimelineError::NotARepository => write!(f, "Not a git repository"),
            TimelineError::NoCommits => write!(f, "Repository has no commits"),
        }
    }
}

impl std::error::Error for TimelineError {}

/// Parse a repository's git history into timeline data
pub fn parse_timeline(
    repo_path: &Path,
    max_commits: usize,
) -> Result<TimelineData, TimelineError> {
    let repo = Repository::open(repo_path)
        .map_err(|e| TimelineError::GitError(e.message().to_string()))?;

    let repo_name = repo_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    // Walk the commit history
    let mut revwalk = repo
        .revwalk()
        .map_err(|e| TimelineError::GitError(e.message().to_string()))?;

    revwalk
        .push_head()
        .map_err(|e| TimelineError::GitError(e.message().to_string()))?;

    revwalk.set_sorting(git2::Sort::TIME)
        .map_err(|e| TimelineError::GitError(e.message().to_string()))?;

    // Collect commits (up to max_commits)
    let mut commits_data: Vec<CommitSnapshot> = Vec::new();
    let mut file_events: BTreeMap<String, Vec<FileEvent>> = BTreeMap::new();

    let mut commit_count = 0;

    for oid_result in revwalk {
        let oid = match oid_result {
            Ok(oid) => oid,
            Err(_) => continue,
        };

        let commit = match repo.find_commit(oid) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let timestamp = DateTime::from_timestamp(commit.time().seconds(), 0)
            .unwrap_or_else(|| Utc::now());

        let author = commit
            .author()
            .name()
            .unwrap_or("unknown")
            .to_string();

        let message = commit
            .message()
            .unwrap_or("")
            .lines()
            .next()
            .unwrap_or("")
            .to_string();

        let hash = oid.to_string();
        let short_hash = hash[..hash.len().min(8)].to_string();

        // Get file changes from diff
        let file_changes = get_commit_file_changes(&repo, &commit);

        // Record file events
        for fc in &file_changes {
            let event = FileEvent {
                timestamp,
                commit_hash: hash.clone(),
                additions: fc.additions,
                deletions: fc.deletions,
                author: author.clone(),
            };
            file_events
                .entry(fc.path.clone())
                .or_default()
                .push(event);
        }

        commits_data.push(CommitSnapshot {
            hash,
            short_hash,
            message,
            author,
            timestamp,
            file_changes,
        });

        commit_count += 1;
        if max_commits > 0 && commit_count >= max_commits {
            break;
        }
    }

    if commits_data.is_empty() {
        return Err(TimelineError::NoCommits);
    }

    // Build file timelines (events are already in reverse chronological order)
    let mut file_timelines: Vec<FileTimeline> = Vec::new();

    for (path, mut events) in file_events {
        // Sort events chronologically (oldest first)
        events.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        let total_additions: u64 = events.iter().map(|e| e.additions).sum();
        let total_deletions: u64 = events.iter().map(|e| e.deletions).sum();
        let total_churn = events.len() as u64;

        let mut contributors: Vec<String> = events
            .iter()
            .map(|e| e.author.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        contributors.sort();

        let current_lines = total_additions.saturating_sub(total_deletions);

        file_timelines.push(FileTimeline {
            path,
            events,
            total_additions,
            total_deletions,
            total_churn,
            commit_count: total_churn as usize,
            contributors,
            current_lines,
        });
    }

    // Sort file timelines by churn (most changed first)
    file_timelines.sort_by(|a, b| b.total_churn.cmp(&a.total_churn));

    // Determine date range
    let oldest = commits_data.last().map(|c| c.timestamp);
    let newest = commits_data.first().map(|c| c.timestamp);
    let date_range = match (oldest, newest) {
        (Some(o), Some(n)) => Some((o, n)),
        _ => None,
    };

    let total_commits = commits_data.len();
    let total_files = file_timelines.len();

    Ok(TimelineData {
        commits: commits_data,
        files: file_timelines,
        date_range,
        total_commits,
        total_files,
        repo_name,
    })
}

/// Extract file-level additions/deletions from a commit
fn get_commit_file_changes(
    repo: &Repository,
    commit: &git2::Commit,
) -> Vec<FileChange> {
    let tree = match commit.tree() {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };

    let parent_tree = commit.parent(0).ok().and_then(|p| p.tree().ok());

    let mut diff_opts = DiffOptions::new();
    diff_opts.context_lines(0);

    let diff = match repo.diff_tree_to_tree(
        parent_tree.as_ref(),
        Some(&tree),
        Some(&mut diff_opts),
    ) {
        Ok(d) => d,
        Err(_) => return Vec::new(),
    };

    // Collect per-file stats
    let mut file_stats: HashMap<String, (u64, u64)> = HashMap::new();

    let _ = diff.print(git2::DiffFormat::Patch, |delta, _hunk, line| {
        if let Some(path) = delta.new_file().path() {
            let path_str = path.to_string_lossy().to_string();
            let entry = file_stats.entry(path_str).or_insert((0, 0));
            match line.origin() {
                '+' => entry.0 += 1,
                '-' => entry.1 += 1,
                _ => {}
            }
        }
        true
    });

    file_stats
        .into_iter()
        .map(|(path, (additions, deletions))| FileChange {
            path,
            additions,
            deletions,
        })
        .collect()
}

/// Validate that a path is a valid git repository
pub fn validate_repo_path(path: &Path) -> Result<String, String> {
    if !path.exists() {
        return Err("Path does not exist".to_string());
    }

    if !path.is_dir() {
        return Err("Path is not a directory".to_string());
    }

    let git_dir = path.join(".git");
    if !git_dir.exists() {
        return Err("Not a git repository (no .git directory)".to_string());
    }

    // Try to open the repo
    match Repository::open(path) {
        Ok(_) => {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "unknown".to_string());
            Ok(name)
        }
        Err(e) => Err(format!("Failed to open repository: {}", e.message())),
    }
}
