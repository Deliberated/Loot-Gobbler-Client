//! The Profile tab's Fame Bonuses page: the fame bonuses for completing every dungeon of a set on one character, for
//! the character in focus (else your top character). On top your favourite characters (a click focuses one) and
//! "Pick a Character" (the Characters tab, its focus eyes lit); below a cell for each set, filled as far as the
//! character got. A click on a cell opens the set's dungeons below it; a tracked set joins the quest route.

use crate::icons::Icons;
use crate::jtext;
use crate::profile::Ctx;
use crate::theme::{Palette, fixed};
use crate::widgets::{self, text};
use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use lg_app::App;
use lg_app::characters::Char;
use lg_app::fame_bonus::{self, SETS, Set};

/// The setting turning off the note shown when picking a character from here.
pub const HINT_OFF_KEY: &str = "fameBonusPickHintOff";

const CARD: f32 = 96.0;
const CARD_GAP: f32 = 14.0;
const CELL_W: f32 = 300.0;
const CELL_H: f32 = 92.0;
const GAP: f32 = 12.0;
const TILE_W: f32 = 124.0;
const TILE_H: f32 = 114.0;
const TILE_GAP: f32 = 8.0;
const PORTAL: f32 = 44.0;

#[derive(Default)]
pub struct FameBonusesView {
    /// The set whose dungeons are open below its cell.
    open: Option<&'static str>,
    /// A set opened from the quest route: highlighted a moment (its name, since when; below 0: from the next frame).
    flash: Option<(&'static str, f64)>,
}

impl FameBonusesView {
    /// Opens a set's dungeons (from the quest route).
    pub fn show_bonus(&mut self, name: &str) {
        self.open = SETS.iter().find(|s| s.name == name).map(|s| s.name);
        self.flash = self.open.map(|n| (n, -1.0));
    }
}

/// Your living favourites, in the Characters tab's order (the most recently played first).
pub fn favourites(app: &App) -> Vec<&Char> {
    let mut v: Vec<&Char> = app.characters.all().filter(|c| c.alive && c.favorite).collect();
    v.sort_by(|a, b| b.last_played.cmp(&a.last_played).then(b.fame.cmp(&a.fame)));
    v
}

/// The character the page (and the quest route's bonuses) is for: the one in focus, else your top character (the
/// first favourite, else the one played last).
pub fn character<'a>(app: &'a App, props: &lg_app::properties::Properties) -> Option<&'a Char> {
    crate::focus::focused_char(app, props)
        .or_else(|| favourites(app).first().copied())
        .or_else(|| app.characters.all().filter(|c| c.alive).max_by(|a, b| a.last_played.cmp(&b.last_played).then(a.fame.cmp(&b.fame))))
}

/// The bonuses tracked on the quest route, each with the dungeons of its set the character still has to do.
pub fn route_bonuses(app: &App, props: &lg_app::properties::Properties) -> Vec<(String, Vec<String>)> {
    let tracked = fame_bonus::tracked(props.get(fame_bonus::KEY).unwrap_or(""));
    if tracked.is_empty() {
        return Vec::new();
    }
    let counts = character(app, props).and_then(|c| fame_bonus::counts(app, c));
    SETS.iter()
        .filter(|s| tracked.iter().any(|t| t == s.name))
        .map(|s| (s.name.to_string(), fame_bonus::left(s, counts.as_ref())))
        .collect()
}

/// A share done as a colour: dim gold at nothing, through gold, to green when complete.
fn share_colour(p: &Palette, share: f32) -> Color32 {
    let lerp = |a: Color32, b: Color32, t: f32| {
        let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
        Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
    };
    if share >= 1.0 { fixed::GREEN } else { lerp(p.gold.gamma_multiply(0.55), p.gold, share) }
}

