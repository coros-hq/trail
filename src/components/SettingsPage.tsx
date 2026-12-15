import { Check, RefreshCw } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { SidebarTrigger } from "@/components/ui/sidebar";
import { ago } from "@/fmt";
import { cn } from "@/lib/utils";
import { useTheme, type ThemePref } from "@/theme";

interface Props {
  scanning: boolean;
  lastScan: number | null;
  onScanAll: () => void;
  sidebarHidden: boolean;
}

const themes: { id: ThemePref; label: string; hint: string }[] = [
  { id: "system", label: "System", hint: "Follows your device" },
  { id: "light", label: "Light", hint: "Graphite" },
  { id: "dark", label: "Dark", hint: "Onyx" },
];

/** A miniature of the app, drawn with the real tokens of whichever theme it sits in. */
function Mini({ theme }: { theme: "light" | "dark" }) {
  return (
    <div data-theme={theme} className="grid size-full grid-cols-[32%_1fr] bg-sidebar">
      <div className="grid content-start gap-1.5 p-2">{[0, 1, 2].map((i) => <i key={i} className="block h-1.5 rounded-full bg-sidebar-border" />)}</div>
      <div className="m-1 grid content-start gap-1.5 rounded-md bg-background p-2">
        <b className="block h-2 w-2/5 rounded-full bg-foreground" />
        {[0, 1, 2].map((i) => <i key={i} className="block h-1.5 rounded-full bg-border" />)}
      </div>
    </div>
  );
}

export function SettingsPage({ scanning, lastScan, onScanAll, sidebarHidden }: Props) {
  const [pref, setPref] = useTheme();
  return (
    <div className="mx-auto grid w-full max-w-5xl gap-6 p-6">
      <header className="flex items-center gap-3">
        {sidebarHidden && <SidebarTrigger className="-ml-1" />}
        <h1 className="text-2xl font-semibold tracking-tight">Settings</h1>
      </header>

      <Card className="shadow-none">
        <CardHeader>
          <CardTitle>Appearance</CardTitle>
          <CardDescription>Choose how Trail looks. System follows your device and changes with it.</CardDescription>
        </CardHeader>
        <CardContent>
          <div role="radiogroup" aria-label="Appearance" className="flex flex-wrap gap-4">
            {themes.map((t) => {
              const on = pref === t.id;
              return (
                <button key={t.id} type="button" role="radio" aria-checked={on} onClick={() => setPref(t.id)} className="grid justify-items-start gap-0.5 rounded-xl text-left">
                  <span className={cn("relative block h-[6.75rem] w-44 overflow-hidden rounded-xl border transition-[border-color,box-shadow]", on ? "border-foreground ring-2 ring-foreground" : "hover:border-muted-foreground")}>
                    {t.id === "system" ? (
                      <>
                        <span className="absolute inset-0"><Mini theme="light" /></span>
                        <span className="absolute inset-0 [clip-path:inset(0_0_0_50%)]"><Mini theme="dark" /></span>
                      </>
                    ) : <Mini theme={t.id} />}
                    {on && <span className="absolute right-2 top-2 grid size-5 place-items-center rounded-full bg-primary text-primary-foreground"><Check className="size-3" /></span>}
                  </span>
                  <span className="mt-1 font-medium">{t.label}</span>
                  <span className="text-xs text-muted-foreground">{t.hint}</span>
                </button>
              );
            })}
          </div>
        </CardContent>
      </Card>

      <Card className="shadow-none">
        <CardHeader>
          <CardTitle>Scanning</CardTitle>
          <CardDescription>Trail scans every project when it opens. Scan now to refresh them all.</CardDescription>
        </CardHeader>
        <CardContent className="flex items-center gap-4">
          <Button variant="outline" onClick={onScanAll} disabled={scanning}><RefreshCw className={scanning ? "animate-spin" : undefined} /> {scanning ? "Scanning" : "Scan all projects"}</Button>
          <p className="text-sm text-muted-foreground">{lastScan ? `Last scan ${ago(lastScan)}` : "Not scanned yet"}</p>
        </CardContent>
      </Card>

    </div>
  );
}
