//! The account bar: the character icon left of the tabs opens it over the tabs, from under the window's title down.
//! At its top the character shown (click: another), your name and the fame of all your characters, the arrow that
//! closes it; then boxes that open and close smoothly, at most one open per level: LOOT (the scope, seasonal, regular
//! or both, on a sliding switch; the season), ACCOUNTS (the ones you played, the one sniffed marked), SETTINGS (the
//! Settings tab's sections, each a box of its own); "Say Thanks!" at the bottom.

use crate::jtext;
use crate::profile::Ctx;
use crate::theme::{Palette, fixed};
use crate::widgets::text;
use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

/// The loot shown: "seasonal", "regular" or "both" (the default).
pub const SCOPE_KEY: &str = "lootScope";
/// The season shown: "all" (the default), "latest" (always the newest) or a season's number.
pub const SEASON_KEY: &str = "lootSeason";
/// The character the bar and its icon show (its id; none: the one played most).
pub const CHAR_KEY: &str = "accountChar";
/// The seasons seen in the missions, kept: "number|end (unix s)|name~name|start (ms, 0 unknown)" per season, ";"
/// between them.
pub const SEASONS_KEY: &str = "seasonsSeen";
/// The bar's boxes left open: "loot", "accounts", "settings", "," between them (none saved yet: LOOT open).
pub const BOXES_KEY: &str = "accountBoxes";
const BOXES: [&str; 3] = ["loot", "accounts", "settings"];

/// An account's own copy of a loot setting (scope, season, character): `<key>.<account>`; the plain key (from before
/// accounts had their own) is the fallback. Without a name yet: the plain key.
pub fn own_key(app: &lg_app::App, key: &str) -> String {
    match app.account().trim().to_lowercase() {
        a if a.is_empty() => key.to_string(),
        a => format!("{key}.{a}"),
    }
}

/// A loot setting of the account shown (see [`own_key`]).
pub fn own<'a>(app: &lg_app::App, props: &'a lg_app::properties::Properties, key: &str) -> Option<&'a str> {
    props.get(&own_key(app, key)).or_else(|| props.get(key))
}

const SCOPES: [(&str, &str); 3] = [("seasonal", "Seasonal"), ("regular", "Regular"), ("both", "Both")];
/// The bar's width and how long it takes to slide (and a box to open).
pub const W: f32 = 380.0;
pub const SLIDE_S: f32 = 0.22;
const OPEN_S: f32 = 0.22;
const HEAD_H: f32 = 34.0;
const SUB_HEAD_H: f32 = 30.0;

/// A season: two battle passes ending together (that end is the season's), its number from the passes' pictures.
#[derive(Debug, Clone, PartialEq)]
pub struct Season {
    pub number: i32,
    /// Its end (unix s) and its start (ms; 0 while not known: the server tells the one running).
    pub end: i64,
    pub names: Vec<String>,
    pub start: i64,
}

/// The seasons known, the newest first: those kept, and the ones the missions list now (passes ending together as
/// one season).
pub fn seasons(app: &lg_app::App, props: &lg_app::properties::Properties) -> Vec<Season> {
    let mut out = kept(props);
    for s in current(app) {
        match out.iter_mut().find(|k| k.number == s.number) {
            Some(k) => {
                for n in s.names {
                    if !k.names.contains(&n) {
                        k.names.push(n);
                    }
                }
                k.end = s.end;
                k.start = k.start.max(s.start);
            }
            None => out.push(s),
        }
    }
    out.sort_by_key(|s| std::cmp::Reverse(s.number));
    out
}

fn kept(props: &lg_app::properties::Properties) -> Vec<Season> {
    props
        .get(SEASONS_KEY)
        .unwrap_or("")
        .split(';')
        .filter_map(|e| {
            let mut parts = e.splitn(4, '|');
            let number = parts.next()?.trim().parse().ok()?;
            let end = parts.next()?.trim().parse().ok()?;
            let names = parts.next().unwrap_or("").split('~').filter(|n| !n.is_empty()).map(str::to_string).collect();
            let start = parts.next().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
            Some(Season { number, end, names, start })
        })
        .collect()
}

