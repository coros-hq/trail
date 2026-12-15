CREATE TABLE repos (
  id              INTEGER PRIMARY KEY,
  path            TEXT NOT NULL UNIQUE,
  name            TEXT NOT NULL,
  default_branch  TEXT,
  current_branch  TEXT,
  dirty_files     INTEGER,
  last_commit_at  INTEGER,
  added_at        INTEGER NOT NULL,
  last_scanned_at INTEGER,
  missing         INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE branches (
  id               INTEGER PRIMARY KEY,
  repo_id          INTEGER NOT NULL REFERENCES repos(id) ON DELETE CASCADE,
  name             TEXT NOT NULL,
  tip_sha          TEXT NOT NULL,
  created_from     TEXT,
  created_at       INTEGER,
  created_source   TEXT,
  last_commit_at   INTEGER NOT NULL,
  last_commit_sha  TEXT NOT NULL,
  last_commit_msg  TEXT NOT NULL,
  upstream         TEXT,
  base_ref         TEXT,
  ahead            INTEGER,
  behind           INTEGER,
  merged           INTEGER,
  first_seen_at    INTEGER NOT NULL,
  last_seen_at     INTEGER NOT NULL,
  deleted_at       INTEGER,
  UNIQUE(repo_id, name)
);

CREATE TABLE stashes (
  id          INTEGER PRIMARY KEY,
  repo_id     INTEGER NOT NULL REFERENCES repos(id) ON DELETE CASCADE,
  idx         INTEGER NOT NULL,
  message     TEXT NOT NULL,
  branch_hint TEXT,
  created_at  INTEGER NOT NULL
);

CREATE TABLE notes (
  id         INTEGER PRIMARY KEY,
  repo_id    INTEGER NOT NULL REFERENCES repos(id) ON DELETE CASCADE,
  branch     TEXT NOT NULL,
  body       TEXT NOT NULL,
  created_at INTEGER NOT NULL
);
CREATE INDEX notes_lookup ON notes(repo_id, branch, created_at DESC);

-- Reserved for the future activity timeline.
CREATE TABLE events (
  id      INTEGER PRIMARY KEY,
  repo_id INTEGER NOT NULL REFERENCES repos(id) ON DELETE CASCADE,
  branch  TEXT,
  kind    TEXT NOT NULL,
  detail  TEXT,
  at      INTEGER NOT NULL
);
CREATE INDEX events_repo_time ON events(repo_id, at DESC);
