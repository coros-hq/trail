//! Trail core: git scanning + SQLite storage. No UI code lives here.
//!
//! Layering: `git` reads repositories (read-only) into plain snapshots,
//! `db` persists them, `service` is the API the CLI and Tauri call.

pub mod db;
pub mod discover;
pub mod error;
pub mod git;
pub mod github;
pub mod model;
pub mod service;

pub use db::Db;
pub use error::{Error, Result};

/// Current unix time in seconds.
pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
