//! How the dock's processes find and talk to the running dock window.

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, WAIT_OBJECT_0, WPARAM},
        System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
        UI::WindowsAndMessaging::{
            FindWindowW, GetWindowThreadProcessId, PostMessageW, RegisterWindowMessageW,
            SMTO_ABORTIFHUNG, SMTO_ERRORONEXIT, SendMessageTimeoutW, WM_CLOSE,
        },
    },
    core::{Owned, PCWSTR, w},
};

/// Window class of the dock's main window, unique to this app.
pub const WINDOW_CLASS: PCWSTR = w!("ModernDockWindow");

/// How long the guard waits for a health answer before counting a miss.
const PING_TIMEOUT_MS: u32 = 250;

/// Registered message the guard sends; the dock answers it with 1.
pub fn health_message() -> u32 {
    // SAFETY: static, NUL-terminated name.
    unsafe { RegisterWindowMessageW(w!("ModernDock.HealthCheck")) }
}

/// The running dock's window and process ID, if there is one.
pub fn find_dock() -> Option<(HWND, u32)> {
    // SAFETY: read-only lookups; a stale handle yields pid 0.
    unsafe {
        let window = FindWindowW(WINDOW_CLASS, None).ok()?;
        let mut pid = 0u32;
        GetWindowThreadProcessId(window, Some(&mut pid));
        (pid != 0).then_some((window, pid))
    }
}

/// True if the dock window of process `pid` answers within the timeout.
pub fn dock_responds(pid: u32) -> bool {
    let Some((window, owner)) = find_dock() else {
        return false;
    };
    if owner != pid {
        return false;
    }
    // SAFETY: a scalar-only message with a bounded wait; nothing is shared.
    let answer = unsafe {
        SendMessageTimeoutW(
            window,
            health_message(),
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
            PING_TIMEOUT_MS,
            None,
        )
    };
    answer.0 != 0
}

/// Asks a running dock to close and waits up to `timeout_ms` for it to exit.
/// Returns true if a dock was running and has exited.
pub fn close_running_dock(timeout_ms: u32) -> bool {
    let Some((window, pid)) = find_dock() else {
        return false;
    };
    // SAFETY: opening for SYNCHRONIZE only; the handle is closed by `Owned`.
    let Ok(process) = (unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) }) else {
        return false;
    };
    // SAFETY: `process` is a valid handle we own from here on.
    let process = unsafe { Owned::new(process) };
    // SAFETY: posting a plain message; no pointers cross processes.
    let posted = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    // SAFETY: waiting on a handle we own.
    posted.is_ok() && unsafe { WaitForSingleObject(*process, timeout_ms) } == WAIT_OBJECT_0
}
