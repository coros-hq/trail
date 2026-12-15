import { Plus } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";

export function Welcome({ onAdd, busy }: { onAdd: () => void; busy: boolean }) {
  return (
    <div className="mx-auto mt-[18dvh] grid max-w-xl justify-items-start gap-3 px-6">
      <h1 className="text-3xl font-semibold tracking-tight">Pick up where you left off</h1>
      <p className="text-base text-muted-foreground">Trail reads your git repositories and remembers where each branch came from and how far it has moved. It never changes them.</p>
      <Button size="lg" onClick={onAdd} disabled={busy}><Plus /> {busy ? "Adding" : "Add repository"}</Button>
      <p className="text-xs text-muted-foreground">Choose one repository, or a folder and Trail finds every repository inside it.</p>
    </div>
  );
}

export function LoadFailed({ message, onRetry }: { message: string; onRetry: () => void }) {
  return (
    <div role="alert" className="mx-auto mt-[18dvh] grid max-w-xl justify-items-start gap-3 px-6">
      <h1 className="text-3xl font-semibold tracking-tight">Trail could not read its data</h1>
      <p className="text-base text-muted-foreground">{message}</p>
      <Button variant="outline" onClick={onRetry}>Try again</Button>
    </div>
  );
}

export function MainSkeleton() {
  return (
    <div aria-busy="true" aria-label="Loading project" className="mx-auto grid w-full max-w-5xl gap-4 p-6">
      <Skeleton className="h-9 w-56" />
      <div className="grid grid-cols-4 gap-4">{[0, 1, 2, 3].map((i) => <Skeleton key={i} className="h-20" />)}</div>
      {[0, 1, 2, 3].map((i) => <Skeleton key={i} className="h-12" />)}
    </div>
  );
}
