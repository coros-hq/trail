import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Check, Copy, ExternalLink, Lock, Search } from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { toast } from "sonner";
import { api } from "@/api";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import { ago } from "@/fmt";
import type { DeviceCode, GithubStatus, RemoteRepo } from "@/types";

async function openExternal(url: string) {
  try {
    await openUrl(url);
  } catch {
    window.open(url, "_blank", "noopener"); // plain browser during UI development
  }
}

/** Optional GitHub connection: sign in with the device flow, then pick repositories to track. Read-only. */
export function GithubCard({ onChanged }: { onChanged: () => void | Promise<void> }) {
  const [status, setStatus] = useState<GithubStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [code, setCode] = useState<DeviceCode | null>(null);
  const [copied, setCopied] = useState(false);
  const [repos, setRepos] = useState<RemoteRepo[] | null>(null);
  const [loadingRepos, setLoadingRepos] = useState(false);
  const [query, setQuery] = useState("");
  const [tracking, setTracking] = useState<string | null>(null);
  const cancelled = useRef(false);

  const refresh = useCallback(async () => {
    try {
      setStatus(await api.githubStatus());
    } catch (e) {
      setError(String(e));
    }
  }, []);

  useEffect(() => {
    cancelled.current = false;
    void refresh();
    return () => { cancelled.current = true; };
  }, [refresh]);

  const poll = useCallback(async (c: DeviceCode) => {
    let wait = c.interval;
    const deadline = Date.now() + c.expires_in * 1000;
    while (!cancelled.current && Date.now() < deadline) {
      await new Promise((r) => setTimeout(r, wait * 1000));
      if (cancelled.current) return;
      try {
        const r = await api.githubConnectPoll(c.device_code);
        if (r.state === "connected") {
          setCode(null);
          toast(`Connected to GitHub as ${r.login}`);
          await refresh();
          return;
        }
        if (r.state === "slow_down") wait += 5;
        if (r.state === "denied") { setCode(null); setError("Access was denied on GitHub."); return; }
        if (r.state === "expired") break;
      } catch (e) {
        setCode(null);
        setError(String(e));
        return;
      }
    }
    if (!cancelled.current) { setCode(null); setError("The code expired. Start again."); }
  }, [refresh]);

  const connect = async () => {
    setError(null);
    try {
      const c = await api.githubConnectStart();
      setCode(c);
      void openExternal(c.verification_uri);
      void poll(c);
    } catch (e) {
      setError(String(e));
    }
  };

  const cancel = () => {
    cancelled.current = true;
    setCode(null);
    setTimeout(() => { cancelled.current = false; }, 0);
  };

  const disconnect = async () => {
    try {
      await api.githubDisconnect();
      setRepos(null);
      setQuery("");
      toast("Disconnected from GitHub");
      await refresh();
    } catch (e) {
      setError(String(e));
    }
  };

  const browse = async () => {
    setLoadingRepos(true);
    setError(null);
    try {
      setRepos(await api.githubRepos());
    } catch (e) {
      setError(String(e));
    } finally {
      setLoadingRepos(false);
    }
  };

  const track = async (r: RemoteRepo) => {
    setTracking(r.full_name);
    try {
      const rep = await api.githubTrack(r.full_name);
      setRepos((list) => list?.map((x) => (x.full_name === r.full_name ? { ...x, tracked: true } : x)) ?? null);
      await onChanged();
      if (rep.failed.length) toast.error(`Added ${r.full_name}, but the first scan failed: ${rep.failed[0].error}`, { duration: 9000 });
      else toast(`Now tracking ${r.full_name}`);
    } catch (e) {
      toast.error(String(e), { duration: 9000 });
    } finally {
      setTracking(null);
    }
  };

  const shown = useMemo(() => {
    const q = query.trim().toLowerCase();
    return repos?.filter((r) => !q || r.full_name.toLowerCase().includes(q)) ?? [];
  }, [repos, query]);

  const copy = async (text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      toast.error("Could not copy to the clipboard");
    }
  };

  return (
    <Card className="shadow-none">
      <CardHeader>
        <CardTitle>GitHub</CardTitle>
        <CardDescription>
          Optional. Connect to track repositories you do not have on this computer, including private and organisation ones. Trail only reads from GitHub and never changes anything there.
        </CardDescription>
      </CardHeader>
      <CardContent className="grid gap-4">
        {error && <p role="alert" className="rounded-lg border border-destructive/40 bg-destructive/10 px-3 py-2 text-destructive">{error}</p>}

        {!status ? (
          <Skeleton className="h-9 w-40" />
        ) : code ? (
          <div className="grid max-w-md gap-3 rounded-xl border p-4">
            <p>Enter this code on GitHub to approve Trail. This page keeps checking.</p>
            <div className="flex items-center gap-2">
              <code className="rounded-lg bg-muted px-3 py-2 font-mono text-2xl font-semibold tracking-wide">{code.user_code}</code>
              <Button variant="outline" size="icon" className="size-9" aria-label="Copy code" onClick={() => void copy(code.user_code)}>{copied ? <Check /> : <Copy />}</Button>
            </div>
            <div className="flex items-center gap-2">
              <Button variant="outline" size="sm" onClick={() => void openExternal(code.verification_uri)}><ExternalLink /> Open GitHub</Button>
              <Button variant="ghost" size="sm" onClick={cancel}>Cancel</Button>
            </div>
          </div>
        ) : !status.connected ? (
          <div className="grid justify-items-start gap-2">
            <Button onClick={() => void connect()} disabled={!status.configured}>Connect GitHub</Button>
            {!status.configured && (
              <p className="max-w-prose text-sm text-muted-foreground">
                This build has no GitHub client id. Create a GitHub OAuth App with device flow enabled, then start Trail with <code className="font-mono text-xs">TRAIL_GITHUB_CLIENT_ID</code> set to its client id.
              </p>
            )}
          </div>
        ) : (
          <>
            <div className="flex flex-wrap items-center gap-3">
              <p>{status.login ? <>Connected as <b className="font-medium">{status.login}</b></> : "Connected"}</p>
              <Button variant="outline" size="sm" onClick={() => void disconnect()}>Disconnect</Button>
              {repos === null && <Button size="sm" onClick={() => void browse()} disabled={loadingRepos}>{loadingRepos ? "Loading" : "Browse repositories"}</Button>}
            </div>
            {status.problem && <p role="alert" className="text-sm text-destructive">{status.problem}</p>}

            {loadingRepos && <div aria-busy="true" className="grid gap-2">{[0, 1, 2].map((i) => <Skeleton key={i} className="h-12" />)}</div>}
            {repos && (
              <div className="grid gap-2">
                <div className="relative max-w-sm">
                  <Search className="pointer-events-none absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
                  <Input type="search" name="repo-search" autoComplete="off" aria-label="Filter repositories" placeholder="Filter repositories" className="h-9 pl-8" value={query} onChange={(e) => setQuery(e.target.value)} />
                </div>
                <ul className="max-h-80 divide-y overflow-y-auto rounded-xl border">
                  {shown.length === 0 && <li className="px-4 py-3 text-muted-foreground">{repos.length === 0 ? "No repositories found." : `No repository matches “${query}”.`}</li>}
                  {shown.map((r) => (
                    <li key={r.full_name} className="flex items-center gap-3 px-4 py-2.5">
                      <div className="grid min-w-0 flex-1 gap-0.5">
                        <p className="flex min-w-0 items-center gap-2">
                          <span className="truncate font-medium">{r.full_name}</span>
                          {r.private && <Badge variant="secondary"><Lock /> Private</Badge>}
                          {r.archived && <Badge variant="secondary">Archived</Badge>}
                        </p>
                        {r.pushed_at && <p className="text-xs text-muted-foreground">Pushed {ago(r.pushed_at)}</p>}
                      </div>
                      {r.tracked ? (
                        <span className="flex items-center gap-1 text-sm text-muted-foreground"><Check className="size-4" /> Tracked</span>
                      ) : (
                        <Button variant="outline" size="sm" disabled={tracking !== null} onClick={() => void track(r)}>{tracking === r.full_name ? "Adding" : "Track"}</Button>
                      )}
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </>
        )}
      </CardContent>
    </Card>
  );
}
