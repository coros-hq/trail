<p align="center">
  <img src="public/trail.svg" alt="Trail logo: a winding path with a violet endpoint" width="160" height="160" />
</p>

# Trail

Trail helps you remember where you left off across your Git projects. Add your local repositories and get a single place to review branches, recent commits, uncommitted files, stashes, and project activity.

Built with Tauri, Rust, React, and TypeScript, Trail provides a desktop app and an optional command-line tool. Repository scans are read-only: Trail keeps its own local database without changing your branches or working files.

![Trail desktop app showing a project's branches, commit history, and repository status](docs/images/trail-screenshot.png)

## Features

- Add a single repository or discover repositories inside a folder.
- See the current branch, last commit, uncommitted file count, and stashes for each project.
- Compare branches against their base, including ahead/behind counts and merge status.
- Browse branch commit history and inspect changed files and diffs.
- Review project activity and branch origins when available from Git history and reflogs.
- Scan all projects on startup, or refresh individual projects manually.
- Choose light, dark, or system appearance.
- Save a next-step note for the current branch using the CLI.

Local repositories do not require a GitHub account. GitHub connection controls are currently hidden from Settings.

## Install from source

### Prerequisites

Install these tools before building:

- Node.js 22.12 or newer.
- pnpm (`npm install -g pnpm`).
- A current stable Rust toolchain, including Cargo, installed through [rustup](https://rustup.rs/).
- Git to obtain the source and work with your repositories.
- The native dependencies for your operating system described in the [Tauri prerequisites guide](https://v2.tauri.app/start/prerequisites/).

For macOS desktop builds, install Xcode Command Line Tools:

```sh
xcode-select --install
```

Windows requires Microsoft C++ Build Tools and WebView2. Linux requires the development libraries listed for your distribution in the Tauri guide, including WebKitGTK. Build on the operating system where you intend to run the app.

### Build and install the desktop app

Clone or download this repository, open a terminal in its root directory, and run:

```sh
pnpm install --frozen-lockfile
pnpm tauri build
```

The Tauri build compiles the frontend and Rust backend, then generates platform bundles under `target/release/bundle/`.

On macOS:

1. Open the generated `.dmg` inside `target/release/bundle/dmg/`.
2. Drag Trail into Applications.
3. Launch Trail from Applications.

The app bundle is also available at `target/release/bundle/macos/Trail.app`. On Windows or Linux, use the installer or package generated for your platform under `target/release/bundle/`.

### First launch

1. Use **Add repository** to choose a Git repository or a parent folder containing repositories.
2. Select a project in the sidebar to review its branches, stashes, and activity.
3. Open a branch's history to inspect commits and file changes.
4. Use **Scan project**, or **Scan all projects** in Settings, to refresh the information after working in your repositories.

Removing a project from Trail only removes its tracking information; it does not delete the repository.

## Development

Run the desktop app with the native backend and frontend hot reload:

```sh
pnpm tauri dev
```

For frontend development in a browser:

```sh
pnpm dev
```

Browser development uses sample data because the native backend is unavailable there. Use `pnpm tauri dev` to work with real local repositories.

| Command | Purpose |
| --- | --- |
| `pnpm build` | Type-check and build the frontend |
| `pnpm tauri build` | Build the desktop app and platform bundles |
| `pnpm icons` | Regenerate app icons from `public/trail.svg` |
| `cargo test` | Run tests for the core library and CLI |

Plain `cargo build` builds the core library and CLI by default. Use `pnpm tauri build` to package the desktop app.

## Optional CLI

From the repository root, install the `trail` command:

```sh
cargo install --path crates/cli --locked
```

Ensure Cargo's binary directory is on your `PATH`, then register and scan your projects:

```sh
trail add /path/to/your/projects
trail scan
trail status
```

To scan just one repository:

```sh
trail scan /path/to/repository
```

To save a reminder, run this from inside a registered repository:

```sh
trail note Finish the settings screen
```

The note is associated with the current branch. The CLI and desktop app share the same database by default.

## Local data

Trail stores its database at `<OS app data>/trail/trail.db`. Set `TRAIL_DB` to a custom database file path when launching the app or CLI to use a different location.

Branch creation details depend on the repository's available reflogs, so older branches may show an unknown creation date or source. Scan results reflect the local Git data at the time of the last scan.

## Project structure

```text
src/          React interface and API bindings
src-tauri/    Native desktop shell and Tauri commands
crates/core/  Repository scanning, storage, and shared application logic
crates/cli/   The trail command-line tool
public/       Static assets and source app icon
```

## License

Trail is licensed under the [MIT License](LICENSE).
