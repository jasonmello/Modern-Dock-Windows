# Architecture

## Crates
- `crates/dock-core`: platform-independent logic. Every function is pure or owns plain data, so it is unit-tested on any OS. Other crates call it; it calls nothing.
  - `crates/dock-core/src/magnify.rs#magnify`: icon sizes and positions under the cursor.
  - `crates/dock-core/src/spring.rs#Spring`: the only animation primitive for hover and hide.
  - `crates/dock-core/src/genie.rs#Genie`: strip placement for minimize and restore.
  - `crates/dock-core/src/roster.rs#Roster`: pinned apps, groups, running apps, order.
  - `crates/dock-core/src/visibility.rs#should_hide`: when the dock and menu bar hide.
  - `crates/dock-core/src/hit.rs#active_area`: which part of the dock window takes the pointer; the rest clicks through. `crates/dock-core/src/hit.rs#pixel_cover` turns it into the window region; `crates/dock-core/src/hit.rs#leave_ends_hover` ignores false pointer-leave events from child windows.
  - `crates/dock-core/src/spring.rs#curve`: a spring's motion as cubic segments the compositor plays on its own thread.
- `crates/shell`: Windows integration; with `apps/dock`, the only code allowed `unsafe` (each block has a SAFETY comment).
  - `crates/shell/src/taskbar.rs#take_over`: auto-hide on, then every taskbar window transparent and click-through. `crates/shell/src/taskbar.rs#give_back` reverses it and deletes the backup only after it is confirmed.
  - `crates/shell/src/backup.rs#save_once`: the user's auto-hide setting, saved before any change; without it the taskbar is not touched.
  - `crates/shell/src/appbar.rs#AppBar`: reserves the dock's strip so maximized windows stop beside it.
- `crates/config` (M3+): `%APPDATA%\ModernDock\config.json`, atomic write, live reload by a registered window message.
- `crates/net` (M8+): one HTTP client; URLs only in its `endpoints.rs`.
- `apps/dock`: the executable. Modes of the same exe: no arguments (the dock), `--guard <pid>`, `--restore`, and later `--usage-worker` (M8+).
  - `apps/dock/src/dock.rs#run`: single instance, starts the guard, takes the taskbar over, reserves the strip, re-hides the taskbar if Explorer shows it again (`TaskbarCreated` and a 2 s check), gives it back on exit.
  - `apps/dock/src/guard.rs#run`: waits on the dock process; gives the taskbar back when it exits, and after 4 missed health checks (5 s apart) while it hangs.
  - `apps/dock/src/link.rs#WINDOW_CLASS`: how the guard and `--restore` find the running dock.

## Planned runtime shape (M2+, not built yet)
- One UI thread (COM STA) with a dispatcher queue for Windows.UI.Composition.
- Idle: blocks in the message loop. Animating: one step per compositor frame.
- Rendering: hardware D3D11 device first, WARP on failure or device loss.
- Dock window (M3+): `WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP`, shown with `SW_SHOWNOACTIVATE`. It never takes focus from the app in front, never shows in Alt+Tab, and draws only through composition.
- Click-through (M3+): `SetWindowRgn` with the `pixel_cover` of the active area, so other processes get clicks outside it; `WM_NCHITTEST` answers `HTTRANSPARENT` outside it for windows in our own thread. Region swaps to the wake strip only after the hide slide settles.
- Hover (M3+): `TrackMouseEvent(TME_LEAVE)` re-armed on each enter; a leave counts only through `leave_ends_hover`.
- Show and hide slides (M4+): hand the compositor one `Spring::curve` instead of stepping each frame. Magnification still steps per frame, because its target follows the cursor.
- Notch assistant (M12+): its own never-activating window at the top centre, using the same click-through and hover rules as the dock. While it is open, a `WH_KEYBOARD_LL` hook turns keys into text for the notch and swallows them; Win and Alt chords pass through. The hook is removed when the notch closes.

## Capabilities (undocumented Windows APIs)
Jump lists, overlay badges from other apps, toast badges and the tray flyout rely on interfaces Windows does not document. Each lives behind a capability that:
1. probes itself at startup (interface query or file check) and records the Windows build;
2. turns itself off on any failure and reports a reason string;
3. is shown in Settings as on, off by user, or unavailable with that reason.

No other code calls these APIs directly.
