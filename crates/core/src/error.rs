use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("git error: {0}")]
    Git(#[from] git2::Error),
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0} is not a git repository")]
    NotARepo(PathBuf),
    #[error("bare repositories are not supported: {0}")]
    Bare(PathBuf),
    #[error("no git repositories found under {0}")]
    NoReposFound(PathBuf),
    #[error("{0} is not registered; run `trail add` first")]
    NotRegistered(PathBuf),
    #[error("HEAD is detached; check out a branch before saving a note")]
    DetachedHead,
    #[error("the note is empty")]
    EmptyNote,
    #[error("GitHub: {0}")]
    GitHub(String),
    #[error("GitHub is not connected; connect it in Settings")]
    NotConnected,
    #[error("that repository is no longer reachable on GitHub: {0}")]
    RemoteGone(String),
    #[error("keychain error: {0}")]
    Keychain(String),
    #[error("database schema version {0} is newer than this build understands; upgrade Trail")]
    SchemaTooNew(i64),
}

pub type Result<T> = std::result::Result<T, Error>;
