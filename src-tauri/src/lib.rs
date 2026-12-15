//! Thin Tauri shell: every command opens the shared database, calls trail-core,
//! and turns the result into something the frontend can use. No logic lives here.

use std::path::PathBuf;

use serde::Serialize;
use trail_core::github::{DeviceCode, RemoteRepo};
use trail_core::model::{ActivityEvent, CommitDetail, CommitHistory, ConnectPoll, GithubStatus, Project};
use trail_core::{Db, service};

type CmdResult<T> = Result<T, String>;

/// Run blocking core work off the UI thread. Each call gets its own connection;
/// SQLite (WAL) lets the CLI and the app share the file.
async fn blocking<T, F>(f: F) -> CmdResult<T>
where
    T: Send + 'static,
    F: FnOnce(&mut Db) -> trail_core::Result<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || {
        let mut db = Db::open_default()?;
        f(&mut db)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

/// Same, for work that needs no database (the GitHub sign-in).
async fn off_thread<T, F>(f: F) -> CmdResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> trail_core::Result<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct ScanFailure {
    name: String,
    error: String,
}

#[derive(Serialize)]
struct ScanReport {
    scanned: usize,
    failed: Vec<ScanFailure>,
}

fn report(outcomes: Vec<trail_core::model::ScanOutcome>) -> ScanReport {
    let mut r = ScanReport { scanned: 0, failed: vec![] };
    for o in outcomes {
        match o.result {
            Ok(_) => r.scanned += 1,
            Err(error) => r.failed.push(ScanFailure { name: o.repo.name, error }),
        }
    }
    r
}

#[derive(Serialize)]
struct AddResult {
    added: usize,
    existing: usize,
}

#[tauri::command]
async fn list_projects() -> CmdResult<Vec<Project>> {
    blocking(|db| service::status(db)).await
}

/// Register a repo or folder of repos, then scan so it shows up filled in.
#[tauri::command]
async fn add_repository(path: String) -> CmdResult<AddResult> {
    blocking(move |db| {
        let path = PathBuf::from(path);
        let report = service::add(db, &path)?;
        service::scan(db, None)?; // cheap, and keeps everything fresh after an add
        Ok(AddResult { added: report.added.len(), existing: report.existing.len() })
    })
    .await
}

#[tauri::command]
async fn scan_all() -> CmdResult<ScanReport> {
    blocking(|db| service::scan(db, None).map(report)).await
}

#[tauri::command]
async fn scan_project(repo_id: i64) -> CmdResult<ScanReport> {
    blocking(move |db| service::scan_one(db, repo_id).map(|o| report(vec![o]))).await
}

/// Commit history is read live from git and capped; the UI says when it was cut.
#[tauri::command]
async fn branch_commits(repo_id: i64, branch: String) -> CmdResult<CommitHistory> {
    blocking(move |db| service::branch_commits(db, repo_id, &branch, 300)).await
}

#[tauri::command]
async fn project_activity(repo_id: i64) -> CmdResult<Vec<ActivityEvent>> {
    blocking(move |db| service::activity(db, repo_id, 100)).await
}

#[tauri::command]
async fn remove_project(repo_id: i64) -> CmdResult<bool> {
    blocking(move |db| service::remove(db, repo_id)).await
}

#[tauri::command]
async fn github_status() -> CmdResult<GithubStatus> {
    off_thread(service::github_status).await
}

#[tauri::command]
async fn github_connect_start() -> CmdResult<DeviceCode> {
    off_thread(service::github_connect_start).await
}

#[tauri::command]
async fn github_connect_poll(device_code: String) -> CmdResult<ConnectPoll> {
    off_thread(move || service::github_connect_poll(&device_code)).await
}

#[tauri::command]
async fn github_disconnect() -> CmdResult<()> {
    off_thread(service::github_disconnect).await
}

#[tauri::command]
async fn github_repos() -> CmdResult<Vec<RemoteRepo>> {
    blocking(|db| service::github_repos(db)).await
}

#[tauri::command]
async fn github_track(full_name: String) -> CmdResult<ScanReport> {
    blocking(move |db| service::github_track(db, &full_name).map(|o| report(vec![o]))).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            list_projects,
            add_repository,
            scan_all,
            scan_project,
            project_activity,
            branch_commits,
            commit_detail,
            remove_project,
            github_status,
            github_connect_start,
            github_connect_poll,
            github_disconnect,
            github_repos,
            github_track,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
async fn commit_detail(repo_id: i64, sha: String) -> CmdResult<CommitDetail> {
    blocking(move |db| service::commit_detail(db, repo_id, &sha)).await
}
