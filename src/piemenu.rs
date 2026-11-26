//! A pie menu: items in a ring round a point, picked by the way the hand
//! points from the middle. Held open by a key, it is let go over a slice
//! to pick it (a flick, in a known direction, once the hands know it).
//!
//! It opens the way the key strip's words come out ([`crate::hudkeys`]):
//! each item slides out of the middle along its own ray and fades in, a
//! beat after the one before it going clockwise, eased out (quick to
//! leave, gentle to settle). The hovered slice lights; the current item
//! (what is in hand) carries a ring.
//!
//! Item 0 sits straight up, the rest clockwise. Depends on egui only: the
//! caller keeps where it opened and how far out it is (`reveal`, eased
//! with [`ease_toward`]), draws it with [`draw`] and asks [`slice_at`]
//! what the pointer is over.

use egui::{pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Shape, Stroke, Vec2};
use std::f32::consts::{FRAC_PI_2, TAU};

/// One item: its words, the key that also takes it ("F"), and whether it
/// is the current one.
#[derive(Clone, Debug, PartialEq)]
pub struct PieItem {
    pub label: String,
    pub key: Option<String>,
    pub current: bool,
}

/// How it is drawn, in points.
pub mod style {
    /// The ring's inside (the dead middle, where nothing is picked) and
    /// outside.
    pub const INNER: f32 = 30.0;
    pub const OUTER: f32 = 125.0;
    /// Where an item's words sit, out from the middle.
    pub const LABEL: f32 = 88.0;
    /// How far short of its place an item starts as it slides out.
    pub const SLIDE: f32 = 30.0;
    /// Each item comes out this much of the reveal after the one before.
    pub const STAGGER: f32 = 0.07;
    /// The gap between slices, radians.
    pub const GAP: f32 = 0.035;
    pub const TEXT: f32 = 13.0;
    pub const CAP_TEXT: f32 = 11.0;
    pub const CAP_H: f32 = 16.0;
    /// How fast the reveal follows (a second's share, as a rate).
    pub const RATE: f32 = 14.0;
}

/// What it is painted with. `Default`: greys on black, as the key strip.
/// Alphas are scaled by how far out it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    /// An item's words and key cap, and the middle's dot.
    pub text: Color32,
    /// ...the hovered item's.
    pub text_hot: Color32,
    /// A slice, and the hovered one.
    pub slice: Color32,
    pub slice_hot: Color32,
    /// The ring on the current item.
    pub ring: Color32,
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            text: Color32::from_gray(0xd4),
            text_hot: Color32::WHITE,
            slice: Color32::from_black_alpha(150),
            slice_hot: Color32::from_white_alpha(70),
            ring: Color32::from_white_alpha(200),
        }
    }
}

/// `c` with its alpha scaled by `k` (0..1).
fn fade(c: Color32, k: f32) -> Color32 {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, (a as f32 * k.clamp(0.0, 1.0)) as u8)
}

/// The middle of slice `i` of `n`: radians, screen space (y down), 0 at
/// the top and on clockwise.
pub fn angle_of(i: usize, n: usize) -> f32 {
    -FRAC_PI_2 + TAU * i as f32 / n.max(1) as f32
}

/// The slice the pointer is over: the way it points from `center`, once
/// it is out of the dead middle (`dead`, points). How far out past the
/// ring does not matter: a flick goes as far as it goes.
pub fn slice_at(center: Pos2, pointer: Pos2, n: usize, dead: f32) -> Option<usize> {
    let d = pointer - center;
    if n == 0 || d.length() < dead {
        return None;
    }
    // (Clockwise from the top, a half slice back so each slice is centred
    // on its item.)
    let from_top = (d.y.atan2(d.x) + FRAC_PI_2).rem_euclid(TAU);
    let slice = TAU / n as f32;
    Some((((from_top + 0.5 * slice) / slice) as usize) % n)
}

/// How far out item `i` of `n` is, 0..1, the whole pie `reveal` of the
/// way: staggered clockwise, eased out.
pub fn item_reveal(i: usize, n: usize, reveal: f32) -> f32 {
    let p = (reveal * (1.0 + style::STAGGER * n as f32) - style::STAGGER * i as f32).clamp(0.0, 1.0);
    1.0 - (1.0 - p) * (1.0 - p)
}

/// `reveal` eased toward `open` (1) or shut (0) over `dt` seconds.
pub fn ease_toward(reveal: f32, open: bool, dt: f32) -> f32 {
    let target = if open { 1.0 } else { 0.0 };
    let r = reveal + (target - reveal) * (1.0 - (-dt * style::RATE).exp());
    if (target - r).abs() < 0.004 { target } else { r }
}

fn unit(a: f32) -> Vec2 {
    vec2(a.cos(), a.sin())
}

/// One slice's wedge between `a0` and `a1`, `r0` to `r1` from `c`: thin
/// quads round the arc (egui fills only convex shapes).
fn wedge(painter: &Painter, c: Pos2, r0: f32, r1: f32, a0: f32, a1: f32, fill: Color32) {
    let steps = (((a1 - a0).abs() / 0.12).ceil() as usize).max(2);
    for k in 0..steps {
        let (b0, b1) = (a0 + (a1 - a0) * k as f32 / steps as f32, a0 + (a1 - a0) * (k + 1) as f32 / steps as f32);
        let quad = vec![c + unit(b0) * r0, c + unit(b0) * r1, c + unit(b1) * r1, c + unit(b1) * r0];
        painter.add(Shape::convex_polygon(quad, fill, Stroke::NONE));
    }
}

