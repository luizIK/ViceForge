//! Shared progress text updated by background tasks for the launcher UI.

/// What an active background task is doing, for the window.
pub type Progress = std::sync::Arc<std::sync::Mutex<String>>;
