// Mirrors crates/core/src/model.rs (serde output). Timestamps are unix seconds.

export interface BranchView {
  name: string;
  is_current: boolean;
  created_from: string | null;
  created_at: number | null;
  last_commit_at: number;
  last_commit_msg: string;
  upstream: string | null;
  base_ref: string | null;
  ahead: number | null;
  behind: number | null;
  merged: boolean | null;
}

export interface Stash {
  index: number;
  message: string;
  branch_hint: string | null;
  created_at: number;
}

export interface Project {
  id: number;
  path: string;
  name: string;
  default_branch: string | null;
  current_branch: string | null;
  dirty_files: number | null;
  last_scanned_at: number | null;
  missing: boolean;
  /** Tracked through the GitHub API instead of a folder on disk. */
  remote: boolean;
  last_activity: number | null;
  branches: BranchView[];
  stashes: Stash[];
}

export interface ActivityEvent {
  branch: string | null;
  kind: "branch_created" | "branch_deleted" | "note";
  detail: string | null;
  at: number;
}

export interface CommitInfo {
  sha: string;
  short_sha: string;
  summary: string;
  author: string;
  at: number;
}

export interface CommitHistory {
  commits: CommitInfo[];
  /** The branch has more commits than were loaded. */
  truncated: boolean;
}

export interface ScanReport {
  scanned: number;
  failed: { name: string; error: string }[];
}

export interface AddResult {
  added: number;
  existing: number;
}

export type Tab = "branches" | "stashes" | "activity";

export interface GithubStatus {
  /** A GitHub client id is available, so connecting is possible. */
  configured: boolean;
  connected: boolean;
  login: string | null;
  /** Why the saved sign-in could not be used. */
  problem: string | null;
}

export interface DeviceCode {
  device_code: string;
  user_code: string;
  verification_uri: string;
  expires_in: number;
  interval: number;
}

export type ConnectPoll =
  | { state: "pending" | "slow_down" | "denied" | "expired" }
  | { state: "connected"; login: string };

export interface RemoteRepo {
  full_name: string;
  private: boolean;
  archived: boolean;
  description: string | null;
  pushed_at: number | null;
  tracked: boolean;
}

export interface CommitFile {
  path: string;
  previous_path: string | null;
  status: string;
  additions: number;
  deletions: number;
  patch: string | null;
}
export interface CommitDetail {
  message: string;
  parent: string | null;
  files: CommitFile[];
  truncated: boolean;
}
