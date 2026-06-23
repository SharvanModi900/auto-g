//! GitHub PR Classifier
//! Classifies PRs as feature or bugfix based on title and description

use octocrab::params::State;
use octocrab::Octocrab;
use serde::{Deserialize, Serialize};

/// Represents a GitHub Pull Request
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PullRequest {
    pub id: u64,
    pub number: u64,
    pub title: String,
    pub body: Option<String>,
    pub state: String,
    pub html_url: String,
    pub created_at: String,
    pub updated_at: String,
    pub merged_at: Option<String>,
    pub labels: Vec<String>,
}

/// PR Classification Result
#[derive(Debug, Clone)]
pub enum PrType {
    Feature,
    BugFix,
    Documentation,
    Refactor,
    Other,
}

impl std::fmt::Display for PrType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PrType::Feature => write!(f, "Feature"),
            PrType::BugFix => write!(f, "Bug Fix"),
            PrType::Documentation => write!(f, "Documentation"),
            PrType::Refactor => write!(f, "Refactor"),
            PrType::Other => write!(f, "Other"),
        }
    }
}

/// Classified PR with its type
#[derive(Debug, Clone)]
pub struct ClassifiedPr {
    pub pr: PullRequest,
    pub classification: PrType,
    pub confidence: f32,
}

/// Get PRs for a repository
pub async fn get_repository_prs(
    owner: &str,
    repo: &str,
    limit: u32,
) -> Result<Vec<PullRequest>, Box<dyn std::error::Error>> {
    let token = std::env::var("GITHUB_TOKEN").unwrap_or_default();
    let octocrab = if token.is_empty() {
        Octocrab::builder().build()?
    } else {
        Octocrab::builder().personal_token(token).build()?
    };

    let page = octocrab
        .pulls(owner, repo)
        .list()
        .state(octocrab::params::State::All)
        .per_page(limit as u8)
        .send()
        .await?;

    let mut prs = Vec::new();

    for pr in page {
        // Convert DateTime fields to strings safely
        let created_at = format!("{:?}", pr.created_at);
        let updated_at = match pr.updated_at {
            Some(dt) => format!("{:?}", dt),
            None => created_at.clone(),
        };
        let merged_at = pr.merged_at.map(|dt| format!("{:?}", dt));

        prs.push(PullRequest {
            id: pr.id.0,
            number: pr.number,
            title: pr.title.unwrap_or_default(),
            body: pr.body,
            state: format!("{:?}", pr.state),
            html_url: pr.html_url.map(|url| url.to_string()).unwrap_or_default(),
            created_at,
            updated_at,
            merged_at,
            labels: pr
                .labels
                .unwrap_or_default()
                .into_iter()
                .map(|l| l.name)
                .collect(),
        });
    }

    Ok(prs)
}

/// Classify a PR based on its title and description
pub fn classify_pr(pr: &PullRequest) -> (PrType, f32) {
    let title = pr.title.to_lowercase();
    let body = pr
        .body
        .as_ref()
        .map(|b| b.to_lowercase())
        .unwrap_or_default();
    let labels = pr
        .labels
        .iter()
        .map(|l| l.to_lowercase())
        .collect::<Vec<_>>()
        .join(" ");

    let content = format!("{} {} {}", title, body, labels);

    // Feature keywords
    let feature_keywords = ["feature", "add", "implement", "new", "create", "introduce"];

    // Bug fix keywords
    let bug_keywords = ["fix", "bug", "issue", "resolve", "correct", "patch"];

    // Documentation keywords
    let doc_keywords = ["docs", "documentation", "readme", "guide"];

    // Refactor keywords
    let refactor_keywords = ["refactor", "restructure", "cleanup", "optimize", "improve"];

    let mut feature_score: f32 = 0.0;
    let mut bug_score: f32 = 0.0;
    let mut doc_score: f32 = 0.0;
    let mut refactor_score: f32 = 0.0;

    // Check title for keywords (weighted more heavily)
    for keyword in &feature_keywords {
        if title.contains(keyword) {
            feature_score += 2.0;
        }
    }

    for keyword in &bug_keywords {
        if title.contains(keyword) {
            bug_score += 2.0;
        }
    }

    for keyword in &doc_keywords {
        if title.contains(keyword) {
            doc_score += 2.0;
        }
    }

    for keyword in &refactor_keywords {
        if title.contains(keyword) {
            refactor_score += 2.0;
        }
    }

    // Check body and labels for keywords (weighted less)
    for keyword in &feature_keywords {
        if content.contains(keyword) {
            feature_score += 1.0;
        }
    }

    for keyword in &bug_keywords {
        if content.contains(keyword) {
            bug_score += 1.0;
        }
    }

    for keyword in &doc_keywords {
        if content.contains(keyword) {
            doc_score += 1.0;
        }
    }

    for keyword in &refactor_keywords {
        if content.contains(keyword) {
            refactor_score += 1.0;
        }
    }

    // Determine the classification based on scores
    let max_score = feature_score
        .max(bug_score)
        .max(doc_score)
        .max(refactor_score);

    if max_score == 0.0 {
        return (PrType::Other, 0.0);
    }

    let classification = if feature_score == max_score {
        PrType::Feature
    } else if bug_score == max_score {
        PrType::BugFix
    } else if doc_score == max_score {
        PrType::Documentation
    } else if refactor_score == max_score {
        PrType::Refactor
    } else {
        PrType::Other
    };

    // Calculate confidence (0.0 to 1.0)
    let total_score = feature_score + bug_score + doc_score + refactor_score;
    let confidence = if total_score > 0.0 {
        max_score / total_score
    } else {
        0.0
    };

    (classification, confidence)
}

/// Classify multiple PRs
pub fn classify_prs(prs: Vec<PullRequest>) -> Vec<ClassifiedPr> {
    prs.into_iter()
        .map(|pr| {
            let (classification, confidence) = classify_pr(&pr);
            ClassifiedPr {
                pr,
                classification,
                confidence,
            }
        })
        .collect()
}
