//! The API the CLI and Tauri call. Each function is one user-level action.

use std::path::Path;

use crate::model::*;
use crate::{Db, Error, Result, discover, git, github, now};

/// Register the repo at `path`, or every repo found under it.
pub fn add(db: &mut Db, path: &Path) -> Result<AddReport> {
    let path = std::fs::canonicalize(path)?;
    let roots = discover::find_repos(&path)?;
    let mut report = AddReport::default();
    for root in roots {
        if git::open_root(&root).is_err() {
            continue; // has a .git entry but isn't a usable repo
        }
        let name = root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| root.to_string_lossy().into_owned());
        let (row, created) = db.add_repo(&root, &name, now())?;
        if created {
            report.added.push(row);
        } else {
            report.existing.push(row);
        }
    }
    if report.added.is_empty() && report.existing.is_empty() {
        return Err(Error::NoReposFound(path));
    }
    Ok(report)
}

/// Scan one registered repo (any path inside it), or all of them.
/// A failure on one repo is reported in its outcome and doesn't stop the rest.
pub fn scan(db: &mut Db, only: Option<&Path>) -> Result<Vec<ScanOutcome>> {
    let repos = match only {
        Some(p) => {
            let (root, _) = git::locate(p)?;
            vec![db.repo_by_path(&root)?.ok_or(Error::NotRegistered(root))?]
        }
        None => db.list_repos()?,
    };
    let mut out = Vec::new();
    for repo in repos {
        out.push(scan_row(db, repo)?);
    }
    Ok(out)
}

/// Scan one registered repo, local or on GitHub. Errors from the scan itself go in the outcome.
fn scan_row(db: &mut Db, repo: RepoRow) -> Result<ScanOutcome> {
    let remote = github::is_remote(&repo.path);
    let snap = if remote { scan_remote(&repo) } else { git::scan_repo(&repo.path) };
    let result = match snap {
        Ok(snap) => db.apply_snapshot(repo.id, &snap, now()).map_err(|e| e.to_string()),
        Err(e) => {
            // A remote repo is only "missing" when GitHub says so; being offline or signed
            // out must not flag it.
            if !remote || matches!(e, Error::RemoteGone(_)) {
                db.mark_missing(repo.id, now())?;
            }
            Err(e.to_string())
        }
    };
    Ok(ScanOutcome { repo, result })
}

fn scan_remote(repo: &RepoRow) -> Result<RepoSnapshot> {
    let name = github::full_name(&repo.path).ok_or_else(|| Error::GitHub("bad remote path".into()))?;
    github::client()?.snapshot(name)
}

/// Every project, most recently touched first. Reads only the database.
pub fn status(db: &Db) -> Result<Vec<Project>> {
    db.projects()
}

/// Save the "next step" for the branch checked out in `cwd`'s repository.
pub fn add_note(db: &mut Db, cwd: &Path, text: &str) -> Result<(RepoRow, Note)> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Error::EmptyNote);
    }
    let (root, branch) = git::locate(cwd)?;
    let branch = branch.ok_or(Error::DetachedHead)?;
    let repo = db.repo_by_path(&root)?.ok_or(Error::NotRegistered(root))?;
    let note = db.add_note(repo.id, &branch, text, now())?;
    Ok((repo, note))
}

/// Scan a single registered repo by id.
pub fn scan_one(db: &mut Db, repo_id: i64) -> Result<ScanOutcome> {
    let repo = db
        .repo_by_id(repo_id)?
        .ok_or_else(|| Error::NotRegistered(format!("#{repo_id}").into()))?;
    if github::is_remote(&repo.path) {
        return scan_row(db, repo);
    }
    let mut out = scan(db, Some(&repo.path)).or_else(|e| match e {
        // The folder is gone, so `locate` cannot find it: report it like a failed scan.
        Error::NotARepo(_) | Error::Io(_) => {
            db.mark_missing(repo.id, now())?;
            Ok(vec![ScanOutcome { repo: repo.clone(), result: Err(e.to_string()) }])
        }
        e => Err(e),
    })?;
    Ok(out.remove(0))
}

