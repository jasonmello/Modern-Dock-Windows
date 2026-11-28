//! Where the dock window takes the pointer and where clicks fall through.
//!
//! The dock window is larger than what it draws: magnified icons need room
//! above the row, and a hidden dock still needs a thin strip at the screen
//! edge to wake it. Everywhere else the pointer must reach the window
//! behind. The shell does that with two layers fed by this module:
//! a window region (the OS never routes a hit outside it, in any process)
//! and a hit test that answers "transparent" outside the active area.

use crate::geometry::Rect;

/// Rectangle in whole physical pixels. Right and bottom are exclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// The smallest pixel rectangle that covers `area` at `scale` (physical
/// pixels per device-independent pixel). Edges round outward so the region
/// never clips a partly covered pixel. `None` when the result would be
/// empty: the caller keeps its previous region instead of setting an empty
/// one, which would make the window take no input at all.
#[must_use]
pub fn pixel_cover(area: &Rect, scale: f32) -> Option<PixelRect> {
    let rect = PixelRect {
        left: (area.x * scale).floor() as i32,
        top: (area.y * scale).floor() as i32,
        right: (area.right() * scale).ceil() as i32,
        bottom: (area.bottom() * scale).ceil() as i32,
    };
    let non_empty = rect.right > rect.left && rect.bottom > rect.top;
    non_empty.then_some(rect)
}

/// What a point inside the dock window hits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// The dock takes the pointer.
    Dock,
    /// The pointer goes to the window behind.
    PassThrough,
}

/// Hit test for a point in window coordinates against the active area.
#[must_use]
pub fn hit_test(active: &Rect, x: f32, y: f32) -> Hit {
    if active.contains(x, y) {
        Hit::Dock
    } else {
        Hit::PassThrough
    }
}

/// The two areas the dock window switches between, in window coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Areas {
    /// Thin strip at the screen edge that wakes a hidden dock.
    pub wake_strip: Rect,
    /// Everything the shown dock draws, magnification included.
    pub dock: Rect,
}

/// The area that takes the pointer right now.
///
/// A shown dock takes its full area at once, so it is usable while it
/// still slides in. A dock that is hiding keeps its full area until the
/// slide settles; switching to the strip earlier would clip the slide
/// mid-flight. Only a hidden, settled dock shrinks to the wake strip.
#[must_use]
pub fn active_area(areas: &Areas, shown: bool, motion_settled: bool) -> Rect {
    if shown || !motion_settled {
        areas.dock
    } else {
        areas.wake_strip
    }
}

/// True when a pointer-leave event should end hover.
///
/// Child windows (previews, menus, a web view) take the pointer and send
/// the parent a leave while the cursor is still over the dock. Trusting
/// that event would hide and re-show the dock in a loop, so the leave
/// counts only when the cursor is really outside `area`. A cursor position
/// that cannot be read (`None`) counts as outside.
#[must_use]
pub fn leave_ends_hover(area: &Rect, cursor: Option<(f32, f32)>) -> bool {
    cursor.is_none_or(|(x, y)| !area.contains(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREAS: Areas = Areas {
        wake_strip: Rect::new(0.0, 196.0, 1000.0, 4.0),
        dock: Rect::new(100.0, 40.0, 800.0, 160.0),
    };

    #[test]
    fn pixel_cover_rounds_outward() {
        let area = Rect::new(10.3, 0.0, 20.0, 14.1);
        let px = pixel_cover(&area, 1.25);
        assert_eq!(
            px,
            Some(PixelRect {
                left: 12,
                top: 0,
                right: 38,
                bottom: 18,
            })
        );
    }

    #[test]
    fn pixel_cover_of_an_empty_area_is_none() {
        assert_eq!(pixel_cover(&Rect::new(5.0, 5.0, 0.0, 10.0), 1.0), None);
        assert_eq!(pixel_cover(&Rect::new(5.0, 5.0, 10.0, -1.0), 1.0), None);
    }

    #[test]
    fn hit_test_passes_through_outside_the_active_area() {
        let dock = AREAS.dock;
        assert_eq!(hit_test(&dock, 500.0, 100.0), Hit::Dock);
        assert_eq!(hit_test(&dock, 50.0, 100.0), Hit::PassThrough);
        assert_eq!(hit_test(&dock, 500.0, 10.0), Hit::PassThrough);
    }

    #[test]
    fn shown_dock_takes_its_full_area_even_while_moving() {
        assert_eq!(active_area(&AREAS, true, false), AREAS.dock);
        assert_eq!(active_area(&AREAS, true, true), AREAS.dock);
    }

    #[test]
    fn hiding_dock_keeps_its_full_area_until_the_slide_settles() {
        assert_eq!(active_area(&AREAS, false, false), AREAS.dock);
        assert_eq!(active_area(&AREAS, false, true), AREAS.wake_strip);
    }

    #[test]
    fn leave_with_the_cursor_still_inside_does_not_end_hover() {
        assert!(!leave_ends_hover(&AREAS.dock, Some((500.0, 100.0))));
    }

    #[test]
    fn leave_with_the_cursor_outside_or_unknown_ends_hover() {
        assert!(leave_ends_hover(&AREAS.dock, Some((50.0, 100.0))));
        assert!(leave_ends_hover(&AREAS.dock, None));
    }
}
