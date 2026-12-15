import { useState } from "react";
import { Clock, FolderGit2, GitBranch, RefreshCw, Trash2, TriangleAlert } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { SidebarTrigger } from "@/components/ui/sidebar";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { ago } from "@/fmt";
import { go } from "@/route";
import type { Project, Tab } from "@/types";
import { BranchTable } from "./BranchTable";
import type { Paging } from "./data-table";
import { ActivityTrail, StashTable } from "./Lists";

interface Props {
  project: Project;
  tab: Tab;
  focusedBranch: string | null;
  paging: Paging;
  sidebarHidden: boolean;
  scanning: boolean;
  onScan: () => void;
  onRemove: () => void;
}

export function ProjectView({ project: p, tab, focusedBranch, paging, sidebarHidden, scanning, onScan, onRemove }: Props) {
  const [confirming, setConfirming] = useState(false);
  const lastCommit = p.branches.reduce<number | null>((m, b) => Math.max(m ?? 0, b.last_commit_at), null);

  const stats: { label: string; value: string | number }[] = [
    { label: "Uncommitted files", value: p.dirty_files ?? "n/a" },
    { label: "Stashes", value: p.stashes.length },
    { label: "Last commit", value: lastCommit ? ago(lastCommit) : "none" },
    { label: "Last scanned", value: p.last_scanned_at ? ago(p.last_scanned_at) : "never" },
  ];

  return (
    <div className="project-workspace">
      <header className="project-header flex items-center gap-3">
        {sidebarHidden && <SidebarTrigger className="-ml-1" />}
        <span className="project-symbol" aria-hidden="true"><FolderGit2 className="size-5" /></span>
        <div className="min-w-0 flex-1">
          <h1 className="truncate text-xl font-semibold tracking-tight">{p.name}</h1>
          <p className="truncate font-mono text-xs text-muted-foreground" title={p.path}>{p.remote ? p.path.replace(/^github:/, "github.com/") : p.path}</p>
        </div>
        <div className="project-actions ml-auto flex items-center gap-2">
          {confirming ? (
            <>
              <span className="text-sm text-muted-foreground">Forget this project? Your repository is not touched.</span>
              <Button variant="destructive" size="sm" onClick={() => { setConfirming(false); onRemove(); }}>Remove</Button>
              <Button variant="outline" size="sm" onClick={() => setConfirming(false)}>Keep</Button>
            </>
          ) : (
            <>
              <Button variant="outline" size="sm" onClick={onScan} disabled={scanning}><RefreshCw className={scanning ? "animate-spin" : undefined} /> {scanning ? "Scanning" : "Scan project"}</Button>
              <Button variant="outline" size="icon" className="size-8" onClick={() => setConfirming(true)} aria-label={`Remove ${p.name} from Trail`}><Trash2 /></Button>
            </>
          )}
        </div>
      </header>

      <div className="project-body">

        {p.missing && (
          <p role="alert" className="mb-5 flex items-start gap-2 rounded-lg border border-destructive/40 bg-destructive/10 px-3 py-2 text-destructive">
            <TriangleAlert className="mt-0.5 size-4 shrink-0" /> {p.remote ? "GitHub cannot find this repository, or your sign-in cannot see it. Check it still exists and that GitHub is connected, then scan again." : "This folder is gone or is no longer a git repository. Restore it and scan again, or remove it from Trail."}
          </p>
        )}
        {!p.missing && p.last_scanned_at === null && (
          <p className="mb-5 flex items-start gap-2 rounded-lg border px-3 py-2 text-muted-foreground">
            <Clock className="mt-0.5 size-4 shrink-0" /> Not scanned yet. Scan to read its branches.
          </p>
        )}

        <dl aria-label="Working tree" className="working-tree">
          {stats.map((s) => (
            <div key={s.label}>
              <dt>{s.label}</dt>
              <dd>{s.value}</dd>
            </div>
          ))}
        </dl>

        <Tabs className="workspace-tabs" value={tab} onValueChange={(v) => go(p.id, v as Tab)}>
          <TabsList variant="line">
            <TabsTrigger value="branches">Branches <Badge variant="secondary" className="tabular-nums">{p.branches.length}</Badge></TabsTrigger>
            <TabsTrigger value="stashes">Stashes <Badge variant="secondary" className="tabular-nums">{p.stashes.length}</Badge></TabsTrigger>
            <TabsTrigger value="activity">Activity</TabsTrigger>
          </TabsList>
          <TabsContent value="branches" className="mt-1"><BranchTable project={p} focusedBranch={focusedBranch} paging={paging} /></TabsContent>
          <TabsContent value="stashes" className="mt-1"><StashTable project={p} paging={paging} /></TabsContent>
          <TabsContent value="activity" className="mt-1"><ActivityTrail project={p} /></TabsContent>
        </Tabs>
      </div>
      <footer className="workspace-status">
        <GitBranch aria-hidden="true" /><span className="font-mono">{p.current_branch ?? p.default_branch ?? "No branch"}</span>
        <span className="ml-auto flex items-center gap-2"><Clock aria-hidden="true" />{scanning ? "Scanning repository…" : p.last_scanned_at ? `Last scanned ${ago(p.last_scanned_at)}` : "Not scanned yet"}</span>
      </footer>
    </div>
  );
}
