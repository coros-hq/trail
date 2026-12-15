import { useCallback, useEffect, useState } from "react";

export type ResolvedTheme = "light" | "dark";
const readResolved = (): ResolvedTheme => (document.documentElement.dataset.theme === "light" ? "light" : "dark");

/** The theme actually showing right now (System resolved), kept live. */
export function useResolvedTheme(): ResolvedTheme {
  const [t, setT] = useState(readResolved);
  useEffect(() => {
    const mo = new MutationObserver(() => setT(readResolved()));
    mo.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
    return () => mo.disconnect();
  }, []);
  return t;
}

export type ThemePref = "system" | "light" | "dark";
const KEY = "trail-theme";

function stored(): ThemePref {
  const v = localStorage.getItem(KEY);
  return v === "light" || v === "dark" ? v : "system";
}

function apply(pref: ThemePref) {
  const dark = matchMedia("(prefers-color-scheme: dark)").matches;
  document.documentElement.dataset.theme = pref === "system" ? (dark ? "dark" : "light") : pref;
}

/** System follows the OS and updates live; Light (Graphite) and Dark (Onyx) are fixed. */
export function useTheme(): [ThemePref, (p: ThemePref) => void] {
  const [pref, setPref] = useState<ThemePref>(stored);

  useEffect(() => {
    apply(pref);
    if (pref !== "system") return;
    const mq = matchMedia("(prefers-color-scheme: dark)");
    const onChange = () => apply("system");
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, [pref]);

  const set = useCallback((p: ThemePref) => {
    localStorage.setItem(KEY, p);
    setPref(p);
  }, []);
  return [pref, set];
}
