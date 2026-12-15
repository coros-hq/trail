#![allow(dead_code)]
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicI64, Ordering};

use tempfile::TempDir;
use trail_core::Db;

/// Strictly increasing fake clock so commit/reflog times are deterministic and distinct.
static CLOCK: AtomicI64 = AtomicI64::new(1_700_000_000);

/// Run git in `dir` with a hermetic environment. Returns stdout.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let t = CLOCK.fetch_add(100, Ordering::SeqCst);
    let date = format!("{t} +0000");
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .env("GIT_AUTHOR_DATE", &date)
        .env("GIT_COMMITTER_DATE", &date)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

pub struct TestRepo {
    _tmp: TempDir,
    pub path: PathBuf,
}

impl TestRepo {
    /// New repo on `main` with one commit.
    pub fn new() -> TestRepo {
        let tmp = tempfile::tempdir().unwrap();
        let path = fs::canonicalize(tmp.path()).unwrap().join("proj");
        fs::create_dir(&path).unwrap();
        git(&path, &["init", "-q", "-b", "main"]);
        let r = TestRepo { _tmp: tmp, path };
        r.commit("a.txt", "one", "first");
        r
    }

    pub fn git(&self, args: &[&str]) -> String {
        git(&self.path, args)
    }

    pub fn commit(&self, file: &str, content: &str, msg: &str) {
        fs::write(self.path.join(file), content).unwrap();
        self.git(&["add", file]);
        self.git(&["commit", "-q", "-m", msg]);
    }
}

pub fn temp_db() -> (TempDir, Db) {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::open(&dir.path().join("trail.db")).unwrap();
    (dir, db)
}

/// Make a bare repo to act as `origin`, and push `main` of `repo` to it.
pub fn add_origin(repo: &TestRepo) -> PathBuf {
    let dir = repo.path.parent().unwrap().join("origin.git");
    fs::create_dir(&dir).unwrap();
    git(&dir, &["init", "-q", "--bare", "-b", "main"]);
    repo.git(&["remote", "add", "origin", dir.to_str().unwrap()]);
    repo.git(&["push", "-q", "-u", "origin", "main"]);
    dir
}
