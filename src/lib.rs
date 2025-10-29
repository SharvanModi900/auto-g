//! AutoPR library
//! Provides the core functionality for autonomous code improvement and test generation

pub mod analysis {
    pub mod analyzer;
}

pub mod generation {
    pub mod generator;
}

pub mod github {
    pub mod pr;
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

pub mod config;
pub mod discovery;
pub mod gui;

// Re-export the main components for easier access
pub use config::Config;
pub use config::load_config;
pub use config::save_config;