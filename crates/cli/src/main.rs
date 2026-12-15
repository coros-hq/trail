mod fmt;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use trail_core::model::{BranchView, Project};
use trail_core::{Db, now, service};

/// println! that exits quietly when stdout is closed (e.g. `trail status | head`).
macro_rules! out {
    ($($arg:tt)*) => {{
        use std::io::Write;
        if writeln!(std::io::stdout(), $($arg)*).is_err() {
            std::process::exit(0);
        }
    }};
}

#[derive(Parser)]
#[command(name = "trail", version, about = "Remember where you left off across your git projects")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Register a repo, or every repo found under a folder
    Add {
        /// A repository, or a folder containing repositories
        path: PathBuf,
    },
    /// Re-read registered repos (all, or just the one containing PATH)
    Scan {
        /// Only scan the repo containing this path
        path: Option<PathBuf>,
    },
    /// Summary of every project, most recently touched first
    Status,
    /// Save the "next step" for the current branch
    Note {
        /// The note text (no quotes needed)
        #[arg(required = true, num_args = 1..)]
        text: Vec<String>,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> trail_core::Result<ExitCode> {
    let mut db = Db::open_default()?;
    match cli.command {
        Command::Add { path } => {
            let report = service::add(&mut db, &path)?;
            for r in &report.added {
                out!("added     {}", fmt::tilde(&r.path));
            }
            for r in &report.existing {
                out!("already   {}", fmt::tilde(&r.path));
            }
            if !report.added.is_empty() {
                out!("\nRun `trail scan` to read them.");
            }
        }
        Command::Scan { path } => {
            let outcomes = service::scan(&mut db, path.as_deref())?;
            if outcomes.is_empty() {
                out!("No repositories registered. Use `trail add <path>`.");
            }
            let mut failed = false;
            for o in outcomes {
                match o.result {
                    Ok(s) => {
                        let mut extra = String::new();
                        if s.new_branches > 0 {
                            extra += &format!(", {} new", s.new_branches);
                        }
                        if s.deleted_branches > 0 {
                            extra += &format!(", {} gone", s.deleted_branches);
                        }
                        out!("scanned   {}  ({} branches{extra})", o.repo.name, s.branches);
                    }
                    Err(e) => {
                        failed = true;
                        eprintln!("failed    {}  {e}", o.repo.name);
                    }
                }
            }
            if failed {
                return Ok(ExitCode::FAILURE);
            }
        }
        Command::Status => {
            let projects = service::status(&db)?;
            if projects.is_empty() {
                out!("No projects yet. Use `trail add <path>` then `trail scan`.");
            }
            let now = now();
            for (i, p) in projects.iter().enumerate() {
                if i > 0 {
                    out!("");
                }
                print_project(p, now);
            }
        }
        Command::Note { text } => {
            let cwd = std::env::current_dir()?;
            let (repo, note) = service::add_note(&mut db, &cwd, &text.join(" "))?;
            out!("{} / {}: {}", repo.name, note.branch, note.body);
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn print_project(p: &Project, now: i64) {
    out!("{}  {}", p.name, fmt::tilde(&p.path));
    if p.missing {
        out!("  path is missing or no longer a git repository");
    }
    let Some(scanned) = p.last_scanned_at else {
        out!("  not scanned yet. Run `trail scan`.");
        return;
    };

    let mut head = Vec::new();
    match &p.current_branch {
        Some(b) => head.push(format!("on {b}")),
        None => head.push("detached HEAD".into()),
    }
    if let Some(n) = p.dirty_files.filter(|n| *n > 0) {
        head.push(format!("{n} uncommitted file{}", plural(n as usize)));
    }
    if !p.stashes.is_empty() {
        head.push(format!("{} stash{}", p.stashes.len(), if p.stashes.len() == 1 { "" } else { "es" }));
    }
    if let Some(t) = p.last_activity {
        head.push(format!("last activity {}", fmt::ago(now, t)));
    }
    out!("  {}  (scanned {})", head.join(" · "), fmt::ago(now, scanned));

    for b in &p.branches {
        print_branch(b, p.default_branch.as_deref(), now);
    }
    for s in &p.stashes {
        let on = s.branch_hint.as_deref().map(|b| format!(" on {b}")).unwrap_or_default();
        out!("  stash@{{{}}}{on}: {}", s.index, s.message);
    }
}

fn print_branch(b: &BranchView, default: Option<&str>, now: i64) {
    let marker = if b.is_current { "*" } else { " " };
    let tag = if default == Some(b.name.as_str()) { "  (default)" } else { "" };
    out!("  {marker} {}{tag}", b.name);

    let created = match (&b.created_from, b.created_at) {
        (Some(from), Some(at)) => format!("created from {from} on {}", fmt::date(at)),
        (None, Some(at)) => format!("created on {}, source unknown", fmt::date(at)),
        _ => "created: unknown".to_string(),
    };
    out!("      {created}");
    out!(
        "      last commit {}: {}",
        fmt::ago(now, b.last_commit_at),
        b.last_commit_msg
    );

    let mut state = Vec::new();
    if let (Some(a), Some(bh), Some(base)) = (b.ahead, b.behind, &b.base_ref) {
        state.push(format!("{a} ahead, {bh} behind {base}"));
    }
    if b.upstream.is_none() && default != Some(b.name.as_str()) {
        state.push("no upstream".into());
    }
    match b.merged {
        Some(true) => state.push("merged".into()),
        Some(false) => state.push("not merged".into()),
        None => {}
    }
    if !state.is_empty() {
        out!("      {}", state.join(" · "));
    }
    if let Some(n) = &b.note {
        out!("      next: {}  ({})", n.body, fmt::ago(now, n.created_at));
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}