impl FameBonusesView {
    pub fn show(&mut self, ui: &mut Ui, c: &mut Ctx, body: Rect) {
        let p = *c.p;
        let app = c.app;
        let props = c.props;
        let focus = crate::focus::focused_char(app, props).map(|ch| ch.char_id);
        let ch = character(app, props);
        let favs = favourites(app);
        let track_value = props.get(fame_bonus::KEY).unwrap_or("").to_string();
        let tracked = fame_bonus::tracked(&track_value);
        let icons = &mut *c.icons;
        let mut asks: Vec<crate::window::Ask> = Vec::new();
        let open = &mut self.open;
        let time = ui.input(|i| i.time);
        if let Some((_, at)) = &mut self.flash {
            if *at < 0.0 {
                *at = time;
            }
            if time - *at > 2.4 {
                self.flash = None;
            }
        }
        let flash = self.flash;
        widgets::section(
            ui,
            &p,
            body,
            "Fame Bonuses",
            fixed::GOLD,
            |ui, head| {
                let painter = ui.painter().clone();
                let title_w = jtext::width(&painter, "FAME BONUSES", &crate::theme::head(17.0));
                let note = match ch {
                    Some(x) if focus == Some(x.char_id) => format!("for your {} in focus", x.class_name),
                    Some(x) => format!("for your top character, the {} (no focus)", x.class_name),
                    None => String::new(),
                };
                jtext::draw(
                    &painter,
                    pos2(head.left() + 26.0 + title_w + 12.0, head.center().y),
                    Align2::LEFT_CENTER,
                    &note,
                    &text(15.0),
                    fixed::MUTED,
                );
            },
            |ui, r| {
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
                egui::ScrollArea::vertical().id_salt("fame-bonuses").show(&mut child, |ui| {
                    let top = ui.cursor().min;
                    let w = ui.available_width() - 12.0;
                    let mid = top.x + w / 2.0;
                    let painter = ui.painter().clone();
                    let data = app.world.data();
                    let mut y = top.y + 14.0;
                    // the character's counts once a frame, and what each bonus stands at worked out once for them
                    let counts_owned = ch.and_then(|c| fame_bonus::counts(app, c));
                    let prep = ch.map(|c| prepared(ui, app, c, counts_owned.as_ref()));

                    // the top: Pick a Character; the characters in the focus row; your other favourites (a gold
                    // divider before each group; the one shown framed in gold)
                    let in_row: Vec<&Char> =
                        crate::focus::chars(props).into_iter().filter_map(|id| app.characters.get(id).filter(|x| x.alive)).collect();
                    let mut focused: Vec<&Char> = in_row;
                    if let Some(f) = focus.and_then(|id| app.characters.get(id))
                        && !focused.iter().any(|x| x.char_id == f.char_id)
                    {
                        focused.insert(0, f);
                    }
                    let other_favs: Vec<&Char> = favs.iter().copied().filter(|f| !focused.iter().any(|x| x.char_id == f.char_id)).collect();
                    let groups: Vec<&Vec<&Char>> = [&focused, &other_favs].into_iter().filter(|g| !g.is_empty()).collect();
                    let cards: usize = groups.iter().map(|g| g.len()).sum();
                    let row_w = CARD
                        + groups.len().max(1) as f32 * 24.0
                        + cards as f32 * CARD
                        + cards.saturating_sub(groups.len()) as f32 * CARD_GAP;
                    let mut x = (mid - row_w / 2.0).max(top.x + 8.0);
                    let pick_r = Rect::from_min_size(pos2(x, y), vec2(CARD, CARD));
                    let resp = ui
                        .interact(pick_r, ui.scope_id().with("fame-pick"), Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("Pick the character to show the fame bonuses for: focus it with its eye under Characters");
                    painter.rect_filled(pick_r, 5.0, Color32::from_rgb(0x1A, 0x14, 0x20));
                    let ink = if resp.hovered() { p.gold } else { p.ink_soft };
                    // the focus eye, a "+" below it
                    crate::characters::eye(
                        &painter,
                        Rect::from_center_size(pick_r.center() - vec2(0.0, 6.0), vec2(32.0, 32.0)),
                        ink,
                        Color32::from_rgb(0x1A, 0x14, 0x20),
                    );
                    jtext::draw(
                        &painter,
                        pos2(pick_r.center().x, pick_r.bottom() - 22.0),
                        Align2::CENTER_CENTER,
                        "+",
                        &crate::theme::head(18.0),
                        ink,
                    );
                    painter.rect_stroke(pick_r, 5.0, Stroke::new(if resp.hovered() { 2.0 } else { 1.0 }, ink), StrokeKind::Inside);
                    jtext::draw(
                        &painter,
                        pos2(pick_r.center().x, pick_r.bottom() + 4.0),
                        Align2::CENTER_TOP,
                        "Pick a Character",
                        &text(14.0),
                        fixed::MUTED,
                    );
                    if resp.clicked() {
                        crate::window::open_later(ui.ctx(), "Characters:pick-focus");
                    }
                    x += CARD;
                    if groups.is_empty() {
                        crate::quests::divider(&painter, x + 12.0, y + 2.0, y + CARD + 20.0, p.gold.gamma_multiply(0.67));
                        jtext::draw(
                            &painter,
                            pos2(x + 24.0, y + CARD / 2.0),
                            Align2::LEFT_CENTER,
                            "Focus a character, or star your favourites in the game: they show here.",
                            &text(15.0),
                            fixed::MUTED,
                        );
                    }
                    for group in &groups {
                        crate::quests::divider(&painter, x + 12.0, y + 2.0, y + CARD + 20.0, p.gold.gamma_multiply(0.67));
                        x += 24.0;
                        for (k, f) in group.iter().enumerate() {
                            if k > 0 {
                                x += CARD_GAP;
                            }
                            let cr = Rect::from_min_size(pos2(x, y), vec2(CARD, CARD));
                            let shown = ch.is_some_and(|x| x.char_id == f.char_id);
                            let resp = ui
                                .interact(cr, ui.scope_id().with(("fame-char", f.char_id)), Sense::click())
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text(if focus == Some(f.char_id) {
                                    format!("{}: in focus", f.class_name)
                                } else {
                                    format!("{}: click to focus it", f.class_name)
                                });
                            painter.rect_filled(cr, 5.0, Color32::from_rgb(0x1A, 0x14, 0x20));
                            let skin = if f.skin > 0 { f.skin } else { f.class_type };
                            if let Some(t) = icons.skin(ui.ctx(), data, skin, f.tex1, f.tex2, 74) {
                                let tint = if shown || resp.hovered() { Color32::WHITE } else { Color32::from_gray(150) };
                                painter.image(t.id(), Rect::from_center_size(cr.center(), vec2(74.0, 74.0)), crate::detail::uv(), tint);
                            }
                            let (sw, sc) = if shown { (2.5, crate::quests::CLAIMABLE) } else { (1.0, fixed::MUTED) };
                            painter.rect_stroke(cr, 5.0, Stroke::new(sw, sc), StrokeKind::Inside);
                            if focus == Some(f.char_id) {
                                crate::characters::eye(
                                    &painter,
                                    Rect::from_center_size(cr.right_top() + vec2(-14.0, 12.0), vec2(32.0, 32.0)),
                                    p.gold,
                                    Color32::from_rgb(0x1A, 0x14, 0x20),
                                );
                            }
                            jtext::draw(
                                &painter,
                                pos2(cr.center().x, cr.bottom() + 4.0),
                                Align2::CENTER_TOP,
                                &widgets::fit(&painter, &f.class_name, &text(14.0), CARD + CARD_GAP),
                                &text(14.0),
                                if shown { p.gold } else { fixed::MUTED },
                            );
                            if resp.clicked() && focus != Some(f.char_id) {
                                let mut ids = crate::focus::chars(props);
                                if !ids.contains(&f.char_id) {
                                    ids.push(f.char_id);
                                }
                                asks.push(crate::window::Ask::Set(crate::focus::CHARS_KEY.into(), crate::focus::chars_value(&ids)));
                                asks.push(crate::window::Ask::Set(crate::focus::KEY.into(), crate::focus::value_for(app, Some(f.char_id))));
                            }
                            x += CARD;
                        }
                    }
                    // at the right: the fame the bonuses done add to the character's, and that on top in percent
                    if let (Some(ch), Some(prep)) = (ch, prep.as_ref()) {
                        let added: i64 = SETS
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| prep.left_empty[*i])
                            .map(|(_, s)| s)
                            .map(|s| {
                                let (pct, flat) = crate::route::parse_bonus(s.bonus);
                                (ch.fame as f64 * pct / 100.0).round() as i64 + flat
                            })
                            .sum();
                        let share = if ch.fame > 0 { added as f64 * 100.0 / ch.fame as f64 } else { 0.0 };
                        let big = format!("+{} fame", crate::profile::num(added));
                        let small = format!("+{share:.1}% on top of {}", crate::profile::num(ch.fame));
                        let (bf, sf) = (crate::theme::head(26.0), text(14.0));
                        let right = top.x + w - 12.0;
                        let tw = jtext::width(&painter, &big, &bf).max(jtext::width(&painter, &small, &sf));
                        if right - tw > x + 24.0 {
                            let cy = y + CARD / 2.0;
                            jtext::draw(&painter, pos2(right, cy + 2.0), Align2::RIGHT_BOTTOM, &big, &bf, if added > 0 { fixed::GREEN } else { fixed::MUTED });
                            jtext::draw(&painter, pos2(right, cy + 6.0), Align2::RIGHT_TOP, &small, &sf, p.ink_soft);
                            ui.interact(
                                Rect::from_min_max(pos2(right - tw, cy - 30.0), pos2(right, cy + 26.0)),
                                ui.scope_id().with("fame-added"),
                                Sense::hover(),
                            )
                            .on_hover_text("What the fame bonuses this character has done add to its fame when it dies, and that as a share of its fame now");
                        }
                    }
                    y += CARD + 4.0 + jtext::height(&painter, &text(14.0)) + 12.0;
                    painter.rect_filled(Rect::from_min_size(pos2(top.x, y), vec2(w, 2.0)), 0.0, p.gold.gamma_multiply(0.85));
                    y += 2.0 + 16.0;

                    // below, two columns: Get famous at the left, the fame bonuses at the right, a line between
                    const COL_GAP: f32 = 32.0;
                    let col_w = (w - COL_GAP) / 2.0;
                    let cols_top = y;
                    let right_x = top.x + col_w + COL_GAP;
                    let mut famous = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(Rect::from_min_size(pos2(top.x + 8.0, y), vec2(col_w - 8.0, f32::INFINITY)))
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    famous.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    crate::playbag::get_famous(&mut famous, &p, app, props, icons);
                    let famous_bottom = famous.min_rect().bottom();
                    let (w, mid) = (col_w, right_x + col_w / 2.0);

                    let Some(ch) = ch else {
                        jtext::draw(
                            &painter,
                            pos2(mid, y),
                            Align2::CENTER_TOP,
                            "Log in once so your characters are loaded.",
                            &text(15.0),
                            fixed::MUTED,
                        );
                        ui.allocate_exact_size(vec2(w, (y + 40.0).max(famous_bottom) - top.y), Sense::hover());
                        return;
                    };
                    let counts = counts_owned.as_ref();
                    let Some(prep) = prep.as_ref() else { return };
                    if counts.is_none() {
                        jtext::draw(
                            &painter,
                            pos2(mid, y),
                            Align2::CENTER_TOP,
                            "This character's dungeon counts come with the character list: log in to the game once.",
                            &text(15.0),
                            fixed::MUTED,
                        );
                        y += 30.0;
                    }

                    // the bonus bringing the most fame of those not done (the tours point at it)
                    let best = SETS
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| !prep.left_empty[*i])
                        .map(|(_, s)| s)
                        .max_by_key(|s| {
                            let (pct, flat) = crate::route::parse_bonus(s.bonus);
                            (ch.fame as f64 * pct / 100.0).round() as i64 + flat
                        })
                        .map(|s| s.name);
                    // the cells, a row at a time; under the row with the open one its dungeons
                    let per_row = (((w + GAP) / (CELL_W + GAP)).floor() as usize).max(1);
                    let grid_w = per_row as f32 * CELL_W + (per_row - 1) as f32 * GAP;
                    let left = right_x + ((w - grid_w) / 2.0).max(0.0);
                    // all the bonuses, the furthest along first: those whose dungeons left you have all completed
                    // before, then under a line those with a dungeon you never completed
                    let easy: Vec<&'static Set> = prep.easy.iter().map(|i| &SETS[*i]).collect();
                    let hard: Vec<&'static Set> = prep.hard.iter().map(|i| &SETS[*i]).collect();
                    for (gi, group) in [easy, hard].into_iter().enumerate() {
                        if gi == 1 && !group.is_empty() {
                            let hf = crate::theme::head(17.0);
                            let label = "The harder fame for you to obtain";
                            let cy = y + 14.0;
                            let tw = jtext::draw(&painter, pos2(left, cy), Align2::LEFT_CENTER, label, &hf, p.gold).width();
                            painter.line_segment([pos2(left + tw + 12.0, cy), pos2(left + grid_w, cy)], Stroke::new(1.0, p.line));
                            y += 28.0 + GAP;
                        }
                    for row in group.chunks(per_row) {
                        for (i, set) in row.iter().copied().enumerate() {
                            let r = Rect::from_min_size(pos2(left + i as f32 * (CELL_W + GAP), y), vec2(CELL_W, CELL_H));
                            let is_tracked = tracked.iter().any(|t| t == set.name);
                            // opened from the quest route: a gold glow, pulsing out
                            if let Some((n, at)) = flash
                                && n == set.name
                            {
                                let age = (time - at) as f32;
                                let pulse = (1.0 - age / 2.4) * (0.5 + 0.5 * (age * 7.0).cos());
                                for k in 0..4 {
                                    let a = pulse * (0.9 - k as f32 * 0.2);
                                    ui.painter().rect_stroke(
                                        r.expand(2.0 + k as f32 * 2.5),
                                        10.0,
                                        Stroke::new(2.0, crate::quests::CLAIMABLE.gamma_multiply(a.max(0.0))),
                                        StrokeKind::Outside,
                                    );
                                }
                                ui.ctx().request_repaint();
                            }
                            if best == Some(set.name) {
                                crate::guide::mark(ui, "fame.best", r);
                                crate::guide::mark(ui, "fame.best.track", track_rect(r));
                            }
                            let prog = SETS.iter().position(|x| x.name == set.name).map_or((0, 0, 0), |k| prep.progress[k]);
                            match cell(ui, &p, r, set, prog, is_tracked, *open == Some(set.name)) {
                                CellClick::Open => *open = if *open == Some(set.name) { None } else { Some(set.name) },
                                CellClick::Track => {
                                    asks.push(crate::window::Ask::Set(fame_bonus::KEY.into(), fame_bonus::toggled(&track_value, set.name)))
                                }
                                CellClick::None => {}
                            }
                        }
                        y += CELL_H + GAP;
                        // this row's open set: its dungeons in a bar unfolding below it
                        let id = ui.scope_id().with(("fame-bar", row[0].name));
                        let here = row.iter().copied().find(|s| Some(s.name) == *open);
                        let t = ui.ctx().animate_bool_with_time(id, here.is_some(), 0.18);
                        if let Some(set) = here.or_else(|| {
                            if t > 0.0 {
                                ui.data(|d| d.get_temp::<&'static str>(id)).and_then(|n| SETS.iter().find(|s| s.name == n))
                            } else {
                                None
                            }
                        }) {
                            ui.data_mut(|d| d.insert_temp(id, set.name));
                            let full = bar_height(set, grid_w, counts);
                            let br = Rect::from_min_size(pos2(left, y), vec2(grid_w, full * t));
                            if t > 0.0 {
                                let is_tracked = tracked.iter().any(|x| x == set.name);
                                if bar(ui, &p, icons, data, br, full, set, counts, is_tracked) {
                                    asks.push(crate::window::Ask::Set(fame_bonus::KEY.into(), fame_bonus::toggled(&track_value, set.name)));
                                }
                                y += full * t + GAP;
                            }
                        }
                    }
                    }
                    let bottom = y.max(famous_bottom);
                    let line_x = right_x - COL_GAP / 2.0;
                    painter.line_segment([pos2(line_x, cols_top), pos2(line_x, bottom)], egui::Stroke::new(1.0, p.line));
                    ui.allocate_exact_size(vec2(col_w * 2.0 + COL_GAP, bottom - top.y + 12.0), Sense::hover());
                });
            },
        );
        c.asks.extend(asks);
    }
}

