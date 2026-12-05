//! The Modern-Dock-Windows executable.
//!
//! One exe, several roles:
//! - no arguments: the dock itself;
//! - `--guard <pid>`: the watchdog that gives the taskbar back if the dock
//!   exits, crashes or stops answering;
//! - `--restore`: closes a running dock and gives the taskbar back.

mod dock;
mod guard;
mod link;

use std::{error::Error, process::ExitCode};

use dock_shell::{backup, taskbar};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const USAGE: &str = "usage: modern-dock [--restore]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [] => dock::run(),
        [flag] if flag == "--restore" => restore(),
        [flag, pid] if flag == guard::FLAG => match pid.parse() {
            Ok(pid) => guard::run(pid),
            Err(_) => Err(USAGE.into()),
        },
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("modern-dock: {error}");
            ExitCode::FAILURE
        }
    }
}

fn restore() -> Result<()> {
    if link::close_running_dock(5_000) {
        println!("Closed the running dock.");
    }
    if taskbar::give_back(&backup::default_path()) {
        println!("Taskbar restored.");
        Ok(())
    } else {
        Err("could not confirm the taskbar came back; run --restore again".into())
    }
}
