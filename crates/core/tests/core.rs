mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use common::*;
use trail_core::git::scan_repo;
use trail_core::{Error, service};

fn branch<'a>(
    snap: &'a trail_core::model::RepoSnapshot,
    name: &str,
) -> &'a trail_core::model::BranchSnapshot {
    snap.branches.iter().find(|b| b.name == name).expect("branch")
}

// ---- creation info ---------------------------------------------------------

#[test]
fn creation_source_from_reflog() {
    let r = TestRepo::new();
    r.git(&["branch", "explicit", "main"]);
    r.git(&["checkout", "-q", "-b", "from-main"]); // reflog says "Created from HEAD"
    r.commit("b.txt", "b", "on from-main");
    r.git(&["checkout", "-q", "-b", "from-feature"]);

    let snap = scan_repo(&r.path).unwrap();
    for (name, want) in [
        ("explicit", "main"),
        ("from-main", "main"),
        ("from-feature", "from-main"), // recovered from HEAD's reflog
    ] {
        let b = branch(&snap, name);
        assert_eq!(b.created_from.as_deref(), Some(want), "{name}");
        assert!(b.created_at.is_some(), "{name}");
    }
}

#[test]
fn creation_unknown_without_reflog() {
    let r = TestRepo::new();
    r.git(&["branch", "feature"]);
    fs::remove_file(r.path.join(".git/logs/refs/heads/feature")).unwrap();

    let snap = scan_repo(&r.path).unwrap();
    let b = branch(&snap, "feature");
    assert_eq!(b.created_from, None);
    assert_eq!(b.created_at, None);
}

#[test]
fn creation_info_survives_reflog_loss() {
    let r = TestRepo::new();
    r.git(&["branch", "feature", "main"]);
    let (_d, mut db) = temp_db();
    service::add(&mut db, &r.path).unwrap();
    service::scan(&mut db, None).unwrap();

    fs::remove_dir_all(r.path.join(".git/logs")).unwrap(); // reflog expired
    service::scan(&mut db, None).unwrap();

    let p = &service::status(&db).unwrap()[0];
    let b = p.branches.iter().find(|b| b.name == "feature").unwrap();
    assert_eq!(b.created_from.as_deref(), Some("main"));
    assert!(b.created_at.is_some());
}

#[test]
fn recreated_branch_gets_new_creation_info() {
    let r = TestRepo::new();
    r.git(&["branch", "topic", "main"]);
    let (_d, mut db) = temp_db();
    service::add(&mut db, &r.path).unwrap();
    service::scan(&mut db, None).unwrap();
    let first = service::status(&db).unwrap()[0].branches.iter().find(|b| b.name == "topic").unwrap().created_at;

    r.git(&["branch", "-D", "topic"]);
    r.commit("c.txt", "c", "more");
    r.git(&["checkout", "-q", "-b", "other"]);
    r.git(&["branch", "topic", "other"]);
    service::scan(&mut db, None).unwrap();

    let p = &service::status(&db).unwrap()[0];
    let b = p.branches.iter().find(|b| b.name == "topic").unwrap();
    assert_eq!(b.created_from.as_deref(), Some("other"));
    assert!(b.created_at > first);
}

// ---- ahead / behind / merged ------------------------------------------------

#[test]
fn ahead_behind_against_default_branch() {
    let r = TestRepo::new();
    r.git(&["checkout", "-q", "-b", "feature"]);
    r.commit("f1", "1", "f1");
    r.commit("f2", "2", "f2");
    r.git(&["checkout", "-q", "main"]);
    r.commit("m1", "1", "m1");

    let snap = scan_repo(&r.path).unwrap();
    assert_eq!(snap.default_branch.as_deref(), Some("main"));
    let f = branch(&snap, "feature");
    assert_eq!((f.ahead, f.behind), (Some(2), Some(1)));
    assert_eq!(f.base_ref.as_deref(), Some("main"));
    assert_eq!(f.merged, Some(false));
    let m = branch(&snap, "main");
    assert_eq!((m.ahead, m.behind, m.merged), (None, None, None));
}

