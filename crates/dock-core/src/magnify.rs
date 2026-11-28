//! Cursor magnification ("fisheye") along the dock.
//!
//! Each icon's scale follows a smooth bump centred on the cursor:
//! `f(d) = 1 − 3d² + 2d³`, with `d = |x − cursor| / range`, zero past `range`.
//! Neighbours are pushed apart by the integral of that bump, so icons grow
//! without overlapping and the whole dock widens by at most
//! `(max_scale − 1) · range`, split equally between both ends.

use crate::geometry::Rect;

/// How far the effect reaches on each side of the cursor, in icon pitches.
pub const DEFAULT_RANGE_IN_ICONS: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotKind {
    /// Grows under the cursor.
    Icon,
    /// Only moves; never grows.
    Separator,
}

/// One dock item at rest, relative to the dock's left edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub kind: SlotKind,
    pub rect: Rect,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Magnifier {
    /// Scale of the icon right under the cursor, e.g. 2.0 doubles it.
    pub max_scale: f32,
    /// Reach of the effect on each side of the cursor, in pixels.
    pub range: f32,
}

impl Magnifier {
    /// Reach of `DEFAULT_RANGE_IN_ICONS` icons, given an icon size and gap.
    #[must_use]
    pub fn for_icons(icon: f32, gap: f32, max_scale: f32) -> Self {
        Self {
            max_scale,
            range: DEFAULT_RANGE_IN_ICONS * (icon + gap),
        }
    }

    /// Widest the dock can grow at full effect.
    #[must_use]
    pub fn max_growth(&self) -> f32 {
        (self.max_scale - 1.0).max(0.0) * self.range
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Magnified {
    /// Left edge of the dock background; negative when it grows left.
    pub left: f32,
    /// Right edge of the dock background.
    pub right: f32,
    /// One rectangle per input slot, in the same order.
    pub rects: Vec<Rect>,
}

impl Magnified {
    /// Index of the icon under `x`, counting half of each neighbouring gap.
    #[must_use]
    pub fn icon_at(&self, slots: &[Slot], x: f32, gap: f32) -> Option<usize> {
        self.rects
            .iter()
            .zip(slots)
            .position(|(rect, slot)| {
                slot.kind == SlotKind::Icon
                    && x >= rect.x - gap / 2.0
                    && x < rect.right() + gap / 2.0
            })
    }
}

fn falloff(d: f32) -> f32 {
    let d = d.abs().min(1.0);
    1.0 - 3.0 * d * d + 2.0 * d * d * d
}

/// Integral of `falloff` from 0 to `u`: odd, and flat at ±1/2 past |u| = 1.
fn falloff_integral(u: f32) -> f32 {
    let d = u.abs().min(1.0);
    let value = d - d * d * d + d * d * d * d / 2.0;
    if u < 0.0 { -value } else { value }
}

/// Places `slots` for a cursor at `cursor` (relative to the resting dock's
/// left edge). `amount` runs from 0 (at rest) to 1 (full effect) and is what
/// the hover spring animates. Icons grow upward from their bottom edge.
#[must_use]
pub fn magnify(
    slots: &[Slot],
    dock_width: f32,
    cursor: f32,
    amount: f32,
    magnifier: &Magnifier,
) -> Magnified {
    let strength = (magnifier.max_scale - 1.0).max(0.0) * amount.clamp(0.0, 1.0);
    let range = magnifier.range.max(f32::EPSILON);
    let shift = |x: f32| strength * range * falloff_integral((x - cursor) / range);

    let (shift_left, shift_right) = (shift(0.0), shift(dock_width));
    let centering = -(shift_left + shift_right) / 2.0;

    let rects = slots
        .iter()
        .map(|slot| {
            let rest = slot.rect;
            let rest_center = rest.center_x();
            let center = rest_center + shift(rest_center) + centering;
            let scale = match slot.kind {
                SlotKind::Icon => 1.0 + strength * falloff((rest_center - cursor) / range),
                SlotKind::Separator => 1.0,
            };
            let (width, height) = (rest.width * scale, rest.height * scale);
            Rect::new(center - width / 2.0, rest.bottom() - height, width, height)
        })
        .collect();

    Magnified {
        left: shift_left + centering,
        right: dock_width + shift_right + centering,
        rects,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICON: f32 = 48.0;
    const GAP: f32 = 8.0;
    const COUNT: usize = 8;

    fn slots() -> Vec<Slot> {
        (0..COUNT)
            .map(|i| Slot {
                kind: SlotKind::Icon,
                rect: Rect::new(GAP + i as f32 * (ICON + GAP), GAP, ICON, ICON),
            })
            .collect()
    }

    fn width() -> f32 {
        GAP + COUNT as f32 * (ICON + GAP)
    }

    fn magnifier() -> Magnifier {
        Magnifier::for_icons(ICON, GAP, 2.0)
    }

    #[test]
    fn at_rest_nothing_moves() {
        let slots = slots();
        let out = magnify(&slots, width(), 100.0, 0.0, &magnifier());
        for (rect, slot) in out.rects.iter().zip(&slots) {
            assert_eq!(*rect, slot.rect);
        }
        assert_eq!(out.left, 0.0);
        assert_eq!(out.right, width());
    }

    #[test]
    fn icon_under_cursor_reaches_max_scale() {
        let slots = slots();
        let cursor = slots[3].rect.center_x();
        let out = magnify(&slots, width(), cursor, 1.0, &magnifier());
        assert!((out.rects[3].width - 2.0 * ICON).abs() < 0.001);
    }

    #[test]
    fn icons_grow_up_from_their_bottom_edge() {
        let slots = slots();
        let out = magnify(&slots, width(), slots[2].rect.center_x(), 1.0, &magnifier());
        for (rect, slot) in out.rects.iter().zip(&slots) {
            assert!((rect.bottom() - slot.rect.bottom()).abs() < 0.001);
        }
    }

    #[test]
    fn neighbours_never_overlap() {
        let slots = slots();
        let mut cursor = -100.0;
        while cursor < width() + 100.0 {
            let out = magnify(&slots, width(), cursor, 1.0, &magnifier());
            for pair in out.rects.windows(2) {
                assert!(
                    pair[0].right() <= pair[1].x + 0.001,
                    "overlap at cursor {cursor}"
                );
            }
            cursor += 0.5;
        }
    }

    #[test]
    fn both_ends_grow_equally() {
        let slots = slots();
        let out = magnify(&slots, width(), 150.0, 1.0, &magnifier());
        assert!((-out.left - (out.right - width())).abs() < 0.001);
    }

    #[test]
    fn growth_never_exceeds_the_bound() {
        let slots = slots();
        let bound = magnifier().max_growth();
        let mut cursor = -100.0;
        while cursor < width() + 100.0 {
            let out = magnify(&slots, width(), cursor, 1.0, &magnifier());
            assert!(out.right - out.left - width() <= bound + 0.01);
            cursor += 1.0;
        }
    }

    #[test]
    fn separators_move_but_keep_their_size() {
        let mut slots = slots();
        slots[4].kind = SlotKind::Separator;
        let out = magnify(&slots, width(), slots[4].rect.center_x(), 1.0, &magnifier());
        assert_eq!(out.rects[4].width, ICON);
    }

    #[test]
    fn finds_the_icon_under_a_point() {
        let slots = slots();
        let out = magnify(&slots, width(), 0.0, 0.0, &magnifier());
        assert_eq!(out.icon_at(&slots, slots[5].rect.center_x(), GAP), Some(5));
        assert_eq!(out.icon_at(&slots, -50.0, GAP), None);
    }
}
