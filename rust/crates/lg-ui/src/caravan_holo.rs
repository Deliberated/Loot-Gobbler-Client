//! Mockup (switched on by [`super::HOLO_MOCKUP`]): the satellite clicked glides down to the middle of the view and
//! opens a hologram over the caravan: guildmates standing round a command desk, a past season's caravan shining over
//! it, arrows to go through the seasons. Nothing in it is real yet: the seasons and who was in them are made up from
//! the caravan shown.

use super::*;
use egui::{Shape, Vec2};

const HOLO: Color32 = rgb(0x7FE6FF);
const HOLO_DIM: Color32 = rgb(0x2E9CCB);
const HOLO_DEEP: Color32 = rgb(0x0B2740);
/// The timeline (s): the satellite glides down, the beam opens, the hologram unfolds from its floor up.
const GLIDE: f32 = 1.3;
const BEAM_AT: f32 = 1.1;
const UNFOLD_AT: f32 = 1.35;
const OPEN: f32 = 1.9;

/// A season the hologram shows (the one running now first, then the past ones, the latest first): its first battle
/// pass's name, the second's (from half way; none yet), its dates, its caravan (the guild's members with what they
/// found in it).
pub(super) struct Era {
    pub title: String,
    pub second: Option<String>,
    pub dates: String,
    pub members: Vec<CaravanMember>,
}

pub(super) struct Holo {
    /// When the satellite was clicked (the frame clock, s), and when closing began.
    opened: f64,
    closing: Option<f64>,
    /// Where the satellite was in the view when clicked (from its top left; none: pictures).
    from: Option<Vec2>,
    /// The past season shown (0 the last one), and when it was switched to (the hologram flickers).
    season: usize,
    switched: f64,
    /// Pictures: the timeline held there.
    fixed: Option<f32>,
    /// The season whose caravan was clicked (to bring down), until taken.
    brought: Option<usize>,
}

impl Holo {
    pub(super) fn open(now: f64, from: Vec2, season: usize) -> Self {
        Holo { opened: now, closing: None, from: Some(from), season, switched: -10.0, fixed: None, brought: None }
    }

    /// How far the satellite has come down (0 up in the sky, 1 at its spot over the caravan).
    pub(super) fn glide(&self, now: f64) -> f32 {
        ease(self.at(now) / GLIDE)
    }

    /// Whether the view follows the satellite (not while closing: it flies back up alone).
    pub(super) fn following(&self) -> bool {
        self.closing.is_none()
    }

    /// Whether it is all there: open (the beam, the desk, the hologram unfolded) and not closing.
    pub(super) fn ready(&self, now: f64) -> bool {
        self.closing.is_none() && self.at(now) >= OPEN
    }

    /// Whether it hums: from the beam opening until closing begins (not in pictures).
    pub(super) fn humming(&self, now: f64) -> bool {
        self.fixed.is_none() && self.closing.is_none() && self.at(now) >= BEAM_AT
    }

    /// The season clicked to bring down (once).
    pub(super) fn take_brought(&mut self) -> Option<usize> {
        self.brought.take()
    }

    pub(super) fn clicked_at(&self) -> Option<Vec2> {
        self.from
    }

    /// Closing and done (just opened, its timeline is at 0 too).
    pub(super) fn closed(&self, now: f64) -> bool {
        self.closing.is_some() && self.at(now) <= 0.0
    }

    pub(super) fn picture(at: f32, season: usize) -> Self {
        Holo { opened: 0.0, closing: None, from: None, season, switched: -10.0, fixed: Some(at), brought: None }
    }

