import { useEffect, useRef, useState } from "react";
import { ArrowLeft, ChevronLeft, ChevronRight, FileCode2, WrapText } from "lucide-react";
import { api } from "@/api";
import type { CommitDetail, CommitInfo } from "@/types";
import { Button } from "./ui/button";

function Patch({ patch, wrap }: { patch: string; wrap: boolean }) {
  let oldLine = 0, newLine = 0;
  let inHunk = false;
  if (!/^@@ /m.test(patch)) return <p className="changes-state">No line edits in this file. Only file metadata or its path changed.</p>;
  return <table className={`commit-diff changes-diff ${wrap ? "is-wrapped" : ""}`} aria-label="Code changes"><colgroup><col className="diff-line-column" /><col className="diff-line-column" /><col /></colgroup><thead className="sr-only"><tr><th>Old line</th><th>New line</th><th>Change</th></tr></thead><tbody>{patch.split("\n").map((line, i) => {
    const hunk = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@(.*)/.exec(line);
    if (hunk) {
      oldLine = Number(hunk[1]); newLine = Number(hunk[2]); inHunk = true;
      return <tr key={i} data-kind="hunk"><td colSpan={3}><span className="hunk-range">Lines {oldLine} / {newLine}</span><span>{hunk[3].trim()}</span></td></tr>;
    }
    // File paths and blob IDs are already represented in the file navigation.
    // After a hunk starts, +++ and --- can be actual added/removed code.
    if (!inHunk || !line) return null;
    const kind = line.startsWith("+") ? "add" : line.startsWith("-") ? "remove" : line.startsWith(" ") ? "context" : "meta";
    const old = kind === "remove" || kind === "context" ? oldLine++ : "";
    const next = kind === "add" || kind === "context" ? newLine++ : "";
    return <tr key={i} data-kind={kind}><td className="diff-number">{old}</td><td className="diff-number">{next}</td><td className="diff-code">{line}</td></tr>;
  })}</tbody></table>;
}

export function CommitChanges({ repoId, commit, onBack }: { repoId: number; commit: CommitInfo; onBack: () => void }) {
  const [detail, setDetail] = useState<CommitDetail | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [selected, setSelected] = useState(0);
  const [wrap, setWrap] = useState(true);
  const codeRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    let live = true;
    setDetail(null); setError(null); setSelected(0);
    api.commitDetail(repoId, commit.sha).then(d => { if (live) setDetail(d); }, e => { if (live) setError(String(e)); });
    return () => { live = false; };
  }, [repoId, commit.sha, attempt]);
  useEffect(() => { codeRef.current?.scrollTo(0, 0); }, [selected]);
  const file = detail?.files[selected];
  return <div className="changes-view">
    <header className="changes-heading">
      <Button autoFocus variant="ghost" size="sm" className="changes-back" onClick={onBack}><ArrowLeft /> Timeline</Button>
      <h3>{commit.summary}</h3>
      <div className="changes-meta"><span>{commit.author}</span><time dateTime={new Date(commit.at * 1000).toISOString()}>{new Date(commit.at * 1000).toLocaleString()}</time><code>{commit.short_sha}</code></div>
      {detail?.message.includes("\n") && <details className="changes-message"><summary>Full commit message</summary><p>{detail.message.split("\n").slice(1).join("\n").trim()}</p></details>}
    </header>
    {error ? <div role="alert" className="changes-state"><p>Could not load changes: {error}</p><Button variant="outline" size="sm" onClick={() => setAttempt(n => n + 1)}>Try again</Button></div> : !detail ? <div role="status" className="changes-state"><p>Loading changes…</p><div className="h-5 w-2/3 motion-safe:animate-pulse rounded bg-muted" /><div className="h-5 w-1/2 motion-safe:animate-pulse rounded bg-muted" /></div> : <>
      <div className="changes-summary"><span>{detail.files.length} changed files</span><span className="diff-added">+{detail.files.reduce((n, f) => n + f.additions, 0)} added</span><span className="diff-removed">−{detail.files.reduce((n, f) => n + f.deletions, 0)} removed</span><span className="changes-parent">{detail.parent ? `First parent ${detail.parent.slice(0, 7)}` : "Initial commit"}</span></div>
      {detail.truncated && <p role="status" className="changes-notice">Only the first 500 files are shown. More files may have changed.</p>}
      {detail.files.length === 0 ? <p className="changes-state">This commit has no file changes.</p> : <div className="changes-workbench">
        <nav className="changes-files" aria-label="Changed files">
          {detail.files.map((item, i) => {
            const slash = item.path.lastIndexOf("/");
            const folder = slash >= 0 ? item.path.slice(0, slash) : "";
            return <button key={`${item.path}-${i}`} type="button" className="changes-file focus-visible:outline-2 focus-visible:outline-ring active:bg-accent" aria-current={i === selected ? "true" : undefined} onClick={() => setSelected(i)} title={item.path}>
              <FileCode2 aria-hidden="true" /><span className="changes-file-name"><strong>{item.path.slice(slash + 1)}</strong>{folder && <span>{folder}</span>}<span className="changes-file-stats"><span>{item.status}</span><span className="diff-added">+{item.additions}</span><span className="diff-removed">−{item.deletions}</span></span></span>
            </button>;
          })}
        </nav>
        {file && <section className="changes-code" aria-label={`Changes in ${file.path}`}>
          <header className="changes-file-toolbar"><div className="min-w-0"><h4 title={file.path}>{file.path}</h4>{file.previous_path && <p>Previously {file.previous_path}</p>}</div><Button variant="ghost" size="sm" aria-pressed={wrap} onClick={() => setWrap(w => !w)} title="Wrap long lines"><WrapText /> Wrap</Button></header>
          <div ref={codeRef} className="changes-code-scroll" tabIndex={0} aria-label="Scrollable diff">
            {file.patch ? <Patch patch={file.patch} wrap={wrap} /> : <p className="changes-state">No text diff available. This may be a binary file, a large change, or a change without text edits.</p>}
          </div>
          <footer className="changes-file-footer"><span>File {selected + 1} of {detail.files.length}</span><div><Button variant="ghost" size="sm" className="disabled:opacity-50" aria-label="Previous file" disabled={selected === 0} onClick={() => setSelected(n => n - 1)}><ChevronLeft /> Previous</Button><Button variant="ghost" size="sm" className="disabled:opacity-50" aria-label="Next file" disabled={selected === detail.files.length - 1} onClick={() => setSelected(n => n + 1)}>Next <ChevronRight /></Button></div></footer>
        </section>}
      </div>}
    </>}
  </div>;
}
