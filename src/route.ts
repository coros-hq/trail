import { useEffect, useState } from "react";
import type { Tab } from "./types";

// State lives in the URL hash: #/p/<project id>/<tab>?page=&size=, or #/settings.
export interface Route {
  view: "project" | "settings";
  projectId: number | null;
  tab: Tab;
  page: number;
  size: number;
}

const SIZES = [5, 10, 25, 50];

function parse(): Route {
  if (location.hash.startsWith("#/settings")) return { view: "settings", projectId: null, tab: "branches", page: 1, size: 10 };
  const m = location.hash.match(/^#\/p\/(\d+)(?:\/(branches|stashes|activity))?(?:\?(.*))?/);
  const q = new URLSearchParams(m?.[3] ?? "");
  const size = Number(q.get("size"));
  return { view: "project", projectId: m ? Number(m[1]) : null, tab: (m?.[2] as Tab | undefined) ?? "branches", page: Math.max(1, Math.floor(Number(q.get("page"))) || 1), size: SIZES.includes(size) ? size : 10 };
}

export function useRoute(): Route {
  const [route, setRoute] = useState(parse);
  useEffect(() => {
    const onChange = () => setRoute(parse());
    addEventListener("hashchange", onChange);
    return () => removeEventListener("hashchange", onChange);
  }, []);
  return route;
}

export function goSettings() {
  location.hash = "#/settings";
}

export function go(projectId: number, tab: Tab = "branches") {
  location.hash = `#/p/${projectId}/${tab}`;
}

/** Change the page or page size without adding a history entry. */
export function setPaging(projectId: number, tab: Tab, page: number, size: number) {
  const q = new URLSearchParams();
  if (page > 1) q.set("page", String(page));
  if (size !== 10) q.set("size", String(size));
  const qs = q.toString();
  location.replace(`#/p/${projectId}/${tab}${qs ? `?${qs}` : ""}`);
}