    /// Where along the timeline (0 closed, `OPEN` and over: open).
    fn at(&self, now: f64) -> f32 {
        if let Some(f) = self.fixed {
            return f;
        }
        match self.closing {
            Some(c) => OPEN - ((now - c) as f32) * 1.8,
            None => (now - self.opened) as f32,
        }
    }
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn half_ellipse(c: Pos2, rx: f32, ry: f32, lower: bool) -> Vec<Pos2> {
    (0..=24)
        .map(|k| {
            let a = std::f32::consts::PI * k as f32 / 24.0;
            pos2(c.x - rx * a.cos(), c.y + if lower { ry * a.sin() } else { -ry * a.sin() })
        })
        .collect()
}

fn ellipse(p: &egui::Painter, c: Pos2, rx: f32, ry: f32, fill: Color32) {
    p.add(Shape::ellipse_filled(c, vec2(rx, ry), fill));
}

fn ring(p: &egui::Painter, c: Pos2, rx: f32, ry: f32, w: f32, col: Color32) {
    p.add(Shape::ellipse_stroke(c, vec2(rx, ry), Stroke::new(w, col)));
}

/// A guildmate's character standing, `r` its sprite's square, facing left or right.
#[allow(clippy::too_many_arguments)]
fn figure(
    ui: &Ui,
    icons: &mut crate::icons::Icons,
    data: &GameData,
    p: &egui::Painter,
    m: &CaravanMember,
    r: Rect,
    left: bool,
    tint: Color32,
) {
    let Some(c) = &m.character else { return };
    let skin = if c.skin > 0 { c.skin } else { c.class_type };
    let Some(tex) = icons.skin(ui.ctx(), data, skin, c.tex1, c.tex2, DRIVER as u32) else { return };
    // a shadow at its feet, its glow
    ellipse(p, pos2(r.center().x, r.bottom() - r.height() * 0.06), r.width() * 0.3, r.height() * 0.06, Color32::from_black_alpha(90));
    let uv = if left { Rect::from_min_max(pos2(1.0, 0.0), pos2(0.0, 1.0)) } else { Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)) };
    p.image(tex.id(), r, uv, tint);
}

