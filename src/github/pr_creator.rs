use octocrab::Octocrab;
use std::env;

#[derive(Debug)]
pub struct PrCreationRequest {
    pub owner: String,
    pub repo: String,
    pub title: String,
    pub body: String,
    pub head: String,
    pub base: String,
    pub tests_code: String,
}

#[derive(Debug)]
pub struct PrCreationResult {
    pub pr_number: u64,
    pub pr_url: String,
    pub success: bool,
    pub message: String,
}

// ✅ FIX: Add `+ Send + Sync` to the error type
pub async fn create_pr_with_tests(
    request: PrCreationRequest,
) -> Result<PrCreationResult, Box<dyn std::error::Error + Send + Sync>> {
    println!(
        "Creating PR for {}/{} from {} to {}",
        request.owner, request.repo, request.head, request.base
    );

    let token = env::var("GITHUB_TOKEN")
        .map_err(|_| "GITHUB_TOKEN environment variable not set")?;

    let octocrab = Octocrab::builder().personal_token(token).build()?;

    let pr_body = if request.tests_code.is_empty() {
        request.body
    } else {
        format!("{}\n\n## Generated Tests\n``rust\n{}\n```", request.body, request.tests_code)
    };

    let pr_result = octocrab
        .pulls(&request.owner, &request.repo)
        .create(&request.title, &request.head, &request.base)
        .body(&pr_body)
        .send()
        .await;

    match pr_result {
        Ok(pr) => Ok(PrCreationResult {
            pr_number: pr.number,
            pr_url: pr
                .html_url
                .map(|url| url.to_string())
                .unwrap_or_else(|| "https://github.com".to_string()),
            success: true,
            message: format!("Successfully created PR #{}", pr.number),
        }),
        Err(e) => {
            let error_message = match &e {
                octocrab::Error::GitHub { source, .. } => format!(
                    "GitHub API error: {} - {}",
                    source.message,
                    source
                        .documentation_url
                        .as_deref()
                        .unwrap_or("No documentation URL")
                ),
                octocrab::Error::Uri { source, .. } => format!("Invalid URI: {}", source),
                _ => format!("Error creating PR: {}", e),
            };
            Err(error_message.into())
        }
    }
}

// ✅ FIX: Add + Send + Sync here too
pub async fn add_tests_to_pr(
    owner: &str,
    repo: &str,
    pr_number: u64,
    test_files: Vec<(String, String)>,
) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
    let token = env::var("GITHUB_TOKEN")
        .map_err(|_| "GITHUB_TOKEN environment variable not set")?;
    let octocrab = Octocrab::builder().personal_token(token).build()?;

    let mut comment = "## Generated Test Files\n\n".to_string();
    for (file_path, file_content) in test_files {
        comment.push_str(&format!("### {}\n``rust\n{}\n```\n\n", file_path, file_content));
    }

    octocrab
        .issues(owner, repo)
        .create_comment(pr_number, &comment)
        .await?;

    Ok(true)
}

// ✅ FIX: Add + Send + Sync
pub async fn update_pr_with_test_results(
    owner: &str,
    repo: &str,
    pr_number: u64,
    test_results: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let token = env::var("GITHUB_TOKEN")
        .map_err(|_| "GITHUB_TOKEN environment variable not set")?;
    let octocrab = Octocrab::builder().personal_token(token).build()?;

    let comment = format!("## Test Results\n```\n{}\n```", test_results);

    octocrab
        .issues(owner, repo)
        .create_comment(pr_number, &comment)
        .await?;

    Ok(())
}

// ✅ FIX: Add + Send + Sync
pub async fn get_default_branch(
    owner: &str,
    repo: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let token = env::var("GITHUB_TOKEN")
        .map_err(|_| "GITHUB_TOKEN environment variable not set")?;

    let octocrab = Octocrab::builder().personal_token(token).build()?;

    let repository = octocrab.repos(owner, repo).get().await.map_err(|e| match &e {
        octocrab::Error::GitHub { source, .. } => {
            if source.message.contains("Not Found") {
                format!(
                    "Repository '{}/{}' not found. Please verify the repository exists and you have access to it.",
                    owner, repo
                )
            } else {
                format!("Error accessing repository: {}", e)
            }
        }
        _ => format!("Error accessing repository: {}", e),
    })?;

    Ok(repository.default_branch.unwrap_or_else(|| "main".to_string()))
}