/// What each bonus stands at for a character, by its place in SETS: whether none of its dungeons is left, its
/// progress (done, counted, not counted); and the order the cells go in: those you can finish with dungeons you
/// completed before, then the rest, each the furthest along first.
struct Prepared {
    left_empty: Vec<bool>,
    progress: Vec<(usize, usize, usize)>,
    easy: Vec<usize>,
    hard: Vec<usize>,
}

/// [`Prepared`] worked out once for the character's counts and the dungeons ever completed (every frame was too slow:
/// an unfolding bar stuttered).
fn prepared(ui: &Ui, app: &App, ch: &Char, counts: Option<&std::collections::BTreeMap<String, i32>>) -> std::sync::Arc<Prepared> {
    let key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        ch.char_id.hash(&mut h);
        counts.hash(&mut h);
        app.playbag.completed_count().hash(&mut h);
        h.finish()
    };
    let id = egui::Id::unique("fame-bonus-prepared").with(key);
    if let Some(p) = ui.data(|d| d.get_temp::<std::sync::Arc<Prepared>>(id)) {
        return p;
    }
    let lefts: Vec<Vec<String>> = SETS.iter().map(|s| fame_bonus::left(s, counts)).collect();
    let progress: Vec<(usize, usize, usize)> = SETS.iter().map(|s| fame_bonus::progress(s, counts)).collect();
    let share = |k: usize| {
        let (done, counted, unknown) = progress[k];
        let all = counted + unknown;
        if all == 0 { 0.0 } else { done as f32 / all as f32 }
    };
    let (mut easy, mut hard): (Vec<usize>, Vec<usize>) = (0..SETS.len()).partition(|k| lefts[*k].iter().all(|d| app.playbag.completed(d)));
    easy.sort_by(|a, b| share(*b).total_cmp(&share(*a)));
    hard.sort_by(|a, b| share(*b).total_cmp(&share(*a)));
    let p = std::sync::Arc::new(Prepared { left_empty: lefts.iter().map(Vec::is_empty).collect(), progress, easy, hard });
    ui.data_mut(|d| d.insert_temp(id, p.clone()));
    p
}

