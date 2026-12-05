# Decisions

- 2026-11-28 · Start from the shape of crafter-station/Muelle (Rust, Win32 + Windows.UI.Composition, Tauri settings) with our own code. Reason: its architecture is proven; its weak spots are specific and fixable.
- 2026-11-28 · Undocumented Windows APIs only behind probed capabilities. Reason: a Windows update can break them; the dock must degrade, not misbehave.
- 2026-11-28 · All network access in one crate with one endpoint list, mirrored in `docs/privacy.md`. Reason: Muelle's docs claimed the dock never used the network while it did.
- 2026-11-28 · Hardware rendering with WARP fallback. Reason: Muelle forces WARP (software) always.
- 2026-11-28 · AI-usage providers get recorded-response fixtures and a distinct "endpoint changed" state. Reason: their endpoints are internal and change without notice.
- 2026-11-28 · CI on `windows-latest` is the compiler of record. Reason: the maintainer's Mac has no Rust toolchain by choice.
- 2026-11-28 · Core crate named `dock-core`, not `core`. Reason: `core` clashes with Rust's built-in crate.
- 2026-11-28 · Dock window never activates and clicks through outside its active area (window region plus hit test); show/hide slides run on the compositor as precomputed spring curves. Reason: proven in ankitdey01/notchbud; the dock must not steal focus, block clicks above it, or use CPU while a slide plays.
- 2026-11-28 · No low-level keyboard hook. Reason: notchbud needs one to type into a window that never activates; the dock has no text input. Revisit only if a search field is added. (Superseded by the notch assistant decision below.)
- 2026-11-28 · `unsafe` forbidden in `dock-core`, allowed in `crates/shell` and `apps/dock` with a SAFETY comment per block (clippy `undocumented_unsafe_blocks`). Reason: Win32 needs it; keeping it out of the logic crate keeps that crate testable anywhere.
- 2026-11-28 · CI writes `Cargo.lock` and uploads it when stale. Reason: no local toolchain to run `cargo` on the maintainer's Mac.
- 2026-11-28 · Repository private at first; license chosen before going public. Reason: fluxo-github license guide.
- 2026-11-28 · Scope: every Muelle feature (v0.1.27 README), plus an Apple-style glass dock with its animations; roadmap gained M10 (files) and M11 (appearance, languages), installer moved to M12. Reason: maintainer's choice.
- 2026-11-28 · License: GPL-3.0-or-later, and the repository goes public. Reason: maintainer's choice; forks of the dock must stay open source. Version 3 rather than 2 because it can include Apache-2.0 code.
- 2026-11-28 · Add a notch assistant (M12) modelled on ankitdey01/notchbud; installer moves to M13. A low-level keyboard hook is installed only while the notch is open, passes Win and Alt chords to the system, and swallows only keys it delivers to the notch. Reason: maintainer's choice; typing into a window that never activates needs the hook, and limiting it to the open notch keeps it from touching normal typing.
