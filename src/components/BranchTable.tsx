import { useState } from "react";
import type { ColumnDef } from "@tanstack/react-table";
import { GitBranch, History } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ago, shortDate } from "@/fmt";
import type { BranchView, Project } from "@/types";
import { CommitDialog } from "./CommitDialog";
import { DataTable, type Paging } from "./data-table";

interface Props {
  project: Project;
  focusedBranch: string | null;
  paging: Paging;
}

export function BranchTable({ project, focusedBranch, paging }: Props) {
  const [historyOf, setHistoryOf] = useState<string | null>(null);
  const columns: ColumnDef<BranchView>[] = [
    {
      id: "name",
      accessorFn: (b) => b.name,
      header: "Branch",
      cell: ({ row }) => {
        const b = row.original;
        return (
          <div className="flex min-w-0 items-center gap-2">
            <GitBranch className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
            <span className="truncate font-medium" title={b.name}>{b.name}</span>
            {b.is_current && <Badge variant="success">current</Badge>}
            {project.default_branch === b.name && <Badge variant="info">default</Badge>}
          </div>
        );
      },
    },
    {
      id: "status",
      // Active branches sort ahead of merged ones.
      accessorFn: (b) => (b.merged === true ? 1 : 0),
      header: "Status",
      cell: ({ row }) => {
        const b = row.original;
        if (b.merged) return <Badge variant="merged">Merged</Badge>;
        // On GitHub only the first branches are compared; the rest stay unknown rather than guessed.
        if (project.remote && b.merged === null && b.name !== project.default_branch) return <Badge variant="secondary">Unknown</Badge>;
        return <Badge variant="warning">Active</Badge>;
      },
    },
    {
      id: "created",
      enableSorting: false,
      header: "Created",
      cell: ({ row }) => {
        const b = row.original;
        if (b.created_at && b.created_from) return <span className="block truncate">from <span className="font-medium text-foreground">{b.created_from}</span>, {shortDate(b.created_at)}</span>;
        if (b.created_at) return <span>{shortDate(b.created_at)}, source unknown</span>;
        return <span className="text-muted-foreground">unknown</span>;
      },
    },
    {
      id: "last_commit",
      accessorFn: (b) => b.last_commit_at,
      header: "Last commit",
      sortDescFirst: true,
      cell: ({ row }) => (
        <div className="grid min-w-0">
          <span className="truncate" title={row.original.last_commit_msg}>{row.original.last_commit_msg || "No message"}</span>
          <span className="text-xs text-muted-foreground">{ago(row.original.last_commit_at)}</span>
        </div>
      ),
    },
    {
      id: "base",
      enableSorting: false,
      header: "Against base",
      cell: ({ row }) => {
        const b = row.original;
        if (b.base_ref && b.ahead !== null && b.behind !== null) {
          return (
            <div className="grid min-w-0">
              <span className="whitespace-nowrap tabular-nums">{b.ahead} ahead, {b.behind} behind</span>
              <span className="truncate text-xs text-muted-foreground" title={b.base_ref}>{b.base_ref}</span>
            </div>
          );
        }
        return <span className="text-muted-foreground">{b.upstream || project.remote ? "Unknown" : "No upstream"}</span>;
      },
    },
    {
      id: "actions",
      enableSorting: false,
      header: () => <span className="sr-only">Actions</span>,
      cell: ({ row }) => (
        <div className="flex justify-end">
          <Button variant="outline" size="sm" onClick={() => setHistoryOf(row.original.name)} aria-label={`View commit history of ${row.original.name}`}>
            <History /> Commits
          </Button>
        </div>
      ),
    },
  ];

  if (project.branches.length === 0) {
    return (
      <div className="grid justify-items-start gap-1 rounded-xl border border-dashed p-6">
        <h3 className="font-medium">No branches read yet</h3>
        <p className="max-w-prose text-muted-foreground">Scan this project and its branches appear here with where they came from.</p>
      </div>
    );
  }

  return (
    <>
    <DataTable
      columns={columns}
      data={project.branches}
      paging={paging}
      noun="branches"
      getRowId={(b) => b.name}
      initialSorting={[{ id: "status", desc: false }]}
      focusId={focusedBranch}
    />
    <CommitDialog repoId={project.id} branch={historyOf} onClose={() => setHistoryOf(null)} />
    </>
  );
}
