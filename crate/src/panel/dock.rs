//! Where a panel goes: in its corner, beyond the panels before it in `ORDER`.
//!
//! Only arithmetic on rectangles, in pixels, so it's tested without windows.

use super::ScreenCorner;

/// Between two panels, and between a panel and the edge of the work area. In units.
const GAP: f32 = 8.0;
const MARGIN: f32 = 16.0;

/// In pixels on the screen: left, top, right and bottom.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Where a panel of `size` goes in `area`, the screen without the taskbar, and which corner that
/// is. `before` are the panels before it in `ORDER` that are there, in that order.
///
/// Without them it's in `corner`. With them it's in the first one's corner, in line with it, and
/// beyond each one it would overlap or touch. That's what Tycho's released copy does next to
/// ROCI's overlay, so the order holds with copies from before this module too.
pub fn place(
    area: Rect,
    corner: ScreenCorner,
    (width, height): (i32, i32),
    scale: f32,
    before: &[Rect],
) -> (Rect, ScreenCorner) {
    let px = |units: f32| (units * scale).round() as i32;
    let (margin, gap) = (px(MARGIN), px(GAP));
    let first = before.first();
    let corner = first.map_or(corner, |first| corner_of(area, *first));
    let is_right = matches!(corner, ScreenCorner::TopRight | ScreenCorner::BottomRight);
    let is_low = matches!(corner, ScreenCorner::BottomLeft | ScreenCorner::BottomRight);
    let left = match (first, is_right) {
        (Some(first), true) => first.right - width,
        (Some(first), false) => first.left,
        (None, true) => area.right - margin - width,
        (None, false) => area.left + margin,
    };
    let mut top = if is_low { area.bottom - margin - height } else { area.top + margin };
    loop {
        let here = Rect { left, top, right: left + width, bottom: top + height };
        let Some(hit) = before.iter().find(|other| is_near(here, **other, gap)) else {
            return (here, corner);
        };
        // Away from the corner each time, so it passes each one once.
        top = if is_low { hit.top - gap - height } else { hit.bottom + gap };
    }
}

/// The corner whose quarter of the area has the middle of `rect`.
fn corner_of(area: Rect, rect: Rect) -> ScreenCorner {
    let is_low = rect.top + rect.bottom > area.top + area.bottom;
    let is_right = rect.left + rect.right > area.left + area.right;
    match (is_low, is_right) {
        (false, false) => ScreenCorner::TopLeft,
        (false, true) => ScreenCorner::TopRight,
        (true, false) => ScreenCorner::BottomLeft,
        (true, true) => ScreenCorner::BottomRight,
    }
}

