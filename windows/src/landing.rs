//! Where the card goes when it is let go. The Mac has true widget slots;
//! on Windows there are only real work-area edges to align with.

use crate::docking::{along, Edge};
use crate::layout::GAP;
use crate::paint::Canvas;
use crate::system::Screen;
use windows_sys::Win32::Foundation::RECT;

/// This close to a line, the card goes there by itself, in points (not pixels).
const REACH: f64 = 16.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Guides {
    pub across: Option<Edge>,
    pub down: Option<Edge>,
}

#[derive(Clone, Copy)]
pub struct Landing {
    /// How far the card moves from where it is now, in pixels.
    pub shift: (i32, i32),
    /// Where the closed card ends up, on a screen of this scale.
    pub card: RECT,
    pub scale: f64,
    /// An edge the card intentionally aligns to, not a forced recovery.
    pub guides: Guides,
}

impl Landing {
    /// `card` is the closed card and `whole` everything that shows of it now.
    pub fn new(card: RECT, whole: RECT, screen: &Screen, is_free: bool) -> Self {
        let work = screen.work;
        let pixels = |points: f64| (points * screen.scale).round() as i32;
        let (gap, reach) = (pixels(GAP), pixels(REACH));
        let across = along((card.left, card.right), (whole.left, whole.right), (work.left, work.right), gap, reach, is_free);
        let down = along((card.top, card.bottom), (whole.top, whole.bottom), (work.top, work.bottom), gap, reach, is_free);
        let (x, y) = (across.shift, down.shift);
        Self {
            shift: (x, y),
            card: RECT { left: card.left + x, top: card.top + y, right: card.right + x, bottom: card.bottom + y },
            scale: screen.scale,
            guides: Guides { across: across.guide, down: down.guide },
        }
    }

    pub fn is_caught(&self) -> bool {
        self.guides != Guides::default()
    }
}

/// Paint only the matching edge or edges, not a fake destination tile.
/// The thin lines stop short of the corners and fade there, like Mac alignment guides.
pub fn edge_mark((width, height): (i32, i32), scale: f64, guides: Guides) -> (Canvas, i32) {
    let room = (6.0 * scale).ceil() as i32;
    let (w, h) = ((width + 2 * room) as usize, (height + 2 * room) as usize);
    let mut canvas = Canvas::new(w, h);
    let room_f = f64::from(room);
    let (width, height) = (f64::from(width), f64::from(height));
    let fade = |position: f64, length: f64| {
        let shoulder = (18.0 * scale).min(length * 0.25).max(1.0);
        ((position.min(length - position) - 3.0 * scale) / shoulder).clamp(0.0, 1.0)
    };
    let ink = |position: f64, at: f64| (1.5 * scale + 0.5 - (position - at).abs()).clamp(0.0, 1.0);
    let offset = 3.5 * scale;
    let location = |edge: Edge, length: f64| match edge {
        Edge::Low => -offset,
        Edge::High => length + offset,
    };
    for (i, pixel) in canvas.pixels.iter_mut().enumerate() {
        let x = (i % w) as f64 + 0.5 - room_f;
        let y = (i / w) as f64 + 0.5 - room_f;
        let across = guides.across.map_or(0.0, |edge| ink(x, location(edge, width)) * fade(y, height));
        let down = guides.down.map_or(0.0, |edge| ink(y, location(edge, height)) * fade(x, width));
        *pixel = [(0.50 * across.max(down) * 255.0).round() as u8; 4];
    }
    (canvas, room)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn land(left: i32, top: i32, below: i32, is_free: bool) -> ((i32, i32), Guides) {
        let area = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
        let screen = Screen { full: area, work: area, scale: 1.0, device: [0; 32] };
        let card = RECT { left, top, right: left + 524, bottom: top + 164 };
        let landing = Landing::new(card, RECT { bottom: card.bottom + below, ..card }, &screen, is_free);
        ((landing.card.left, landing.card.top), landing.guides)
    }

    #[test]
    fn a_card_lines_up_near_an_edge_and_nowhere_else() {
        assert_eq!(land(600, 400, 0, false), ((600, 400), Guides::default()));
        assert_eq!(land(30, 400, 0, false), ((16, 400), Guides { across: Some(Edge::Low), down: None }));
        assert_eq!(land(33, 400, 0, false), ((33, 400), Guides::default()));
        assert_eq!(land(1375, 870, 0, false), ((1380, 860), Guides { across: Some(Edge::High), down: Some(Edge::High) }));
    }

    #[test]
    fn a_card_comes_back_from_beyond_the_edge_without_a_false_guide() {
        assert_eq!(land(-200, -3, 0, false), ((16, 16), Guides::default()));
        assert_eq!(land(1800, 1000, 0, false), ((1380, 860), Guides::default()));
        assert_eq!(land(1800, 5, 0, true), ((1396, 5), Guides::default()));
        assert_eq!(land(600, 800, 120, false), ((600, 756), Guides::default()));
    }

    #[test]
    fn a_single_edge_has_no_outline_on_the_other_three_sides() {
        let (canvas, room) = edge_mark((164, 164), 1.0, Guides { across: Some(Edge::High), down: None });
        let pixel = |x: i32, y: i32| canvas.pixels[((y + room) as usize) * canvas.width + (x + room) as usize][3];
        assert!(pixel(167, 82) > 100);
        assert_eq!(pixel(-4, 82), 0);
        assert_eq!(pixel(82, -4), 0);
        assert_eq!(pixel(82, 167), 0);
        assert_eq!(pixel(167, 0), 0);
    }
}
