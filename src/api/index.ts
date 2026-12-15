import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type { ActivityEvent, AddResult, CommitDetail, CommitHistory, ConnectPoll, DeviceCode, GithubStatus, Project, RemoteRepo, ScanReport } from "../types";

export interface Api {
  listProjects(): Promise<Project[]>;
  /** Opens the native folder picker. Resolves to null if cancelled. */
  pickFolder(): Promise<string | null>;
  addRepository(path: string): Promise<AddResult>;
  scanAll(): Promise<ScanReport>;
  scanProject(repoId: number): Promise<ScanReport>;
  activity(repoId: number): Promise<ActivityEvent[]>;
  branchCommits(repoId: number, branch: string): Promise<CommitHistory>;
  commitDetail(repoId: number, sha: string): Promise<CommitDetail>;
  removeProject(repoId: number): Promise<boolean>;
  githubStatus(): Promise<GithubStatus>;
  githubConnectStart(): Promise<DeviceCode>;
  githubConnectPoll(deviceCode: string): Promise<ConnectPoll>;
  githubDisconnect(): Promise<void>;
  githubRepos(): Promise<RemoteRepo[]>;
  githubTrack(fullName: string): Promise<ScanReport>;
}

const tauriApi: Api = {
  listProjects: () => invoke("list_projects"),
  async pickFolder() {
    const picked = await open({ directory: true, multiple: false, title: "Choose a repository or a folder of repositories" });
    return typeof picked === "string" ? picked : null;
  },
  addRepository: (path) => invoke("add_repository", { path }),
  scanAll: () => invoke("scan_all"),
  scanProject: (repoId) => invoke("scan_project", { repoId }),
  activity: (repoId) => invoke("project_activity", { repoId }),
  branchCommits: (repoId, branch) => invoke("branch_commits", { repoId, branch }),
  commitDetail: (repoId, sha) => invoke("commit_detail", { repoId, sha }),
  removeProject: (repoId) => invoke("remove_project", { repoId }),
  githubStatus: () => invoke("github_status"),
  githubConnectStart: () => invoke("github_connect_start"),
  githubConnectPoll: (deviceCode) => invoke("github_connect_poll", { deviceCode }),
  githubDisconnect: () => invoke("github_disconnect"),
  githubRepos: () => invoke("github_repos"),
  githubTrack: (fullName) => invoke("github_track", { fullName }),
};

// In a plain browser (`pnpm dev`) there is no Tauri backend. Dev builds fall back to
// fixture data so the UI can be designed and checked; production builds never include it.
let resolved: Promise<Api> | null = null;
function impl(): Promise<Api> {
  resolved ??= "__TAURI_INTERNALS__" in window
    ? Promise.resolve(tauriApi)
    : import.meta.env.DEV
      ? import("./mock").then((m) => m.mockApi)
      : Promise.resolve(tauriApi);
  return resolved;
}

export const api: Api = {
  listProjects: () => impl().then((a) => a.listProjects()),
  pickFolder: () => impl().then((a) => a.pickFolder()),
  addRepository: (p) => impl().then((a) => a.addRepository(p)),
  scanAll: () => impl().then((a) => a.scanAll()),
  scanProject: (id) => impl().then((a) => a.scanProject(id)),
  activity: (id) => impl().then((a) => a.activity(id)),
  branchCommits: (id, b) => impl().then((a) => a.branchCommits(id, b)),
  commitDetail: (id, sha) => impl().then((a) => a.commitDetail(id, sha)),
  removeProject: (id) => impl().then((a) => a.removeProject(id)),
  githubStatus: () => impl().then((a) => a.githubStatus()),
  githubConnectStart: () => impl().then((a) => a.githubConnectStart()),
  githubConnectPoll: (c) => impl().then((a) => a.githubConnectPoll(c)),
  githubDisconnect: () => impl().then((a) => a.githubDisconnect()),
  githubRepos: () => impl().then((a) => a.githubRepos()),
  githubTrack: (n) => impl().then((a) => a.githubTrack(n)),
};
