//! AutoPR library
//! Provides the core functionality for autonomous code improvement and test generation

pub mod analysis {
    pub mod analyzer;
    pub mod repository_analyzer;
}

pub mod generation {
    pub mod advanced_generator;
    pub mod example;
    pub mod generator;
    pub mod templates;
}

pub mod github {
    pub mod pr;
    pub mod pr_classifier;
    pub mod pr_test_generator;
    pub mod pr_creator;
    pub mod forker;
}

pub mod repository {
    pub mod repo;
}

pub mod scheduling {
    pub mod scheduler;
}

pub mod verification {
    pub mod verifier;
}

pub mod logging {
    pub mod audit;
    pub mod logger;
    pub mod safety;
}

pub mod config;
pub mod discovery;
pub mod gui;

// Re-export the main components for easier access
pub use config::load_config;
pub use config::save_config;
pub use config::CloneConfig;
pub use config::Config;
