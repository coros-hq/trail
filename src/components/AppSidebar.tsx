import { useEffect, useMemo, useRef, useState } from "react";
import { Cloud, Folder, GitBranch, Plus, Search, Settings } from "lucide-react";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarInput,
  SidebarMenu,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSkeleton,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
  SidebarTrigger,
} from "@/components/ui/sidebar";
import type { Project } from "@/types";
import { Mark } from "./Mark";

interface Props {
  projects: Project[] | null;
  selectedId: number | null;
  focusedBranch: string | null;
  view: "project" | "settings";
  onSelect: (id: number) => void;
  onSelectBranch: (name: string) => void;
  onAdd: () => void;
  onOpenSettings: () => void;
}

export function AppSidebar({ projects, selectedId, focusedBranch, view, onSelect, onSelectBranch, onAdd, onOpenSettings }: Props) {
  const [query, setQuery] = useState("");
  const searchRef = useRef<HTMLInputElement>(null);

  // "/" jumps to the project search, like most tools.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (e.key === "/" && !/INPUT|TEXTAREA/.test(el.tagName)) {
        e.preventDefault();
        searchRef.current?.focus();
      }
    };
    addEventListener("keydown", onKey);
    return () => removeEventListener("keydown", onKey);
  }, []);

  const shown = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!projects) return null;
    return q ? projects.filter((p) => p.name.toLowerCase().includes(q) || p.path.toLowerCase().includes(q)) : projects;
  }, [projects, query]);

  return (
    <Sidebar variant="inset" collapsible="offcanvas" aria-label="Projects">
      <SidebarHeader className="gap-3">
        <div className="flex items-center justify-between pl-2">
          <span className="flex items-center gap-2 text-base font-semibold tracking-tight"><Mark /> Trail</span>
          <SidebarTrigger />
        </div>
        <div className="relative">
          <Search className="pointer-events-none absolute left-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" aria-hidden="true" />
          <SidebarInput ref={searchRef} type="search" name="project-search" autoComplete="off" placeholder="Search projects" aria-label="Search projects" className="h-9 pl-8 pr-8" value={query} onChange={(e) => setQuery(e.target.value)} />
          <kbd aria-hidden="true" className="pointer-events-none absolute right-2 top-1/2 -translate-y-1/2 rounded border px-1.5 font-mono text-xs text-muted-foreground">/</kbd>
        </div>
      </SidebarHeader>

      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel>Projects <span className="ml-2 font-mono text-[10px]">{projects?.length ?? ""}</span></SidebarGroupLabel>
          <SidebarGroupContent>
            <SidebarMenu>
              {shown === null && [0, 1, 2, 3].map((i) => <SidebarMenuItem key={i}><SidebarMenuSkeleton showIcon /></SidebarMenuItem>)}
              {shown?.length === 0 && (
                <li className="px-2 py-1.5 text-sm text-muted-foreground">{query ? `No project matches “${query}”.` : "Nothing here yet."}</li>
              )}
              {shown?.map((p) => {
                const open = view === "project" && p.id === selectedId;
                return (
                  <SidebarMenuItem key={p.id}>
                    <SidebarMenuButton isActive={open} aria-expanded={open} onClick={() => onSelect(p.id)}>
                      {p.remote ? <Cloud /> : <Folder />}
                      <span>{p.name}</span>
                      {p.missing && <span className="sr-only">Folder missing</span>}
                    </SidebarMenuButton>
                    <SidebarMenuBadge>{p.branches.length}</SidebarMenuBadge>
                    {open && (
                      <SidebarMenuSub>
                        {p.branches.map((b) => (
                          <SidebarMenuSubItem key={b.name}>
                            <SidebarMenuSubButton asChild isActive={focusedBranch === b.name}>
                              <button type="button" className={b.is_current ? "font-medium text-sidebar-accent-foreground" : undefined} onClick={() => onSelectBranch(b.name)}>
                                <GitBranch />
                                <span>{b.name}</span>
                                {b.is_current && <span className="sr-only">Checked out</span>}
                              </button>
                            </SidebarMenuSubButton>
                          </SidebarMenuSubItem>
                        ))}
                        {p.branches.length === 0 && <li className="px-2 py-1 text-xs text-muted-foreground">No branches read yet.</li>}
                      </SidebarMenuSub>
                    )}
                  </SidebarMenuItem>
                );
              })}
            </SidebarMenu>
          </SidebarGroupContent>
        </SidebarGroup>
      </SidebarContent>

      <SidebarFooter>
        <SidebarMenuButton onClick={onAdd} className="border border-sidebar-border bg-background">
          <Plus /> <span>Add repository</span>
        </SidebarMenuButton>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton size="sm" isActive={view === "settings"} onClick={onOpenSettings} className="text-muted-foreground">
              <Settings /> <span>Settings</span>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarFooter>
    </Sidebar>
  );
}