/// The pie at `center`, `reveal` of the way out, `hovered` lit, in the
/// default colours.
pub fn draw(painter: &Painter, center: Pos2, items: &[PieItem], reveal: f32, hovered: Option<usize>) {
    draw_in(painter, center, items, reveal, hovered, &Colors::default());
}

/// [`draw`] in `colors` (an app's palette).
pub fn draw_in(painter: &Painter, center: Pos2, items: &[PieItem], reveal: f32, hovered: Option<usize>, colors: &Colors) {
    if reveal <= 0.001 || items.is_empty() {
        return;
    }
    let n = items.len();
    let half = 0.5 * TAU / n as f32;
    // The middle: a dot, and a faint ring where picking starts.
    let r = reveal.min(1.0);
    painter.circle_filled(center, 3.0, fade(colors.text, r));
    painter.circle_stroke(center, style::INNER * reveal, Stroke::new(1.0, fade(colors.text, r * 0.25)));
    let font = FontId::proportional(style::TEXT);
    let cap_font = FontId::monospace(style::CAP_TEXT);
    for (i, item) in items.iter().enumerate() {
        let e = item_reveal(i, n, reveal);
        if e <= 0.0 {
            continue;
        }
        let mid = angle_of(i, n);
        let lit = hovered == Some(i);
        // The slice grows out with its item.
        let outer = style::INNER + (style::OUTER - style::INNER) * e;
        let fill = fade(if lit { colors.slice_hot } else { colors.slice }, e);
        wedge(painter, center, style::INNER, outer, mid - half + style::GAP, mid + half - style::GAP, fill);
        if item.current {
            let ring = Stroke::new(2.0, fade(colors.ring, e));
            let pts: Vec<Pos2> = (0..=12).map(|k| center + unit(mid - half + style::GAP + (2.0 * (half - style::GAP)) * k as f32 / 12.0) * (outer + 3.0)).collect();
            painter.add(Shape::line(pts, ring));
        }
        // The words slide out along the ray, fading in, shadowed.
        let at = center + unit(mid) * (style::LABEL - (1.0 - e) * style::SLIDE);
        let fg = fade(if lit { colors.text_hot } else { colors.text }, e);
        let shadow = Color32::from_black_alpha((200.0 * e) as u8);
        painter.text(at + vec2(1.0, 1.0), Align2::CENTER_CENTER, &item.label, font.clone(), shadow);
        painter.text(at, Align2::CENTER_CENTER, &item.label, font.clone(), fg);
        // ...and its key on a cap under them, as the key strip draws one.
        if let Some(key) = &item.key {
            let w = (painter.layout_no_wrap(key.clone(), cap_font.clone(), Color32::WHITE).size().x + 8.0).max(style::CAP_H);
            let cap = egui::Rect::from_center_size(pos2(at.x, at.y + style::TEXT + 2.0), vec2(w, style::CAP_H));
            painter.rect(cap, 3.0, fade(colors.slice, e * 0.6), Stroke::new(1.0, fg.gamma_multiply(0.55)), egui::StrokeKind::Outside);
            painter.text(cap.center(), Align2::CENTER_CENTER, key, cap_font.clone(), fg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: Pos2 = Pos2::new(100.0, 100.0);

    #[test]
    fn the_first_item_is_straight_up_and_the_rest_go_clockwise() {
        assert_eq!(slice_at(C, pos2(100.0, 40.0), 4, 10.0), Some(0));
        assert_eq!(slice_at(C, pos2(160.0, 100.0), 4, 10.0), Some(1), "right, a quarter round");
        assert_eq!(slice_at(C, pos2(100.0, 160.0), 4, 10.0), Some(2));
        assert_eq!(slice_at(C, pos2(40.0, 100.0), 4, 10.0), Some(3));
    }

    #[test]
    fn each_slice_is_centred_on_its_item() {
        // (Just left of straight up is still the top item's.)
        assert_eq!(slice_at(C, pos2(95.0, 40.0), 4, 10.0), Some(0));
    }

    #[test]
    fn nothing_is_picked_in_the_dead_middle_but_any_distance_out_is() {
        assert_eq!(slice_at(C, pos2(103.0, 98.0), 4, 10.0), None);
        assert_eq!(slice_at(C, pos2(100.0, -900.0), 4, 10.0), Some(0));
    }

    #[test]
    fn items_come_out_one_after_another_clockwise_and_all_arrive() {
        let early = 0.15;
        assert!(item_reveal(0, 5, early) > item_reveal(3, 5, early));
        for i in 0..5 {
            assert_eq!(item_reveal(i, 5, 1.0), 1.0);
            assert_eq!(item_reveal(i, 5, 0.0), 0.0);
        }
    }

    #[test]
    fn the_reveal_settles_on_open_and_on_shut() {
        let mut r = 0.0;
        for _ in 0..120 {
            r = ease_toward(r, true, 1.0 / 60.0);
        }
        assert_eq!(r, 1.0);
        for _ in 0..120 {
            r = ease_toward(r, false, 1.0 / 60.0);
        }
        assert_eq!(r, 0.0);
    }
}
