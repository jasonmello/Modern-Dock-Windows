//! Genie minimize: a window pours into its dock slot.
//!
//! The window image is cut into horizontal strips. Over the animation:
//! 1. its side edges bend into a funnel from the window's top corners down to
//!    the slot (`bend`, done by `BEND_END`);
//! 2. the image slides down through that funnel into the slot (`slide`,
//!    starting at `SLIDE_START`, accelerating).
//!
//! A strip's width depends only on its current height on screen, so the
//! image narrows as it travels. Restore plays the same frames backwards.

use std::f32::consts::PI;

/// Fraction of the animation by which the edges have finished bending.
pub const BEND_END: f32 = 0.5;
/// Fraction of the animation at which the image starts sliding.
pub const SLIDE_START: f32 = 0.15;

/// Screen rectangle by its four edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edges {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

/// Where one strip of the source image is drawn in a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strip {
    /// Rows of the source image, as fractions of its height (0 = top).
    pub source_top: f32,
    pub source_bottom: f32,
    /// Where it lands on screen; `None` once it has gone into the slot.
    pub target: Option<Edges>,
}

impl Strip {
    pub const EMPTY: Strip = Strip {
        source_top: 0.0,
        source_bottom: 0.0,
        target: None,
    };
}

/// A window above its dock slot. The slot must be below the window's top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Genie {
    pub window: Edges,
    pub slot: Edges,
}

fn smoothstep(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Genie {
    /// How far the side edges have bent toward the slot at time `t` (0..=1).
    #[must_use]
    pub fn bend(t: f32) -> f32 {
        smoothstep(t / BEND_END)
    }

    /// How far the image has slid toward the slot at time `t` (0..=1).
    #[must_use]
    pub fn slide(t: f32) -> f32 {
        let x = ((t - SLIDE_START) / (1.0 - SLIDE_START)).clamp(0.0, 1.0);
        x * x
    }

    /// Left and right edges of the funnel at screen height `y`.
    fn sides(&self, y: f32, bend: f32) -> (f32, f32) {
        let span = self.slot.top - self.window.top;
        let along = if span > 0.0 {
            ((y - self.window.top) / span).clamp(0.0, 1.0)
        } else {
            1.0
        };
        // Cosine ease: vertical at the window's top, vertical again at the slot.
        let curve = (1.0 - (PI * along).cos()) / 2.0 * bend;
        (
            self.window.left + (self.slot.left - self.window.left) * curve,
            self.window.right + (self.slot.right - self.window.right) * curve,
        )
    }

    /// Fills `strips` (equal slices, top to bottom) for time `t`, where 0 is the
    /// untouched window and 1 is fully inside the slot. Reuses the buffer, so
    /// a frame allocates nothing.
    pub fn frame(&self, t: f32, strips: &mut [Strip]) {
        let count = strips.len().max(1) as f32;
        let height = self.window.bottom - self.window.top;
        let bend = Self::bend(t);
        let travel = (self.slot.bottom - self.window.top).max(0.0);
        let shift = Self::slide(t) * travel;

        for (index, strip) in strips.iter_mut().enumerate() {
            let source_top = index as f32 / count;
            let source_bottom = (index + 1) as f32 / count;
            let top = self.window.top + source_top * height + shift;
            let bottom = (self.window.top + source_bottom * height + shift).min(self.slot.bottom);
            strip.source_top = source_top;
            strip.source_bottom = source_bottom;
            strip.target = if top < self.slot.bottom {
                let (left, right) = self.sides((top + bottom) / 2.0, bend);
                Some(Edges {
                    left,
                    top,
                    right,
                    bottom,
                })
            } else {
                None
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GENIE: Genie = Genie {
        window: Edges {
            left: 200.0,
            top: 100.0,
            right: 1000.0,
            bottom: 600.0,
        },
        slot: Edges {
            left: 1200.0,
            top: 1000.0,
            right: 1248.0,
            bottom: 1048.0,
        },
    };

    fn frame(t: f32) -> Vec<Strip> {
        let mut strips = vec![Strip::EMPTY; 100];
        GENIE.frame(t, &mut strips);
        strips
    }

    #[test]
    fn at_start_strips_cover_the_window_exactly() {
        let strips = frame(0.0);
        for strip in &strips {
            let Some(target) = strip.target else {
                panic!("strip hidden at t = 0");
            };
            assert_eq!(target.left, GENIE.window.left);
            assert_eq!(target.right, GENIE.window.right);
        }
        let first = strips.first().and_then(|s| s.target);
        let last = strips.last().and_then(|s| s.target);
        assert_eq!(first.map(|e| e.top), Some(GENIE.window.top));
        assert!(last.is_some_and(|e| (e.bottom - GENIE.window.bottom).abs() < 0.01));
    }

    #[test]
    fn at_the_end_every_strip_is_inside_the_slot() {
        assert!(frame(1.0).iter().all(|s| s.target.is_none()));
    }

    #[test]
    fn strips_never_go_below_the_slot() {
        for step in 0..=20 {
            for strip in frame(step as f32 / 20.0) {
                if let Some(target) = strip.target {
                    assert!(target.bottom <= GENIE.slot.bottom + 0.001);
                }
            }
        }
    }

    #[test]
    fn strips_narrow_on_the_way_down() {
        let strips = frame(0.6);
        let widths: Vec<f32> = strips
            .iter()
            .filter_map(|s| s.target)
            .map(|e| e.right - e.left)
            .collect();
        assert!(widths.len() > 1);
        for pair in widths.windows(2) {
            assert!(pair[1] <= pair[0] + 0.001);
        }
    }

    #[test]
    fn bend_and_slide_run_from_zero_to_one() {
        assert_eq!(Genie::bend(0.0), 0.0);
        assert_eq!(Genie::bend(1.0), 1.0);
        assert_eq!(Genie::slide(SLIDE_START), 0.0);
        assert_eq!(Genie::slide(1.0), 1.0);
    }

    #[test]
    fn an_empty_buffer_does_not_panic() {
        GENIE.frame(0.5, &mut []);
    }
}