#[test]
fn ahead_behind_against_upstream() {
    let r = TestRepo::new();
    let origin = add_origin(&r);
    r.commit("l1", "1", "local1");
    r.commit("l2", "2", "local2");

    // Someone else pushes one commit.
    let other = origin.parent().unwrap().join("other");
    git(origin.parent().unwrap(), &["clone", "-q", origin.to_str().unwrap(), other.to_str().unwrap()]);
    fs::write(other.join("o.txt"), "o").unwrap();
    git(&other, &["add", "o.txt"]);
    git(&other, &["commit", "-q", "-m", "remote"]);
    git(&other, &["push", "-q", "origin", "main"]);
    r.git(&["fetch", "-q"]);

    let snap = scan_repo(&r.path).unwrap();
    let m = branch(&snap, "main");
    assert_eq!(m.upstream.as_deref(), Some("origin/main"));
    assert_eq!(m.base_ref.as_deref(), Some("origin/main"));
    assert_eq!((m.ahead, m.behind), (Some(2), Some(1)));
}

#[test]
fn merged_detection() {
    let r = TestRepo::new();
    r.git(&["checkout", "-q", "-b", "done"]);
    r.commit("d", "d", "done work");
    r.git(&["checkout", "-q", "-b", "wip", "main"]);
    r.commit("w", "w", "wip work");
    r.git(&["checkout", "-q", "main"]);
    r.git(&["merge", "-q", "--no-ff", "-m", "merge done", "done"]);

    let snap = scan_repo(&r.path).unwrap();
    assert_eq!(branch(&snap, "done").merged, Some(true));
    assert_eq!(branch(&snap, "wip").merged, Some(false));
}

// ---- stashes & dirty ----------------------------------------------------------

#[test]
fn stashes_and_uncommitted_files() {
    let r = TestRepo::new();
    fs::write(r.path.join("a.txt"), "changed").unwrap();
    r.git(&["stash", "push", "-q", "-m", "half done"]);
    fs::write(r.path.join("a.txt"), "changed again").unwrap();
    fs::write(r.path.join("new.txt"), "x").unwrap();

    let snap = scan_repo(&r.path).unwrap();
    assert_eq!(snap.dirty_files, Some(2));
    assert_eq!(snap.stashes.len(), 1);
    assert!(snap.stashes[0].message.contains("half done"));
    assert_eq!(snap.stashes[0].branch_hint.as_deref(), Some("main"));
    assert_eq!(snap.current_branch.as_deref(), Some("main"));
}

// ---- deleted branches ------------------------------------------------------------

