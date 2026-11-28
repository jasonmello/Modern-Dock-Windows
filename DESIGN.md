# Design

No interface code exists yet. This file records only what the code already decides; values are added from the code when the dock window lands (M3), never invented ahead of it.

## Principles (from decisions already made)
- Calm when idle: no animation, no CPU use when nothing changes.
- Motion is physical, not timed: springs settle on their own; nothing overshoots.
- Never strand the user: if the dock fails, the Windows taskbar comes back.
- Say why a feature is off: a disabled capability shows its reason in Settings.

## Motion (from `crates/dock-core`)
- Hover magnification: critically damped spring, `HOVER_OMEGA` in `crates/dock-core/src/spring.rs#HOVER_OMEGA` (about 0.2 s to settle).
- Magnification reach: `DEFAULT_RANGE_IN_ICONS` icons each side, `crates/dock-core/src/magnify.rs#DEFAULT_RANGE_IN_ICONS`.
- Show and hide slides play on the compositor from `crates/dock-core/src/spring.rs#curve`, so an idle UI thread stays idle while they run.
- Genie: edges finish bending at `BEND_END`, image starts sliding at `SLIDE_START` (`crates/dock-core/src/genie.rs#SLIDE_START`).

## Visual target (decided, values come with M3)
The dock looks and moves like the macOS dock. Values (blur, colors, radii, timings) are measured and added here when the dock window lands; until then this is the target, not a spec.
- Material: translucent glass over the wallpaper (backdrop blur), a thin light edge, fully rounded ends. Windows 10 has no backdrop blur for desktop apps, so it falls back to a solid color there.
- Layout: pinned apps, a thin separator, running apps; a Downloads stack and the Recycle Bin at the far end. A small dot under each running app.
- Motion: magnification under the cursor; launch bounce while an app starts; attention bounce when an app asks for it; genie or scale on minimize; slide in and out for auto-hide; icons glide to make room when reordering. The bounces are hops of the icon, not overshoot of a spring.
- No Apple assets: our own icons for Downloads and Recycle Bin, app icons from Windows.

## To fill in M3
Colors, materials, typography, spacing, components, voice and content rules.
