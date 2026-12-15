use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::Result;

/// Folders never worth descending into.
const SKIP: &[&str] = &["node_modules", "target", ".venv", "venv", "__pycache__"];
const MAX_DEPTH: usize = 8;

fn is_repo_root(p: &Path) -> bool {
    p.join(".git").exists()
}

/// `root` itself if it is a repo, else every repo found beneath it.
/// Hidden folders and `SKIP` folders are not entered, and a repo's own
/// subfolders are not searched (so submodules/nested clones are ignored).
pub fn find_repos(root: &Path) -> Result<Vec<PathBuf>> {
    if is_repo_root(root) {
        return Ok(vec![root.to_path_buf()]);
    }
    let mut out = Vec::new();
    let mut it = WalkDir::new(root)
        .max_depth(MAX_DEPTH)
        .follow_links(false)
        .into_iter();
    while let Some(entry) = it.next() {
        let Ok(entry) = entry else { continue }; // unreadable dir: skip
        if entry.depth() == 0 || !entry.file_type().is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy();
        if name.starts_with('.') || SKIP.contains(&name.as_ref()) {
            it.skip_current_dir();
            continue;
        }
        if is_repo_root(entry.path()) {
            out.push(entry.path().to_path_buf());
            it.skip_current_dir();
        }
    }
    out.sort();
    Ok(out)
}
