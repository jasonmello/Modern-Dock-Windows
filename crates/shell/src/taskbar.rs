//! Hiding the Windows taskbar while the dock runs, and giving it back.
//!
//! Two steps, both reversible:
//! 1. turn on the taskbar's auto-hide, which frees the screen area it held;
//! 2. make every taskbar window fully transparent and click-through.
//!
//! `ShowWindow(SW_HIDE)` is not used: Explorer on Windows 11 shows the
//! taskbar again. The user's own auto-hide setting is saved first (see
//! `backup`); without that backup, nothing is touched.

use std::{io, mem::size_of, path::Path};

use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM},
        UI::{
            Shell::{ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage},
            WindowsAndMessaging::{
                FindWindowExW, FindWindowW, GWL_EXSTYLE, GetLayeredWindowAttributes,
                GetWindowLongPtrW, IsWindow, LWA_ALPHA, SetLayeredWindowAttributes,
                SetWindowLongPtrW, WS_EX_LAYERED, WS_EX_TRANSPARENT,
            },
        },
    },
    core::{PCWSTR, w},
};

use crate::backup;

const PRIMARY: PCWSTR = w!("Shell_TrayWnd");
const SECONDARY: PCWSTR = w!("Shell_SecondaryTrayWnd");
const GHOST: isize = (WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) as isize;

/// Why the taskbar was not taken over.
#[derive(Debug)]
pub enum TakeOverError {
    /// Explorer has not created the taskbar yet (early at sign-in).
    NoTaskbar,
    /// The user's setting could not be saved; nothing was changed.
    Backup(io::Error),
    /// Windows did not apply auto-hide or transparency.
    NotApplied,
}

impl std::fmt::Display for TakeOverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoTaskbar => write!(f, "the Windows taskbar does not exist yet"),
            Self::Backup(error) => write!(f, "could not save the taskbar setting: {error}"),
            Self::NotApplied => write!(f, "Windows did not hide the taskbar"),
        }
    }
}

impl std::error::Error for TakeOverError {}

/// Hides the taskbar on every display. Safe to call again, for example after
/// Explorer restarts and sends `TaskbarCreated`.
pub fn take_over(backup_path: &Path) -> Result<(), TakeOverError> {
    let bars = taskbars();
    let Some(&primary) = bars.first() else {
        return Err(TakeOverError::NoTaskbar);
    };
    let autohide = autohide(primary).ok_or(TakeOverError::NoTaskbar)?;
    backup::save_once(backup_path, autohide).map_err(TakeOverError::Backup)?;
    if !autohide && !set_autohide(primary, true) {
        return Err(TakeOverError::NotApplied);
    }
    let mut hidden = true;
    for bar in bars {
        hidden &= is_ghost(bar) || set_ghost(bar, true);
    }
    if hidden {
        Ok(())
    } else {
        Err(TakeOverError::NotApplied)
    }
}

/// Shows the taskbar again and restores the saved auto-hide setting, then
/// deletes the backup. Without a backup it only makes the taskbar visible.
/// Returns false if anything could not be confirmed; the backup is then kept
/// so a later call (the guard, or `--restore`) can finish the job.
pub fn give_back(backup_path: &Path) -> bool {
    let saved = backup::read(backup_path);
    let bars = taskbars();
    let mut restored = true;
    for &bar in &bars {
        restored &= set_ghost(bar, false);
    }
    match (saved, bars.first()) {
        (Ok(Some(original)), Some(&primary)) => {
            restored &= set_autohide(primary, original);
            restored && backup::remove(backup_path).is_ok()
        }
        // A backup but no taskbar: keep the backup for later.
        (Ok(Some(_)), None) => false,
        (Ok(None), _) => restored,
        // Unreadable backup: the taskbar is visible again, but keep the file.
        (Err(_), _) => false,
    }
}

/// True when some taskbar is visible again (Explorer may undo the ghosting).
#[must_use]
pub fn needs_repair() -> bool {
    taskbars().into_iter().any(|bar| !is_ghost(bar))
}

fn taskbars() -> Vec<HWND> {
    let mut found = Vec::new();
    // SAFETY: read-only window lookups with static class names.
    unsafe {
        if let Ok(primary) = FindWindowW(PRIMARY, None) {
            found.push(primary);
        }
        let mut previous = None;
        while let Ok(bar) = FindWindowExW(None, previous, SECONDARY, None) {
            found.push(bar);
            previous = Some(bar);
        }
    }
    found
}

fn appbar_data(primary: HWND) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: primary,
        ..Default::default()
    }
}

/// The taskbar's auto-hide state, or `None` if the taskbar is gone.
fn autohide(primary: HWND) -> Option<bool> {
    let mut data = appbar_data(primary);
    // SAFETY: `data` is a valid APPBARDATA with its size set.
    let state = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data) };
    // SAFETY: read-only check that the handle still names a window.
    let alive = unsafe { IsWindow(Some(primary)) }.as_bool();
    alive.then_some(state as u32 & ABS_AUTOHIDE != 0)
}

fn set_autohide(primary: HWND, enabled: bool) -> bool {
    let mut data = appbar_data(primary);
    // SAFETY: `data` is a valid APPBARDATA with its size set.
    let current = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data) } as u32;
    let wanted = if enabled {
        current | ABS_AUTOHIDE
    } else {
        current & !ABS_AUTOHIDE
    };
    data.lParam = LPARAM(wanted as isize);
    // SAFETY: as above. ABM_SETSTATE always returns TRUE, so verify below.
    unsafe { SHAppBarMessage(ABM_SETSTATE, &mut data) };
    autohide(primary) == Some(enabled)
}

fn set_ghost(bar: HWND, ghost: bool) -> bool {
    // SAFETY: `bar` came from FindWindow; on a destroyed window these calls
    // fail without effect, and the checks below report it.
    unsafe {
        let style = GetWindowLongPtrW(bar, GWL_EXSTYLE);
        if ghost {
            SetWindowLongPtrW(bar, GWL_EXSTYLE, style | GHOST);
            if SetLayeredWindowAttributes(bar, COLORREF(0), 0, LWA_ALPHA).is_err() {
                return false;
            }
        } else if style & GHOST != 0 {
            let _ = SetLayeredWindowAttributes(bar, COLORREF(0), 255, LWA_ALPHA);
            SetWindowLongPtrW(bar, GWL_EXSTYLE, style & !GHOST);
        }
    }
    if ghost {
        is_ghost(bar)
    } else {
        // SAFETY: read-only checks; a destroyed window does not pass.
        unsafe {
            IsWindow(Some(bar)).as_bool() && GetWindowLongPtrW(bar, GWL_EXSTYLE) & GHOST == 0
        }
    }
}

fn is_ghost(bar: HWND) -> bool {
    // SAFETY: read-only queries with valid out-pointers.
    unsafe {
        if GetWindowLongPtrW(bar, GWL_EXSTYLE) & GHOST != GHOST {
            return false;
        }
        let mut alpha = 255u8;
        let mut flags = Default::default();
        GetLayeredWindowAttributes(bar, None, Some(&mut alpha), Some(&mut flags)).is_ok()
            && alpha == 0
            && flags.contains(LWA_ALPHA)
    }
}
