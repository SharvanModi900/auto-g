//! GUI components module
//! Exposes all GUI components

pub mod action_buttons;
pub mod analysis_panel;
pub mod cloned_repos;
pub mod discovery_controls;
pub mod menu_bar;
pub mod repository_details;
pub mod repository_info;
pub mod repository_list;
pub mod repository_table;
pub mod settings_panel;
pub mod status_bar;

pub use action_buttons::ActionButtons;
pub use analysis_panel::AnalysisPanel;
pub use cloned_repos::ClonedReposPanel;
pub use discovery_controls::DiscoveryControls;
pub use menu_bar::MenuBar;
pub use repository_details::RepositoryDetails;
pub use repository_info::RepositoryInfo;
pub use repository_list::RepositoryList;
pub use repository_table::RepositoryTable;
pub use settings_panel::SettingsPanel;
pub use status_bar::StatusBar;