/// The seasons the missions list now: the passes grouped by their end, numbered by their pictures ("...Season-32").
fn current(app: &lg_app::App) -> Vec<Season> {
    let mut out: Vec<Season> = Vec::new();
    for s in app.missions.defs.iter().flatten().filter(|s| s.end_date > 0) {
        let number = s.game_data.as_ref().and_then(|g| g.get("backgroundSprite")).and_then(|u| u.as_string().ok()).and_then(|u| {
            let at = u.find("Season-")? + "Season-".len();
            u[at..].chars().take_while(char::is_ascii_digit).collect::<String>().parse::<i32>().ok()
        });
        let name = s.name.clone().unwrap_or_default();
        match out.iter_mut().find(|k| k.end == s.end_date) {
            Some(k) => {
                if k.number == 0
                    && let Some(n) = number
                {
                    k.number = n;
                }
                if !name.is_empty() {
                    k.names.push(name);
                }
            }
            None => out.push(Season {
                number: number.unwrap_or(0),
                end: s.end_date,
                names: vec![name].into_iter().filter(|n| !n.is_empty()).collect(),
                start: 0,
            }),
        }
    }
    out.retain(|s| s.number > 0);
    // the start of the one running, from the server (it keeps the seasons' ends)
    if let Some((start, end)) = app.server.guild.season_range() {
        for s in out.iter_mut().filter(|s| (s.end * 1000 - end).abs() < 86_400_000) {
            s.start = start;
        }
    }
    out
}

/// The seasons as kept in the settings; Some when the missions show one not kept yet (to save).
pub fn to_keep(app: &lg_app::App, props: &lg_app::properties::Properties) -> Option<String> {
    let all = seasons(app, props);
    let before = kept(props);
    (all != before && !all.is_empty())
        .then(|| all.iter().map(|s| format!("{}|{}|{}|{}", s.number, s.end, s.names.join("~"), s.start)).collect::<Vec<_>>().join(";"))
}

/// The loot the bar's scope and season let through, and a few words for it ("Season 32 · seasonal"; empty when it
/// lets everything through). A season runs from the end of the one before it (or the start the server gives the
/// season running) to its own end; with neither known, from the beginning.
pub fn loot_filter(app: &lg_app::App, props: &lg_app::properties::Properties) -> (lg_app::collection::LootFilter, String) {
    let seasonal = match own(app, props, SCOPE_KEY) {
        Some("seasonal") => Some(true),
        Some("regular") => Some(false),
        _ => None,
    };
    let list = seasons(app, props);
    let pick = match own(app, props, SEASON_KEY).unwrap_or("all") {
        "all" => None,
        "latest" => (!list.is_empty()).then_some(0),
        n => list.iter().position(|s| s.number.to_string() == n),
    };
    let mut words: Vec<String> = Vec::new();
    let (mut from, mut to) = (0, 0);
    if let Some(i) = pick {
        let s = &list[i];
        to = s.end * 1000;
        from = list.get(i + 1).map(|before| before.end * 1000).filter(|e| *e > 0).unwrap_or(s.start);
        words.push(format!("Season {}", s.number));
    }
    match seasonal {
        Some(true) => words.push("seasonal".into()),
        Some(false) => words.push("regular".into()),
        None => {}
    }
    (lg_app::collection::LootFilter { seasonal, from, to }, words.join(" · "))
}

/// The character the bar shows: the one picked, else the one played most (alive), else any alive.
pub fn shown_char<'a>(app: &'a lg_app::App, props: &lg_app::properties::Properties, now: i64) -> Option<&'a lg_app::characters::Char> {
    own(app, props, CHAR_KEY)
        .and_then(|v| v.trim().parse::<i32>().ok())
        .and_then(|id| app.characters.get(id))
        .filter(|c| c.alive)
        .or_else(|| app.characters.most_played(now))
        .or_else(|| app.characters.all().find(|c| c.alive))
}

/// The bar's state: open, a box forced open for a picture (0 loot, 1 accounts, 2 settings; None: as saved), the settings section open in
/// Settings, the character picker and the season list open; each box's last height (to open to).
#[derive(Default)]
pub struct AccountBar {
    pub open: bool,
    /// The account the sniffer records (the one played), whichever is shown.
    pub live: String,
    section: Option<usize>,
    setting: Option<usize>,
    picking: bool,
    seasons_open: bool,
    heights: std::collections::HashMap<String, f32>,
}

impl AccountBar {
    /// Opened with a box open (0 loot, 1 accounts, 2 settings) and in Settings a section (pictures of it).
    pub fn preview(&mut self, section: Option<usize>, setting: Option<usize>, seasons_open: bool) {
        self.open = true;
        self.section = section;
        self.setting = setting;
        self.seasons_open = seasons_open;
    }

