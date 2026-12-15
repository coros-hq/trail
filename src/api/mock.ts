// Dev-only fixtures for previewing the UI in a browser. Not used inside the Tauri app.
import type { Api } from "./index";
import type { ActivityEvent, BranchView, CommitHistory, Project } from "../types";

const t = () => Math.floor(Date.now() / 1000);
const H = 3600;
const D = 86_400;

function branch(p: Partial<BranchView> & { name: string }): BranchView {
  return {
    is_current: false, created_from: "main", created_at: t() - 20 * D, last_commit_at: t() - 2 * D,
    last_commit_msg: "wip", upstream: null, base_ref: "main", ahead: 0, behind: 0, merged: false, ...p,
  };
}

const gh = { connected: false, polls: 0 };

let projects: Project[] = [
  {
    id: 1, path: "/Users/dev/code/ledger-api", name: "ledger-api", default_branch: "main", current_branch: "invoice-reminders",
    dirty_files: 3, last_scanned_at: t() - 4 * 60, missing: false, remote: false, last_activity: t() - 3 * H,
    stashes: [{ index: 0, message: "WIP on invoice-reminders: 4f2a1c9 add reminder schedule", branch_hint: "invoice-reminders", created_at: t() - 1 * D }],
    branches: [
      branch({ name: "invoice-reminders", is_current: true, created_at: t() - 9 * D, last_commit_at: t() - 3 * H, last_commit_msg: "add reminder schedule to invoice model", upstream: "origin/invoice-reminders", base_ref: "origin/invoice-reminders", ahead: 2, behind: 0 }),
      branch({ name: "main", is_current: false, created_from: null, created_at: null, last_commit_at: t() - 2 * D, last_commit_msg: "release 1.8.2", upstream: "origin/main", base_ref: "origin/main", merged: null }),
      branch({ name: "fix-rounding", created_at: t() - 30 * D, last_commit_at: t() - 22 * D, last_commit_msg: "round half to even in tax lines", ahead: 1, behind: 14 }),
      branch({ name: "csv-export", created_at: t() - 60 * D, last_commit_at: t() - 41 * D, last_commit_msg: "stream rows instead of buffering", merged: true, ahead: 0, behind: 23 }),
      branch({ name: "drop-legacy-auth", created_from: "origin/main", created_at: t() - 80 * D, last_commit_at: t() - 70 * D, last_commit_msg: "remove basic auth middleware", merged: true, ahead: 0, behind: 40 }),
    ],
  },
  {
    id: 2, path: "/Users/dev/code/trail", name: "trail", default_branch: "main", current_branch: "desktop-ui",
    dirty_files: 0, last_scanned_at: t() - 4 * 60, missing: false, remote: false, last_activity: t() - 1 * D, stashes: [],
    branches: [
      branch({ name: "desktop-ui", is_current: true, created_at: t() - 1 * D, last_commit_at: t() - 1 * D, last_commit_msg: "scaffold react shell", ahead: 3, behind: 0 }),
      branch({ name: "main", created_from: null, created_at: null, last_commit_at: t() - 2 * D, last_commit_msg: "milestone 1: core and cli", merged: null, base_ref: null, ahead: null, behind: null }),
    ],
  },
  {
    id: 3, path: "/Users/dev/code/field-notes", name: "field-notes", default_branch: "main", current_branch: "main",
    dirty_files: 1, last_scanned_at: t() - 4 * 60, missing: false, remote: false, last_activity: t() - 12 * D,
    stashes: [
      { index: 0, message: "On main: half-finished tag filter", branch_hint: "main", created_at: t() - 15 * D },
      { index: 1, message: "WIP on search-index: 91bd2e0 try fuzzy match", branch_hint: "search-index", created_at: t() - 33 * D },
    ],
    branches: [
      branch({ name: "main", created_from: null, created_at: null, last_commit_at: t() - 12 * D, last_commit_msg: "fix typo in readme", merged: null, is_current: true, base_ref: "origin/main", upstream: "origin/main" }),
      branch({ name: "search-index", created_at: t() - 50 * D, last_commit_at: t() - 33 * D, last_commit_msg: "try fuzzy match", ahead: 4, behind: 6, created_from: null }),
    ],
  },
  { id: 4, path: "/Users/dev/code/old-prototype", name: "old-prototype", default_branch: null, current_branch: null, dirty_files: null, last_scanned_at: null, missing: false, remote: false, last_activity: null, stashes: [], branches: [] },
];