/// Newest activity for a project (branches created or deleted, notes saved).
pub fn activity(db: &Db, repo_id: i64, limit: u32) -> Result<Vec<ActivityEvent>> {
    db.events(repo_id, limit)
}

/// Stop tracking a project. Only Trail's own data is deleted, never the repository.
pub fn remove(db: &mut Db, repo_id: i64) -> Result<bool> {
    db.remove_repo(repo_id)
}

/// Commit history of one branch of a registered repo, read live (git or GitHub), not stored.
pub fn branch_commits(db: &Db, repo_id: i64, branch: &str, limit: usize) -> Result<CommitHistory> {
    let repo = db
        .repo_by_id(repo_id)?
        .ok_or_else(|| Error::NotRegistered(format!("#{repo_id}").into()))?;
    match github::full_name(&repo.path) {
        Some(name) => github::client()?.commits(name, branch, limit),
        None => git::branch_commits(&repo.path, branch, limit),
    }
}

// ---- Optional GitHub connection ------------------------------------------------

pub fn github_status() -> Result<GithubStatus> {
    let configured = github::client_id().is_some();
    let Some(token) = github::load_token()? else {
        return Ok(GithubStatus { configured, connected: false, login: None, problem: None });
    };
    Ok(match github::Client::new(token).viewer() {
        Ok(login) => GithubStatus { configured, connected: true, login: Some(login), problem: None },
        Err(e) => GithubStatus { configured, connected: true, login: None, problem: Some(e.to_string()) },
    })
}

/// Step 1 of signing in: GitHub gives a short code the user enters in the browser.
pub fn github_connect_start() -> Result<github::DeviceCode> {
    let id = github::client_id().ok_or_else(|| Error::GitHub("no GitHub client id is set for this build".into()))?;
    github::device_start(&id)
}

/// Step 2, called every few seconds until the user approves. Saves the token to the keychain.
pub fn github_connect_poll(device_code: &str) -> Result<ConnectPoll> {
    let id = github::client_id().ok_or_else(|| Error::GitHub("no GitHub client id is set for this build".into()))?;
    Ok(match github::device_poll(&id, device_code)? {
        github::Poll::Pending => ConnectPoll::Pending,
        github::Poll::SlowDown => ConnectPoll::SlowDown,
        github::Poll::Denied => ConnectPoll::Denied,
        github::Poll::Expired => ConnectPoll::Expired,
        github::Poll::Done(token) => {
            let login = github::Client::new(token.clone()).viewer()?;
            github::save_token(&token)?;
            ConnectPoll::Connected { login }
        }
    })
}

/// Forget the token. Tracked GitHub projects stay listed and scan again after reconnecting.
pub fn github_disconnect() -> Result<()> {
    github::clear_token()
}

/// The user's GitHub repositories, each marked if Trail already tracks it.
pub fn github_repos(db: &Db) -> Result<Vec<github::RemoteRepo>> {
    let mut repos = github::client()?.list_repos()?;
    for r in &mut repos {
        r.tracked = db.repo_by_path(&github::path_for(&r.full_name))?.is_some();
    }
    Ok(repos)
}

/// Start tracking one GitHub repository, then read it once so it shows up filled in.
pub fn github_track(db: &mut Db, full_name: &str) -> Result<ScanOutcome> {
    if !github::valid_full_name(full_name) {
        return Err(Error::GitHub(format!("{full_name} is not an owner/name repository")));
    }
    let (row, _) = db.add_repo(&github::path_for(full_name), full_name, now())?;
    scan_row(db, row)
}

pub fn commit_detail(db: &Db, repo_id: i64, sha: &str) -> Result<CommitDetail> {
    // Accept an object ID, never a revision expression or arbitrary URL path.
    git2::Oid::from_str(sha)?;
    let repo = db.repo_by_id(repo_id)?.ok_or_else(|| Error::NotRegistered(format!("#{repo_id}").into()))?;
    match github::full_name(&repo.path) {
        Some(name) => github::client()?.commit_detail(name, sha),
        None => git::commit_detail(&repo.path, sha),
    }
}
