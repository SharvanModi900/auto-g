//! Analysis module
//! Exposes analysis related functionality

pub mod analyzer;
pub mod repository_analyzer;

pub use crate::analysis::analyzer::{find_missing_tests, find_missing_docs};
pub use crate::analysis::repository_analyzer::{analyze_repository, AnalysisResult};