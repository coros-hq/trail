use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, Row, params};

use super::Db;
use crate::Result;
use crate::model::*;

fn ps(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn repo_row(r: &Row) -> rusqlite::Result<RepoRow> {
    Ok(RepoRow {
        id: r.get(0)?,
        path: PathBuf::from(r.get::<_, String>(1)?),
        name: r.get(2)?,
    })
}

/// Creation info is persisted the first time it is seen (reflogs expire).
/// It is only replaced when we never had it, or the branch was deleted and
/// recreated (older row marked deleted, or the reflog shows a later creation).
const REPLACE_CREATION: &str = "(branches.created_at IS NULL OR branches.deleted_at IS NOT NULL \
     OR excluded.created_at > branches.created_at)";

impl Db {
    // ---- repos --------------------------------------------------------

    /// Register a repo. Returns the row and whether it was newly added.
    pub fn add_repo(&mut self, path: &Path, name: &str, now: i64) -> Result<(RepoRow, bool)> {
        let n = self.conn.execute(
            "INSERT OR IGNORE INTO repos (path, name, added_at) VALUES (?1, ?2, ?3)",
            params![ps(path), name, now],
        )?;
        let row = self.repo_by_path(path)?.expect("row exists after insert");
        Ok((row, n == 1))
    }

    pub fn repo_by_path(&self, path: &Path) -> Result<Option<RepoRow>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, path, name FROM repos WHERE path = ?1",
                params![ps(path)],
                repo_row,
            )
            .optional()?)
    }

    pub fn list_repos(&self) -> Result<Vec<RepoRow>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, path, name FROM repos ORDER BY name, path")?;
        let rows = stmt.query_map([], repo_row)?.collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    pub fn mark_missing(&mut self, repo_id: i64, now: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE repos SET missing = 1, last_scanned_at = ?2 WHERE id = ?1",
            params![repo_id, now],
        )?;
        Ok(())
    }

    /// Forget a repo and everything stored about it. Never touches the repo on disk.
    pub fn remove_repo(&mut self, repo_id: i64) -> Result<bool> {
        let n = self
            .conn
            .execute("DELETE FROM repos WHERE id = ?1", params![repo_id])?;
        Ok(n > 0)
    }

    pub fn repo_by_id(&self, repo_id: i64) -> Result<Option<RepoRow>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, path, name FROM repos WHERE id = ?1",
                params![repo_id],
                repo_row,
            )
            .optional()?)
    }

    /// Newest events first.
    pub fn events(&self, repo_id: i64, limit: u32) -> Result<Vec<ActivityEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT branch, kind, detail, at FROM events WHERE repo_id = ?1
             ORDER BY at DESC, id DESC LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![repo_id, limit], |r| {
                Ok(ActivityEvent {
                    branch: r.get(0)?,
                    kind: r.get(1)?,
                    detail: r.get(2)?,
                    at: r.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    // ---- scan results ---------------------------------------------------

    /// Store a snapshot in one transaction: upsert branches (keeping known
    /// creation info), mark vanished branches deleted, replace stashes.
    pub fn apply_snapshot(
        &mut self,
        repo_id: i64,
        snap: &RepoSnapshot,
        now: i64,
    ) -> Result<ScanSummary> {
        let tx = self.conn.transaction()?;
        let mut summary = ScanSummary {
            branches: snap.branches.len(),
            stashes: snap.stashes.len(),
            dirty_files: snap.dirty_files,
            ..Default::default()
        };

        let upsert = format!(
            "INSERT INTO branches (repo_id, name, tip_sha, created_from, created_at, created_source,
                last_commit_at, last_commit_sha, last_commit_msg, upstream, base_ref, ahead, behind,
                merged, first_seen_at, last_seen_at, deleted_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?15,NULL)
             ON CONFLICT(repo_id, name) DO UPDATE SET
                tip_sha = excluded.tip_sha,
                created_from = CASE WHEN {r} THEN excluded.created_from ELSE branches.created_from END,
                created_source = CASE WHEN {r} THEN excluded.created_source ELSE branches.created_source END,
                created_at = CASE WHEN {r} THEN excluded.created_at ELSE branches.created_at END,
                last_commit_at = excluded.last_commit_at,
                last_commit_sha = excluded.last_commit_sha,
                last_commit_msg = excluded.last_commit_msg,
                upstream = excluded.upstream,
                base_ref = excluded.base_ref,
                ahead = excluded.ahead,
                behind = excluded.behind,
                merged = excluded.merged,
                last_seen_at = excluded.last_seen_at,
                deleted_at = NULL",
            r = REPLACE_CREATION
        );

        let mut live: HashSet<&str> = HashSet::new();
        for b in &snap.branches {
            live.insert(b.name.as_str());
            // Was it known and alive before this scan?
            let prev: Option<Option<i64>> = tx
                .query_row(
                    "SELECT deleted_at FROM branches WHERE repo_id = ?1 AND name = ?2",
                    params![repo_id, b.name],
                    |r| r.get(0),
                )
                .optional()?;
            let is_new = !matches!(prev, Some(None));

            tx.execute(
                &upsert,
                params![
                    repo_id,
                    b.name,
                    b.tip_sha,
                    b.created_from,
                    b.created_at,
                    b.created_at.map(|_| "reflog"),
                    b.last_commit_at,
                    b.last_commit_sha,
                    b.last_commit_msg,
                    b.upstream,
                    b.base_ref,
                    b.ahead,
                    b.behind,
                    b.merged,
                    now,
                ],
            )?;

            if is_new {
                summary.new_branches += 1;
                tx.execute(
                    "INSERT INTO events (repo_id, branch, kind, detail, at) VALUES (?1,?2,'branch_created',?3,?4)",
                    params![repo_id, b.name, b.created_from, b.created_at.unwrap_or(now)],
                )?;
            }
        }

        // Branches git no longer has: keep the row, mark deleted.
        let known: Vec<String> = {
            let mut stmt = tx.prepare(
                "SELECT name FROM branches WHERE repo_id = ?1 AND deleted_at IS NULL",
            )?;
            stmt.query_map(params![repo_id], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        for name in known.iter().filter(|n| !live.contains(n.as_str())) {
            tx.execute(
                "UPDATE branches SET deleted_at = ?3 WHERE repo_id = ?1 AND name = ?2",
                params![repo_id, name, now],
            )?;
            tx.execute(
                "INSERT INTO events (repo_id, branch, kind, detail, at) VALUES (?1,?2,'branch_deleted',NULL,?3)",
                params![repo_id, name, now],
            )?;
            summary.deleted_branches += 1;
        }

        tx.execute("DELETE FROM stashes WHERE repo_id = ?1", params![repo_id])?;
        for s in &snap.stashes {
            tx.execute(
                "INSERT INTO stashes (repo_id, idx, message, branch_hint, created_at) VALUES (?1,?2,?3,?4,?5)",
                params![repo_id, s.index, s.message, s.branch_hint, s.created_at],
            )?;
        }

        let last_commit_at = snap.branches.iter().map(|b| b.last_commit_at).max();
        tx.execute(
            "UPDATE repos SET name = ?2, default_branch = ?3, current_branch = ?4, dirty_files = ?5,
                last_commit_at = ?6, last_scanned_at = ?7, missing = 0
             WHERE id = ?1",
            params![
                repo_id,
                snap.name,
                snap.default_branch,
                snap.current_branch,
                snap.dirty_files,
                last_commit_at,
                now
            ],
        )?;

        tx.commit()?;
        Ok(summary)
    }

    // ---- notes ----------------------------------------------------------

    pub fn add_note(&mut self, repo_id: i64, branch: &str, body: &str, now: i64) -> Result<Note> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO notes (repo_id, branch, body, created_at) VALUES (?1,?2,?3,?4)",
            params![repo_id, branch, body, now],
        )?;
        tx.execute(
            "INSERT INTO events (repo_id, branch, kind, detail, at) VALUES (?1,?2,'note',?3,?4)",
            params![repo_id, branch, body, now],
        )?;
        tx.commit()?;
        Ok(Note {
            branch: branch.to_string(),
            body: body.to_string(),
            created_at: now,
        })
    }

    // ---- status ---------------------------------------------------------

    /// All projects, most recently touched first.
    pub fn projects(&self) -> Result<Vec<Project>> {
        struct RepoFull {
            row: RepoRow,
            default_branch: Option<String>,
            current_branch: Option<String>,
            dirty_files: Option<u32>,
            last_scanned_at: Option<i64>,
            missing: bool,
        }
        let repos: Vec<RepoFull> = {
            let mut stmt = self.conn.prepare(
                "SELECT id, path, name, default_branch, current_branch, dirty_files, last_scanned_at, missing
                 FROM repos",
            )?;
            stmt.query_map([], |r| {
                Ok(RepoFull {
                    row: repo_row(r)?,
                    default_branch: r.get(3)?,
                    current_branch: r.get(4)?,
                    dirty_files: r.get(5)?,
                    last_scanned_at: r.get(6)?,
                    missing: r.get::<_, i64>(7)? != 0,
                })
            })?
            .collect::<rusqlite::Result<_>>()?
        };

        let mut out = Vec::new();
        for rf in repos {
            let id = rf.row.id;

            // Latest note per branch (newest first, keep the first seen).
            let mut notes: HashMap<String, Note> = HashMap::new();
            let mut newest_note: Option<i64> = None;
            {
                let mut stmt = self.conn.prepare(
                    "SELECT branch, body, created_at FROM notes WHERE repo_id = ?1
                     ORDER BY created_at DESC, id DESC",
                )?;
                let rows = stmt.query_map(params![id], |r| {
                    Ok(Note {
                        branch: r.get(0)?,
                        body: r.get(1)?,
                        created_at: r.get(2)?,
                    })
                })?;
                for n in rows {
                    let n = n?;
                    newest_note = newest_note.max(Some(n.created_at));
                    notes.entry(n.branch.clone()).or_insert(n);
                }
            }

            let branches: Vec<BranchView> = {
                let mut stmt = self.conn.prepare(
                    "SELECT name, created_from, created_at, last_commit_at, last_commit_msg, upstream,
                            base_ref, ahead, behind, merged
                     FROM branches WHERE repo_id = ?1 AND deleted_at IS NULL
                     ORDER BY last_commit_at DESC, name",
                )?;
                stmt.query_map(params![id], |r| {
                    let name: String = r.get(0)?;
                    Ok(BranchView {
                        is_current: rf.current_branch.as_deref() == Some(name.as_str()),
                        note: notes.get(&name).cloned(),
                        name,
                        created_from: r.get(1)?,
                        created_at: r.get(2)?,
                        last_commit_at: r.get(3)?,
                        last_commit_msg: r.get(4)?,
                        upstream: r.get(5)?,
                        base_ref: r.get(6)?,
                        ahead: r.get(7)?,
                        behind: r.get(8)?,
                        merged: r.get(9)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?
            };

            let stashes: Vec<StashSnapshot> = {
                let mut stmt = self.conn.prepare(
                    "SELECT idx, message, branch_hint, created_at FROM stashes
                     WHERE repo_id = ?1 ORDER BY idx",
                )?;
                stmt.query_map(params![id], |r| {
                    Ok(StashSnapshot {
                        index: r.get(0)?,
                        message: r.get(1)?,
                        branch_hint: r.get(2)?,
                        created_at: r.get(3)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?
            };

            let last_commit = branches.iter().map(|b| b.last_commit_at).max();
            let remote = crate::github::is_remote(&rf.row.path);
            out.push(Project {
                id,
                path: rf.row.path,
                name: rf.row.name,
                default_branch: rf.default_branch,
                current_branch: rf.current_branch,
                dirty_files: rf.dirty_files,
                last_scanned_at: rf.last_scanned_at,
                missing: rf.missing,
                remote,
                last_activity: last_commit.max(newest_note),
                branches,
                stashes,
            });
        }

        out.sort_by(|a, b| {
            b.last_activity
                .cmp(&a.last_activity)
                .then_with(|| a.name.cmp(&b.name))
        });
        Ok(out)
    }
}