/// The command desk: round, steel-grey, an orange rim round its glowing top, struts round its side, a screen and a
/// keyboard at its front, standing on a wider ring of floor. `c` the middle of its top, `rx`/`ry` its top's radii.
fn desk(p: &egui::Painter, c: Pos2, rx: f32, ry: f32, body: f32, phase: f64) {
    let ink = rgb(0x1A2028);
    let base = c + vec2(0.0, body + ry * 0.35);
    // the floor ring and its edge
    ellipse(p, base + vec2(0.0, 7.0), rx * 1.38, ry * 1.55, ink);
    ellipse(p, base + vec2(0.0, 5.0), rx * 1.36, ry * 1.5, rgb(0x4B535D));
    ellipse(p, base, rx * 1.36, ry * 1.5, rgb(0x6E7782));
    ellipse(p, base, rx * 1.2, ry * 1.25, rgb(0x5C6570));
    // a yellow and black warning strip at the front of the ring
    for k in -3..=3 {
        let x = base.x + k as f32 * rx * 0.06;
        let y = base.y + ry * 1.36;
        p.rect_filled(Rect::from_center_size(pos2(x, y), vec2(rx * 0.04, 3.0)), 0.0, if k % 2 == 0 { rgb(0xE0A82C) } else { ink });
    }
    // the side: a band and the lower half of an ellipse, outlined
    let bottom = c + vec2(0.0, body);
    p.add(Shape::convex_polygon(
        {
            let mut pts = vec![pos2(c.x - rx - 2.0, c.y - 1.0)];
            pts.extend(half_ellipse(bottom, rx + 2.0, ry + 2.0, true));
            pts.push(pos2(c.x + rx + 2.0, c.y - 1.0));
            pts
        },
        ink,
        Stroke::NONE,
    ));
    p.add(Shape::convex_polygon(
        {
            let mut pts = vec![pos2(c.x - rx, c.y)];
            pts.extend(half_ellipse(bottom, rx, ry, true));
            pts.push(pos2(c.x + rx, c.y));
            pts
        },
        rgb(0x8C96A1),
        Stroke::NONE,
    ));
    // the recesses between the struts (dark), the struts (light, with a shine down their left)
    let at = |t: f32, y_top: f32| -> (f32, f32) {
        let x = c.x + t * rx;
        let down = ry * (1.0 - t * t).max(0.0).sqrt();
        (x, y_top + down)
    };
    for (a, b) in [(-0.92f32, -0.55f32), (-0.36, -0.12), (0.12, 0.36), (0.55, 0.92)] {
        let (x0, y0) = at(a, c.y);
        let (x1, y1) = at(b, c.y);
        let (_, b0) = at(a, bottom.y);
        let (_, b1) = at(b, bottom.y);
        p.add(Shape::convex_polygon(
            vec![pos2(x0, y0 + 8.0), pos2(x1, y1 + 8.0), pos2(x1, b1 - 10.0), pos2(x0, b0 - 10.0)],
            rgb(0x3E4650),
            Stroke::NONE,
        ));
        // a lit vent in each recess
        let (vx, vy) = at((a + b) / 2.0, c.y);
        p.rect_filled(Rect::from_center_size(pos2(vx, vy + body * 0.62), vec2((x1 - x0) * 0.5, 3.0)), 0.0, HOLO_DIM.gamma_multiply(0.8));
    }
    for t in [-0.55f32, -0.12, 0.36, 0.92, -0.92, 0.12, -0.36, 0.55] {
        let (x, y) = at(t, c.y);
        let (_, yb) = at(t, bottom.y);
        let w = rx * 0.09 * (1.0 - t * t).max(0.15).sqrt();
        p.rect_filled(Rect::from_min_max(pos2(x - w / 2.0, y), pos2(x + w / 2.0, yb + 4.0)), 0.0, ink);
        p.rect_filled(Rect::from_min_max(pos2(x - w / 2.0 + 1.5, y), pos2(x + w / 2.0 - 1.5, yb + 2.0)), 0.0, rgb(0xC3CAD2));
        p.rect_filled(Rect::from_min_max(pos2(x - w / 2.0 + 1.5, y), pos2(x - w / 2.0 + 3.5, yb + 2.0)), 0.0, rgb(0xE6EBF0));
    }
    // the front: a screen with a radar on it, a keyboard below
    let scr = Rect::from_center_size(pos2(c.x, c.y + ry + body * 0.28), vec2(rx * 0.34, body * 0.42));
    p.rect_filled(scr.expand(3.0), 0.0, ink);
    p.rect_filled(scr, 0.0, rgb(0x123A66));
    ring(p, scr.center(), scr.height() * 0.32, scr.height() * 0.32, 1.5, HOLO);
    let sweep = (phase * 0.08) as f32;
    p.line_segment([scr.center(), scr.center() + vec2(sweep.cos(), sweep.sin()) * scr.height() * 0.32], Stroke::new(1.5, HOLO));
    p.rect_filled(Rect::from_min_size(scr.min + vec2(4.0, 4.0), vec2(scr.width() * 0.22, 2.0)), 0.0, HOLO_DIM);
    let kb = Rect::from_center_size(pos2(c.x, scr.bottom() + body * 0.2), vec2(rx * 0.44, body * 0.16));
    p.rect_filled(kb.expand(2.0), 0.0, ink);
    p.rect_filled(kb, 0.0, rgb(0x2A323C));
    for k in 0..9 {
        let x = kb.left() + 4.0 + k as f32 * (kb.width() - 8.0) / 9.0;
        p.rect_filled(
            Rect::from_min_size(pos2(x, kb.top() + 2.0), vec2((kb.width() - 8.0) / 9.0 - 2.0, kb.height() - 4.0)),
            0.0,
            rgb(0x6F8E9E),
        );
    }
    // the top: an outline, the orange rim, the steel lip, the dark glass with its rings glowing
    ellipse(p, c, rx + 2.0, ry + 2.0, ink);
    ellipse(p, c, rx, ry, rgb(0xE38B2B));
    ellipse(p, c - vec2(0.0, 2.0), rx - 3.0, ry - 3.0, rgb(0xB9C1CA));
    ellipse(p, c - vec2(0.0, 2.0), rx * 0.86, ry * 0.78, rgb(0x0E2236));
    let pulse = 0.6 + 0.4 * ((phase * 0.12).sin() as f32);
    for (k, f) in [0.78f32, 0.58, 0.38, 0.18].into_iter().enumerate() {
        let a = if k % 2 == 0 { pulse } else { 1.2 - pulse };
        ring(p, c - vec2(0.0, 2.0), rx * f, ry * f * 0.92, 1.5, HOLO.gamma_multiply(0.35 + 0.5 * a));
    }
    ellipse(p, c - vec2(0.0, 2.0), rx * 0.07, ry * 0.12, HOLO);
}

