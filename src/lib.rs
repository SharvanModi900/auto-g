//! ForgeSight — Codebase Time Machine
//! X-ray vision into how your Rust code evolved over time

pub mod analysis {
    pub mod time_machine;
}

pub mod config;

pub mod logging {
    pub mod audit;
    pub mod logger;
    pub mod safety;
}

pub mod gui;

// Re-export config for convenience
pub use config::Config;
