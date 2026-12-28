//! Screen-edge docking geometry shared by the Windows panel and portable tests.
//! Positions are physical pixels; reach and gap are converted once for the destination display.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Low,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Along {
    pub shift: i32,
    /// Only an intentional alignment gets a guide, never a recovery from off-screen.
    pub guide: Option<Edge>,
}

/// Keep an interval inside the working area. When there is physically not enough space,
/// favor its leading edge rather than bouncing from one edge to the other.
fn inside(low: i32, high: i32, first: i32, last: i32) -> i32 {
    if high - low > last - first {
        first - low
    } else {
        (last - high).min(0).max(first - low)
    }
}

/// Dock the closed card on one axis, then keep the full (possibly open) panel visible.
pub fn along(card: (i32, i32), whole: (i32, i32), work: (i32, i32), gap: i32, reach: i32, free: bool) -> Along {
    let (low, high) = card;
    let (first, last) = work;
    let (all_low, all_high) = whole;
    let (to_low, to_high) = (first + gap - low, last - gap - high);
    let off_screen = low < first || high > last;
    let target_fits = high - low <= last - first - 2 * gap;

    // A drop made outside the work area has to come back, but is not a target
    // the user intentionally approached. Normal drops retain the usual inset.
    if !free && off_screen {
        let margin = if target_fits { gap } else { 0 };
        let recovered = inside(low, high, first + margin, last - margin);
        let shift = recovered + inside(all_low + recovered, all_high + recovered, first, last);
        return Along { shift, guide: None };
    }

    // There are no desktop widget tiles on Windows analogous to those from
    // Notification Center on Mac. We align only to its two actual work edges,
    // never to a grid of imaginary slots in the middle of the desktop.
    let candidate = if !free && target_fits {
        [(to_low, Edge::Low), (to_high, Edge::High)].into_iter()
            .filter(|(shift, _)| shift.abs() <= reach)
            .min_by_key(|(shift, _)| shift.abs())
    } else {
        None
    };
    let (snap, guide) = candidate.map_or((0, None), |(shift, edge)| (shift, Some(edge)));
    let correction = inside(all_low + snap, all_high + snap, first, last);

    // If the open detail forces a different destination, don't promise an
    // alignment the card can't actually reach.
    if correction != 0 {
        // If the inset is unreachable, preserve the hand's position as far as
        // possible. Don't silently half-snap an otherwise visible detail.
        Along { shift: inside(all_low, all_high, first, last), guide: None }
    } else {
        Along { shift: snap, guide }
    }
}

/// Transfer a grabbed anchor to a different panel scale without moving its
/// logical point under the user's cursor. Works with negative monitor origins.
pub fn scaled_grip(anchor: i32, cursor: i32, scale_before: f64, scale_after: f64) -> i32 {
    cursor + ((f64::from(anchor) - f64::from(cursor)) * scale_after / scale_before).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dock(low: i32, free: bool) -> Along {
        along((low, low + 164), (low, low + 164), (0, 1000), 16, 16, free)
    }

    #[test]
    fn alignment_is_only_within_the_mac_style_edge_reach() {
        assert_eq!(dock(400, false), Along { shift: 0, guide: None });
        assert_eq!(dock(32, false), Along { shift: -16, guide: Some(Edge::Low) });
        assert_eq!(dock(33, false), Along { shift: 0, guide: None });
        assert_eq!(dock(16, false), Along { shift: 0, guide: Some(Edge::Low) });
        assert_eq!(dock(805, false), Along { shift: 15, guide: Some(Edge::High) });
        assert_eq!(dock(803, false), Along { shift: 0, guide: None });
    }

    #[test]
    fn control_is_free_but_never_leaves_the_card_unreachable() {
        assert_eq!(dock(3, true), Along { shift: 0, guide: None });
        assert_eq!(dock(-81, true), Along { shift: 81, guide: None });
        assert_eq!(dock(-81, false), Along { shift: 97, guide: None });
        assert_eq!(dock(900, false), Along { shift: -80, guide: None });
    }

    #[test]
    fn work_area_and_open_detail_take_precedence() {
        // The lower bar is not part of the monitor's working area.
        assert_eq!(along((700, 880), (700, 1040), (0, 960), 16, 16, false), Along { shift: -80, guide: None });
        assert_eq!(along((763, 927), (763, 1087), (0, 960), 16, 16, false), Along { shift: -127, guide: None });
        // The closed card has an inset target, but moving the wider detail to
        // that target would clip it. No guide, and no hidden partial movement.
        assert_eq!(along((20, 184), (3, 200), (0, 960), 16, 16, false), Along { shift: 0, guide: None });
        // A tall detail that cannot fit is kept on its leading edge.
        assert_eq!(along((30, 194), (30, 1030), (20, 800), 16, 16, false), Along { shift: -10, guide: None });
    }

    #[test]
    fn target_monitor_scale_and_negative_origin_decide_the_edges() {
        let work = (-2560, 0);
        // At 150% 16 pt becomes 24 physical pixels. Near but not inland.
        assert_eq!(along((-2513, -1727), (-2513, -1727), work, 24, 24, false), Along { shift: -23, guide: Some(Edge::Low) });
        assert_eq!(along((-2511, -1725), (-2511, -1725), work, 24, 24, false), Along { shift: 0, guide: None });
        // An edge with no room for the preferred gap can't be advertised.
        assert_eq!(along((-29, 10), (-29, 10), (-30, 20), 24, 24, false), Along { shift: 0, guide: None });
    }

    #[test]
    fn every_advertised_guide_is_exact_and_every_visible_free_drop_is_unchanged() {
        let work = (-1280, 640);
        for scale in [1.0_f64, 1.25, 1.5, 2.0] {
            let gap = (16.0 * scale).round() as i32;
            for width in [164, 524, 1700] {
                for low in -1800..850 {
                    let high = low + width;
                    let closed = (low, high);
                    for extent in [0, 80] {
                        let whole = (low, high + extent);
                        for free in [false, true] {
                            let result = along(closed, whole, work, gap, gap, free);
                            if let Some(edge) = result.guide {
                                assert!(!free);
                                let distance = match edge {
                                    Edge::Low => low + result.shift - work.0,
                                    Edge::High => work.1 - high - result.shift,
                                };
                                assert_eq!(distance, gap);
                            }
                            if free && whole.0 >= work.0 && whole.1 <= work.1 {
                                assert_eq!(result, Along { shift: 0, guide: None });
                            }
                            if whole.1 - whole.0 <= work.1 - work.0 {
                                assert!(whole.0 + result.shift >= work.0);
                                assert!(whole.1 + result.shift <= work.1);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn moving_across_displays_preserves_the_logical_grip() {
        assert_eq!(scaled_grip(-40, -240, 1.0, 1.5), 60);
        assert_eq!(scaled_grip(-440, -240, 1.0, 1.5), -540);
        assert_eq!(scaled_grip(101, 301, 1.5, 1.0), 168);
        assert_eq!(scaled_grip(101, 301, 1.0, 1.0), 101);
    }
}