    /// The bar over the window (`below_title`: where the window's title bar ends; `bottom`: where the status bar
    /// starts); `sniffing`: the sniffer is on.
    pub fn show(&mut self, ctx: &egui::Context, c: &mut Ctx, below_title: f32, bottom: f32, sniffing: bool) {
        let t = ctx.animate_bool_with_time(egui::Id::unique("account-bar-open"), self.open, SLIDE_S);
        if t <= 0.0 {
            return;
        }
        let t = t * t * (3.0 - 2.0 * t);
        let screen = ctx.content_rect();
        // the window behind dimmed a little (a click on it closes the bar) and the bar, in one layer: as two, the
        // dimming clicked (closing the bar) was raised above the bar, which opened again greyed out
        let dim_area = Rect::from_min_max(pos2(screen.left(), below_title), pos2(screen.right(), bottom));
        let p = *c.p;
        let x = screen.left() - W * (1.0 - t);
        let bar = Rect::from_min_max(pos2(x, below_title), pos2(x + W, bottom));
        egui::Area::new(egui::Id::unique("account-bar")).order(egui::Order::Foreground).fixed_pos(dim_area.min).show(ctx, |ui| {
            ui.set_min_size(dim_area.size());
            ui.painter().rect_filled(dim_area, 0.0, Color32::from_black_alpha((90.0 * t) as u8));
            let dim = ui.interact(dim_area, ui.scope_id().with("dim"), Sense::click());
            if dim.clicked() && dim.interact_pointer_pos().is_some_and(|at| !bar.contains(at)) {
                self.open = false;
            }
            let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(bar));
            let ui = &mut ui;
            let painter = ui.painter().clone();
            painter.rect_filled(bar, 0.0, p.sand);
            painter.rect_filled(Rect::from_min_max(pos2(bar.right() - 3.0, bar.top()), bar.max), 0.0, p.gold);
            // "Say Thanks!" at the bottom, in the middle
            let tw = crate::info::say_thanks_width(&painter);
            let thanks_top = bar.bottom() - 16.0 - 36.0;
            crate::info::say_thanks(ui, &p, pos2(bar.center().x - tw / 2.0, thanks_top), "account-thanks", c.asks);
            // the rest scrolls when it is taller than the room
            let room = Rect::from_min_max(bar.min, pos2(bar.right() - 3.0, thanks_top - 12.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(room));
            child.set_clip_rect(room);
            egui::ScrollArea::vertical().id_salt("account-bar-scroll").max_height(room.height()).show(&mut child, |ui| {
                let top = ui.cursor().min;
                let h = self.contents(ui, c, top, room.width(), sniffing);
                ui.allocate_exact_size(vec2(room.width(), h), Sense::hover());
            });
        });
    }

