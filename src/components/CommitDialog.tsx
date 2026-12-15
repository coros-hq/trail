import { useEffect, useMemo, useState } from "react";
import { CommitChanges } from "./CommitChanges";
import { Copy, GitBranch, Search } from "lucide-react";
import { toast } from "sonner";
import { api } from "@/api";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import { ago, plural } from "@/fmt";
import type { CommitHistory, CommitInfo } from "@/types";

interface Props {
  repoId: number;
  branch: string | null;
  onClose: () => void;
}

const initials = (name: string) =>
  name.split(/\s+/).filter(Boolean).slice(0, 2).map((p) => p[0]?.toUpperCase()).join("") || "?";

/** Same author, same colour: a stable hash of the name picks one of the eight author tokens. */
function authorColor(name: string): { background: string; color: string } {
  let h = 0;
  for (const ch of name) h = (h * 31 + ch.charCodeAt(0)) >>> 0;
  const i = h % 8;
  return { background: `var(--author-${i}-bg)`, color: `var(--author-${i}-fg)` };
}

const dayKey = (ts: number) => {
  const d = new Date(ts * 1000);
  return `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`;
};

function dayLabel(ts: number): string {
  const now = Date.now() / 1000;
  if (dayKey(ts) === dayKey(now)) return "Today";
  if (dayKey(ts) === dayKey(now - 86400)) return "Yesterday";
  return new Date(ts * 1000).toLocaleDateString(undefined, { weekday: "long", month: "short", day: "numeric", year: new Date(ts * 1000).getFullYear() === new Date().getFullYear() ? undefined : "numeric" });
}

const clock = (ts: number) => new Date(ts * 1000).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });

/** Group commits (already newest first) by calendar day. */
function byDay(commits: CommitInfo[]): { key: string; label: string; items: CommitInfo[] }[] {
  const days: { key: string; label: string; items: CommitInfo[] }[] = [];
  for (const c of commits) {
    const key = dayKey(c.at);
    const last = days[days.length - 1];
    if (last?.key === key) last.items.push(c);
    else days.push({ key, label: dayLabel(c.at), items: [c] });
  }
  return days;
}

async function copySha(sha: string) {
  try {
    await navigator.clipboard.writeText(sha);
    toast(`Copied ${sha.slice(0, 7)}`);
  } catch {
    toast.error("Could not copy to the clipboard");
  }
}

