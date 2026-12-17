//! The "Difficulty" pick in Battles > Dungeons' Show strip: a slider from 1 to 10 between two circles. Off at first;
//! a click or drag on the slider picks a difficulty (only those dungeons show: 6 is 6 and 6.5), a click on the one
//! picked turns it off again. The left circle makes
//! it "up to" (1 to 6), the right one "from" (6 to 10); a circle clicked again goes back to the one difficulty, the
//! other one takes over. Coming near a circle, a mist rises behind it.

use crate::jtext;
use crate::theme::Palette;
use crate::widgets::{self, small};
use egui::{Align2, Pos2, Rect, Sense, Ui, pos2, vec2};

/// Which way the pick reaches: only that difficulty, up to it, or from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    #[default]
    Exact,
    UpTo,
    From,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DifficultyFilter {
    /// The difficulty picked, 1 to 10; None: off (every dungeon).
    pub value: Option<u8>,
    pub side: Side,
}

const LO: u8 = 1;
const HI: u8 = 10;
const CIRCLE_R: f32 = 12.0;
const TRACK_W: f32 = 170.0;
const GAP: f32 = 10.0;
/// How far from a circle's centre the pointer starts its mist, how strong it is just outside, how long it takes.
const NEAR: f32 = 70.0;

impl DifficultyFilter {
    pub fn active(&self) -> bool {
        self.value.is_some()
    }

    /// Whether a dungeon of this difficulty shows (None or 0: not rated, hidden while a difficulty is picked).
    pub fn keeps(&self, difficulty: Option<f64>) -> bool {
        let Some(v) = self.value else { return true };
        let Some(d) = difficulty.filter(|d| *d > 0.0) else { return false };
        let whole = d.floor() as i64;
        let v = i64::from(v);
        match self.side {
            Side::Exact => whole == v,
            Side::UpTo => whole <= v,
            Side::From => whole >= v,
        }
    }

    /// Its words, for the tips ("6 to 6.5", "1 to 6.5", "6 to 10").
    fn words(&self) -> String {
        match (self.value, self.side) {
            (None, _) => "Every difficulty".into(),
            (Some(v), Side::Exact) if v == HI => format!("Difficulty {v}"),
            (Some(v), Side::Exact) => format!("Difficulty {v} to {v}.5"),
            (Some(v), Side::UpTo) if v == HI => format!("Difficulty {LO} to {HI}"),
            (Some(v), Side::UpTo) => format!("Difficulty {LO} to {v}.5"),
            (Some(v), Side::From) => format!("Difficulty {v} to {HI}"),
        }
    }

    /// How wide [`Self::show`] draws, caption to right circle.
    pub fn width(ui: &Ui) -> f32 {
        jtext::width(ui.painter(), "Difficulty", &small()) + 14.0 + 4.0 * CIRCLE_R + 2.0 * GAP + TRACK_W
    }

