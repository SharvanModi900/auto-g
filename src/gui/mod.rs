//! GUI module for AutoPR
//! Provides a graphical interface for the AutoPR application

pub mod app;
pub mod splash;
#[cfg(test)]
pub mod app_state_test;

pub use app::AutoPRApp;