// ✅ FIX: Add + Send + Sync (already partially fixed, but make consistent)
pub async fn get_default_branch_with_fork_detection(
    owner: &str,
    repo: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    match get_default_branch(owner, repo).await {
        Ok(default_branch) => Ok(default_branch),
        Err(_) => {
            match std::env::var("GITHUB_TOKEN") {
                Ok(token) if !token.is_empty() => match get_user_info().await {
                    Ok(user_info) => match get_default_branch(&user_info.login, repo).await {
                        Ok(fork_default_branch) => Ok(fork_default_branch),
                        Err(_) => Err(Box::new(std::io::Error::new(
                            std::io::ErrorKind::NotFound,
                            format!("Repository not found: {}/{}", owner, repo),
                        ))),
                    },
                    Err(_) => Err(Box::new(std::io::Error::new(
                        std::io::ErrorKind::NotFound,
                        format!("Repository not found: {}/{}", owner, repo),
                    ))),
                },
                _ => Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("Repository not found: {}/{}", owner, repo),
                ))),
            }
        }
    }
}

// ✅ FIX: Add + Send + Sync
pub async fn get_user_info(
) -> Result<octocrab::models::Author, Box<dyn std::error::Error + Send + Sync>> {
    let token = env::var("GITHUB_TOKEN")
        .map_err(|_| "GITHUB_TOKEN environment variable not set")?;
    let octocrab = Octocrab::builder().personal_token(token).build()?;
    let user = octocrab.current().user().await?;
    Ok(user)
}

/// Check if a repository is a fork and get the correct owner
pub async fn get_repository_owner_info(
    owner: &str,
    repo: &str,
) -> Result<(String, bool), Box<dyn std::error::Error + Send + Sync>> {
    let token = env::var("GITHUB_TOKEN")
        .map_err(|_| "GITHUB_TOKEN environment variable not set")?;

    let octocrab = Octocrab::builder().personal_token(token).build()?;

    // Get repository information
    let repository = octocrab.repos(owner, repo).get().await.map_err(|e| match &e {
        octocrab::Error::GitHub { source, .. } => {
            if source.message.contains("Not Found") {
                format!(
                    "Repository '{}/{}' not found. Please verify the repository exists and you have access to it.",
                    owner, repo
                )
            } else {
                format!("Error accessing repository: {}", e)
            }
        }
        _ => format!("Error accessing repository: {}", e),
    })?;

    // Check if this is a fork
    if repository.fork.unwrap_or(false) {
        // If it's a fork, get the parent repository owner
        if let Some(parent) = repository.parent {
            if let Some(parent_owner) = parent.owner {
                Ok((parent_owner.login, true))
            } else {
                Ok((owner.to_string(), true))
            }
        } else {
            Ok((owner.to_string(), true))
        }
    } else {
        // Not a fork
        Ok((owner.to_string(), false))
    }
}

/// Create a properly formatted head reference for PR creation
pub async fn create_pr_head_reference(
    original_owner: &str,
    repo: &str,
    head_branch: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // Get current user info
    let user_info = get_user_info().await?;
    let current_user = user_info.login;
    
    // Check if the repository is a fork
    match get_repository_owner_info(original_owner, repo).await {
        Ok((actual_owner, is_fork)) => {
            if is_fork && actual_owner != current_user {
                // This is a fork owned by someone else, use the current user's fork
                Ok(format!("{}:{}", current_user, head_branch))
            } else {
                // This is either not a fork or it's our own fork
                Ok(head_branch.to_string())
            }
        }
        Err(_) => {
            // If we can't determine if it's a fork, default to using the current user
            Ok(format!("{}:{}", current_user, head_branch))
        }
    }
}