    /// Drawn from `left` at the height `cy`; true if the pick changed.
    pub fn show(&mut self, ui: &mut Ui, p: &Palette, left: f32, cy: f32) -> bool {
        let before = (self.value, self.side);
        let painter = ui.painter().clone();
        let caption = jtext::draw(&painter, pos2(left, cy), Align2::LEFT_CENTER, "Difficulty", &small(), p.ink);
        let lc = pos2(caption.right() + 14.0 + CIRCLE_R, cy);
        let track = Rect::from_min_size(pos2(lc.x + CIRCLE_R + GAP, cy - 12.0), vec2(TRACK_W, 24.0));
        let rc = pos2(track.right() + GAP + CIRCLE_R, cy);
        let x_of = |v: u8| track.left() + 10.0 + f32::from(v - LO) * (track.width() - 20.0) / f32::from(HI - LO);

        // the circles: up to / from
        for (c, side, id, arrow) in [(lc, Side::UpTo, "difficulty-up-to", -1.0f32), (rc, Side::From, "difficulty-from", 1.0)] {
            let on = self.value.is_some() && self.side == side;
            let room = Rect::from_center_size(c, vec2(2.0 * CIRCLE_R, 2.0 * CIRCLE_R));
            let resp =
                ui.interact(room.expand(3.0), ui.scope_id().with(id), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let dist = ui.ctx().pointer_hover_pos().map(|h| h.distance(c));
            let (glow, size) = crate::radar::proximity_glow(ui, ui.scope_id().with((id, "glow")), dist, CIRCLE_R + 3.0, NEAR);
            if glow > 0.01 {
                crate::radar::mist(&painter, c, CIRCLE_R * (2.2 + 0.6 * size), p.gold, glow);
            }
            painter.circle(c, CIRCLE_R, if on { p.gold } else { p.paper }, egui::Stroke::new(2.0, p.gold));
            // a chevron pointing the way the range reaches
            let ink = if on { p.on_accent } else { p.gold };
            let tip = |dx: f32, dy: f32| Pos2::new(c.x + arrow * dx, c.y + dy);
            painter.line_segment([tip(-3.0, -5.0), tip(3.0, 0.0)], egui::Stroke::new(2.0, ink));
            painter.line_segment([tip(3.0, 0.0), tip(-3.0, 5.0)], egui::Stroke::new(2.0, ink));
            if resp.clicked() {
                let v = self.value.unwrap_or(5);
                if on {
                    self.side = Side::Exact;
                } else {
                    self.value = Some(v);
                    self.side = side;
                }
            }
            let what = if side == Side::UpTo { "Up to" } else { "From" };
            let tip = match self.value {
                Some(v) if on => format!("{what} {v}: on\nClick to show only difficulty {v} again"),
                Some(v) => format!("{what} {v}: the easier dungeons too"),
                None => format!("{what} the difficulty on the slider"),
            };
            let tip = if side == Side::From { tip.replace("the easier", "the harder") } else { tip };
            widgets::tip(ui, room, (id, "tip"), &tip);
        }

        // the slider
        let resp = ui
            .interact(track, ui.scope_id().with("difficulty-track"), Sense::click_and_drag())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if let Some(h) = resp.interact_pointer_pos()
            && (resp.clicked() || resp.dragged() || resp.drag_started())
        {
            let t = ((h.x - track.left() - 10.0) / (track.width() - 20.0)).clamp(0.0, 1.0);
            let v = LO + (t * f32::from(HI - LO)).round() as u8;
            // a click on the difficulty already picked turns the pick off
            if resp.clicked() && self.value == Some(v) {
                self.value = None;
                self.side = Side::Exact;
            } else {
                self.value = Some(v);
            }
        }
        let line_y = track.center().y;
        painter.line_segment([pos2(x_of(LO), line_y), pos2(x_of(HI), line_y)], egui::Stroke::new(3.0, p.line));
        for v in LO..=HI {
            painter.circle_filled(pos2(x_of(v), line_y), 2.0, p.ink_muted);
        }
        match self.value {
            Some(v) => {
                // the reach lit gold
                let (a, b) = match self.side {
                    Side::Exact => (x_of(v), x_of(v)),
                    Side::UpTo => (x_of(LO), x_of(v)),
                    Side::From => (x_of(v), x_of(HI)),
                };
                if b > a {
                    painter.line_segment([pos2(a, line_y), pos2(b, line_y)], egui::Stroke::new(3.0, p.gold));
                }
                let at = pos2(x_of(v), line_y);
                painter.circle(at, 10.0, p.gold, egui::Stroke::new(2.0, p.paper));
                jtext::draw(&painter, at, Align2::CENTER_CENTER, &v.to_string(), &small(), p.on_accent);
            }
            None => {
                // off: a hollow knob in the middle
                painter.circle(pos2((x_of(5) + x_of(6)) / 2.0, line_y), 8.0, p.paper, egui::Stroke::new(2.0, p.ink_muted));
            }
        }
        widgets::tip(
            ui,
            track,
            "difficulty-track-tip",
            &format!("{}\nClick or drag to pick a difficulty; ALL shows every dungeon again", self.words()),
        );
        (self.value, self.side) != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_by_whole_difficulty() {
        let off = DifficultyFilter::default();
        assert!(off.keeps(None) && off.keeps(Some(6.5)));
        let six = DifficultyFilter { value: Some(6), side: Side::Exact };
        assert!(six.keeps(Some(6.0)) && six.keeps(Some(6.5)) && !six.keeps(Some(7.0)) && !six.keeps(Some(5.5)));
        // not rated: hidden while picking
        assert!(!six.keeps(None) && !six.keeps(Some(0.0)));
        let up_to = DifficultyFilter { value: Some(6), side: Side::UpTo };
        assert!(up_to.keeps(Some(1.0)) && up_to.keeps(Some(6.5)) && !up_to.keeps(Some(7.0)));
        let from = DifficultyFilter { value: Some(6), side: Side::From };
        assert!(from.keeps(Some(10.0)) && from.keeps(Some(6.0)) && !from.keeps(Some(5.5)));
    }
}
