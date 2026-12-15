# Graph Report - trail  (2026-12-14)

## Corpus Check
- 70 files · ~47,231 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 746 nodes · 1421 edges · 51 communities (50 shown, 1 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 26 edges (avg confidence: 0.77)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- [[_COMMUNITY_scan_repo|scan_repo]]
- [[_COMMUNITY_core.rs|core.rs]]
- [[_COMMUNITY_Result|Result]]
- [[_COMMUNITY_model.rs|model.rs]]
- [[_COMMUNITY_tauri.conf.json|tauri.conf.json]]
- [[_COMMUNITY_main.rs|main.rs]]
- [[_COMMUNITY_mod.rs|mod.rs]]
- [[_COMMUNITY_locate|locate]]
- [[_COMMUNITY_scan|scan]]
- [[_COMMUNITY_Db|Db]]
- [[_COMMUNITY_fmt.rs|fmt.rs]]
- [[_COMMUNITY_find_repos|find_repos]]
- [[_COMMUNITY_creation_info|creation_info]]
- [[_COMMUNITY_default.json|default.json]]
- [[_COMMUNITY_error.rs|error.rs]]
- [[_COMMUNITY_migrate|migrate]]
- [[_COMMUNITY_lib.rs|lib.rs]]
- [[_COMMUNITY_Tauri + Vanilla|Tauri + Vanilla]]
- [[_COMMUNITY_main.js|main.js]]
- [[_COMMUNITY_definitions|definitions]]
- [[_COMMUNITY_compilerOptions|compilerOptions]]
- [[_COMMUNITY_SettingsPage.tsx|SettingsPage.tsx]]
- [[_COMMUNITY_permissions|permissions]]
- [[_COMMUNITY_webviews|webviews]]
- [[_COMMUNITY_CapabilityRemote|CapabilityRemote]]
- [[_COMMUNITY_properties|properties]]
- [[_COMMUNITY_desktop-schema.json|desktop-schema.json]]
- [[_COMMUNITY_Capability|Capability]]
- [[_COMMUNITY_description|description]]
- [[_COMMUNITY_local|local]]
- [[_COMMUNITY_webviews|webviews]]
- [[_COMMUNITY_CapabilityRemote|CapabilityRemote]]
- [[_COMMUNITY_macOS-schema.json|macOS-schema.json]]
- [[_COMMUNITY_Capability|Capability]]
- [[_COMMUNITY_description|description]]
- [[_COMMUNITY_Identifier|Identifier]]
- [[_COMMUNITY_Identifier|Identifier]]
- [[_COMMUNITY_cn|cn]]
- [[_COMMUNITY_sheet.tsx|sheet.tsx]]
- [[_COMMUNITY_creation_info|creation_info]]
- [[_COMMUNITY_tabs.tsx|tabs.tsx]]
- [[_COMMUNITY_description|description]]
- [[_COMMUNITY_tooltip.tsx|tooltip.tsx]]
- [[_COMMUNITY_Value|Value]]
- [[_COMMUNITY_Number|Number]]
- [[_COMMUNITY_PermissionEntry|PermissionEntry]]
- [[_COMMUNITY_Number|Number]]
- [[_COMMUNITY_PermissionEntry|PermissionEntry]]

## God Nodes (most connected - your core abstractions)
1. `cn()` - 82 edges
2. `Api` - 20 edges
3. `scan_repo()` - 17 edges
4. `temp_db()` - 15 edges
5. `ago()` - 14 edges
6. `RepoRow` - 13 edges
7. `blocking()` - 13 edges
8. `compilerOptions` - 13 edges
9. `Button()` - 12 edges
10. `Project` - 12 edges

## Surprising Connections (you probably didn't know these)
- `DataTable()` --references--> `css`  [EXTRACTED]
  src/components/data-table.tsx → components.json
- `report()` --references--> `ScanOutcome`  [EXTRACTED]
  src-tauri/src/lib.rs → crates/core/src/model.rs
- `scan_repo()` --calls--> `creation_info()`  [INFERRED]
  crates/core/src/git/scan.rs → crates/core/src/git/creation.rs
- `scan_repo()` --calls--> `open_root()`  [INFERRED]
  crates/core/src/git/scan.rs → crates/core/src/git/mod.rs
- `scan_repo()` --calls--> `head_branch()`  [INFERRED]
  crates/core/src/git/scan.rs → crates/core/src/git/mod.rs

## Import Cycles
- 2-file cycle: `src/api/index.ts -> src/api/mock.ts -> src/api/index.ts`

## Communities (51 total, 1 thin omitted)

### Community 0 - "scan_repo"
Cohesion: 0.22
Nodes (13): branch_commits(), CommitHistory, Path, Result, head_branch(), locate(), open_root(), Option (+5 more)

### Community 1 - "core.rs"
Cohesion: 0.07
Nodes (48): BTreeMap, default_branch(), default_tip(), dirty_count(), read_stashes(), Option, Path, Repository (+40 more)

### Community 2 - "Result"
Cohesion: 0.12
Nodes (29): Db, ps(), repo_row(), ActivityEvent, Option, Path, Project, Result (+21 more)

### Community 3 - "model.rs"
Cohesion: 0.22
Nodes (9): properties, Identifier, description, oneOf, type, identifier, remote, anyOf (+1 more)

### Community 4 - "tauri.conf.json"
Cohesion: 0.11
Nodes (18): app, security, windows, withGlobalTauri, build, beforeBuildCommand, beforeDevCommand, devUrl (+10 more)

### Community 5 - "main.rs"
Cohesion: 0.20
Nodes (14): BranchView, Cli, Command, main(), print_branch(), print_project(), Option, PathBuf (+6 more)

### Community 6 - "mod.rs"
Cohesion: 0.13
Nodes (14): anyOf, anyOf, description, definitions, Application, Target, Value, description (+6 more)

### Community 7 - "locate"
Cohesion: 0.06
Nodes (33): dependencies, class-variance-authority, clsx, @fontsource/geist-mono, @fontsource/geist-sans, lucide-react, radix-ui, react-dom (+25 more)

### Community 8 - "scan"
Cohesion: 0.11
Nodes (31): react, Mark(), Sidebar(), SidebarContent(), SidebarContext, SidebarContextProps, SidebarFooter(), SidebarGroup() (+23 more)

### Community 9 - "Db"
Cohesion: 0.36
Nodes (5): Db, Connection, Path, PathBuf, Result

### Community 10 - "fmt.rs"
Cohesion: 0.32
Nodes (5): ago(), date(), Path, String, tilde()

### Community 11 - "find_repos"
Cohesion: 0.48
Nodes (6): find_repos(), is_repo_root(), Path, PathBuf, Result, Vec

### Community 12 - "creation_info"
Cohesion: 0.11
Nodes (17): aliases, components, hooks, lib, ui, utils, iconLibrary, rsc (+9 more)

### Community 13 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 14 - "error.rs"
Cohesion: 0.12
Nodes (29): Agent, CommitInfo, Error, PathBuf, String, agent(), branches_from(), Client (+21 more)

### Community 15 - "migrate"
Cohesion: 0.67
Nodes (3): migrate(), Connection, Result

### Community 16 - "lib.rs"
Cohesion: 0.15
Nodes (31): CmdResult, F, add_repository(), AddResult, blocking(), branch_commits(), github_connect_poll(), github_connect_start() (+23 more)

### Community 18 - "main.js"
Cohesion: 0.09
Nodes (20): Api, impl(), tauriApi, branch(), gh, mockApi, projects, t() (+12 more)

### Community 21 - "definitions"
Cohesion: 0.13
Nodes (14): anyOf, anyOf, description, definitions, Application, Target, Value, description (+6 more)

### Community 22 - "compilerOptions"
Cohesion: 0.12
Nodes (15): compilerOptions, isolatedModules, jsx, lib, module, moduleResolution, noUnusedLocals, noUnusedParameters (+7 more)

### Community 23 - "SettingsPage.tsx"
Cohesion: 0.18
Nodes (16): authorColor(), byDay(), clock(), CommitDialog(), copySha(), dayKey(), dayLabel(), initials() (+8 more)

### Community 24 - "permissions"
Cohesion: 0.20
Nodes (10): $ref, description, items, type, uniqueItems, description, items, type (+2 more)

### Community 25 - "webviews"
Cohesion: 0.20
Nodes (10): type, webviews, windows, items, description, items, type, description (+2 more)

### Community 26 - "CapabilityRemote"
Cohesion: 0.25
Nodes (8): description, properties, required, type, CapabilityRemote, urls, description, type

### Community 27 - "properties"
Cohesion: 0.22
Nodes (9): properties, Identifier, description, oneOf, type, identifier, remote, anyOf (+1 more)

### Community 28 - "desktop-schema.json"
Cohesion: 0.16
Nodes (22): PAGE_SIZES, Props, Select(), SelectContent(), SelectItem(), SelectLabel(), SelectScrollDownButton(), SelectScrollUpButton() (+14 more)

### Community 29 - "Capability"
Cohesion: 0.50
Nodes (4): description, required, type, Capability

### Community 30 - "description"
Cohesion: 0.20
Nodes (10): $ref, description, items, type, uniqueItems, description, items, type (+2 more)

### Community 31 - "local"
Cohesion: 0.15
Nodes (30): Result, ScanOutcome, activity(), add(), add_note(), branch_commits(), github_connect_poll(), github_connect_start() (+22 more)

### Community 33 - "webviews"
Cohesion: 0.20
Nodes (10): type, webviews, windows, items, description, items, type, description (+2 more)

### Community 34 - "CapabilityRemote"
Cohesion: 0.25
Nodes (8): description, properties, required, type, CapabilityRemote, urls, description, type

### Community 35 - "macOS-schema.json"
Cohesion: 0.10
Nodes (28): sonner, App(), describeScan(), Notice, say(), AppSidebar(), LoadFailed(), MainSkeleton() (+20 more)

### Community 36 - "Capability"
Cohesion: 0.50
Nodes (4): description, required, type, Capability

### Community 37 - "description"
Cohesion: 0.50
Nodes (4): default, description, type, description

### Community 38 - "Identifier"
Cohesion: 0.18
Nodes (15): clear_token(), client(), client_id(), entry(), full_name(), is_remote(), load_token(), path_for() (+7 more)

### Community 39 - "Identifier"
Cohesion: 0.50
Nodes (3): days_from_civil(), parse_rfc3339(), Option

### Community 40 - "cn"
Cohesion: 0.17
Nodes (14): GithubCard(), openExternal(), Props, themes, Card(), CardAction(), CardContent(), CardDescription() (+6 more)

### Community 41 - "sheet.tsx"
Cohesion: 0.18
Nodes (7): Sheet(), SheetContent(), SheetDescription(), SheetFooter(), SheetHeader(), SheetOverlay(), SheetTitle()

### Community 42 - "creation_info"
Cohesion: 0.67
Nodes (5): creation_info(), previous_branch_from_head_log(), Option, Repository, String

### Community 43 - "tabs.tsx"
Cohesion: 0.16
Nodes (21): BranchTable(), Props, DataTable(), Paging, ActivityTrail(), stashColumns, StashTable(), Props (+13 more)

### Community 44 - "description"
Cohesion: 0.50
Nodes (4): default, description, type, description

### Community 45 - "tooltip.tsx"
Cohesion: 0.50
Nodes (4): default, description, type, local

### Community 46 - "Value"
Cohesion: 0.50
Nodes (4): default, description, type, local

### Community 47 - "Number"
Cohesion: 0.67
Nodes (3): Number, anyOf, description

### Community 48 - "PermissionEntry"
Cohesion: 0.67
Nodes (3): PermissionEntry, anyOf, description

### Community 49 - "Number"
Cohesion: 0.67
Nodes (3): Number, anyOf, description

### Community 50 - "PermissionEntry"
Cohesion: 0.67
Nodes (3): PermissionEntry, anyOf, description

## Knowledge Gaps
- **173 isolated node(s):** `$schema`, `style`, `rsc`, `tsx`, `config` (+168 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **1 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `cn()` connect `desktop-schema.json` to `macOS-schema.json`, `cn`, `sheet.tsx`, `scan`, `tabs.tsx`, `SettingsPage.tsx`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Why does `dependencies` connect `locate` to `scan`, `macOS-schema.json`?**
  _High betweenness centrality (0.029) - this node is a cross-community bridge._
- **Why does `react` connect `scan` to `locate`?**
  _High betweenness centrality (0.023) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `scan_repo()` (e.g. with `creation_info()` and `head_branch()`) actually correct?**
  _`scan_repo()` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `$schema`, `style`, `rsc` to the rest of the system?**
  _173 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `core.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0734006734006734 - nodes in this community are weakly interconnected._
- **Should `Result` be split into smaller, more focused modules?**
  _Cohesion score 0.11585365853658537 - nodes in this community are weakly interconnected._