enum CellClick {
    None,
    Open,
    Track,
}

/// A set's cell: its name, what dungeons, the bonus; filled from the left as far as the character got, the count at
/// the right; the route mark top right tracks it on the quest route.
fn cell(
    ui: &Ui,
    p: &Palette,
    r: Rect,
    set: &Set,
    progress: (usize, usize, usize),
    tracked: bool,
    open: bool,
) -> CellClick {
    let painter = ui.painter();
    // of all its dungeons (one the game does not count is done once the app saw you clear it)
    let (done, counted, unknown) = progress;
    let all = counted + unknown;
    let share = if all == 0 { 0.0 } else { done as f32 / all as f32 };
    let complete = all > 0 && done == all;
    let colour = share_colour(p, share);
    let resp = ui.interact(r, ui.scope_id().with(("fame-cell", set.name)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    painter.rect_filled(r, 8.0, p.header);
    // the share done, filled from the left
    if share > 0.0 {
        let fr = Rect::from_min_size(r.min, vec2(r.width() * share, r.height()));
        painter.with_clip_rect(fr).rect_filled(r, 8.0, colour.gamma_multiply(0.28));
        painter.line_segment(
            [pos2(fr.right(), r.top() + 6.0), pos2(fr.right(), r.bottom() - 6.0)],
            Stroke::new(1.0, colour.gamma_multiply(if share < 1.0 { 0.7 } else { 0.0 })),
        );
    }
    // the frame: complete in gold, tracked dashed, open brighter
    if complete {
        painter.rect_stroke(r, 8.0, Stroke::new(2.5, crate::quests::CLAIMABLE), StrokeKind::Inside);
    } else if tracked {
        crate::quests::dashed_frame(painter, r.shrink(1.0), 8.0, Stroke::new(2.0, crate::quests::LANES[0]));
    } else {
        painter.rect_stroke(
            r,
            8.0,
            Stroke::new(if open || resp.hovered() { 1.5 } else { 1.0 }, if open { p.ink_soft } else { p.line }),
            StrokeKind::Inside,
        );
    }
    if open {
        // a small notch under it: its dungeons are below
        let c = pos2(r.center().x, r.bottom() + 1.0);
        painter.add(egui::Shape::convex_polygon(
            vec![pos2(c.x - 7.0, c.y), pos2(c.x + 7.0, c.y), pos2(c.x, c.y + 7.0)],
            p.ink_soft,
            Stroke::NONE,
        ));
    }
    let x = r.left() + 14.0;
    jtext::draw(
        painter,
        pos2(x, r.top() + 10.0),
        Align2::LEFT_TOP,
        &widgets::fit(painter, set.name, &text(18.0), CELL_W - 110.0),
        &text(18.0),
        p.ink,
    );
    jtext::draw(
        painter,
        pos2(x, r.top() + 34.0),
        Align2::LEFT_TOP,
        &widgets::fit(painter, set.group, &text(13.0), CELL_W - 110.0),
        &text(13.0),
        fixed::MUTED,
    );
    jtext::draw(painter, pos2(x, r.bottom() - 10.0), Align2::LEFT_BOTTOM, set.bonus, &text(14.0), p.gold);
    // the count
    let count = format!("{done}/{all}");
    jtext::draw(
        painter,
        pos2(r.right() - 14.0, r.center().y + 2.0),
        Align2::RIGHT_CENTER,
        &count,
        &crate::theme::head(22.0),
        if complete { fixed::GREEN } else { colour },
    );
    let sub = if unknown > 0 { format!("{unknown} not counted") } else { format!("{}%", (share * 100.0).round() as i32) };
    jtext::draw(painter, pos2(r.right() - 14.0, r.bottom() - 10.0), Align2::RIGHT_BOTTOM, &sub, &text(13.0), fixed::MUTED);
    // the route mark: tracked on the quest route
    let tr = track_rect(r);
    let tresp = ui
        .interact(tr, ui.scope_id().with(("fame-track", set.name)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if tracked { "On the quest route: click to take it off" } else { "Track it on the quest route (Overview)" });
    route_mark(painter, tr.center(), tracked, tresp.hovered(), p);
    let mut tip = format!("{}: {}\n{done} of {all} done", set.name, set.group);
    if unknown > 0 {
        tip += &format!("\n{unknown} the game does not count for a character, and the app has not seen you clear (they may be done)");
    }
    tip += "\nClick: its dungeons";
    let body = Rect::from_min_max(r.min, pos2(tr.left() - 4.0, r.bottom()));
    widgets::tip(ui, body, ("fame-cell-tip", set.name), &tip);
    if tresp.clicked() {
        CellClick::Track
    } else if resp.clicked() {
        CellClick::Open
    } else {
        CellClick::None
    }
}

/// Where a cell's route mark stands.
fn track_rect(r: Rect) -> Rect {
    Rect::from_center_size(pos2(r.right() - 18.0, r.top() + 18.0), vec2(22.0, 22.0))
}

/// The quest route mark: a ring with a dot, filled in the route's first colour while tracked.
fn route_mark(painter: &egui::Painter, c: egui::Pos2, on: bool, hover: bool, p: &Palette) {
    let col = if on {
        crate::quests::LANES[0]
    } else if hover {
        p.ink
    } else {
        fixed::MUTED
    };
    painter.circle_stroke(c, 8.0, Stroke::new(1.5, col));
    if on {
        painter.circle_filled(c, 4.5, col);
    } else {
        painter.circle_filled(c, 2.0, col);
    }
}

/// A set's dungeon with its place in the set.
type Placed<'a> = (usize, &'a (&'static str, f64));

/// A set's dungeons: those still to do first, then (from a new row) those done.
fn bar_order<'a>(set: &'a Set, counts: Option<&std::collections::BTreeMap<String, i32>>) -> (Vec<Placed<'a>>, Vec<Placed<'a>>) {
    set.dungeons.iter().enumerate().partition(|(_, (d, _))| fame_bonus::completed(counts, d).is_none_or(|n| n == 0))
}

fn bar_per_row(w: f32) -> usize {
    (((w - 24.0 + TILE_GAP) / (TILE_W + TILE_GAP)).floor() as usize).max(1)
}

fn bar_height(set: &Set, w: f32, counts: Option<&std::collections::BTreeMap<String, i32>>) -> f32 {
    let per_row = bar_per_row(w);
    let (open, done) = bar_order(set, counts);
    let rows = open.len().div_ceil(per_row) + done.len().div_ceil(per_row);
    let split = if !open.is_empty() && !done.is_empty() { 12.0 } else { 0.0 };
    50.0 + rows as f32 * (TILE_H + 8.0) + split + 8.0
}

/// A set's dungeons, unfolding under its row: each its portal, its difficulty below, its name below that; framed in
/// gold once done. Those still to do on top, those done below. Whether its track button was clicked.
#[allow(clippy::too_many_arguments)]
fn bar(
    ui: &Ui,
    p: &Palette,
    icons: &mut Icons,
    data: &lg_gamedata::GameData,
    r: Rect,
    full: f32,
    set: &Set,
    counts: Option<&std::collections::BTreeMap<String, i32>>,
    tracked: bool,
) -> bool {
    let painter = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    painter.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), full)), 8.0, p.paper);
    painter.rect_stroke(Rect::from_min_size(r.min, vec2(r.width(), full)), 8.0, Stroke::new(1.0, p.line), StrokeKind::Inside);
    let (done, counted, unknown) = fame_bonus::progress(set, counts);
    let head = format!("{} · {} · {done} of {} done", set.name, set.group, counted + unknown);
    jtext::draw(&painter, pos2(r.left() + 14.0, r.top() + 24.0), Align2::LEFT_CENTER, &head, &text(15.0), p.ink_soft);
    let label = if tracked { "Take off the quest route" } else { "Track on the quest route" };
    let bw = jtext::width(&painter, &label.to_uppercase(), &widgets::small()) + 32.0;
    let br = Rect::from_min_size(pos2(r.right() - 12.0 - bw, r.top() + 10.0), vec2(bw, 28.0));
    let ready = r.height() >= full - 1.0;
    let clicked = ready && crate::inventory::button(ui, p, br, label, false, &format!("fame-bar-track-{}", set.name));
    let per_row = bar_per_row(r.width());
    let (open, finished) = bar_order(set, counts);
    let mut y = r.top() + 50.0;
    for (gi, group) in [open, finished].iter().enumerate() {
        if group.is_empty() {
            continue;
        }
        if gi == 1 && y > r.top() + 50.0 {
            y += 12.0;
        }
        let n_row = group.len().min(per_row);
        let row_w = n_row as f32 * TILE_W + (n_row - 1) as f32 * TILE_GAP;
        let left = r.left() + ((r.width() - row_w) / 2.0).max(12.0);
        for (j, (k, (name, diff))) in group.iter().enumerate() {
            let tr = Rect::from_min_size(
                pos2(left + (j % per_row) as f32 * (TILE_W + TILE_GAP), y + (j / per_row) as f32 * (TILE_H + 8.0)),
                vec2(TILE_W, TILE_H),
            );
            let n = fame_bonus::completed(counts, name);
            let solved = n.is_some_and(|n| n > 0);
            // done: greyed out
            let grey = |c: Color32| if solved { c.gamma_multiply(0.4) } else { c };
            // the portal, the difficulty below it, the name below that
            let ic = pos2(tr.center().x, tr.top() + 6.0 + PORTAL / 2.0);
            if let Some(id) = portal_id(data, name) {
                let tint = if solved { Color32::from_gray(80) } else { Color32::WHITE };
                icons.draw_portal(ui.ctx(), &painter, data, id, Rect::from_center_size(ic, vec2(PORTAL, PORTAL)), tint);
            }
            let dr = Rect::from_center_size(pos2(tr.center().x, tr.top() + 6.0 + PORTAL + 12.0), vec2(30.0, 14.0));
            painter.rect_stroke(dr, 3.0, Stroke::new(1.0, grey(p.gold.gamma_multiply(0.9))), StrokeKind::Inside);
            let dt = if (diff - diff.round()).abs() < 1e-9 { format!("{}", diff.round() as i64) } else { format!("{diff}") };
            jtext::draw(&painter, dr.center(), Align2::CENTER_CENTER, &dt, &text(11.0), grey(p.gold));
            let f = text(14.0);
            let mut ny = dr.bottom() + 5.0;
            for line in name_lines(&painter, name, &f, TILE_W - 8.0) {
                jtext::draw(
                    &painter,
                    pos2(tr.center().x, ny),
                    Align2::CENTER_TOP,
                    &line,
                    &f,
                    if solved { fixed::MUTED.gamma_multiply(0.7) } else { p.ink },
                );
                ny += 15.0;
            }
            if ready {
                let tip = match n {
                    None => format!(
                        "{name} (difficulty {dt}): the game does not count it for a character, and the app has not seen you clear it"
                    ),
                    Some(0) => format!("{name} (difficulty {dt}): not done on this character yet"),
                    Some(n) => format!("{name} (difficulty {dt}): done {n} time{}", if n == 1 { "" } else { "s" }),
                };
                widgets::tip(ui, tr, ("fame-dungeon", set.name, *k), &tip);
            }
        }
        y += group.len().div_ceil(per_row) as f32 * (TILE_H + 8.0);
    }
    clicked
}