#[test]
fn deleted_branch_is_kept_with_history() {
    let r = TestRepo::new();
    r.git(&["branch", "gone", "main"]);
    let (d, mut db) = temp_db();
    service::add(&mut db, &r.path).unwrap();
    service::scan(&mut db, None).unwrap();

    r.git(&["branch", "-D", "gone"]);
    let out = service::scan(&mut db, None).unwrap();
    assert_eq!(out[0].result.as_ref().unwrap().deleted_branches, 1);

    let p = &service::status(&db).unwrap()[0];
    assert!(p.branches.iter().all(|b| b.name != "gone"));

    let conn = rusqlite::Connection::open(d.path().join("trail.db")).unwrap();
    let (deleted_at, from): (Option<i64>, Option<String>) = conn
        .query_row("SELECT deleted_at, created_from FROM branches WHERE name='gone'", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert!(deleted_at.is_some());
    assert_eq!(from.as_deref(), Some("main"));
    let kinds: Vec<String> = conn
        .prepare("SELECT kind FROM events WHERE branch='gone' ORDER BY id").unwrap()
        .query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
    assert_eq!(kinds, ["branch_created", "branch_deleted"]);
}

// ---- add / discovery ------------------------------------------------------------------

#[test]
fn add_folder_finds_repos_and_is_idempotent() {
    let tmp = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(tmp.path()).unwrap();
    for sub in ["one", "group/two", "node_modules/skipped", ".hidden/skipped"] {
        let p = root.join(sub);
        fs::create_dir_all(&p).unwrap();
        git(&p, &["init", "-q", "-b", "main"]);
    }
    fs::create_dir_all(root.join("not-a-repo")).unwrap();
    // A nested repo inside a repo is not registered separately.
    fs::create_dir_all(root.join("one/vendor/inner")).unwrap();
    git(&root.join("one/vendor/inner"), &["init", "-q"]);

    let (_d, mut db) = temp_db();
    let first = service::add(&mut db, &root).unwrap();
    let names: Vec<_> = first.added.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["two", "one"]); // sorted by path: group/two, one

    let second = service::add(&mut db, &root).unwrap();
    assert!(second.added.is_empty());
    assert_eq!(second.existing.len(), 2);

    // A single repo path works too, and a folder with no repos errors.
    assert_eq!(service::add(&mut db, &root.join("one")).unwrap().existing.len(), 1);
    assert!(matches!(service::add(&mut db, &root.join("not-a-repo")), Err(Error::NoReposFound(_))));
}

// ---- notes -------------------------------------------------------------------------------

#[test]
fn notes_latest_wins_per_branch() {
    let r = TestRepo::new();
    let (_d, mut db) = temp_db();
    service::add(&mut db, &r.path).unwrap();
    service::scan(&mut db, None).unwrap();

    service::add_note(&mut db, &r.path, "first idea").unwrap();
    service::add_note(&mut db, &r.path, "  write the parser  ").unwrap();
    r.git(&["checkout", "-q", "-b", "other"]);
    service::scan(&mut db, None).unwrap();
    service::add_note(&mut db, &r.path, "other thing").unwrap();

    let p = &service::status(&db).unwrap()[0];
    let note = |n: &str| p.branches.iter().find(|b| b.name == n).unwrap().note.clone().unwrap().body;
    assert_eq!(note("main"), "write the parser");
    assert_eq!(note("other"), "other thing");
}

#[test]
fn note_errors() {
    let r = TestRepo::new();
    let (_d, mut db) = temp_db();
    assert!(matches!(service::add_note(&mut db, &r.path, "x"), Err(Error::NotRegistered(_))));

    service::add(&mut db, &r.path).unwrap();
    assert!(matches!(service::add_note(&mut db, &r.path, "   "), Err(Error::EmptyNote)));

    r.git(&["checkout", "-q", "--detach"]);
    assert!(matches!(service::add_note(&mut db, &r.path, "x"), Err(Error::DetachedHead)));

    let outside = tempfile::tempdir().unwrap();
    assert!(matches!(service::add_note(&mut db, outside.path(), "x"), Err(Error::NotARepo(_))));
}

#[test]
fn note_works_from_subdirectory() {
    let r = TestRepo::new();
    fs::create_dir_all(r.path.join("src/deep")).unwrap();
    let (_d, mut db) = temp_db();
    service::add(&mut db, &r.path).unwrap();
    let (repo, note) = service::add_note(&mut db, &r.path.join("src/deep"), "from a subdir").unwrap();
    assert_eq!(repo.name, "proj");
    assert_eq!(note.branch, "main");
}

// ---- status ordering / robustness -------------------------------------------------------------

#[test]
fn status_most_recent_first_and_missing_repo_is_reported() {
    let old = TestRepo::new();
    let new = TestRepo::new(); // created later => later fake-clock commit
    let (_d, mut db) = temp_db();
    service::add(&mut db, &old.path).unwrap();
    service::add(&mut db, &new.path).unwrap();
    service::scan(&mut db, None).unwrap();

    let p = service::status(&db).unwrap();
    assert!(p[0].last_activity > p[1].last_activity);
    assert_eq!(p[0].path, new.path);

    drop(new); // deletes the temp dir: repo vanishes
    let out = service::scan(&mut db, None).unwrap();
    assert!(out.iter().any(|o| o.result.is_err()));
    assert!(service::status(&db).unwrap().iter().any(|p| p.missing));
}

