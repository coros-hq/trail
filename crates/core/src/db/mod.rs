//! SQLite storage. One database file shared by the CLI and the desktop app.

mod migrations;
mod store;

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::Connection;

use crate::Result;

pub struct Db {
    pub(crate) conn: Connection,
}

impl Db {
    /// Open (creating and migrating if needed) the database at `path`.
    pub fn open(path: &Path) -> Result<Db> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut conn = Connection::open(path)?;
        // WAL + busy timeout so the CLI and the desktop app can share the file.
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")?;
        migrations::migrate(&mut conn)?;
        Ok(Db { conn })
    }

    /// Open the shared database at [`Db::default_path`].
    pub fn open_default() -> Result<Db> {
        Db::open(&Db::default_path())
    }

    /// `$TRAIL_DB` if set, else `<OS app data>/trail/trail.db`.
    pub fn default_path() -> PathBuf {
        if let Some(p) = std::env::var_os("TRAIL_DB") {
            return PathBuf::from(p);
        }
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("trail")
            .join("trail.db")
    }
}
