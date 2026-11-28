//! Registering a window as an AppBar reserves a strip along a screen edge,
//! so maximized windows stop beside the dock instead of under it.

use std::mem::size_of;

use windows::Win32::{
    Foundation::{HWND, RECT},
    UI::Shell::{
        ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS,
        APPBARDATA, SHAppBarMessage,
    },
};

/// `wParam` of the callback message when a fullscreen app opens or closes.
pub const ABN_FULLSCREENAPP: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

/// The strip `depth` pixels deep along `edge` of `screen`.
#[must_use]
pub fn strip(edge: Edge, screen: RECT, depth: i32) -> RECT {
    match edge {
        Edge::Top => RECT {
            bottom: screen.top + depth,
            ..screen
        },
        Edge::Bottom => RECT {
            top: screen.bottom - depth,
            ..screen
        },
        Edge::Left => RECT {
            right: screen.left + depth,
            ..screen
        },
        Edge::Right => RECT {
            left: screen.right - depth,
            ..screen
        },
    }
}

/// Puts back the depth after another bar on the same edge pushed the strip
/// inward: the side away from the edge moves, the edge side stays.
#[must_use]
pub fn keep_depth(edge: Edge, mut rect: RECT, depth: i32) -> RECT {
    match edge {
        Edge::Top => rect.bottom = rect.top + depth,
        Edge::Bottom => rect.top = rect.bottom - depth,
        Edge::Left => rect.right = rect.left + depth,
        Edge::Right => rect.left = rect.right - depth,
    }
    rect
}

/// A registered AppBar; unregisters itself when dropped.
pub struct AppBar {
    hwnd: HWND,
    reserved: Option<RECT>,
}

impl AppBar {
    /// Registers `hwnd`. Windows sends notifications to it as `callback`
    /// messages, with the notification code in `wParam`.
    #[must_use]
    pub fn register(hwnd: HWND, callback: u32) -> Option<Self> {
        let mut data = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            uCallbackMessage: callback,
            ..Default::default()
        };
        // SAFETY: `data` is a valid APPBARDATA with its size set.
        let registered = unsafe { SHAppBarMessage(ABM_NEW, &mut data) } != 0;
        registered.then_some(Self {
            hwnd,
            reserved: None,
        })
    }

    /// Reserves `depth` pixels along `edge` of `screen`. Calls Windows only
    /// when the strip changes: each reservation broadcasts a settings change,
    /// and repeating it would loop.
    pub fn reserve(&mut self, edge: Edge, screen: RECT, depth: i32) {
        let wanted = strip(edge, screen, depth);
        if self.reserved == Some(wanted) {
            return;
        }
        let mut data = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: self.hwnd,
            uEdge: match edge {
                Edge::Top => ABE_TOP,
                Edge::Bottom => ABE_BOTTOM,
                Edge::Left => ABE_LEFT,
                Edge::Right => ABE_RIGHT,
            },
            rc: wanted,
            ..Default::default()
        };
        // SAFETY: `data` stays valid for both synchronous calls.
        unsafe {
            SHAppBarMessage(ABM_QUERYPOS, &mut data);
            data.rc = keep_depth(edge, data.rc, depth);
            SHAppBarMessage(ABM_SETPOS, &mut data);
        }
        // Count it as done only if Windows granted the requested depth.
        let (got, want) = (data.rc, wanted);
        let granted = match edge {
            Edge::Top | Edge::Bottom => got.top == want.top && got.bottom == want.bottom,
            Edge::Left | Edge::Right => got.left == want.left && got.right == want.right,
        };
        self.reserved = granted.then_some(wanted);
    }

    /// Forgets the last reservation so the next `reserve` asks Windows again
    /// (after Explorer restarts, for example).
    pub fn invalidate(&mut self) {
        self.reserved = None;
    }
}

impl Drop for AppBar {
    fn drop(&mut self) {
        let mut data = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: self.hwnd,
            ..Default::default()
        };
        // SAFETY: `data` is valid for the synchronous call.
        unsafe { SHAppBarMessage(ABM_REMOVE, &mut data) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: RECT = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };

    #[test]
    fn bottom_strip_hugs_the_bottom_edge() {
        let rect = strip(Edge::Bottom, SCREEN, 64);
        assert_eq!(
            (rect.left, rect.top, rect.right, rect.bottom),
            (0, 1016, 1920, 1080)
        );
    }

    #[test]
    fn side_strips_hug_their_edges() {
        let left = strip(Edge::Left, SCREEN, 64);
        let right = strip(Edge::Right, SCREEN, 64);
        assert_eq!((left.left, left.right), (0, 64));
        assert_eq!((right.left, right.right), (1856, 1920));
    }

    #[test]
    fn keep_depth_moves_only_the_inner_side() {
        let pushed = RECT {
            top: 968,
            bottom: 1032,
            ..SCREEN
        };
        let fixed = keep_depth(Edge::Bottom, pushed, 64);
        assert_eq!((fixed.top, fixed.bottom), (968, 1032));
        let squeezed = RECT {
            bottom: 10,
            ..SCREEN
        };
        let top = keep_depth(Edge::Top, squeezed, 32);
        assert_eq!((top.top, top.bottom), (0, 32));
    }
}
