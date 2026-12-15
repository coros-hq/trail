use std::path::PathBuf;

use serde::Serialize;

// ---- Produced by reading git (no database involved) -----------------------

#[derive(Debug, Clone, Serialize)]
pub struct RepoSnapshot {
    pub name: String,
    pub default_branch: Option<String>,
    /// `None` when HEAD is detached.
    pub current_branch: Option<String>,
    /// Uncommitted files (modified, staged, untracked). `None` for bare repos.
    pub dirty_files: Option<u32>,
    pub branches: Vec<BranchSnapshot>,
    pub stashes: Vec<StashSnapshot>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BranchSnapshot {
    pub name: String,
    pub tip_sha: String,
    /// What the branch was created from. `None` = unknown (never guessed).
    pub created_from: Option<String>,
    pub created_at: Option<i64>,
    pub last_commit_at: i64,
    pub last_commit_sha: String,
    pub last_commit_msg: String,
    pub upstream: Option<String>,
    /// The ref ahead/behind was computed against (upstream, else default branch).
    pub base_ref: Option<String>,
    pub ahead: Option<u32>,
    pub behind: Option<u32>,
    /// `None` for the default branch itself or when there is no default branch.
    pub merged: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StashSnapshot {
    pub index: u32,
    pub message: String,
    pub branch_hint: Option<String>,
    pub created_at: i64,
}

// ---- Read back from the database ------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct RepoRow {
    pub id: i64,
    pub path: PathBuf,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Note {
    pub branch: String,
    pub body: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BranchView {
    pub name: String,
    pub is_current: bool,
    pub created_from: Option<String>,
    pub created_at: Option<i64>,
    pub last_commit_at: i64,
    pub last_commit_msg: String,
    pub upstream: Option<String>,
    pub base_ref: Option<String>,
    pub ahead: Option<u32>,
    pub behind: Option<u32>,
    pub merged: Option<bool>,
    /// Latest "next step" note for this branch.
    pub note: Option<Note>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Project {
    pub id: i64,
    pub path: PathBuf,
    pub name: String,
    pub default_branch: Option<String>,
    pub current_branch: Option<String>,
    pub dirty_files: Option<u32>,
    pub last_scanned_at: Option<i64>,
    pub missing: bool,
    /// Tracked through the GitHub API instead of a folder on disk.
    pub remote: bool,
    /// Newest of: last commit on any branch, latest note.
    pub last_activity: Option<i64>,
    pub branches: Vec<BranchView>,
    pub stashes: Vec<StashSnapshot>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ActivityEvent {
    pub branch: Option<String>,
    /// `branch_created`, `branch_deleted` or `note`.
    pub kind: String,
    pub detail: Option<String>,
    pub at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommitInfo {
    pub sha: String,
    pub short_sha: String,
    pub summary: String,
    pub author: String,
    pub at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommitHistory {
    /// Newest first.
    pub commits: Vec<CommitInfo>,
    /// True when the branch has more commits than were returned.
    pub truncated: bool,
}

// ---- Service results -------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize)]
pub struct ScanSummary {
    pub branches: usize,
    pub new_branches: usize,
    pub deleted_branches: usize,
    pub stashes: usize,
    pub dirty_files: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanOutcome {
    pub repo: RepoRow,
    pub result: std::result::Result<ScanSummary, String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct AddReport {
    pub added: Vec<RepoRow>,
    pub existing: Vec<RepoRow>,
}

// ---- GitHub connection (optional) -------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct GithubStatus {
    /// A GitHub OAuth client id is built in or set, so connecting is possible.
    pub configured: bool,
    pub connected: bool,
    pub login: Option<String>,
    /// Why the saved sign-in could not be used, when it could not.
    pub problem: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ConnectPoll {
    Pending,
    SlowDown,
    Denied,
    Expired,
    Connected { login: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct CommitDetail {
    pub message: String,
    pub parent: Option<String>,
    pub files: Vec<CommitFile>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommitFile {
    pub path: String,
    pub previous_path: Option<String>,
    pub status: String,
    pub additions: usize,
    pub deletions: usize,
    pub patch: Option<String>,
}
