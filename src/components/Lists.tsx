import { useEffect, useState } from "react";
import type { ColumnDef } from "@tanstack/react-table";
import { api } from "@/api";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { ago, shortDate } from "@/fmt";
import type { ActivityEvent, Project, Stash } from "@/types";
import { DataTable, type Paging } from "./data-table";

const stashColumns: ColumnDef<Stash>[] = [
  { id: "stash", enableSorting: false, header: "Stash", cell: ({ row }) => <span className="font-mono text-xs">stash@{`{${row.original.index}}`}</span> },
  { id: "branch", enableSorting: false, header: "On branch", cell: ({ row }) => row.original.branch_hint ?? <span className="text-muted-foreground">unknown</span> },
  { id: "message", enableSorting: false, header: "Message", cell: ({ row }) => <span className="block max-w-[28rem] truncate" title={row.original.message}>{row.original.message}</span> },
  { id: "saved", accessorFn: (s) => s.created_at, header: "Saved", sortDescFirst: true, cell: ({ row }) => <span className="text-muted-foreground">{ago(row.original.created_at)}</span> },
];

export function StashTable({ project, paging }: { project: Project; paging: Paging }) {
  if (project.stashes.length === 0) {
    return (
      <div className="grid justify-items-start gap-1 rounded-xl border border-dashed p-6">
        <h3 className="font-medium">No stashes</h3>
        <p className="max-w-prose text-muted-foreground">{project.remote ? "Stashes only exist on your own computer, so GitHub projects have none." : "When you stash work in this repository, it is listed here so it does not get lost."}</p>
      </div>
    );
  }
  return <DataTable columns={stashColumns} data={project.stashes} paging={paging} noun="stashes" getRowId={(s) => String(s.index)} />;
}

export function ActivityTrail({ project }: { project: Project }) {
  const [events, setEvents] = useState<ActivityEvent[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let live = true;
    setEvents(null);
    setError(null);
    api.activity(project.id).then((e) => live && setEvents(e), (e) => live && setError(String(e)));
    return () => { live = false; };
  }, [project.id, project.last_activity, project.last_scanned_at, attempt]);

  if (error) {
    return (
      <div role="alert" className="grid justify-items-start gap-2 rounded-xl border border-dashed p-6">
        <h3 className="font-medium">Could not load activity</h3>
        <p className="text-muted-foreground">{error}</p>
        <Button variant="outline" size="sm" onClick={() => setAttempt((n) => n + 1)}>Try again</Button>
      </div>
    );
  }
  if (!events) {
    return <div aria-busy="true" aria-label="Loading activity" className="grid gap-2">{[1, 2, 3].map((i) => <Skeleton key={i} className="h-11 w-full" />)}</div>;
  }
  if (events.length === 0) {
    return (
      <div className="grid justify-items-start gap-1 rounded-xl border border-dashed p-6">
        <h3 className="font-medium">No activity yet</h3>
        <p className="max-w-prose text-muted-foreground">Branches created or deleted are recorded here once the project is scanned.</p>
      </div>
    );
  }
  return (
    <ol className="grid gap-4 border-l pl-4">
      {events.map((e, i) => (
        <li key={i} className="grid grid-cols-[7.5rem_minmax(0,1fr)] items-baseline gap-4 text-muted-foreground">
          <span className="tabular-nums" title={shortDate(e.at)}>{ago(e.at)}</span>
          <span>
            {e.kind === "note" && <>Next step on <b className="font-medium text-foreground">{e.branch}</b>: {e.detail}</>}
            {e.kind === "branch_created" && <>Branch <b className="font-medium text-foreground">{e.branch}</b> created{e.detail ? <> from {e.detail}</> : null}</>}
            {e.kind === "branch_deleted" && <>Branch <b className="font-medium text-foreground">{e.branch}</b> deleted</>}
          </span>
        </li>
      ))}
    </ol>
  );
}