/// A pixel chevron pointing left or right in `r`.
fn chevron(p: &egui::Painter, r: Rect, left: bool, col: Color32) {
    let (a, b) = if left { (r.right(), r.left()) } else { (r.left(), r.right()) };
    let th = r.width() * 0.42;
    let s = if left { 1.0 } else { -1.0 };
    p.add(Shape::convex_polygon(
        vec![pos2(a, r.top()), pos2(a + s * th, r.top()), pos2(b + s * th, r.center().y), pos2(b, r.center().y)],
        col,
        Stroke::NONE,
    ));
    p.add(Shape::convex_polygon(
        vec![pos2(b, r.center().y), pos2(b + s * th, r.center().y), pos2(a + s * th, r.bottom()), pos2(a, r.bottom())],
        col,
        Stroke::NONE,
    ));
}

/// Corner brackets round `r`.
fn brackets(p: &egui::Painter, r: Rect, len: f32, col: Color32) {
    let s = Stroke::new(2.0, col);
    for (c, dx, dy) in [(r.left_top(), 1.0, 1.0), (r.right_top(), -1.0, 1.0), (r.left_bottom(), 1.0, -1.0), (r.right_bottom(), -1.0, -1.0)]
    {
        p.line_segment([c, c + vec2(dx * len, 0.0)], s);
        p.line_segment([c, c + vec2(0.0, dy * len)], s);
    }
}

