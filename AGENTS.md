# Modern-Dock-Windows

A macOS-style dock and menu bar that replaces the Windows 10/11 taskbar. Rust workspace. Inspired by crafter-station/Muelle (MIT); our own code, credits in `NOTICE`.

## Where things are
| Path | What |
|---|---|
| `crates/dock-core` | Pure logic, no Windows deps: magnify, spring, genie, roster, visibility, hit |
| `crates/shell` | Win32 integration: taskbar takeover, AppBar, backup of the user's setting |
| `crates/config` | Settings file and live reload (from M3) |
| `crates/net` | All network access; every URL in one `endpoints.rs` (from M8) |
| `apps/dock` | The executable: dock window, guard process (`--guard`), `--restore` |
| `apps/settings` | Tauri + React settings app (from M7) |
| `docs/` | Detail read on demand (table below) |
| `scripts/check-docs.mjs` | Fails if a doc cites a missing path or symbol |

## Commands
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `node scripts/check-docs.mjs`

The maintainer's Mac has no Rust toolchain. The compiler of record is CI on `windows-latest`; read CI logs for build errors. When CI reports `Cargo.lock` is stale, download the `Cargo.lock` artifact of that run and commit it. Runtime testing happens on the maintainer's Windows PC.

## Rules that do not break
- Undocumented Windows APIs only behind a probed capability that turns itself off on failure. See `docs/architecture.md`.
- No network call outside `crates/net` (from M8). `docs/privacy.md` lists every endpoint.
- The taskbar must always come back: normal exit, crash, hang and `--restore`.
- Docs cite code as `path` or `path#symbol`; the docs check verifies both. A line naming a future milestone, like "(from M3)" or "(M3+)", may cite paths that do not exist yet.
- English everywhere. Git flow: the `fluxo-github` skill.

## Not verified yet
Nothing has run on Windows: taskbar takeover, the guard and `--restore` only compile and pass unit tests in CI.

## Before X, read Y
| Before | Read |
|---|---|
| Touching UI, colors, motion or user-facing text | `DESIGN.md` |
| Adding a module or crossing crates | `docs/architecture.md` |
| Changing a past decision | `docs/decisions.md` |
| Adding any network call | `docs/privacy.md` |
| Picking the next delivery | `docs/roadmap.md` |
