//! Read-only git access. Nothing in here writes to a repository.

mod creation;
mod history;
mod scan;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use git2::{Repository, RepositoryOpenFlags};

use crate::{Error, Result};

pub use history::{branch_commits, commit_detail};
pub use scan::scan_repo;

/// Open `path` only if it is itself a repository root (no searching upward).
pub(crate) fn open_root(path: &Path) -> Result<Repository> {
    Repository::open_ext(
        path,
        RepositoryOpenFlags::NO_SEARCH,
        std::iter::empty::<&OsStr>(),
    )
    .map_err(|_| Error::NotARepo(path.to_path_buf()))
}

/// Branch HEAD points at, even for an unborn branch. `None` if detached.
pub(crate) fn head_branch(repo: &Repository) -> Option<String> {
    let head = repo.find_reference("HEAD").ok()?;
    head.symbolic_target()
        .ok()??
        .strip_prefix("refs/heads/")
        .map(String::from)
}

/// Find the repo containing `dir` (searching upward). Returns its canonical
/// working directory and the checked-out branch (`None` if detached).
pub fn locate(dir: &Path) -> Result<(PathBuf, Option<String>)> {
    let repo = Repository::discover(dir).map_err(|_| Error::NotARepo(dir.to_path_buf()))?;
    let workdir = repo.workdir().ok_or_else(|| Error::Bare(dir.to_path_buf()))?;
    Ok((std::fs::canonicalize(workdir)?, head_branch(&repo)))
}