// ---- read-only guarantee -------------------------------------------------------------------------

fn snapshot_dir(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut m = BTreeMap::new();
    for e in walk(root) {
        let rel = e.strip_prefix(root).unwrap().to_string_lossy().into_owned();
        m.insert(rel, fs::read(&e).unwrap());
    }
    m
}
fn walk(p: &Path) -> Vec<std::path::PathBuf> {
    let mut v = vec![];
    for e in fs::read_dir(p).unwrap() {
        let e = e.unwrap().path();
        if e.is_dir() { v.extend(walk(&e)) } else { v.push(e) }
    }
    v
}

#[test]
fn scan_does_not_modify_the_repository() {
    let r = TestRepo::new();
    r.git(&["checkout", "-q", "-b", "feature"]);
    fs::write(r.path.join("a.txt"), "dirty").unwrap();
    fs::write(r.path.join("untracked.txt"), "u").unwrap();
    r.git(&["stash", "push", "-q", "--include-untracked"]);
    fs::write(r.path.join("a.txt"), "dirty again").unwrap();

    let before = snapshot_dir(&r.path);
    let (_d, mut db) = temp_db();
    service::add(&mut db, &r.path).unwrap();
    service::scan(&mut db, None).unwrap();
    service::scan(&mut db, None).unwrap();
    let after = snapshot_dir(&r.path);
    assert_eq!(before, after, "scan changed files in the repository");
}

// ---- storage -------------------------------------------------------------------------------------------

#[test]
fn database_migrates_once_and_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sub/trail.db");
    drop(trail_core::Db::open(&path).unwrap());
    drop(trail_core::Db::open(&path).unwrap());
    let conn = rusqlite::Connection::open(&path).unwrap();
    let v: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0)).unwrap();
    assert_eq!(v, 1);
}

// ---- desktop-facing service calls ------------------------------------------------------------

#[test]
fn activity_and_remove() {
    let r = TestRepo::new();
    let (_d, mut db) = temp_db();
    let repo = service::add(&mut db, &r.path).unwrap().added.remove(0);
    service::scan_one(&mut db, repo.id).unwrap().result.unwrap();

    db.add_note(repo.id, "main", "wire up the dialog", trail_core::now()).unwrap();
    let p = &service::status(&db).unwrap()[0];
    assert_eq!(p.branches[0].note.as_ref().unwrap().body, "wire up the dialog");

    let kinds: Vec<_> = service::activity(&db, repo.id, 10).unwrap().into_iter().map(|e| e.kind).collect();
    assert!(kinds.contains(&"note".to_string()) && kinds.contains(&"branch_created".to_string()));

    assert!(service::remove(&mut db, repo.id).unwrap());
    assert!(service::status(&db).unwrap().is_empty());
    assert!(r.path.join(".git").exists(), "the repository itself must be untouched");
}

#[test]
fn scan_one_reports_a_vanished_repo() {
    let r = TestRepo::new();
    let (_d, mut db) = temp_db();
    let repo = service::add(&mut db, &r.path).unwrap().added.remove(0);
    let path = r.path.clone();
    drop(r);
    assert!(!path.exists());
    let out = service::scan_one(&mut db, repo.id).unwrap();
    assert!(out.result.is_err());
    assert!(service::status(&db).unwrap()[0].missing);
}

