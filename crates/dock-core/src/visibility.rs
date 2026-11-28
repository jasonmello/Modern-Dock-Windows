//! When the dock (or menu bar) should hide.

use crate::geometry::Rect;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HideMode {
    /// Always on screen, except under a fullscreen app.
    #[default]
    AlwaysVisible,
    /// Hidden until the pointer reaches the screen edge.
    Automatic,
    /// Hidden only while the front window reaches under it.
    Intelligent,
}

/// Things that keep the dock on screen whatever the mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holds {
    pub pointer_over: bool,
    pub menu_open: bool,
    pub dragging: bool,
    pub preview_open: bool,
}

impl Holds {
    #[must_use]
    pub fn any(&self) -> bool {
        self.pointer_over || self.menu_open || self.dragging || self.preview_open
    }
}

/// What the shell knows about the front window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Foreground {
    /// Visible frame of the front app window (DWM extended frame), if any.
    /// `None` for the desktop, shell UI or no window.
    pub frame: Option<Rect>,
    pub fullscreen: bool,
}

/// True when `frame` reaches under the dock's area.
#[must_use]
pub fn covers(frame: &Rect, dock: &Rect) -> bool {
    frame.overlaps(dock)
}

/// Decides whether the dock at `dock` should hide right now.
#[must_use]
pub fn should_hide(mode: HideMode, holds: Holds, foreground: Foreground, dock: &Rect) -> bool {
    if foreground.fullscreen {
        // A fullscreen app wins over every mode, as with the Windows taskbar,
        // unless the user is in the middle of using the dock.
        return !holds.any();
    }
    if holds.any() {
        return false;
    }
    match mode {
        HideMode::AlwaysVisible => false,
        HideMode::Automatic => true,
        HideMode::Intelligent => foreground.frame.is_some_and(|frame| covers(&frame, dock)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCK: Rect = Rect::new(400.0, 1000.0, 800.0, 80.0);

    fn window(bottom: f32) -> Foreground {
        Foreground {
            frame: Some(Rect::new(100.0, 100.0, 1000.0, bottom - 100.0)),
            fullscreen: false,
        }
    }

    #[test]
    fn always_visible_never_hides_for_normal_windows() {
        assert!(!should_hide(
            HideMode::AlwaysVisible,
            Holds::default(),
            window(1080.0),
            &DOCK
        ));
    }

    #[test]
    fn automatic_hides_unless_held() {
        let none = Foreground::default();
        assert!(should_hide(
            HideMode::Automatic,
            Holds::default(),
            none,
            &DOCK
        ));
        let held = Holds {
            menu_open: true,
            ..Holds::default()
        };
        assert!(!should_hide(HideMode::Automatic, held, none, &DOCK));
    }

    #[test]
    fn intelligent_hides_only_when_covered() {
        let mode = HideMode::Intelligent;
        assert!(should_hide(mode, Holds::default(), window(1050.0), &DOCK));
        assert!(!should_hide(mode, Holds::default(), window(900.0), &DOCK));
        assert!(!should_hide(
            mode,
            Holds::default(),
            Foreground::default(),
            &DOCK
        ));
    }

    #[test]
    fn a_window_ending_exactly_at_the_dock_does_not_cover_it() {
        assert!(!should_hide(
            HideMode::Intelligent,
            Holds::default(),
            window(1000.0),
            &DOCK
        ));
    }

    #[test]
    fn fullscreen_hides_even_when_always_visible() {
        let full = Foreground {
            frame: None,
            fullscreen: true,
        };
        assert!(should_hide(
            HideMode::AlwaysVisible,
            Holds::default(),
            full,
            &DOCK
        ));
    }
}
