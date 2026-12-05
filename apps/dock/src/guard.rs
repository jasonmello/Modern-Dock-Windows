//! The guard: a second copy of the exe that waits for the dock to exit
//! (normally, after a crash, or killed from Task Manager) and then gives the
//! taskbar back. It also gives it back while the dock stops answering, and
//! keeps watching in case the dock recovers.

use std::{env, os::windows::process::CommandExt, process::Command};

use dock_shell::{backup, taskbar};
use windows::{
    Win32::{
        Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
        System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
    },
    core::Owned,
};

use crate::{Result, link};

pub const FLAG: &str = "--guard";

/// No console, own process group: Ctrl+C in the dock's terminal must not
/// stop the guard too.
const DETACHED_PROCESS: u32 = 0x0000_0008;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
/// How often the guard checks that the dock still answers.
const HEALTH_INTERVAL_MS: u32 = 5_000;
/// Missed checks in a row (20 s) before the taskbar comes back.
const MISSES_BEFORE_RESTORE: u8 = 4;

/// Starts the guard for this process. Call before touching the taskbar.
pub fn spawn() -> Result<()> {
    let exe = env::current_exe()?;
    Command::new(exe)
        .args([FLAG, &std::process::id().to_string()])
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .spawn()?;
    Ok(())
}

/// The guard's whole life: watch the dock process `pid` until it exits.
pub fn run(pid: u32) -> Result<()> {
    let path = backup::default_path();
    // SAFETY: opening for SYNCHRONIZE only.
    let process = match unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
        // SAFETY: the handle is valid and owned from here on.
        Ok(handle) => unsafe { Owned::new(handle) },
        Err(error) => {
            // The dock may already have died before we got here.
            taskbar::give_back(&path);
            return Err(error.into());
        }
    };

    let mut health = Health::default();
    loop {
        // SAFETY: waiting on a handle we own.
        let wait = unsafe { WaitForSingleObject(*process, HEALTH_INTERVAL_MS) };
        if wait == WAIT_TIMEOUT {
            if health.observe(link::dock_responds(pid)) {
                eprintln!("modern-dock guard: dock not answering, restoring the taskbar");
                taskbar::give_back(&path);
            }
            continue;
        }
        // Exited, or the wait itself failed: either way, restore.
        if wait != WAIT_OBJECT_0 {
            eprintln!("modern-dock guard: wait failed ({wait:?}); restoring the taskbar");
        }
        break;
    }

    if taskbar::give_back(&path) {
        Ok(())
    } else {
        Err("could not confirm the taskbar came back; run modern-dock --restore".into())
    }
}

/// Counts missed health checks. `observe` returns true once per hang, when
/// the misses reach the limit; an answer resets it.
#[derive(Debug, Default)]
struct Health {
    missed: u8,
    restored: bool,
}

impl Health {
    fn observe(&mut self, responsive: bool) -> bool {
        if responsive {
            *self = Self::default();
            return false;
        }
        self.missed = self.missed.saturating_add(1);
        if self.missed >= MISSES_BEFORE_RESTORE && !self.restored {
            self.restored = true;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_once_after_enough_misses() {
        let mut health = Health::default();
        let fired: Vec<bool> = (0..8).map(|_| health.observe(false)).collect();
        assert_eq!(fired.iter().filter(|&&f| f).count(), 1);
        assert!(fired[usize::from(MISSES_BEFORE_RESTORE) - 1]);
    }

    #[test]
    fn an_answer_resets_the_count() {
        let mut health = Health::default();
        for _ in 0..MISSES_BEFORE_RESTORE - 1 {
            assert!(!health.observe(false));
        }
        assert!(!health.observe(true));
        for _ in 0..MISSES_BEFORE_RESTORE - 1 {
            assert!(!health.observe(false));
        }
        assert!(health.observe(false));
    }
}