/// A name in up to two lines that fit the width (the second cut short if it must).
fn name_lines(painter: &egui::Painter, name: &str, f: &egui::FontId, w: f32) -> Vec<String> {
    if jtext::width(painter, name, f) <= w {
        return vec![name.to_string()];
    }
    let words: Vec<&str> = name.split(' ').collect();
    let mut first = String::new();
    let mut i = 0;
    while i < words.len() {
        let next = if first.is_empty() { words[i].to_string() } else { format!("{first} {}", words[i]) };
        if !first.is_empty() && jtext::width(painter, &next, f) > w {
            break;
        }
        first = next;
        i += 1;
    }
    let rest = words[i..].join(" ");
    if rest.is_empty() {
        vec![widgets::fit(painter, &first, f, w)]
    } else {
        vec![widgets::fit(painter, &first, f, w), widgets::fit(painter, &rest, f, w)]
    }
}

/// A dungeon's portal by its name as the sets write it ("Oryx's Castle", "Santa's Workshop").
pub fn portal_id(data: &lg_gamedata::GameData, name: &str) -> Option<i32> {
    if let Some(id) = data.dungeons.portal_by_name.get(name) {
        return Some(*id);
    }
    let p = fame_bonus::plain(name);
    data.dungeons.portal_by_name.iter().find(|(n, _)| fame_bonus::plain(n) == p).map(|(_, id)| *id)
}