    /// Everything above "Say Thanks!", from `top`; its height.
    fn contents(&mut self, ui: &mut Ui, c: &mut Ctx, top: egui::Pos2, w: f32, sniffing: bool) -> f32 {
        let p = *c.p;
        let app = c.app;
        let data = app.world.data();
        let painter = ui.painter().clone();
        let (x, bw) = (top.x + 12.0, w - 24.0);
        let mut y = top.y + 14.0;
        // the character shown (no square behind it): a click picks another
        let ch = shown_char(app, c.props, c.now);
        let pic = Rect::from_min_size(pos2(x, y), vec2(112.0, 112.0));
        let pr = ui
            .interact(pic, ui.scope_id().with("account-pic"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Click to show another character");
        // a golden mist in the frame, behind the character
        crate::widgets::golden_mist(&painter.with_clip_rect(pic.shrink(2.0).intersect(painter.clip_rect())), pic.center(), 44.0);
        painter.rect_stroke(
            pic,
            0.0,
            Stroke::new(2.0, if pr.hovered() || self.picking { p.gold_hover } else { p.gold }),
            StrokeKind::Inside,
        );
        if let Some(ch) = ch {
            let skin = if ch.skin > 0 { ch.skin } else { ch.class_type };
            if let Some(tx) = c.icons.skin(ui.ctx(), data, skin, ch.tex1, ch.tex2, 96) {
                painter.image(tx.id(), pic.shrink(8.0), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
        }
        if pr.clicked() {
            self.picking = !self.picking;
        }
        // your name and the fame of all your characters (seasonal and regular)
        // (the account shown: another one's name while viewing it)
        let name = match app.account().trim() {
            "" => c.props.get("playerName").unwrap_or("").to_string(),
            n => n.to_string(),
        };
        let fame: i64 = app.characters.all().filter(|c| c.alive).map(|c| c.fame).sum();
        let tx = pic.right() + 16.0;
        jtext::draw(&painter, pos2(tx, y + 14.0), Align2::LEFT_TOP, &name, &crate::theme::head(30.0), p.ink);
        jtext::draw(&painter, pos2(tx, y + 54.0), Align2::LEFT_TOP, &format!("{} fame", crate::profile::num(fame)), &text(22.0), p.gold);
        jtext::draw(&painter, pos2(tx, y + 80.0), Align2::LEFT_TOP, "all your characters", &text(16.0), fixed::MUTED);
        // the arrow closing the bar, at the right of the picture's row
        let ar = Rect::from_center_size(pos2(x + bw - 8.0, pic.center().y), vec2(28.0, 40.0));
        let resp = ui
            .interact(ar, ui.scope_id().with("account-close"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Close");
        let ac = ar.center();
        let col = if resp.hovered() { p.gold_hover } else { p.gold };
        painter.add(egui::Shape::convex_polygon(
            vec![pos2(ac.x + 5.0, ac.y - 9.0), pos2(ac.x + 5.0, ac.y + 9.0), pos2(ac.x - 6.0, ac.y)],
            col,
            Stroke::NONE,
        ));
        if resp.clicked() {
            self.open = false;
        }
        y = pic.bottom() + 12.0;
        // the picker: your living characters, a click shows one
        let pick_t = ui.ctx().animate_bool_with_time(ui.scope_id().with("account-picking"), self.picking, OPEN_S);
        if pick_t > 0.0 {
            let living: Vec<&lg_app::characters::Char> = app.characters.all().filter(|c| c.alive).collect();
            let per = ((bw + 6.0) / (48.0 + 6.0)).floor().max(1.0) as usize;
            let full = living.len().div_ceil(per) as f32 * (48.0 + 6.0) + 6.0;
            let h = full * pick_t;
            let clip = Rect::from_min_size(pos2(x, y), vec2(bw, h));
            let pp = painter.with_clip_rect(clip.intersect(ui.clip_rect()));
            pp.rect_filled(clip, 0.0, p.paper);
            for (i, lc) in living.iter().enumerate() {
                let r = Rect::from_min_size(pos2(x + 6.0 + (i % per) as f32 * 54.0, y + 6.0 + (i / per) as f32 * 54.0), vec2(48.0, 48.0));
                if r.top() > clip.bottom() {
                    break;
                }
                let on = ch.is_some_and(|c| c.char_id == lc.char_id);
                let hit = ui.interact(r.intersect(clip), ui.scope_id().with(("pick-char", lc.char_id)), Sense::click()).on_hover_text(
                    format!("{} · {} fame{}", lc.class_name, crate::profile::num(lc.fame), if lc.seasonal { " · seasonal" } else { "" }),
                );
                pp.rect(
                    r,
                    0.0,
                    if hit.hovered() { p.header } else { p.paper },
                    Stroke::new(if on { 2.0 } else { 1.0 }, if on { p.gold } else { Color32::BLACK }),
                    StrokeKind::Inside,
                );
                let skin = if lc.skin > 0 { lc.skin } else { lc.class_type };
                if let Some(t) = c.icons.skin(ui.ctx(), data, skin, lc.tex1, lc.tex2, 40) {
                    pp.image(t.id(), r.shrink(4.0), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
                if hit.clicked() {
                    c.asks.push(crate::window::Ask::Set(own_key(c.app, CHAR_KEY), lc.char_id.to_string()));
                    self.picking = false;
                }
            }
            if pick_t < 1.0 {
                ui.ctx().request_repaint();
            }
            y += h + 8.0;
        }
        // the boxes
        let names = ["LOOT", "ACCOUNTS", "SETTINGS"];
        for (k, title) in names.iter().enumerate() {
            let note = if k == 1 { accounts(app, c.props).len().to_string() } else { String::new() };
            // each box opens and closes on its own, as left (kept in the settings)
            let open = match self.section {
                Some(s) => s == k,
                None => c.props.get(BOXES_KEY).unwrap_or("loot").split(',').any(|b| b == BOXES[k]),
            };
            let (clicked, body_top, t) = self.head(ui, &p, pos2(x, y), bw, title, &note, open, true);
            if clicked {
                self.section = None;
                let now: Vec<&str> = BOXES
                    .iter()
                    .enumerate()
                    .filter(|(i, b)| if *i == k { !open } else { c.props.get(BOXES_KEY).unwrap_or("loot").split(',').any(|x| x == **b) })
                    .map(|(_, b)| *b)
                    .collect();
                c.asks.push(crate::window::Ask::Set(BOXES_KEY.into(), now.join(",")));
                if k == 0 {
                    self.seasons_open = false;
                }
            }
            let key = title.to_string();
            let full = self.heights.get(&key).copied().unwrap_or(0.0);
            let shown = (full * t).round();
            let clip = Rect::from_min_size(pos2(x, body_top), vec2(bw, shown));
            if t > 0.0 {
                let mut body = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(clip.min, vec2(bw, f32::INFINITY))));
                body.set_clip_rect(clip.intersect(ui.clip_rect()));
                body.painter().rect_filled(clip, 0.0, p.paper);
                let h = match k {
                    0 => self.loot(&mut body, c, clip.min, bw),
                    1 => self.accounts_box(&mut body, c, clip.min, bw, sniffing),
                    _ => self.settings_box(&mut body, c, clip.min, bw),
                };
                self.heights.insert(key, h);
            }
            let total = HEAD_H + if t > 0.0 { 2.0 + shown } else { 0.0 };
            painter.rect_stroke(
                Rect::from_min_size(pos2(x, y), vec2(bw, total)),
                0.0,
                Stroke::new(1.0, Color32::BLACK),
                StrokeKind::Inside,
            );
            y += total + 10.0;
        }
        y - top.y
    }

    /// A box's head (and the gold bar under it while it is open or opening): whether it was clicked, where its
    /// contents start, how far open it is.
    #[allow(clippy::too_many_arguments)]
    fn head(&self, ui: &Ui, p: &Palette, at: egui::Pos2, w: f32, title: &str, note: &str, open: bool, big: bool) -> (bool, f32, f32) {
        let painter = ui.painter();
        let h = if big { HEAD_H } else { SUB_HEAD_H };
        let r = Rect::from_min_size(at, vec2(w, h));
        let resp =
            ui.interact(r, ui.scope_id().with(("account-head", title)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        painter.rect_filled(r, 0.0, if resp.hovered() { crate::theme::mix(p.header, p.gold, 0.12) } else { p.header });
        let font = if big { crate::theme::head(22.0) } else { text(19.0) };
        jtext::draw(painter, pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, title, &font, if big { p.gold } else { p.ink });
        if !note.is_empty() {
            jtext::draw(painter, pos2(r.right() - 34.0, r.center().y), Align2::RIGHT_CENTER, note, &text(17.0), fixed::MUTED);
        }
        let t = ui.ctx().animate_bool_with_time(ui.scope_id().with(("account-open", title)), open, OPEN_S);
        if t > 0.0 && t < 1.0 {
            ui.ctx().request_repaint();
        }
        // the arrow turns from right to down as it opens
        let c = pos2(r.right() - 16.0, r.center().y);
        let a = std::f32::consts::FRAC_PI_2 * t;
        let rot = |dx: f32, dy: f32| pos2(c.x + dx * a.cos() - dy * a.sin(), c.y + dx * a.sin() + dy * a.cos());
        let col = if big { p.gold } else { fixed::MUTED };
        painter.add(egui::Shape::convex_polygon(vec![rot(-4.0, -7.0), rot(5.0, 0.0), rot(-4.0, 7.0)], col, Stroke::NONE));
        if t > 0.0 {
            painter.rect_filled(Rect::from_min_size(pos2(r.left(), r.bottom()), vec2(w, 2.0)), 0.0, p.gold.gamma_multiply(t));
        }
        (resp.clicked(), r.bottom() + 2.0, t)
    }

    /// LOOT: "Scope: <scope>" with the sliding switch at the right; the season and its list.
    fn loot(&mut self, ui: &mut Ui, c: &mut Ctx, at: egui::Pos2, w: f32) -> f32 {
        let p = *c.p;
        let painter = ui.painter().clone();
        let f = text(20.0);
        let mut y = at.y + 22.0;
        let scope = own(c.app, c.props, SCOPE_KEY).and_then(|v| SCOPES.iter().position(|s| s.0 == v)).unwrap_or(2);
        let label = jtext::draw(&painter, pos2(at.x + 12.0, y), Align2::LEFT_CENTER, &format!("Scope: {}", SCOPES[scope].1), &f, p.ink);
        // the words step it on too
        let words = ui
            .interact(label.expand(4.0), ui.scope_id().with("scope-words"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Seasonal, Regular or Both: click to switch");
        let mut next = switch(ui, &p, pos2(at.x + w - 12.0, y), scope);
        if words.clicked() {
            next = Some((scope + 1) % 3);
        }
        if let Some(n) = next {
            c.asks.push(crate::window::Ask::Set(own_key(c.app, SCOPE_KEY), SCOPES[n].0.into()));
        }
        y += 42.0;
        // the season: All, the newest (latest: it follows a new season), the others
        let seasons = seasons(c.app, c.props);
        let saved = own(c.app, c.props, SEASON_KEY).unwrap_or("all");
        let label = |s: &Season, latest: bool| format!("Season {}{}", s.number, if latest { " (latest)" } else { "" });
        let shown = match saved {
            "latest" => seasons.first().map_or("All".to_string(), |s| label(s, true)),
            "all" => "All".to_string(),
            n => seasons.iter().find(|s| s.number.to_string() == n).map_or("All".to_string(), |s| label(s, false)),
        };
        jtext::draw(&painter, pos2(at.x + 12.0, y), Align2::LEFT_CENTER, "Season", &f, p.ink);
        let dd = Rect::from_min_max(pos2(at.x + w - 12.0 - 200.0, y - 15.0), pos2(at.x + w - 12.0, y + 15.0));
        let resp = ui.interact(dd, ui.scope_id().with("season-dd"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        painter.rect(dd, 0.0, if resp.hovered() { p.header } else { p.paper }, Stroke::new(1.5, p.gold), StrokeKind::Inside);
        jtext::draw(&painter, pos2(dd.left() + 10.0, y), Align2::LEFT_CENTER, &shown, &text(18.0), p.ink);
        let ac = pos2(dd.right() - 14.0, y);
        painter.add(egui::Shape::convex_polygon(
            vec![pos2(ac.x - 6.0, ac.y - 3.0), pos2(ac.x + 6.0, ac.y - 3.0), pos2(ac.x, ac.y + 4.0)],
            p.gold,
            Stroke::NONE,
        ));
        if resp.clicked() {
            self.seasons_open = !self.seasons_open;
        }
        y += 22.0;
        // a season whose start is not known yet: all before its end counts (said so)
        let (lf, _) = loot_filter(c.app, c.props);
        if lf.to > 0 && lf.from == 0 {
            y += crate::widgets::wrapped(
                &painter,
                pos2(at.x + 12.0, y),
                "Its start is not known yet: everything before its end counts. Being logged in to your server once while it runs tells it.",
                &text(15.0),
                w - 24.0,
                fixed::MUTED,
            );
        }
        // the list, opening under it (the box grows with it)
        let list_t = ui.ctx().animate_bool_with_time(ui.scope_id().with("season-list"), self.seasons_open, OPEN_S);
        if list_t > 0.0 {
            let mut rows: Vec<(String, String)> = vec![("All".into(), "all".into())];
            for (i, s) in seasons.iter().enumerate() {
                rows.push(if i == 0 { (label(s, true), "latest".into()) } else { (label(s, false), s.number.to_string()) });
            }
            let full = 8.0 + rows.len() as f32 * 32.0 + if rows.len() > 1 { 10.0 } else { 0.0 };
            let lr = Rect::from_min_size(pos2(dd.left() - 60.0, y + 4.0), vec2(dd.width() + 60.0, full * list_t));
            let lp = painter.with_clip_rect(lr.intersect(ui.clip_rect()));
            lp.rect(lr, 0.0, p.sand, Stroke::new(1.5, p.gold), StrokeKind::Inside);
            let mut ry = lr.top() + 4.0;
            for (i, (text_, value)) in rows.iter().enumerate() {
                let rr = Rect::from_min_size(pos2(lr.left() + 4.0, ry), vec2(lr.width() - 8.0, 30.0));
                let on = value == saved || (saved != "all" && saved != "latest" && value == saved);
                let hit = ui.interact(rr.intersect(lr), ui.scope_id().with(("season-row", i)), Sense::click());
                if on || hit.hovered() {
                    lp.rect_filled(rr, 0.0, p.header);
                }
                let names = if i == 0 { String::new() } else { seasons.get(i - 1).map_or(String::new(), |s| s.names.join(" · ")) };
                jtext::draw(
                    &lp,
                    pos2(rr.left() + 8.0, rr.center().y),
                    Align2::LEFT_CENTER,
                    text_,
                    &text(18.0),
                    if on { p.gold } else { p.ink },
                );
                if !names.is_empty() {
                    let room = rr.width() - 16.0 - jtext::width(&lp, text_, &text(18.0)) - 12.0;
                    let n = crate::widgets::fit(&lp, &names, &text(14.0), room.max(20.0));
                    jtext::draw(&lp, pos2(rr.right() - 8.0, rr.center().y), Align2::RIGHT_CENTER, &n, &text(14.0), fixed::MUTED);
                }
                if hit.clicked() {
                    c.asks.push(crate::window::Ask::Set(own_key(c.app, SEASON_KEY), value.clone()));
                    self.seasons_open = false;
                }
                ry += 32.0;
                if i == 0 && rows.len() > 1 {
                    lp.rect_filled(Rect::from_min_size(pos2(lr.left() + 8.0, ry + 1.0), vec2(lr.width() - 16.0, 2.0)), 0.0, p.gold);
                    ry += 10.0;
                }
            }
            if list_t < 1.0 {
                ui.ctx().request_repaint();
            }
            y += 4.0 + full * list_t + 6.0;
        }
        y + 8.0 - at.y
    }

    /// ACCOUNTS: the accounts you played (yours first), the one the sniffer records marked.
    fn accounts_box(&mut self, ui: &mut Ui, c: &mut Ctx, at: egui::Pos2, w: f32, sniffing: bool) -> f32 {
        let p = *c.p;
        let painter = ui.painter().clone();
        let app = c.app;
        let mut y = at.y + 8.0;
        // the account shown (its records in the window) and the one played (the sniffer's)
        let shown = app.players.active.clone().unwrap_or_else(|| accounts(app, c.props).first().cloned().unwrap_or_default());
        let live = if self.live.is_empty() { shown.clone() } else { self.live.clone() };
        for name in accounts(app, c.props) {
            let r = Rect::from_min_size(pos2(at.x + 8.0, y), vec2(w - 16.0, 44.0));
            let on = name.eq_ignore_ascii_case(&shown);
            let played = name.eq_ignore_ascii_case(&live);
            let resp = ui.interact(r, ui.scope_id().with(("account-row", &name)), if on { Sense::hover() } else { Sense::click() });
            let resp = if on { resp } else { resp.on_hover_cursor(egui::CursorIcon::PointingHand) };
            if resp.clicked() {
                c.asks.push(crate::window::Ask::ViewAccount(name.clone()));
            }
            let hovered = resp.hovered() && !on;
            painter.rect(
                r,
                0.0,
                if on || hovered { p.header } else { p.sand },
                Stroke::new(if on { 2.0 } else { 1.0 }, if on { p.gold } else { Color32::BLACK }),
                StrokeKind::Inside,
            );
            painter.circle_filled(pos2(r.left() + 18.0, r.center().y), 6.0, if played { fixed::GREEN } else { fixed::MUTED });
            jtext::draw(
                &painter,
                pos2(r.left() + 34.0, r.center().y),
                Align2::LEFT_CENTER,
                &name,
                &crate::theme::head(20.0),
                if on || hovered { p.ink } else { fixed::MUTED },
            );
            // badges from the right: SNIFFING on the one played, VIEWING on another shown
            let f = text(15.0);
            let mut right = r.right() - 12.0;
            let mut badge = |label: &str, colour: Color32| {
                let tw = jtext::width(&painter, label, &f) + 12.0;
                let br = Rect::from_min_size(pos2(right - tw, r.center().y - 10.0), vec2(tw, 20.0));
                painter.rect_stroke(br, 3.0, Stroke::new(1.2, colour), StrokeKind::Inside);
                jtext::draw_bold(&painter, br.center(), Align2::CENTER_CENTER, label, &f, colour);
                right = br.left() - 6.0;
            };
            if played && sniffing {
                badge("SNIFFING", Color32::from_rgb(0x3F, 0xC4, 0xD6));
            }
            if on && !played {
                badge("VIEWING", p.gold);
            }
            let _ = resp.on_hover_text(match (on, played) {
                (true, true) => "Shown, and the account the sniffer records".to_string(),
                (true, false) => format!("Shown; the sniffer keeps recording {live}"),
                (false, true) => "Click: back to the account you play".to_string(),
                (false, false) => format!("Click: show {name}'s records"),
            });
            y += 52.0;
        }
        y += crate::widgets::wrapped(
            &painter,
            pos2(at.x + 12.0, y),
            "The sniffer keeps recording the account you play, whichever one you view.",
            &text(15.0),
            w - 24.0,
            fixed::MUTED,
        );
        y + 6.0 - at.y
    }

    /// SETTINGS: the Settings tab's sections, each a box of its own (at most one open).
    fn settings_box(&mut self, ui: &mut Ui, c: &mut Ctx, at: egui::Pos2, w: f32) -> f32 {
        let p = *c.p;
        let painter = ui.painter().clone();
        let (x, bw) = (at.x + 8.0, w - 16.0);
        let mut y = at.y + 8.0;
        for (k, name) in crate::settings::SECTIONS.iter().enumerate() {
            let open = self.setting == Some(k);
            let (clicked, body_top, t) = self.head(ui, &p, pos2(x, y), bw, name, "", open, false);
            if clicked {
                self.setting = if open { None } else { Some(k) };
            }
            let key = format!("setting:{name}");
            let full = self.heights.get(&key).copied().unwrap_or(0.0);
            let shown = (full * t).round();
            let clip = Rect::from_min_size(pos2(x, body_top), vec2(bw, shown));
            if t > 0.0 {
                let mut body = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(clip.min, vec2(bw, f32::INFINITY))));
                body.set_clip_rect(clip.intersect(ui.clip_rect()));
                body.painter().rect_filled(clip, 0.0, p.sand);
                let inner = Rect::from_min_size(clip.min + vec2(6.0, 8.0), vec2(bw - 12.0, 0.0));
                let h = crate::settings::section_body(&mut body, c, name, inner) + 16.0;
                self.heights.insert(key, h);
            }
            let total = SUB_HEAD_H + if t > 0.0 { 2.0 + shown } else { 0.0 };
            painter.rect_stroke(
                Rect::from_min_size(pos2(x, y), vec2(bw, total)),
                0.0,
                Stroke::new(1.0, Color32::BLACK),
                StrokeKind::Inside,
            );
            y += total + 8.0;
        }
        y - at.y
    }
}

/// The accounts played: yours, then the others whose records are kept (players/<name>).
pub fn accounts(app: &lg_app::App, props: &lg_app::properties::Properties) -> Vec<String> {
    let main = if app.players.main.is_empty() { props.get("playerName").unwrap_or("").to_string() } else { app.players.main.clone() };
    let mut out = vec![main];
    if let Some(root) = &app.players.root
        && let Ok(dir) = std::fs::read_dir(root.join("players"))
    {
        let mut others: Vec<String> = dir
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| !n.eq_ignore_ascii_case(&out[0]))
            .collect();
        others.sort_by_key(|n| n.to_lowercase());
        out.extend(others);
    }
    out.retain(|n| !n.is_empty());
    out
}

/// The scope's sliding switch (Collector Mode's look, short): a sunk gold track, a silver knob at one of three stops
/// gliding to the one clicked (or dragged to); its right end at `right`, centred on its y. The stop picked.
fn switch(ui: &Ui, p: &Palette, right: egui::Pos2, stop: usize) -> Option<usize> {
    let (w, h) = (76.0, 24.0);
    let r = Rect::from_min_size(pos2(right.x - w, right.y - h / 2.0), vec2(w, h));
    let resp = ui.interact(r, ui.scope_id().with("scope-switch"), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let painter = ui.painter();
    painter.rect(
        r,
        h / 2.0,
        Color32::from_rgb(0x4A, 0x3C, 0x16),
        Stroke::new(2.0, Color32::from_rgb(0x28, 0x1E, 0x0C)),
        StrokeKind::Inside,
    );
    painter.rect_filled(
        Rect::from_min_max(r.min + vec2(4.0, 3.0), pos2(r.right() - 4.0, r.top() + 8.0)),
        3.0,
        Color32::from_rgb(0x3A, 0x2E, 0x10),
    );
    let stops = [r.left() + h / 2.0, r.center().x, r.right() - h / 2.0];
    for s in stops {
        painter.circle_filled(pos2(s, r.center().y), 2.0, Color32::from_rgb(0x6E, 0x5C, 0x28));
    }
    // the stop glided to, not a place on screen: the bar sliding in moves the track, and the knob with it
    let at = ui.ctx().animate_value_with_time(ui.scope_id().with("scope-knob"), stop.min(2) as f32, 0.15);
    let kx = stops[0] + (stops[2] - stops[0]) * at / 2.0;
    painter.circle(
        pos2(kx, r.center().y),
        10.0,
        Color32::from_rgb(0xCD, 0xCD, 0xD2),
        Stroke::new(2.0, Color32::from_rgb(0x5A, 0x5A, 0x5F)),
    );
    painter.circle_filled(pos2(kx - 3.0, r.center().y - 3.0), 4.0, Color32::from_rgb(0xEE, 0xEE, 0xF2));
    let _ = p;
    let nearest = |x: f32| stops.iter().enumerate().min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs())).map_or(stop, |(i, _)| i);
    // clicked (a press with a little movement is a click too): on the knob, the next stop (around again after the
    // last); beside it, the stop there
    if resp.clicked()
        && let Some(q) = resp.interact_pointer_pos()
    {
        let n = if (q.x - kx).abs() <= 11.0 { (stop.min(2) + 1) % 3 } else { nearest(q.x) };
        return (n != stop).then_some(n);
    }
    // dragged further than a click: the stop nearest where it was let go
    if resp.drag_stopped()
        && let (Some(from), Some(q)) = (ui.input(|i| i.pointer.press_origin()), ui.input(|i| i.pointer.latest_pos()))
        && (q.x - from.x).abs() > 6.0
    {
        let n = nearest(q.x);
        return (n != stop).then_some(n);
    }
    None
}
