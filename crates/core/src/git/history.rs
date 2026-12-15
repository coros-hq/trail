use std::path::Path;

use git2::{BranchType, Sort};

use super::open_root;
use crate::Result;
use crate::model::{CommitHistory, CommitInfo};

/// Commits reachable from `branch`, newest first, at most `limit`.
/// Read-only: walks history, never touches the repository.
pub fn branch_commits(path: &Path, branch: &str, limit: usize) -> Result<CommitHistory> {
    let repo = open_root(path)?;
    let tip = repo
        .find_branch(branch, BranchType::Local)?
        .get()
        .target()
        .ok_or_else(|| git2::Error::from_str("branch has no commits"))?;

    let mut walk = repo.revwalk()?;
    walk.set_sorting(Sort::TIME)?;
    walk.push(tip)?;

    let mut commits = Vec::new();
    let mut truncated = false;
    for oid in walk {
        if commits.len() == limit {
            truncated = true;
            break;
        }
        let commit = repo.find_commit(oid?)?;
        let sha = commit.id().to_string();
        commits.push(CommitInfo {
            short_sha: sha.chars().take(7).collect(),
            sha,
            summary: commit.summary().ok().flatten().unwrap_or("").to_string(),
            author: commit.author().name().unwrap_or("unknown").to_string(),
            at: commit.time().seconds(),
        });
    }
    Ok(CommitHistory { commits, truncated })
}

/// Compare the committed tree with its first parent (empty tree for a root commit).
pub fn commit_detail(path: &Path, sha: &str) -> Result<crate::model::CommitDetail> {
    use crate::model::{CommitDetail, CommitFile};
    let repo = open_root(path)?;
    let commit = repo.find_commit(git2::Oid::from_str(sha)?)?;
    let tree = commit.tree()?;
    let parent = if commit.parent_count() > 0 { Some(commit.parent(0)?) } else { None };
    let old_tree = parent.as_ref().map(|p| p.tree()).transpose()?;
    let mut diff = repo.diff_tree_to_tree(old_tree.as_ref(), Some(&tree), None)?;
    diff.find_similar(None)?;
    let mut files = Vec::new();
    let total = diff.deltas().len();
    for (i, delta) in diff.deltas().take(500).enumerate() {
        let mut patch = git2::Patch::from_diff(&diff, i)?;
        let (_, additions, deletions) = patch.as_ref().map(|p| p.line_stats()).transpose()?.unwrap_or((0, 0, 0));
        let content = match patch.as_mut() {
            Some(p) if !p.delta().old_file().is_binary() && !p.delta().new_file().is_binary()
                && delta.old_file().size().max(delta.new_file().size()) <= 1_000_000 => {
                let buf = p.to_buf()?;
                if buf.len() <= 1_000_000 { Some(String::from_utf8_lossy(&buf).into_owned()) } else { None }
            }
            _ => None,
        };
        let old = delta.old_file().path().map(|p| p.to_string_lossy().into_owned());
        let new = delta.new_file().path().map(|p| p.to_string_lossy().into_owned());
        files.push(CommitFile {
            path: new.clone().or(old.clone()).unwrap_or_default(),
            previous_path: if old != new { old } else { None },
            status: format!("{:?}", delta.status()).to_lowercase(),
            additions, deletions, patch: content,
        });
    }
    Ok(CommitDetail { message: commit.message().unwrap_or("").into(), parent: parent.map(|p| p.id().to_string()), files, truncated: total > 500 })
}
