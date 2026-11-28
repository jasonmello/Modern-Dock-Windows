# Roadmap

One delivery per row, one PR each. Target: feature parity with Muelle, with the fixes in `docs/decisions.md`.

| # | Delivery | Done when |
|---|---|---|
| M0 | Foundation: docs, CI, repo files | CI green |
| M1 | `crates/dock-core`: magnify, spring, genie, roster, visibility, hit-testing | Unit tests green in CI |
| M2 | Taskbar takeover, AppBar space, guard process, `--restore` | On a PC: taskbar hides, returns on Ctrl+C, on killing the dock, and with `--restore` |
| M3 | Dock window: composition, GPU with WARP fallback, glass, icons, pins, launch, magnification | Dock shows, pins and launches apps, magnifies |
| M4 | Window tracking, previews, click to minimize, genie, auto and smart hide | Genie plays; previews switch windows |
| M5 | Capabilities: jump lists, overlay badges, toast badges, tray flyout | Settings shows each one with its state and reason |
| M6 | Menu bar: clock, network, volume, battery, mic/camera, media, multiple displays | Items update live |
| M7 | Settings app (Tauri) with live config | A change applies to the running dock |
| M8 | AI usage island: fixtures, "endpoint changed" state, endpoint test | Fixtures green; real usage shown |
| M9 | Mascot, weather, accessory battery, system monitor | Each toggle works |
| M10 | Installer, signing, auto-update, winget | Install and update work on a clean Windows |

M0 and M1 ship together: M1 is the only part CI can fully verify without a Windows PC.
