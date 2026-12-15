const nowSec = () => Math.floor(Date.now() / 1000);

/** "3 days ago", "just now". */
export function ago(ts: number): string {
  const d = Math.max(0, nowSec() - ts);
  if (d < 60) return "just now";
  const [n, unit] =
    d < 3600 ? [Math.floor(d / 60), "minute"]
    : d < 86_400 ? [Math.floor(d / 3600), "hour"]
    : d < 2_592_000 ? [Math.floor(d / 86_400), "day"]
    : d < 31_536_000 ? [Math.floor(d / 2_592_000), "month"]
    : [Math.floor(d / 31_536_000), "year"];
  return `${n} ${unit}${n === 1 ? "" : "s"} ago`;
}

export function shortDate(ts: number): string {
  const d = new Date(ts * 1000);
  const sameYear = d.getFullYear() === new Date().getFullYear();
  return d.toLocaleDateString("en-US", { month: "short", day: "numeric", ...(sameYear ? {} : { year: "numeric" }) });
}

export function plural(n: number, one: string, many = `${one}s`): string {
  return `${n} ${n === 1 ? one : many}`;
}