impl Holo {
    /// Draws it over the view `vp` (the scene under it); false once it has closed.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn show(
        &mut self,
        ui: &Ui,
        icons: &mut crate::icons::Icons,
        data: &GameData,
        weights: &lg_app::server::ScoreWeights,
        eras: &[Era],
        era_now: usize,
        vp: Rect,
        gold: Color32,
        phase: f64,
        sat: Pos2,
        u: f32,
        me: i64,
    ) -> bool {
        let now = ui.input(|i| i.time);
        let at = self.at(now);
        if self.closed(now) {
            return false;
        }
        if self.fixed.is_none() && at < OPEN + 0.1 {
            ui.ctx().request_repaint();
        }
        let p = ui.painter().with_clip_rect(vp.intersect(ui.clip_rect()));
        let glide = ease(at / GLIDE);
        let beam = ease((at - BEAM_AT) / 0.35);
        let unfold = ease((at - UNFOLD_AT) / 0.5);
        // the caravan dims behind
        p.rect_filled(vp, 0.0, Color32::from_rgba_unmultiplied(4, 10, 22, (glide * 175.0) as u8));
        // everything sized to the view's height
        let s0 = (vp.height() / 720.0).clamp(0.72, 1.35);
        // the satellite where the scene has it (coming down over the caravan), the hologram over it
        let dish = sat - vec2(0.0, 13.0 * u);
        // the hologram's frame: from the top of the view down to just over the satellite
        let hb = (sat.y - 13.0 * u - 30.0 * s0).max(vp.top() + 200.0);
        // its contents sized to the room over the satellite
        let s = ((hb - vp.top() - 14.0) / 480.0).clamp(0.45, 1.35);
        let hw = (vp.width() - 80.0).min(1000.0 * s);
        let cx = sat.x.clamp(vp.left() + hw / 2.0 + 10.0, (vp.right() - hw / 2.0 - 10.0).max(vp.left() + hw / 2.0 + 10.0));
        let frame = Rect::from_min_max(pos2(cx - hw / 2.0, vp.top() + 14.0), pos2(cx + hw / 2.0, hb));
        // the beam from the dish up to the frame's floor
        if beam > 0.0 {
            let spread = frame.width() * 0.5 * beam;
            p.add(Shape::convex_polygon(
                vec![dish + vec2(-3.0 * u, 0.0), dish + vec2(3.0 * u, 0.0), pos2(cx + spread, hb), pos2(cx - spread, hb)],
                HOLO.gamma_multiply(0.16 * beam),
                Stroke::NONE,
            ));
            p.add(Shape::convex_polygon(
                vec![dish + vec2(-1.2 * u, 0.0), dish + vec2(1.2 * u, 0.0), pos2(cx + spread * 0.4, hb), pos2(cx - spread * 0.4, hb)],
                HOLO.gamma_multiply(0.14 * beam),
                Stroke::NONE,
            ));
            p.circle_filled(dish, 4.0 * u, HOLO.gamma_multiply(0.35 * beam));
        }
        super::satellite(&p, sat, u, phase);
        if unfold <= 0.0 {
            return true;
        }
        // it unfolds from its floor up, flickering as it does
        let shown = Rect::from_min_max(pos2(frame.left(), frame.bottom() - frame.height() * unfold), frame.max);
        let flick = if unfold < 1.0 && ((now * 40.0) as i64 % 3 == 0) { 0.55 } else { 1.0 };
        let hp = p.with_clip_rect(shown.expand(4.0).intersect(p.clip_rect()));
        hp.rect_filled(frame, 6.0, HOLO_DEEP.gamma_multiply(0.72 * flick));
        hp.rect_stroke(frame, 6.0, Stroke::new(1.5, HOLO_DIM.gamma_multiply(flick)), StrokeKind::Inside);
        brackets(&hp, frame.shrink(6.0), 22.0 * s, HOLO.gamma_multiply(flick));
        // the season shown and what is in it
        let n = eras.len().max(1);
        self.season = self.season.min(n - 1);
        let k = self.season;
        let empty = Era { title: "This season".into(), second: None, dates: String::new(), members: Vec::new() };
        let era = eras.get(k).unwrap_or(&empty);
        let sm = &era.members;
        let riders: Vec<&CaravanMember> = sm.iter().filter(|m| m.total >= WALK_BELOW).collect();
        let items: i64 = sm.iter().map(|m| m.total).sum();
        // its name, its dates, a dot for each season
        let mut y = frame.top() + 16.0 * s;
        let what = match (k, k == era_now) {
            (0, true) => "THIS SEASON  ·  ON THE ROAD",
            (0, false) => "THIS SEASON",
            (_, true) => "PAST SEASON  ·  ON THE ROAD",
            _ => "PAST SEASON",
        };
        let r = jtext::draw(&hp, pos2(cx, y), Align2::CENTER_TOP, what, &text((15.0 * s).max(12.0)), HOLO_DIM);
        y = r.bottom() + 4.0 * s;
        let r = jtext::draw(&hp, pos2(cx, y), Align2::CENTER_TOP, &era.title.to_uppercase(), &crate::theme::head(30.0 * s), HOLO);
        y = r.bottom() + 4.0 * s;
        let mut parts: Vec<String> = Vec::new();
        if let Some(two) = &era.second {
            parts.push(format!("with {two}"));
        }
        if !era.dates.is_empty() {
            parts.push(era.dates.clone());
        }
        parts.push(format!("{} wagons", riders.len()));
        parts.push(format!("{} items", crate::profile::num(items)));
        let line = parts.join("  ·  ");
        let r = jtext::draw(&hp, pos2(cx, y), Align2::CENTER_TOP, &line, &text((17.0 * s).max(13.0)), HOLO.gamma_multiply(0.8));
        y = r.bottom() + 6.0 * s;
        for i in 0..n {
            // the latest at the left
            let x = cx + (i as f32 - (n as f32 - 1.0) / 2.0) * 16.0 * s;
            let on = i == k;
            let d = Rect::from_center_size(pos2(x, y + 4.0 * s), vec2(8.0, 8.0) * s);
            if on {
                hp.rect_filled(d.expand(3.0 * s), 0.0, HOLO.gamma_multiply(0.25));
                hp.rect_filled(d.expand(1.0 * s), 0.0, HOLO);
            } else {
                hp.rect_stroke(d, 0.0, Stroke::new(1.5, HOLO_DIM), StrokeKind::Inside);
            }
        }
        let head_bottom = y + 10.0 * s;
        // the desk and its floor at the bottom of the frame
        // (the desk and the crew a little smaller: the more room for the hologram)
        let d = s * 0.8;
        let (rx, ry, body) = (175.0 * d, 32.0 * d, 62.0 * d);
        let top = pos2(cx, frame.bottom() - body - ry * 2.3 - 12.0 * d);
        // the hologram over the desk: the season's caravan
        let pic = Rect::from_min_max(pos2(cx - 380.0 * s, head_bottom + 4.0 * s), pos2(cx + 380.0 * s, top.y - ry - 12.0 * d));
        // the players: two behind the desk (before it), two at its front corners (after it)
        let fig = 84.0 * d;
        let crew: Vec<&CaravanMember> = sm.iter().filter(|m| m.character.is_some()).take(4).collect();
        let tint = Color32::from_rgb(0xD8, 0xF6, 0xFF).gamma_multiply(flick);
        let names = text((14.0 * s).max(12.0));
        let mut tips: Vec<(Rect, String)> = Vec::new();
        // two out at the sides, a step behind the two at the desk's corners (none behind it: the hologram reaches
        // down to it)
        let back = [(-1.0f32, false), (1.0, true)];
        for (i, (t, left)) in back.iter().enumerate() {
            if let Some(m) = crew.get(i + 2) {
                let r = Rect::from_center_size(pos2(cx + t * (rx * 1.32 + fig * 1.15), top.y + body * 0.45), vec2(fig, fig));
                figure(ui, icons, data, &hp, m, r, *left, tint);
                jtext::draw(&hp, pos2(r.center().x, r.bottom() + 2.0 * s), Align2::CENTER_TOP, &m.ign, &names, HOLO.gamma_multiply(0.85));
                tips.push((r, format!("{}: {} items that season", m.ign, m.total)));
            }
        }
        // the projection from the desk's top up to the hologram
        hp.add(Shape::convex_polygon(
            vec![
                pos2(cx - rx * 0.55, top.y),
                pos2(cx + rx * 0.55, top.y),
                pic.right_bottom() + vec2(-20.0, 0.0),
                pic.left_bottom() + vec2(20.0, 0.0),
            ],
            HOLO.gamma_multiply(0.10 * flick),
            Stroke::NONE,
        ));
        for f in [-0.4f32, -0.15, 0.15, 0.4] {
            hp.line_segment(
                [pos2(cx + f * rx, top.y), pos2(cx + f * pic.width(), pic.bottom())],
                Stroke::new(1.0, HOLO.gamma_multiply(0.18 * flick)),
            );
        }
        desk(&hp, top, rx, ry, body, phase);
        let front = [(-1.0f32 - 0.32, false), (1.0 + 0.32, true)];
        for (i, (t, left)) in front.iter().enumerate() {
            if let Some(m) = crew.get(i) {
                let r = Rect::from_center_size(pos2(cx + t * rx, top.y + body * 0.75), vec2(fig, fig));
                figure(ui, icons, data, &hp, m, r, *left, tint);
                jtext::draw(&hp, pos2(r.center().x, r.bottom() + 2.0 * s), Align2::CENTER_TOP, &m.ign, &names, HOLO.gamma_multiply(0.85));
                tips.push((r, format!("{}: {} items that season", m.ign, m.total)));
            }
        }
        // the caravan, small, shining: switched to just now, it flickers in
        let switching = (now - self.switched) < 0.3;
        hp.rect_filled(pic, 0.0, HOLO.gamma_multiply(0.06 * flick));
        let mut you: Option<Rect> = None;
        if !riders.is_empty() && !(switching && (now * 30.0) as i64 % 2 == 0) {
            let scene = Scene {
                data,
                animal: k % 4,
                weights,
                riders,
                walkers: Vec::new(),
                phase,
                picked: -1,
                me: -1,
                own_balloon: None,
                own_tether: None,
                own_paint: None,
                own_wheels: None,
                gold,
                gold_hover: gold,
                small: false,
            };
            let cw = PAD + scene.content_width(&hp) + PAD;
            let ch = scene.content_height() + 34.0 + 10.0;
            let z = ((pic.width() - 16.0) / cw).min((pic.height() - 12.0) / ch);
            let ground = HEIGHT - 34.0;
            let gy = pic.bottom() - 18.0 * z - 6.0;
            let t = T { o: pos2(cx - cw * z / 2.0, 0.0), start: PAD * z, ground, f: z, gy };
            // the road it stands on
            hp.rect_filled(
                Rect::from_min_max(pos2(pic.left() + 8.0, gy + 16.0 * z), pos2(pic.right() - 8.0, gy + 16.0 * z + 2.0)),
                0.0,
                HOLO_DIM,
            );
            let cp = hp.with_clip_rect(pic.intersect(hp.clip_rect()));
            scene.paint_ox(&cp, &t, PAD, ground);
            let plate_w = scene.riders.iter().map(|m| jtext::width(&cp, &scene.plate(m), &text(19.0)) + 10.0).fold(0.0, f32::max);
            let mut xx = PAD + OX_W;
            let mut bx = xx;
            for i in 0..scene.riders.len() {
                let bar = if i == 0 { BAR } else { STEP_W + BAR };
                cp.rect_filled(t.r(bx, ground - 40.0, bar, 4.0), 0.0, INK);
                bx += bar + WAGON_W;
            }
            let mut hits = Hits::default();
            for i in 0..scene.riders.len() {
                xx += if i == 0 { BAR } else { STEP_W + BAR };
                scene.wagon(ui, icons, &cp, &t, scene.riders[i], i, xx, ground, plate_w, &mut hits);
                xx += WAGON_W;
            }
            you = hits.members.iter().find(|(_, id)| *id == me).map(|(r, _)| *r);
        }
        // the hologram's light over it: a blue wash, scan lines, a brighter line sweeping down
        hp.rect_filled(pic, 0.0, HOLO_DIM.gamma_multiply(0.14 * flick));
        let mut ly = pic.top();
        while ly < pic.bottom() {
            hp.rect_filled(Rect::from_min_size(pos2(pic.left(), ly), vec2(pic.width(), 1.0)), 0.0, Color32::from_black_alpha(26));
            ly += 3.0;
        }
        let sweep = pic.top() + ((now * 0.35).fract() as f32) * pic.height();
        hp.rect_filled(Rect::from_min_size(pos2(pic.left(), sweep), vec2(pic.width(), 3.0)), 0.0, HOLO.gamma_multiply(0.18));
        brackets(&hp, pic, 14.0 * s, HOLO_DIM);
        // your own wagon: a gold light up its column, a line under it, YOU over it
        if let Some(r) = you {
            let cp = hp.with_clip_rect(pic.intersect(hp.clip_rect()));
            let pulse = 0.8 + 0.2 * ((now * 3.0).sin() as f32);
            let col = Rect::from_min_max(pos2(r.left() - 3.0, pic.top() + 22.0 * s), pos2(r.right() + 3.0, r.bottom() + 3.0));
            // the pillar fading out to its sides and its top
            let glow = gold.gamma_multiply(0.42 * pulse * flick);
            let xs = [col.left(), col.left() + col.width() * 0.3, col.right() - col.width() * 0.3, col.right()];
            let (ys, fy) = ([col.top(), col.top() + col.height() * 0.45, col.bottom()], [0.0f32, 0.55, 1.0]);
            let fx = [0.0f32, 1.0, 1.0, 0.0];
            let mut mesh = egui::Mesh::default();
            for (j, y) in ys.iter().enumerate() {
                for (i, x) in xs.iter().enumerate() {
                    mesh.colored_vertex(pos2(*x, *y), glow.gamma_multiply(fx[i] * fy[j]));
                }
            }
            for j in 0..2u32 {
                for i in 0..3u32 {
                    let a = j * 4 + i;
                    mesh.add_triangle(a, a + 1, a + 5);
                    mesh.add_triangle(a, a + 5, a + 4);
                }
            }
            cp.add(Shape::mesh(mesh));
            // a line under it, below the wheels
            let line = Rect::from_min_max(pos2(col.left(), col.bottom()), pos2(col.right(), col.bottom() + 2.0));
            cp.rect_filled(line.expand(1.5), 0.0, gold.gamma_multiply(0.35 * flick));
            cp.rect_filled(line, 0.0, gold.gamma_multiply(flick));
            jtext::draw(
                &cp,
                pos2(col.center().x, pic.top() + 6.0 * s),
                Align2::CENTER_TOP,
                "YOU",
                &text((14.0 * s).max(12.0)),
                gold.gamma_multiply(flick),
            );
        }
        // the arrows: the latest seasons at the left, older ones to the right
        let ah = vec2(30.0, 50.0) * s;
        let newer = Rect::from_center_size(pos2(pic.left() - 48.0 * s, pic.center().y), ah);
        let older = Rect::from_center_size(pos2(pic.right() + 48.0 * s, pic.center().y), ah);
        // the frame keeps clicks off the caravan under it; outside it, a click closes
        let ids = ui.scope_id().with("caravan-holo");
        let veil = ui.interact(vp, ids.with("veil"), Sense::click_and_drag());
        let mut close = veil.clicked() && veil.interact_pointer_pos().is_some_and(|q| !frame.contains(q));
        let fr = ui.interact(frame, ids.with("frame"), Sense::click_and_drag());
        let _ = fr;
        // (for the tour: the hologram, the way to an older season, the caravan to bring down)
        if at >= OPEN {
            crate::guide::mark(ui, "caravan.holo", frame);
            if k + 1 < n {
                crate::guide::mark(ui, "caravan.holo.older", older.expand(10.0));
            }
            crate::guide::mark(ui, "caravan.holo.pic", pic);
        }
        for (r, can, older_one, tip) in [(older, k + 1 < n, true, "An older season"), (newer, k > 0, false, "A newer season")] {
            let hit = ui.interact(r.expand(10.0), ids.with(tip), Sense::click());
            let hot = can && hit.hovered();
            if hot {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                hp.rect_filled(r.expand(10.0), 4.0, HOLO.gamma_multiply(0.12));
            }
            chevron(
                &hp,
                r,
                !older_one,
                if !can {
                    HOLO_DIM.gamma_multiply(0.35)
                } else if hot {
                    Color32::WHITE
                } else {
                    HOLO
                },
            );
            if can && hit.on_hover_text(tip).clicked() {
                self.season = if older_one { k + 1 } else { k - 1 };
                self.switched = now;
                crate::window::ask_later(ui.ctx(), crate::window::Ask::Play("holo_select.wav".into()));
            }
        }
        // the caravan pictured: a click brings it down (the hologram closes, the lightning swaps the wagons)
        let pr = ui.interact(pic, ids.with("pic"), Sense::click());
        if pr.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            hp.rect_stroke(pic, 0.0, Stroke::new(2.0, HOLO), StrokeKind::Outside);
        }
        let tip = if k == era_now {
            "Click: back to the road (this caravan is on it)"
        } else {
            "Click: bring this season's caravan down onto the road"
        };
        if pr.on_hover_text(tip).clicked() {
            if k != era_now {
                self.brought = Some(k);
            }
            close = true;
        }
        for (r, tip) in tips {
            let _ = ui.interact(r, ids.with(&tip), Sense::hover()).on_hover_text(tip);
        }
        // close: the cross at the top right, or Esc
        let x = Rect::from_min_size(pos2(frame.right() - 34.0 * s, frame.top() + 10.0 * s), vec2(24.0, 24.0) * s);
        let xr = ui.interact(x, ids.with("close"), Sense::click());
        let xc = if xr.hovered() { Color32::WHITE } else { HOLO_DIM };
        hp.line_segment([x.left_top() + vec2(5.0, 5.0), x.right_bottom() - vec2(5.0, 5.0)], Stroke::new(2.5, xc));
        hp.line_segment([x.right_top() + vec2(-5.0, 5.0), x.left_bottom() + vec2(5.0, -5.0)], Stroke::new(2.5, xc));
        close |= xr.on_hover_text("Close (Esc)").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape));
        // the hint at the frame's foot
        jtext::draw(
            &hp,
            pos2(cx, frame.bottom() - 8.0 * s),
            Align2::CENTER_BOTTOM,
            "< > go through the seasons  ·  click the hologram to bring that caravan down",
            &text((14.0 * s).max(12.0)),
            HOLO_DIM,
        );
        if close && self.closing.is_none() && self.fixed.is_none() {
            self.closing = Some(now - f64::from((OPEN - at.min(OPEN)) / 1.8));
        }
        true
    }
}
