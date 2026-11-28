# Roadmap

One delivery per row, one PR each. Target: every feature of Muelle (checked against its v0.1.27 README), with the fixes in `docs/decisions.md`, an Apple-style glass dock with its animations (see `DESIGN.md`), and a notch assistant (M12), which Muelle does not have.

| # | Delivery | Done when |
|---|---|---|
| M0 | Foundation: docs, CI, repo files | CI green |
| M1 | `crates/dock-core`: magnify, spring, genie, roster, visibility, hit-testing | Unit tests green in CI |
| M2 | Taskbar takeover, AppBar space, guard process, `--restore` | On a PC: taskbar hides, returns on Ctrl+C, on killing the dock, and with `--restore` |
| M3 | Dock window: composition, GPU with WARP fallback, Apple-style glass, icons, pins, launch with bounce, running dots, magnification, reorder by dragging, remove by dragging out; dock on the left, bottom or right edge | Dock shows, pins and launches apps, magnifies, on any of the three edges |
| M4 | Window tracking, previews, click to minimize, genie or scale minimize, option to keep minimized windows as live thumbnails, groups that fan out, auto and smart hide | Genie plays; previews switch windows |
| M5 | Capabilities: jump lists, overlay badges, toast badges, attention bounce, tray flyout | Settings shows each one with its state and reason |
| M6 | Menu bar: app in front, clock, network, volume, battery, input language, mic/camera, media, Search/Task View/Widgets buttons, multiple displays | Items update live |
| M7 | Settings app (Tauri) with live config | A change applies to the running dock |
| M8 | AI usage island: fixtures, "endpoint changed" state, endpoint test | Fixtures green; real usage shown |
| M9 | Mascot, weather, accessory battery, system monitor | Each toggle works |
| M10 | Files: drop files onto apps, a Downloads stack and the Recycle Bin at the end of the dock; shortcuts folder that opens as a menu | Dropped files open or move; folder menu shows subfolders |
| M11 | Appearance and languages: follow Windows, Light, Dark, Frosted glass, Clear, Aurora; offline wallpaper gallery; Settings in eight languages | A theme change applies live; Settings follows the Windows language |
| M12 | Notch assistant: an island at the top centre of the screen opens on hover; type a question while the app in front keeps focus; the answer streams in; optional screenshot; the user's own Groq key or an OpenAI-compatible endpoint, sealed with DPAPI | On a PC: hover opens it, typing goes only to the notch, the answer streams, moving away closes it and stops the reply |
| M13 | Installer, signing, auto-update, winget | Install and update work on a clean Windows |

M0 and M1 ship together: M1 is the only part CI can fully verify without a Windows PC.
