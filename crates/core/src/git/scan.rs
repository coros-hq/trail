use std::path::Path;

use git2::{BranchType, Oid, Repository, StatusOptions};

use super::{creation::creation_info, head_branch, open_root};
use crate::Result;
use crate::model::{BranchSnapshot, RepoSnapshot, StashSnapshot};

/// Read everything Trail tracks about the repository at `path` (its root).
/// Uses read-only git2 calls only.
pub fn scan_repo(path: &Path) -> Result<RepoSnapshot> {
    let mut repo = open_root(path)?;

    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned());

    let default_branch = default_branch(&repo);
    let default_oid = default_branch
        .as_deref()
        .and_then(|d| default_tip(&repo, d));

    let mut branches = Vec::new();
    for item in repo.branches(Some(BranchType::Local))? {
        let (branch, _) = item?;
        let Some(bname) = branch.name()?.map(String::from) else {
            continue; // non-UTF-8 branch name
        };
        let Some(tip) = branch.get().target() else {
            continue;
        };
        let commit = repo.find_commit(tip)?;

        let (upstream, upstream_oid) = match branch.upstream() {
            Ok(u) => (u.name()?.map(String::from), u.get().target()),
            Err(_) => (None, None),
        };

        // Compare against the upstream if there is one, else the default branch.
        let base: Option<(String, Oid)> = match (&upstream, upstream_oid) {
            (Some(n), Some(o)) => Some((n.clone(), o)),
            _ if default_branch.as_deref() != Some(bname.as_str()) => {
                default_branch.clone().zip(default_oid)
            }
            _ => None,
        };
        let (ahead, behind) = match &base {
            Some((_, o)) => repo
                .graph_ahead_behind(tip, *o)
                .map(|(a, b)| (Some(a as u32), Some(b as u32)))
                .unwrap_or((None, None)),
            None => (None, None),
        };

        let merged = if default_branch.as_deref() == Some(bname.as_str()) {
            None
        } else {
            default_oid.map(|d| d == tip || repo.graph_descendant_of(d, tip).unwrap_or(false))
        };

        let (created_from, created_at) = creation_info(&repo, &bname);

        branches.push(BranchSnapshot {
            tip_sha: tip.to_string(),
            created_from,
            created_at,
            last_commit_at: commit.time().seconds(),
            last_commit_sha: tip.to_string(),
            last_commit_msg: commit.summary().ok().flatten().unwrap_or("").to_string(),
            upstream,
            base_ref: base.map(|(n, _)| n),
            ahead,
            behind,
            merged,
            name: bname,
        });
    }

    let current_branch = head_branch(&repo);
    let dirty_files = dirty_count(&repo)?;
    let stashes = read_stashes(&mut repo)?;

    Ok(RepoSnapshot {
        name,
        default_branch,
        current_branch,
        dirty_files,
        branches,
        stashes,
    })
}

/// `origin/HEAD` if set, else a local `main` or `master`. `None` if neither.
fn default_branch(repo: &Repository) -> Option<String> {
    if let Ok(r) = repo.find_reference("refs/remotes/origin/HEAD") {
        if let Some(name) = r
            .symbolic_target()
            .ok()
            .flatten()
            .and_then(|t| t.strip_prefix("refs/remotes/origin/"))
        {
            return Some(name.to_string());
        }
    }
    ["main", "master"]
        .into_iter()
        .find(|c| repo.find_branch(c, BranchType::Local).is_ok())
        .map(String::from)
}

fn default_tip(repo: &Repository, name: &str) -> Option<Oid> {
    repo.find_reference(&format!("refs/heads/{name}"))
        .or_else(|_| repo.find_reference(&format!("refs/remotes/origin/{name}")))
        .ok()?
        .target()
}

/// Modified, staged and untracked files. Never writes the index.
fn dirty_count(repo: &Repository) -> Result<Option<u32>> {
    if repo.is_bare() {
        return Ok(None);
    }
    let mut opts = StatusOptions::new();
    opts.include_untracked(true)
        .recurse_untracked_dirs(false)
        .include_ignored(false)
        .update_index(false);
    Ok(Some(repo.statuses(Some(&mut opts))?.len() as u32))
}

fn read_stashes(repo: &mut Repository) -> Result<Vec<StashSnapshot>> {
    let mut raw: Vec<(usize, String, Oid)> = Vec::new();
    repo.stash_foreach(|i, msg, oid| {
        raw.push((i, msg.to_string(), *oid));
        true
    })?;
    raw.into_iter()
        .map(|(i, message, oid)| {
            let created_at = repo.find_commit(oid)?.time().seconds();
            Ok(StashSnapshot {
                index: i as u32,
                branch_hint: stash_branch_hint(&message),
                message,
                created_at,
            })
        })
        .collect()
}

/// "WIP on feature: abc subject" / "On feature: text" -> "feature".
fn stash_branch_hint(msg: &str) -> Option<String> {
    let rest = msg.strip_prefix("WIP on ").or_else(|| msg.strip_prefix("On "))?;
    let (branch, _) = rest.split_once(':')?;
    (!branch.starts_with('(')).then(|| branch.to_string())
}