const delay = <T,>(v: T, ms = 250) => new Promise<T>((r) => setTimeout(() => r(v), ms));
const sorted = () => [...projects].sort((a, b) => (b.last_activity ?? 0) - (a.last_activity ?? 0));

export const mockApi: Api = {
  listProjects: () => delay(structuredClone(sorted()), 600),
  pickFolder: () => delay("/Users/dev/code/new-project"),
  async addRepository(path) {
    const name = path.split("/").pop() ?? "project";
    projects.push({ id: Date.now(), path, name, default_branch: "main", current_branch: "main", dirty_files: 0, last_scanned_at: t(), missing: false, remote: false, last_activity: t(), stashes: [], branches: [branch({ name: "main", is_current: true, merged: null, created_from: null, created_at: null, last_commit_at: t(), last_commit_msg: "initial commit" })] });
    return delay({ added: 1, existing: 0 });
  },
  scanAll() { projects = projects.map((p) => ({ ...p, last_scanned_at: t() })); return delay({ scanned: projects.length, failed: [] }, 700); },
  scanProject(id) { projects = projects.map((p) => (p.id === id ? { ...p, last_scanned_at: t() } : p)); return delay({ scanned: 1, failed: [] }, 500); },
  async activity(id) {
    const p = projects.find((x) => x.id === id);
    const ev: ActivityEvent[] = [];
    for (const b of p?.branches ?? []) {
      if (b.created_at) ev.push({ branch: b.name, kind: "branch_created", detail: b.created_from, at: b.created_at });
    }
    return delay(ev.sort((a, b) => b.at - a.at), 400);
  },
  async branchCommits(_id, b) {
    const authors = ["Sam Rivera", "Jo Park", "Alex Chen"];
    const msgs = ["add reminder schedule to invoice model", "fix rounding in tax lines", "stream rows instead of buffering", "remove basic auth middleware", "update dependencies", "wire up the export button", "initial commit"];
    const commits = msgs.map((summary, i) => ({ sha: `${i}`.repeat(40).slice(0, 40), short_sha: `${i}a1b2c3`.slice(0, 7), summary: `${summary} (${b})`, author: authors[i % 3], at: t() - (i * 2 + 1) * D }));
    const h: CommitHistory = { commits, truncated: false };
    return delay(h, 400);
  },
  async commitDetail(_id, sha) {
    return delay({ message: `Example change (${sha.slice(0, 7)})`, parent: "a".repeat(40), truncated: false, files: [{ path: "src/reminders.ts", previous_path: null, status: "modified", additions: 2, deletions: 1, patch: "@@ -1,3 +1,4 @@\n export const reminder = {\n-  enabled: false,\n+  enabled: true,\n+  daysBefore: 3,\n };" }] });
  },
  async githubStatus() {
    return delay({ configured: true, connected: gh.connected, login: gh.connected ? "octo-dev" : null, problem: null }, 300);
  },
  async githubConnectStart() {
    gh.polls = 0;
    return delay({ device_code: "mock", user_code: "WDJB-MJHT", verification_uri: "https://github.com/login/device", expires_in: 900, interval: 2 }, 300);
  },
  async githubConnectPoll() {
    gh.polls += 1;
    if (gh.polls < 3) return delay({ state: "pending" as const }, 200);
    gh.connected = true;
    return delay({ state: "connected" as const, login: "octo-dev" }, 200);
  },
  async githubDisconnect() {
    gh.connected = false;
    await delay(null, 200);
  },
  async githubRepos() {
    const mk = (full_name: string, priv: boolean, days: number, archived = false) => ({ full_name, private: priv, archived, description: null, pushed_at: t() - days * D, tracked: projects.some((p) => p.path === `github:${full_name}`) });
    return delay([mk("octo-dev/trail-site", false, 1), mk("acme/billing-core", true, 3), mk("acme/web", true, 9), mk("octo-dev/dotfiles", false, 40), mk("acme/legacy-admin", true, 400, true)], 600);
  },
  async githubTrack(fullName) {
    const id = Math.max(0, ...projects.map((p) => p.id)) + 1;
    projects = [...projects, { id, path: `github:${fullName}`, name: fullName, default_branch: "main", current_branch: null, dirty_files: null, last_scanned_at: t(), missing: false, remote: true, last_activity: t() - D, stashes: [], branches: [branch({ name: "main", created_from: null, created_at: null, merged: null, ahead: null, behind: null, base_ref: null, last_commit_msg: "initial work" })] }];
    return delay({ scanned: 1, failed: [] }, 500);
  },
  async removeProject(id) { projects = projects.filter((p) => p.id !== id); return delay(true, 150); },
};
