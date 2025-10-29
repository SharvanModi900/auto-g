# AutoPR - Autonomous Code Improvement & Test Generation System

AutoPR is an autonomous software system that continuously analyzes code repositories, identifies missing tests, generates validated improvements, and submits verified Pull Requests (PRs) without human intervention.

## Features

- **Repository Analysis**: Detects missing tests in code repositories
- **Basic Test Generation**: Generates simple test cases
- **Local Verification**: Runs cargo test for validation
- **GitHub Integration**: Connects to GitHub for repository operations
- **Configuration Management**: Uses TOML configuration files
- **CLI Interface**: Command-line interface for execution
- **Repository Discovery**: Automatically discovers public repositories that lack tests
- **GUI Interface**: Graphical user interface for interactive repository analysis
- **Commit Information**: Extracts and displays repository commit information

## Installation

```bash
# Clone the repository
git clone <repository-url>
cd autoPR

# Build the project
cargo build
```

## Usage

### Command Line Interface

```bash
# Run immediately on a specific repository
cargo run -- --repository https://github.com/example/repo --now

# Run with custom configuration
cargo run -- --config my_config.toml

# Run in dry-run mode (no actual PRs created)
cargo run -- --dry-run --now
```

### Graphical User Interface

```bash
# Launch the GUI application
cargo run --bin autoPR-gui
```

### Docker

```bash
# Build the Docker image
docker build -t autopR .

# Run the CLI version
docker run --rm -v $(pwd)/config.toml:/app/config.toml autopR

# Run with custom configuration
docker run --rm -v $(pwd)/config.toml:/app/config.toml autopR --config /app/config.toml

# Run in dry-run mode
docker run --rm -v $(pwd)/config.toml:/app/config.toml autopR --dry-run --now
```

## Configuration

Create a `config.toml` file:

```toml
# GitHub personal access token
github_token = "your_github_token_here"

# Repository URL to analyze (leave empty for automatic discovery)
repository_url = ""

# Schedule in cron format (default: daily at 2 AM)
schedule = "0 2 * * *"

# Rate limiting
max_prs_per_day = 2
max_prs_per_week = 10

# Verification settings
run_tests = true
check_formatting = true
run_clippy = true

# Generation settings
generate_missing_tests = true
generate_missing_docs = true
```

## GUI Features

The AutoPR GUI provides an interactive interface for repository analysis with the following implemented features:

### Repository Discovery
- Configure discovery parameters (min/max stars, limit, date range)
- Discover public repositories automatically based on criteria
- View repository statistics and discovery timestamp

### Repository Analysis
- Analyze individual repositories for missing tests
- View analysis results with repository name identification
- Manual repository analysis by URL

### Commit Information
- View base commit, head commit, and commit hash for repositories
- Clone repositories automatically for analysis

### Visual Features
- Splash screen during application startup
- Loading indicators during operations
- Clear status messages and progress feedback
- Scrollable analysis results window

## How It Works

### Command Line Mode
1. **Repo Analyzer**: Scans repositories for missing tests
2. **Code/Test Generator**: Creates new test files
3. **Verifier Engine**: Runs cargo test for validation
4. **GitHub Connector**: Repository operations

### GUI Mode
1. **Repository Discovery**: Search for public repositories based on criteria
2. **Interactive Analysis**: Select repositories for detailed analysis
3. **Real-time Feedback**: View analysis results and commit information
4. **Manual Control**: Analyze specific repositories by URL

## Safety & Ethics

- **Non-destructive**: Only adds code, never deletes
- **Verified Changes**: Operations only proceed if tests pass locally
- **Rate Limited**: Configurable limits on operations
- **Transparent**: Operations are clearly labeled

## Technical Architecture

### Modules
- **analysis**: Code analysis for detecting missing tests
- **discovery**: GitHub repository discovery using search APIs
- **generation**: Test generation (basic implementation)
- **github**: GitHub API integration
- **gui**: Graphical user interface using egui
- **repository**: Repository management (cloning, branching, etc.)
- **verification**: Code verification (test running)
- **config**: Configuration management
- **cli**: Command-line interface

### Dependencies
- **git2**: Git repository operations
- **reqwest**: HTTP client for GitHub API
- **serde**: Serialization/deserialization
- **tokio**: Asynchronous runtime
- **egui/eframe**: GUI framework
- **cron**: Cron expression parsing
- **clap**: Command-line argument parsing

## Contributing

1. Fork the repository
2. Create a feature branch
3. Commit your changes
4. Push to the branch
5. Create a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.