/// Whether they overlap, or are closer than `gap` above or below each other.
fn is_near(a: Rect, b: Rect, gap: i32) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom + gap && b.top < a.bottom + gap
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 4K screen without a taskbar of 72 pixels.
    const AREA: Rect = Rect { left: 0, top: 0, right: 3840, bottom: 2088 };
    /// The sizes of ROCI's overlay and Tycho's panel at 100%, and of this one.
    const ROCI: (i32, i32) = (236, 149);
    const TYCHO: (i32, i32) = (236, 118);
    const OURS: (i32, i32) = (236, 64);

    fn at(left: i32, top: i32, (width, height): (i32, i32)) -> Rect {
        Rect { left, top, right: left + width, bottom: top + height }
    }

    fn scaled((width, height): (i32, i32), scale: f32) -> (i32, i32) {
        ((width as f32 * scale).round() as i32, (height as f32 * scale).round() as i32)
    }

    #[test]
    fn alone_it_has_its_corner() {
        let alone = |corner, scale| place(AREA, corner, scaled(OURS, scale), scale, &[]);
        let (place, corner) = alone(ScreenCorner::BottomRight, 1.0);
        assert_eq!((place, corner), (at(3840 - 16 - 236, 2088 - 16 - 64, OURS), corner));
        assert_eq!(alone(ScreenCorner::TopLeft, 1.0).0, at(16, 16, OURS));
        assert_eq!(alone(ScreenCorner::TopRight, 1.0).0, at(3840 - 16 - 236, 16, OURS));
        assert_eq!(alone(ScreenCorner::BottomLeft, 1.0).0, at(16, 2088 - 16 - 64, OURS));
        // At 150%, so is the margin.
        let (place, _) = alone(ScreenCorner::BottomRight, 1.5);
        assert_eq!(place, at(3840 - 24 - 354, 2088 - 24 - 96, (354, 96)));
    }

    #[test]
    fn it_goes_beyond_roci() {
        let roci = at(3840 - 16 - 236, 2088 - 16 - 149, ROCI);
        let (place, corner) = place(AREA, ScreenCorner::BottomRight, OURS, 1.0, &[roci]);
        assert_eq!(corner, ScreenCorner::BottomRight);
        assert_eq!(place, at(roci.left, roci.top - 8 - 64, OURS));
    }

    /// Where Tycho's released copy puts itself: above ROCI's overlay, 8 units apart.
    fn tycho_next_to(roci: Rect, scale: f32) -> Rect {
        let (width, height) = scaled(TYCHO, scale);
        let gap = (8.0 * scale).round() as i32;
        let low = roci.top + roci.bottom > AREA.bottom;
        let top = if low { roci.top - gap - height } else { roci.bottom + gap };
        Rect { top, bottom: top + height, right: roci.left + width, ..roci }
    }

    #[test]
    fn it_goes_beyond_roci_and_tycho() {
        for scale in [1.0_f32, 1.5] {
            let margin = (16.0 * scale).round() as i32;
            let (width, height) = scaled(ROCI, scale);
            let roci =
                at(AREA.right - margin - width, AREA.bottom - margin - height, (width, height));
            let tycho = tycho_next_to(roci, scale);
            let ours = scaled(OURS, scale);
            let (place, corner) =
                place(AREA, ScreenCorner::BottomRight, ours, scale, &[roci, tycho]);
            assert_eq!(corner, ScreenCorner::BottomRight);
            let gap = (8.0 * scale).round() as i32;
            assert_eq!(place, at(roci.left, tycho.top - gap - ours.1, ours), "at {scale}");
        }
    }

    #[test]
    fn at_the_top_it_goes_down() {
        let roci = at(16, 16, ROCI);
        let tycho = tycho_next_to(roci, 1.0);
        let (place, corner) = place(AREA, ScreenCorner::BottomRight, OURS, 1.0, &[roci, tycho]);
        assert_eq!(corner, ScreenCorner::TopLeft);
        assert_eq!(place, at(16, tycho.bottom + 8, OURS));
    }

    #[test]
    fn it_follows_the_first_one_into_its_corner() {
        // Only Tycho, at the top right: this one leaves the bottom right for there.
        let tycho = at(3840 - 16 - 236, 16, TYCHO);
        let (place, corner) = place(AREA, ScreenCorner::BottomRight, OURS, 1.0, &[tycho]);
        assert_eq!(corner, ScreenCorner::TopRight);
        assert_eq!(place, at(tycho.left, tycho.bottom + 8, OURS));
    }

    #[test]
    fn it_never_covers_one_that_is_out_of_line() {
        // ROCI in the corner, and Tycho where it was before ROCI came, half in the way.
        let roci = at(3840 - 16 - 236, 2088 - 16 - 149, ROCI);
        let tycho = at(roci.left - 100, roci.top - 40, TYCHO);
        let (place, _) = place(AREA, ScreenCorner::BottomRight, OURS, 1.0, &[roci, tycho]);
        assert!(!is_near(place, roci, 8) && !is_near(place, tycho, 8));
        assert_eq!(place, at(roci.left, tycho.top - 8 - 64, OURS));
    }

    #[test]
    fn the_corner_is_where_its_middle_is() {
        assert_eq!(corner_of(AREA, at(10, 10, OURS)), ScreenCorner::TopLeft);
        assert_eq!(corner_of(AREA, at(3000, 2000, OURS)), ScreenCorner::BottomRight);
        assert_eq!(corner_of(AREA, at(3000, 10, OURS)), ScreenCorner::TopRight);
        assert_eq!(corner_of(AREA, at(10, 2000, OURS)), ScreenCorner::BottomLeft);
    }
}