/** Commit history of one branch: a vertical line of commits grouped by day, newest first. */
export function CommitDialog({ repoId, branch, onClose }: Props) {
  const [history, setHistory] = useState<CommitHistory | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [selectedCommit, setSelectedCommit] = useState<CommitInfo | null>(null);
  useEffect(() => setSelectedCommit(null), [repoId, branch]);
  const [query, setQuery] = useState("");

  useEffect(() => {
    if (!branch) return;
    let live = true;
    setHistory(null);
    setError(null);
    setQuery("");
    api.branchCommits(repoId, branch).then((h) => live && setHistory(h), (e) => live && setError(String(e)));
    return () => { live = false; };
  }, [repoId, branch, attempt]);

  const q = query.trim().toLowerCase();
  const shown = useMemo(
    () => (history ? history.commits.filter((c) => !q || c.summary.toLowerCase().includes(q) || c.author.toLowerCase().includes(q) || c.sha.startsWith(q)) : []),
    [history, q],
  );
  const days = useMemo(() => byDay(shown), [shown]);
  const latest = history?.commits[0]?.sha;
  const people = history ? new Set(history.commits.map((c) => c.author)).size : 0;

  return (
    <Dialog open={branch !== null} onOpenChange={(o) => !o && onClose()}>
      <DialogContent className={`commit-dialog flex flex-col gap-0 overflow-hidden p-0 ${selectedCommit ? "commit-dialog-changes h-[90dvh] sm:max-w-6xl" : "h-[min(44rem,88dvh)] sm:max-w-3xl"}`}>
        <DialogHeader className="gap-3 border-b px-5 py-4 pr-12">
          <div className="grid gap-1">
            <DialogTitle className="flex min-w-0 items-center gap-2 text-base tracking-tight">
              <GitBranch className="size-5 shrink-0 text-muted-foreground" aria-hidden="true" />
              <span className="truncate">{branch}</span>
            </DialogTitle>
            <DialogDescription className="text-xs">
              {selectedCommit ? "Commit changes" : history ? `${history.truncated ? "Latest " : ""}${plural(history.commits.length, "commit")} by ${plural(people, "person", "people")}, newest first.` : "Commit history, newest first."}
            </DialogDescription>
          </div>
          {!selectedCommit && <div className="relative">
            <Search className="pointer-events-none absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
            <Input type="search" name="commit-search" autoComplete="off" aria-label="Filter commits" placeholder="Filter by message, author or SHA" className="h-8 pl-8 text-xs shadow-none" value={query} onChange={(e) => setQuery(e.target.value)} disabled={!history} />
          </div>}
        </DialogHeader>

        {selectedCommit ? <CommitChanges key={selectedCommit.sha} repoId={repoId} commit={selectedCommit} onBack={() => setSelectedCommit(null)} /> : <div className="min-h-0 flex-1 overflow-y-auto px-5 pb-4">
          {error ? (
            <div role="alert" className="mt-5 grid justify-items-start gap-2 rounded-xl border border-dashed p-5">
              <h3 className="font-medium">Could not load commits</h3>
              <p className="text-muted-foreground">{error}</p>
              <Button variant="outline" size="sm" onClick={() => setAttempt((n) => n + 1)}>Try again</Button>
            </div>
          ) : !history ? (
            <div aria-busy="true" aria-label="Loading commits" className="mt-5 grid gap-3">
              {[0, 1, 2, 3, 4].map((i) => (
                <div key={i} className="flex items-center gap-3"><Skeleton className="size-8 shrink-0 rounded-full" /><Skeleton className="h-14 flex-1" /></div>
              ))}
            </div>
          ) : history.commits.length === 0 ? (
            <p className="mt-5 text-muted-foreground">This branch has no commits.</p>
          ) : days.length === 0 ? (
            <p className="mt-5 text-muted-foreground">No commit matches “{query}”.</p>
          ) : (
            <>
              {/* One continuous rail connects the date groups and author markers. */}
              <ol className="commit-timeline">
                {days.map((day) => (
                  <li key={day.key} className="relative">
                    <h3 className="commit-day"><span>{day.label}</span><span className="font-normal text-muted-foreground">{plural(day.items.length, "commit")}</span></h3>
                    <ul className="grid">
                      {day.items.map((c) => {
                        const isLatest = c.sha === latest;
                        return (
                          <li key={c.sha} className="commit-row">
                            <span aria-hidden="true" style={authorColor(c.author)} className="commit-avatar">{initials(c.author)}</span>
                            <div className="commit-entry">
                              <button type="button" className="grid min-w-0 flex-1 cursor-pointer gap-0.5 rounded-sm text-left hover:text-[var(--selection)]" onClick={() => setSelectedCommit(c)} aria-label={`View changes in ${c.short_sha}: ${c.summary}`}>
                                <p className="flex min-w-0 items-center gap-2 text-[13px] font-medium leading-snug">
                                  <span className="line-clamp-2 break-words" title={c.summary}>{c.summary || "No message"}</span>
                                  {isLatest && <Badge variant="secondary" className="commit-latest shrink-0">Latest</Badge>}
                                </p>
                                <p className="truncate text-xs text-muted-foreground">
                                  <span className="text-foreground/80">{c.author}</span><span aria-hidden="true" className="px-1.5">·</span><time dateTime={new Date(c.at * 1000).toISOString()} title={`${clock(c.at)}, ${ago(c.at)}`}>{clock(c.at)}</time>
                                </p>
                              </button>
                              <Button variant="ghost" size="sm" className="commit-copy shrink-0 font-mono text-[11px] text-muted-foreground" onClick={() => void copySha(c.sha)} aria-label={`Copy commit ${c.short_sha}`} title="Copy full SHA">
                                {c.short_sha} <Copy />
                              </Button>
                            </div>
                          </li>
                        );
                      })}
                    </ul>
                  </li>
                ))}
              </ol>
              {history.truncated && !q && <p className="mt-5 text-xs text-muted-foreground">Showing the latest {history.commits.length}. Older commits are not loaded.</p>}
            </>
          )}
        </div>}
        {!selectedCommit && history && <footer className="flex items-center justify-between gap-3 border-t px-5 py-2.5 text-xs text-muted-foreground">
          <span role="status">{q ? `${shown.length} of ${history.commits.length} commits` : plural(history.commits.length, "commit")}</span>
          <span>Newest first</span>
        </footer>}
      </DialogContent>
    </Dialog>
  );
}
