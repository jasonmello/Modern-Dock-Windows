//! The dock process. In M2 it has no visuals yet: a hidden window owns the
//! AppBar reservation, answers the guard, and keeps the taskbar hidden until
//! the dock exits.

use std::{
    cell::RefCell,
    sync::atomic::{AtomicIsize, AtomicU32, Ordering},
};

use dock_shell::{
    appbar::{AppBar, Edge},
    backup, taskbar,
};
use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, RECT, WPARAM},
        System::{
            Console::{CTRL_BREAK_EVENT, CTRL_C_EVENT, SetConsoleCtrlHandler},
            LibraryLoader::GetModuleHandleW,
            Threading::CreateMutexW,
        },
        UI::{
            HiDpi::{
                DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow,
                SetProcessDpiAwarenessContext,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
                GetSystemMetrics, MSG, PostMessageW, PostQuitMessage, RegisterClassW,
                RegisterWindowMessageW, SM_CXSCREEN, SM_CYSCREEN, SetTimer, TranslateMessage,
                WM_APP, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE, WM_TIMER, WNDCLASSW,
                WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
            },
        },
    },
    core::{BOOL, Owned, w},
};

use crate::{Result, guard, link};

/// Depth of the strip reserved for the dock, in device-independent pixels.
const DOCK_DEPTH_DIP: i32 = 64;
/// AppBar notifications arrive as this message.
const APPBAR_CALLBACK: u32 = WM_APP + 1;
/// Timer that re-hides the taskbar if Explorer shows it again on its own.
const REPAIR_TIMER: usize = 1;
const REPAIR_INTERVAL_MS: u32 = 2_000;

static WINDOW: AtomicIsize = AtomicIsize::new(0);
static HEALTH_CHECK: AtomicU32 = AtomicU32::new(0);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static APPBAR: RefCell<Option<AppBar>> = const { RefCell::new(None) };
}

pub fn run() -> Result<()> {
    // SAFETY: static name; the handle lives until the process exits.
    let _single = unsafe { Owned::new(CreateMutexW(None, false, w!("Local\\ModernDock.Dock"))?) };
    // SAFETY: reads this thread's last error right after the call.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return Err("Modern Dock is already running".into());
    }
    // SAFETY: process-wide setting made before any window exists.
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };

    // The guard must be running before the taskbar is touched.
    guard::spawn()?;
    let window = create_window()?;
    WINDOW.store(window.0 as isize, Ordering::Relaxed);
    // SAFETY: the handler only posts a message to our window.
    unsafe {
        // Some launchers start children ignoring Ctrl+C; clear that first.
        let _ = SetConsoleCtrlHandler(None, false);
        let _ = SetConsoleCtrlHandler(Some(on_console), true);
    }

    let path = backup::default_path();
    if let Err(error) = taskbar::take_over(&path) {
        // Not fatal: the repair timer and TaskbarCreated try again.
        eprintln!("modern-dock: {error}");
    }
    APPBAR.with_borrow_mut(|slot| *slot = AppBar::register(window, APPBAR_CALLBACK));
    reserve(window);
    // SAFETY: a timer on our own window.
    unsafe { SetTimer(Some(window), REPAIR_TIMER, REPAIR_INTERVAL_MS, None) };

    run_message_loop();

    APPBAR.with_borrow_mut(|slot| *slot = None);
    if taskbar::give_back(&path) {
        Ok(())
    } else {
        Err("could not confirm the taskbar came back; run modern-dock --restore".into())
    }
}

fn create_window() -> Result<HWND> {
    HEALTH_CHECK.store(link::health_message(), Ordering::Relaxed);
    // SAFETY: static, NUL-terminated name.
    let taskbar_created = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
    TASKBAR_CREATED.store(taskbar_created, Ordering::Relaxed);
    // SAFETY: standard class registration and window creation with valid,
    // static strings; the window procedure is defined below.
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: instance.into(),
            lpszClassName: link::WINDOW_CLASS,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err("could not register the dock window class".into());
        }
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            link::WINDOW_CLASS,
            w!("Modern Dock"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        Ok(window)
    }
}

fn run_message_loop() {
    let mut message = MSG::default();
    // SAFETY: the standard loop on this thread's own queue.
    unsafe {
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&message);
            let _ = DispatchMessageW(&message);
        }
    }
}

/// Reserves the dock's strip at the bottom of the primary display.
fn reserve(window: HWND) {
    // SAFETY: read-only system queries.
    let (width, height, dpi) = unsafe {
        (
            GetSystemMetrics(SM_CXSCREEN),
            GetSystemMetrics(SM_CYSCREEN),
            GetDpiForWindow(window).max(96),
        )
    };
    let screen = RECT {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    let depth = DOCK_DEPTH_DIP * dpi as i32 / 96;
    with_appbar(|appbar| appbar.reserve(Edge::Bottom, screen, depth));
}

/// Runs `action` on the AppBar unless it is missing or already in use
/// (Windows can call back into the window procedure during a reservation).
fn with_appbar(action: impl FnOnce(&mut AppBar)) {
    APPBAR.with(|cell| {
        if let Ok(mut slot) = cell.try_borrow_mut()
            && let Some(appbar) = slot.as_mut()
        {
            action(appbar);
        }
    });
}

fn repair(window: HWND, forced: bool) {
    if forced || taskbar::needs_repair() {
        if let Err(error) = taskbar::take_over(&backup::default_path()) {
            eprintln!("modern-dock: {error}");
        }
        with_appbar(AppBar::invalidate);
        reserve(window);
    }
}

unsafe extern "system" fn wndproc(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let health = HEALTH_CHECK.load(Ordering::Relaxed);
    let taskbar_created = TASKBAR_CREATED.load(Ordering::Relaxed);
    if health != 0 && message == health {
        return LRESULT(1);
    }
    if taskbar_created != 0 && message == taskbar_created {
        // Explorer restarted: its new taskbar is visible again.
        repair(window, true);
        return LRESULT(0);
    }
    match message {
        WM_TIMER if w.0 == REPAIR_TIMER => {
            repair(window, false);
            LRESULT(0)
        }
        WM_DISPLAYCHANGE => {
            reserve(window);
            LRESULT(0)
        }
        // Fullscreen handling arrives with the visible dock (M4).
        APPBAR_CALLBACK => LRESULT(0),
        WM_CLOSE => {
            // SAFETY: destroying our own window on its thread.
            let _ = unsafe { DestroyWindow(window) };
            LRESULT(0)
        }
        WM_DESTROY => {
            // Unregister the AppBar while the window still exists.
            APPBAR.with(|cell| {
                if let Ok(mut slot) = cell.try_borrow_mut() {
                    *slot = None;
                }
            });
            // SAFETY: ends this thread's message loop.
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        // SAFETY: default handling for everything else.
        _ => unsafe { DefWindowProcW(window, message, w, l) },
    }
}

unsafe extern "system" fn on_console(event: u32) -> BOOL {
    let window = WINDOW.load(Ordering::Relaxed);
    if (event == CTRL_C_EVENT || event == CTRL_BREAK_EVENT) && window != 0 {
        // SAFETY: posts a plain message; harmless if the window is gone.
        let _ = unsafe {
            PostMessageW(Some(HWND(window as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0))
        };
        return true.into();
    }
    false.into()
}
