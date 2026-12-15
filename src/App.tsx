import { useCallback, useEffect, useState } from "react";
import { toast } from "sonner";
import { api } from "@/api";
import { AppSidebar } from "@/components/AppSidebar";
import { LoadFailed, MainSkeleton, Welcome } from "@/components/Empty";
import { ProjectView } from "@/components/ProjectView";
import { SettingsPage } from "@/components/SettingsPage";
import { SidebarInset, SidebarProvider } from "@/components/ui/sidebar";
import { Toaster } from "@/components/ui/sonner";
import { plural } from "@/fmt";
import { go, goSettings, setPaging, useRoute } from "@/route";
import type { Project, ScanReport } from "@/types";

interface Notice { text: string; bad?: boolean }

function describeScan(r: ScanReport): Notice {
  if (r.failed.length === 0) return { text: `Scanned ${plural(r.scanned, "project")}` };
  const first = r.failed[0];
  return { text: `Scanned ${r.scanned}, ${r.failed.length} failed: ${first.name} (${first.error})`, bad: true };
}

function say(n: Notice) {
  if (n.bad) toast.error(n.text, { duration: 9000 });
  else toast(n.text);
}

export default function App() {
  const route = useRoute();
  const [projects, setProjects] = useState<Project[] | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [busy, setBusy] = useState<"scan" | "add" | null>(null);
  const [open, setOpen] = useState(() => innerWidth >= 960);
  const [focusedBranch, setFocusedBranch] = useState<string | null>(null);

  const reload = useCallback(async () => {
    try {
      setProjects(await api.listProjects());
      setLoadError(null);
    } catch (e) {
      setLoadError(String(e));
    }
  }, []);

  const run = useCallback(async (kind: "scan" | "add", work: () => Promise<Notice | null>) => {
    setBusy(kind);
    try {
      const n = await work();
      await reload();
      if (n) say(n);
    } catch (e) {
      say({ text: String(e), bad: true });
    } finally {
      setBusy(null);
    }
  }, [reload]);

  // Scan when the app opens (there is no background service), but show stored data first.
  useEffect(() => {
    void (async () => {
      await reload();
      await run("scan", async () => { await api.scanAll(); return null; });
    })();
  }, [reload, run]);

  const selected = projects?.find((p) => p.id === route.projectId) ?? projects?.[0] ?? null;
  useEffect(() => setFocusedBranch(null), [selected?.id]);

  const addRepository = () =>
    void run("add", async () => {
      const path = await api.pickFolder();
      if (!path) return null;
      const r = await api.addRepository(path);
      return { text: r.added > 0 ? `Added ${plural(r.added, "project")}` : "Already tracked" };
    });

  const scanAll = () => void run("scan", async () => describeScan(await api.scanAll()));
  const lastScan = projects?.reduce<number | null>((m, p) => (p.last_scanned_at ? Math.max(m ?? 0, p.last_scanned_at) : m), null) ?? null;

  return (
    <SidebarProvider open={open} onOpenChange={setOpen}>
      <AppSidebar
        projects={projects}
        selectedId={selected?.id ?? null}
        focusedBranch={focusedBranch}
        view={route.view}
        onSelect={(id) => go(id)}
        onSelectBranch={(name) => {
          if (selected) go(selected.id, "branches");
          setFocusedBranch(name);
        }}
        onAdd={addRepository}
        onOpenSettings={goSettings}
      />

      <SidebarInset className="min-w-0 overflow-hidden border md:peer-data-[variant=inset]:h-[calc(100svh-1rem)] md:peer-data-[variant=inset]:min-h-0 md:peer-data-[variant=inset]:shadow-none">
        <div className="min-h-0 flex-1 overflow-y-auto [&>.project-workspace]:min-h-full">
        {route.view === "settings" ? (
          <SettingsPage scanning={busy === "scan"} lastScan={lastScan} onScanAll={scanAll} sidebarHidden={!open} />
        ) : loadError && !projects ? (
          <LoadFailed message={loadError} onRetry={() => void reload()} />
        ) : projects === null ? (
          <MainSkeleton />
        ) : selected === null ? (
          <Welcome onAdd={addRepository} busy={busy === "add"} />
        ) : (
          <ProjectView
            key={selected.id}
            project={selected}
            tab={route.tab}
            focusedBranch={focusedBranch}
            paging={{ page: route.page, size: route.size, onChange: (page, size) => setPaging(selected.id, route.tab, page, size) }}
            sidebarHidden={!open}
            scanning={busy === "scan"}
            onScan={() => void run("scan", async () => describeScan(await api.scanProject(selected.id)))}
            onRemove={() => void run("add", async () => { await api.removeProject(selected.id); return { text: `Removed ${selected.name} from Trail` }; })}
          />
        )}
        </div>
      </SidebarInset>

      <Toaster />
    </SidebarProvider>
  );
}
