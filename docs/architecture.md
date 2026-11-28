# Architecture

## Crates
- `crates/dock-core`: platform-independent logic. Every function is pure or owns plain data, so it is unit-tested on any OS. Other crates call it; it calls nothing.
  - `crates/dock-core/src/magnify.rs#magnify`: icon sizes and positions under the cursor.
  - `crates/dock-core/src/spring.rs#Spring`: the only animation primitive for hover and hide.
  - `crates/dock-core/src/genie.rs#Genie`: strip placement for minimize and restore.
  - `crates/dock-core/src/roster.rs#Roster`: pinned apps, groups, running apps, order.
  - `crates/dock-core/src/visibility.rs#should_hide`: when the dock and menu bar hide.
- `crates/shell` (M2+): Windows integration. Owns every `unsafe` call.
- `crates/config` (M3+): `%APPDATA%\ModernDock\config.json`, atomic write, live reload by a registered window message.
- `crates/net` (M8+): one HTTP client; URLs only in its `endpoints.rs`.
- `apps/dock` (M2+): the executable. Helper modes of the same exe: `--guard <pid>`, `--usage-worker`, `--restore`.

## Planned runtime shape (M2+, not built yet)
- One UI thread (COM STA) with a dispatcher queue for Windows.UI.Composition.
- Idle: blocks in the message loop. Animating: one step per compositor frame.
- Rendering: hardware D3D11 device first, WARP on failure or device loss.
- A separate guard process restores the taskbar if the dock exits, crashes or stops answering.

## Capabilities (undocumented Windows APIs)
Jump lists, overlay badges from other apps, toast badges and the tray flyout rely on interfaces Windows does not document. Each lives behind a capability that:
1. probes itself at startup (interface query or file check) and records the Windows build;
2. turns itself off on any failure and reports a reason string;
3. is shown in Settings as on, off by user, or unavailable with that reason.

No other code calls these APIs directly.
