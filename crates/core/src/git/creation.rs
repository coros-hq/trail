//! Where and when was a branch created? Only what git actually recorded.

use git2::Repository;

/// `(created_from, created_at)`; `None` fields mean "unknown".
///
/// Source of truth is the oldest reflog entry of the branch, which git writes
/// as `branch: Created from <x>`. If the reflog is gone or starts with anything
/// else (it expired and was truncated), we return unknown rather than guess.
///
/// When `<x>` is `HEAD` (plain `git checkout -b`), the name of the previous
/// branch is only recoverable from HEAD's own reflog, via the
/// `checkout: moving from <prev> to <branch>` entry written at the same moment.
/// That is a recorded fact, so we use it when present.
pub fn creation_info(repo: &Repository, branch: &str) -> (Option<String>, Option<i64>) {
    let Ok(log) = repo.reflog(&format!("refs/heads/{branch}")) else {
        return (None, None);
    };
    let n = log.len();
    if n == 0 {
        return (None, None);
    }
    // Index 0 is the newest entry, so the oldest is last.
    let Some(entry) = log.get(n - 1) else {
        return (None, None);
    };
    let msg = entry.message().ok().flatten().unwrap_or("");
    let Some(source) = msg.strip_prefix("branch: Created from ") else {
        return (None, None);
    };
    let at = entry.committer().when().seconds();
    let source = source.trim();

    if source == "HEAD" {
        return (previous_branch_from_head_log(repo, branch, at), Some(at));
    }
    let source = source
        .strip_prefix("refs/heads/")
        .or_else(|| source.strip_prefix("refs/remotes/"))
        .unwrap_or(source);
    (Some(source.to_string()), Some(at))
}

fn previous_branch_from_head_log(repo: &Repository, branch: &str, at: i64) -> Option<String> {
    const PREFIX: &str = "checkout: moving from ";
    let suffix = format!(" to {branch}");
    let log = repo.reflog("HEAD").ok()?;
    for e in log.iter() {
        let Some(msg) = e.message().ok().flatten() else {
            continue;
        };
        if !msg.starts_with(PREFIX) || !msg.ends_with(&suffix) {
            continue;
        }
        if (e.committer().when().seconds() - at).abs() > 2 {
            continue;
        }
        let from = msg.get(PREFIX.len()..msg.len() - suffix.len())?.trim();
        let detached = from.len() == 40 && from.bytes().all(|b| b.is_ascii_hexdigit());
        if from.is_empty() || detached {
            continue;
        }
        return Some(from.to_string());
    }
    None
}