#[test]
fn branch_history_lists_commits_newest_first_with_authors() {
    let r = TestRepo::new();
    r.commit("b.txt", "b", "second");
    r.git(&["checkout", "-q", "-b", "feature"]);
    r.commit("c.txt", "c", "third");
    let (_d, mut db) = temp_db();
    let repo = service::add(&mut db, &r.path).unwrap().added.remove(0);

    let h = service::branch_commits(&db, repo.id, "feature", 50).unwrap();
    let summaries: Vec<_> = h.commits.iter().map(|c| c.summary.as_str()).collect();
    assert_eq!(summaries, ["third", "second", "first"]);
    assert!(!h.truncated);
    assert!(h.commits.iter().all(|c| c.author == "Test" && c.short_sha.len() == 7));

    // main does not include the feature commit.
    let main = service::branch_commits(&db, repo.id, "main", 50).unwrap();
    assert_eq!(main.commits.len(), 2);

    let capped = service::branch_commits(&db, repo.id, "feature", 2).unwrap();
    assert_eq!(capped.commits.len(), 2);
    assert!(capped.truncated);

    assert!(service::branch_commits(&db, repo.id, "nope", 5).is_err());
}

#[test]
fn commit_details_compare_committed_trees_and_handle_root_rename_delete_binary() {
    let r = TestRepo::new();
    let root = r.git(&["rev-parse", "HEAD"]).trim().to_string();
    let detail = trail_core::git::commit_detail(&r.path, &root).unwrap();
    assert!(detail.parent.is_none());
    assert_eq!(detail.files[0].status, "added");
    assert!(detail.files[0].patch.as_ref().unwrap().contains("+one"));

    r.commit("a.txt", "two\n", "edit");
    let sha = r.git(&["rev-parse", "HEAD"]).trim().to_string();
    fs::write(r.path.join("a.txt"), "uncommitted changes").unwrap();
    let detail = trail_core::git::commit_detail(&r.path, &sha).unwrap();
    assert_eq!(detail.parent.as_deref(), Some(root.as_str()));
    assert_eq!((detail.files[0].additions, detail.files[0].deletions), (1, 1));
    let patch = detail.files[0].patch.as_ref().unwrap();
    assert!(patch.contains("-one") && patch.contains("+two"));
    assert!(!patch.contains("uncommitted"));
    r.git(&["restore", "a.txt"]);
    r.git(&["mv", "a.txt", "renamed.txt"]);
    r.git(&["commit", "-qm", "rename"]);
    let sha = r.git(&["rev-parse", "HEAD"]);
    let detail = trail_core::git::commit_detail(&r.path, sha.trim()).unwrap();
    assert_eq!(detail.files[0].status, "renamed");
    assert_eq!(detail.files[0].previous_path.as_deref(), Some("a.txt"));
    r.git(&["rm", "renamed.txt"]);
    fs::write(r.path.join("image.bin"), [0, 1, 0, 2]).unwrap();
    r.git(&["add", "image.bin"]);
    r.git(&["commit", "-qm", "delete and add binary"]);
    let sha = r.git(&["rev-parse", "HEAD"]);
    let detail = trail_core::git::commit_detail(&r.path, sha.trim()).unwrap();
    assert!(detail.files.iter().any(|f| f.status == "deleted"));
    assert!(detail.files.iter().find(|f| f.path == "image.bin").unwrap().patch.is_none());
    assert!(trail_core::git::commit_detail(&r.path, "not-a-sha").is_err());
}

#[test]
fn commit_details_merge_uses_first_parent() {
    let r = TestRepo::new();
    r.git(&["checkout", "-qb", "feature"]);
    r.commit("feature.txt", "feature\n", "feature");
    r.git(&["checkout", "main"]);
    r.commit("main.txt", "main\n", "main change");
    let parent = r.git(&["rev-parse", "HEAD"]).trim().to_string();
    r.git(&["merge", "--no-ff", "feature", "-m", "merge feature"]);
    let sha = r.git(&["rev-parse", "HEAD"]);
    let detail = trail_core::git::commit_detail(&r.path, sha.trim()).unwrap();
    assert_eq!(detail.parent.as_deref(), Some(parent.as_str()));
    assert_eq!(detail.files.len(), 1);
    assert_eq!(detail.files[0].path, "feature.txt");
}
