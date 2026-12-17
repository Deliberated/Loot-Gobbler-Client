//! Profile > Playbag (beta): what the app understands of the player (see `lg_app::playbag`). Headline tiles (average
//! difficulty, potential, where they die, their best dungeon), over all the data (most visited dungeon, loot,
//! rarity), radar charts of the classes and dungeons played most, the hardest dungeons not completed yet, and each
//! dungeon's last 50 runs, the hardest first and the least damage taken first.

use crate::profile::{clock, duration, num};
use crate::theme::{Palette, fixed};
use crate::widgets::{self, heading, muted, row, soft, text};
use egui::{Align2, Sense, Ui, pos2, vec2};
use lg_app::App;
use lg_app::playbag::LAST_RUNS;

/// The classes on the radar (at least 3 to draw it).
const CLASSES: usize = 8;
const DUNGEONS: usize = 10;
const HARDEST: usize = 6;
const RADAR_H: f32 = 340.0;
const TREEMAP_H: f32 = 300.0;
/// The dungeons played as bubbles.
const BUBBLES_H: f32 = 620.0;
/// The guild's dungeons per day: how many days, and the chart's height.
const DAILY_DAYS: usize = 30;
const DAILY_H: f32 = 320.0;
const GAP: f32 = 16.0;
/// Where the headline bar keeps which tile is open.
const BAR_ID: &str = "playbag-headline-bar";

/// A headline tile's icon, at the right of its value.
#[derive(Clone)]
enum TileIcon {
    None,
    /// A texture and its size boost.
    Picture(egui::TextureHandle, f32),
}

/// The icons' size in the headline tiles.
const TILE_ICON: f32 = 72.0;
/// The game's fame icon (the orange chevron) in lofiObj3.
pub(crate) const FAME_SPRITE: i32 = 224;
/// The headline tiles: how many.
const HEAD_TILES: usize = 4;

/// A headline tile: its heading at the top, its value (with its icon) and words centred in the room below, all the
/// tiles as tall as the tallest wants (its height from the frame before). `more`: words (and how open they are)
/// kept room for at the bottom; while they show, the value and words above glide up to make room. `k`: the tile's
/// place in the row.
fn head_tile(ui: &mut Ui, p: &Palette, k: usize, caption_text: &str, value: &str, sub: &str, icon: TileIcon, more: Option<(&str, f32)>) {
    let room = ui.max_rect().width();
    let top = ui.max_rect().top();
    let painter = ui.painter().clone();
    for line in widgets::wrap(&painter, caption_text, &widgets::head_px(30.0), room) {
        heading(ui, p, &widgets::fit(&painter, &line, &widgets::head_px(30.0), room));
    }
    // the icon at the right, beside the value and its words
    let room_all = room;
    let room = if matches!(icon, TileIcon::None) { room } else { room - TILE_ICON - 12.0 };
    let value_room = room;
    let mut px = 42.0;
    while px > 20.0 && crate::jtext::width(&painter, value, &widgets::head_px(px)) > value_room {
        px -= 2.0;
    }
    let font = widgets::head_px(px);
    let shown = widgets::fit(&painter, value, &font, value_room);
    let value_h = crate::jtext::height(&painter, &widgets::head_px(42.0));
    let lh = crate::jtext::height(&painter, &text(18.0));
    let sub_lines = widgets::wrap(&painter, sub, &text(18.0), room);
    let block = value_h + sub_lines.len() as f32 * lh;
    let block = block.max(TILE_ICON);
    let more_lines = more.map(|(t, _)| widgets::wrap(&painter, t, &text(18.0), room_all)).unwrap_or_default();
    let more_h = if more.is_some() { 6.0 + more_lines.len() as f32 * lh } else { 0.0 };
    let head_h = ui.cursor().min.y - top;
    // all the tiles as tall as the tallest wants
    let key = |i: usize| egui::Id::unique(BAR_ID).with(("tile-h", i));
    ui.ctx().data_mut(|d| d.insert_temp(key(k), head_h + block + more_h));
    let tall = (0..HEAD_TILES).filter_map(|i| ui.ctx().data(|d| d.get_temp::<f32>(key(i)))).fold(0.0f32, f32::max);
    let rest = (tall - head_h).max(block + more_h);
    let open = more.map_or(0.0, |m| m.1);
    let lift = ((rest - block - more_h * open) / 2.0).max(0.0);
    ui.add_space(lift);
    let block_top = ui.cursor().min.y;
    let text_h = value_h + sub_lines.len() as f32 * lh;
    ui.add_space((block - text_h) / 2.0);
    let (r, _) = ui.allocate_exact_size(vec2(room, value_h), Sense::hover());
    crate::jtext::draw(&painter, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, &shown, &font, p.ink);
    let at = pos2(r.left() + room_all - TILE_ICON / 2.0, block_top + block / 2.0);
    match icon {
        TileIcon::None => {}
        TileIcon::Picture(t, boost) => {
            let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(t.id(), egui::Rect::from_center_size(at, vec2(TILE_ICON, TILE_ICON) * boost), uv, egui::Color32::WHITE);
        }
    }
    for line in &sub_lines {
        soft(ui, p, &widgets::fit(&painter, line, &text(18.0), room));
    }
    ui.add_space((block - text_h) / 2.0);
    if let Some((_, open)) = more {
        // painted where they go, their room being the tile's own (kept by the height below)
        let mut y = ui.cursor().min.y + 6.0;
        for line in &more_lines {
            crate::jtext::draw(&painter, pos2(ui.cursor().min.x, y), Align2::LEFT_TOP, line, &text(18.0), p.ink_soft.gamma_multiply(open));
            y += lh;
        }
    }
    let used = ui.cursor().min.y - top;
    if used < head_h + rest {
        ui.add_space(head_h + rest - used);
    }
}

/// Soft text wrapped to the width the ui was given (not to what is already in it).
fn wrapped_soft(ui: &mut Ui, p: &Palette, t: &str) {
    let painter = ui.painter().clone();
    let room = ui.max_rect().width();
    for line in widgets::wrap(&painter, t, &text(18.0), room) {
        soft(ui, p, &widgets::fit(&painter, &line, &text(18.0), room));
    }
}

/// A dungeon for each hundred's average (the blocks', then the average now): the one with a difficulty closest to
/// it, and when the hundred before rounds to the same number, another one than that one's, so the hundreds' icons
/// change with them. Settled by the averages alone, so a hundred keeps its dungeon. `shown`: whether a dungeon can
/// be drawn (has a portal).
fn average_portals(
    bag: &lg_app::playbag::Playbag,
    diff: &std::collections::HashMap<String, f64>,
    shown: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut known: Vec<(&String, f64)> = diff.iter().filter(|(d, x)| **x > 0.0 && shown(d)).map(|(d, x)| (d, *x)).collect();
    known.sort_by(|a, b| a.0.cmp(b.0));
    let averages: Vec<f64> = bag.blocks.iter().map(|b| b.average).chain(bag.average()).collect();
    let mut out: Vec<String> = Vec::new();
    let mut before: Option<f64> = None;
    for a in averages {
        let mut near: Vec<&(&String, f64)> = known.iter().collect();
        near.sort_by(|x, y| (x.1 - a).abs().total_cmp(&(y.1 - a).abs()).then(x.0.cmp(y.0)));
        let same = before.is_some_and(|b| b.round() == a.round());
        let pick = near.iter().find(|x| !(same && out.last() == Some(x.0))).or(near.first()).map(|x| x.0.clone());
        if let Some(d) = pick {
            out.push(d);
        }
        before = Some(a);
    }
    out
}

/// The two charts' height; how many players the guild's chord chart names, and the sankey of yours.
const CHORD_H: f32 = 600.0;
const CHORD_MOST: usize = 6;
const SANKEY_MOST: usize = 10;

/// Who plays with whom in your runs (see `lg_app::playbag::together`; you and the SANKEY_MOST in the most runs, the
/// rest stacked), worked out again only when the runs or the guild change.
/// The setting keeping how "Who you play with" counts: every run once (0), or each by its dungeon's difficulty (1).
const WITH_KEY: &str = "playbagWithMode";
const WITH_MODES: [&str; 2] = ["Overall", "Hardest dungeons"];

/// Who you play with as counted in that mode (`hardest`: each run weighted by its dungeon's difficulty).
fn together(ui: &Ui, app: &App, hardest: bool) -> std::sync::Arc<lg_app::playbag::Together> {
    use std::hash::{Hash, Hasher};
    let dps = &app.dps_history;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (dps.runs.len(), dps.runs.last().map(|r| (r.start, r.hidden)), dps.runs.iter().filter(|r| r.hidden).count()).hash(&mut h);
    app.profile.guild.hash(&mut h);
    hardest.hash(&mut h);
    let mut names: Vec<&String> = app.server.mates.names.iter().collect();
    names.sort();
    names.hash(&mut h);
    let key = egui::Id::unique("playbag-together").with(h.finish());
    if let Some(t) = ui.ctx().data(|d| d.get_temp::<std::sync::Arc<lg_app::playbag::Together>>(key)) {
        return t;
    }
    let data = app.world.data();
    // a tenth of a difficulty point a unit, so halves count
    let weight = |d: &str| if hardest { data.difficulty.get(d).map_or(0, |x| (x.max(0.0) * 10.0).round() as u32) } else { 1 };
    let t =
        std::sync::Arc::new(lg_app::playbag::together_weighted(dps, &app.profile.guild, &app.server.mates.names, SANKEY_MOST + 1, &weight));
    ui.ctx().data_mut(|d| d.insert_temp(key, t.clone()));
    t
}

/// Each caravan member's balloon colour for the charts (by name, lower case); yours as you picked it last.
fn balloon_colours(app: &App) -> std::collections::HashMap<String, egui::Color32> {
    let me = app.profile.ign.trim().to_lowercase();
    // each Gobbler user's balloon middle (and member id, to keep the order fixed)
    let mut middles: std::collections::HashMap<String, (egui::Color32, i64)> = std::collections::HashMap::new();
    let mut my_id = 0;
    if let Some(Ok(caravan)) = &app.server.guild.caravan {
        for m in &caravan.members {
            let ign = m.ign.trim().to_lowercase();
            if ign == me {
                my_id = m.id;
            }
            let colour = if ign == me { app.profile.balloon.or(m.balloon) } else { m.balloon };
            middles.insert(ign, (crate::caravan::balloon_middle(m.id, colour), m.id));
        }
    }
    // yours from your profile even before the caravan is loaded
    if !me.is_empty() && app.profile.balloon.is_some() {
        middles.insert(me, (crate::caravan::balloon_middle(my_id, app.profile.balloon), my_id));
    }
    let players: Vec<(String, egui::Color32, i64)> = middles.into_iter().map(|(n, (c, id))| (n, c, id)).collect();
    crate::chord::vivid(&players)
}

fn plural(n: impl Into<i64>, one: &str, many: &str) -> String {
    let n = n.into();
    format!("{} {}", num(n), if n == 1 { one } else { many })
}

fn difficulty(d: f64) -> String {
    if d.fract() == 0.0 { format!("{d:.0}") } else { format!("{d:.1}") }
}

pub fn page(ui: &mut Ui, p: &Palette, app: &App, props: &lg_app::properties::Properties, icons: &mut crate::icons::Icons) {
    let bag = &app.playbag;
    let data = app.world.data();
    title(ui, p);
    ui.add_space(12.0);

    // --- headline: average, potential, deaths, best ---
    let (avg, avg_sub) = match bag.average() {
        Some(a) => (
            format!("{a:.1}"),
            match bag.recent.len() {
                1 => "over your last completed dungeon".to_string(),
                n => format!("over your last {n} completed dungeons"),
            },
        ),
        None => ("-".to_string(), "complete a dungeon to start".to_string()),
    };
    let (potential, potential_sub) = if bag.potential > 0 {
        (num(bag.potential), format!("fame, the most of one character ({})", bag.potential_class))
    } else {
        ("-".to_string(), "no character known yet".to_string())
    };
    let (death, death_sub) = match bag.death_dungeon() {
        Some((d, n)) => (d.to_string(), format!("{} there, more than anywhere", plural(n, "death", "deaths"))),
        None => ("-".to_string(), "no deaths seen".to_string()),
    };
    let verdict = skill_verdict(app, &windows(ui, app));
    let (best, best_sub) = match &verdict {
        Some(v) => (v.0.clone(), v.1.clone()),
        None => ("-".to_string(), "play 200 dungeons to compare two hundreds".to_string()),
    };
    // the tiles' icons: a dungeon as hard as your average, the fame icon, a gravestone; the best dungeon none yet
    let avg_icon = average_portals(bag, &data.difficulty, |d| crate::fame_bonuses::portal_id(data, d).is_some())
        .last()
        .and_then(|d| crate::fame_bonuses::portal_id(data, d))
        .and_then(|id| icons.portal(ui.ctx(), data, id, TILE_ICON))
        .map_or(TileIcon::None, |(t, k)| TileIcon::Picture(t, k));
    // the game's own fame icon
    let fame = icons.sprite(ui.ctx(), "lofiObj3", FAME_SPRITE, TILE_ICON as u32).map_or(TileIcon::None, |t| TileIcon::Picture(t, 1.0));
    // the game's arrows, as the verdict goes: up when the bigger change from the hundred before was a gain
    let arrow = match &verdict {
        None => TileIcon::None,
        Some(v) => {
            let up = v.2;
            // up in the fame contribution's green, down in the charts' red
            let c = if up { fixed::GREEN } else { crate::damage_graph::BAR };
            icons
                .sprite_in(ui.ctx(), "lofiInterface2", if up { 0 } else { 1 }, TILE_ICON as u32, [c.r(), c.g(), c.b()])
                .map_or(TileIcon::None, |t| TileIcon::Picture(t, 1.0))
        }
    };
    let grave = crate::battles::grave_icon(ui.ctx()).map_or(TileIcon::None, |t| TileIcon::Picture(t, 1.0));
    let (row_top, row_w) = (ui.cursor().min, ui.available_width());
    let tiles: Vec<widgets::Card<'_, ()>> = vec![
        Box::new(|ui: &mut Ui, _: &mut ()| head_tile(ui, p, 0, "Average dungeon difficulty", &avg, &avg_sub, avg_icon.clone(), None)),
        Box::new(|ui: &mut Ui, _: &mut ()| head_tile(ui, p, 1, "Dungeon Performance", &best, &best_sub, arrow.clone(), None)),
        Box::new(|ui: &mut Ui, _: &mut ()| head_tile(ui, p, 2, "Fame historian", &potential, &potential_sub, fame.clone(), None)),
        Box::new(|ui: &mut Ui, _: &mut ()| head_tile(ui, p, 3, "Most common death dungeon", &death, &death_sub, grave.clone(), None)),
    ];
    row(ui, p, 12.0, &mut (), tiles);
    // the average's tile opens its history below the row
    headline_bar(ui, p, app, props, icons, row_top, row_w, HEAD_TILES);
    ui.add_space(20.0);

    // --- every dungeon and drop: the playbag is the whole player, never the account bar's scope or season ---
    let filter = lg_app::collection::LootFilter { seasonal: None, from: 0, to: 0 };
    heading(ui, p, "Your player from the viewpoint of...");
    ui.add_space(8.0);
    let loot = lg_app::playbag::loot(&app.collection, &filter);
    // the pill and what the viewpoint picked shows, in one card: the pill its top. Another picked: what was shown fades
    // out, then the new one in, the card growing or shrinking to it meanwhile
    let vid = egui::Id::unique("playbag-viewpoint-shown");
    let target = viewpoint(props);
    let mut shown: usize = ui.data(|d| d.get_temp(vid)).unwrap_or(target);
    let fade = ui.ctx().animate_value_with_time(vid.with("fade"), if shown == target { 1.0 } else { 0.0 }, 0.15);
    if shown != target && fade <= 0.0 {
        shown = target;
    }
    ui.data_mut(|d| d.insert_temp(vid, shown));
    let view = VIEWPOINTS[shown];
    let bubbles: Vec<crate::bubbles::Bubble> = if view == "Most played" {
        lg_app::playbag::visit_counts(&app.dungeon_visits, &app.characters, &filter)
            .into_iter()
            .map(|(d, n)| crate::bubbles::Bubble { portal: crate::fame_bonuses::portal_id(data, &d), name: d, value: n as f64 })
            .collect()
    } else {
        Vec::new()
    };
    let cards: Vec<widgets::Card<'_, crate::icons::Icons>> = vec![Box::new(|card: &mut Ui, icons: &mut crate::icons::Icons| {
        viewpoints(card, p, props);
        let ui = &mut *card;
        // the content: faded as it goes, cut to the card's height while that follows the content's (last frame's)
        let top = ui.cursor().min;
        let w = ui.available_width();
        let hid = vid.with("height");
        let last: Option<f32> = ui.data(|d| d.get_temp(hid));
        let held = last.map(|t| ui.ctx().animate_value_with_time(hid.with("anim"), t, 0.25));
        let mut c = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(egui::Rect::from_min_size(top, vec2(w, f32::INFINITY)))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        c.spacing_mut().item_spacing = vec2(0.0, 0.0);
        c.multiply_opacity(fade);
        if let Some(h) = held {
            let cut = egui::Rect::from_min_max(top - vec2(16.0, 10.0), pos2(top.x + w + 16.0, top.y + h));
            c.set_clip_rect(c.clip_rect().intersect(cut));
        }
        let ui = &mut c;
        match view {
            // most played: every dungeon played, as a bubble as big as how often
            "Most played" => {
                ui.add_space(18.0);
                heading(ui, p, "Dungeons played");
                ui.add_space(4.0);
                soft(ui, p, "Each dungeon as big as how often you played it.");
                ui.add_space(10.0);
                if bubbles.is_empty() {
                    muted(ui, "Run some dungeons to see them here.");
                } else {
                    crate::bubbles::bubbles(ui, p, icons, data, "dungeons-played", &bubbles, BUBBLES_H, &|n| {
                        plural(n as i64, "run", "runs")
                    });
                }
            }
            // levelling and 8/8: a character's fame as a road, with level 20 and its stat pots on it
            "Levelling and 8/8" => {
                ui.add_space(18.0);
                heading(ui, p, "Levelling and 8/8");
                ui.add_space(4.0);
                soft(
                    ui,
                    p,
                    "How you levelled up to 20, then your way along your fame: which stat pots you drank, and the dungeons and players you got them from.",
                );
                ui.add_space(10.0);
                crate::levelling::section(ui, p, app, props, icons);
            }
            // farming loot: each character's loot road
            "Farming loot" => {
                ui.add_space(18.0);
                heading(ui, p, "Loot road");
                ui.add_space(4.0);
                soft(ui, p, "Showing you which dungeons you ran and which loot you got from them, that you still keep around.");
                ui.add_space(10.0);
                crate::loot_road::section(ui, p, app, props, icons);
            }
            // exaltations: each class's road, a stretch for each of its characters
            "Exaltations" => {
                ui.add_space(18.0);
                heading(ui, p, "Exaltations");
                ui.add_space(4.0);
                soft(
                    ui,
                    p,
                    "Each character of a class has to get to level 20 and 8/8 first; then which exaltations the class got while you played it.",
                );
                ui.add_space(10.0);
                crate::exalt_road::section(ui, p, app, props, icons);
            }
            _ => {
                ui.add_space(18.0);
                muted(ui, "Under construction, content coming soon");
            }
        }
        let content_h = c.min_rect().height();
        let outer = c.ctx().clone();
        let h = held.unwrap_or_else(|| outer.animate_value_with_time(hid.with("anim"), content_h, 0.25));
        outer.data_mut(|d| d.insert_temp(hid, content_h));
        if (h - content_h).abs() > 0.5 || fade < 1.0 {
            outer.request_repaint();
        }
        card.allocate_exact_size(vec2(w, h), Sense::hover());
    })];
    row(ui, p, GAP, icons, cards);
    ui.add_space(20.0);
    // the loot by kind, each item as big as how often it dropped
    // each kind in one of the app's colours: weapons red, abilities blue, armor green, rings purple, the rest gold
    let kind_colour = [fixed::RED, fixed::BLUE, fixed::GREEN, fixed::PURPLE, p.gold];
    let mut groups: Vec<crate::treemap::Group> = lg_gamedata::items::CATEGORIES
        .iter()
        .zip(kind_colour)
        // the last kind (consumables worn in the ability slot...) as Equippables
        .map(|(n, colour)| {
            let name = if *n == "Other" { "Equippables".to_string() } else { n.to_string() };
            crate::treemap::Group { name, parts: Vec::new(), colour }
        })
        .collect();
    // what of the last kind can't be worn (forge materials and the like) on its own, after the Equippables
    groups.push(crate::treemap::Group { name: "Materials".to_string(), parts: Vec::new(), colour: fixed::MUTED });
    for (id, n) in &loot.items {
        let it = data.items.item(*id);
        let k = it.map_or(5, |i| match lg_gamedata::items::category(i.slot_type).clamp(0, 4) as usize {
            4 if !i.labels.contains("EQUIPMENT") => 5,
            k => k,
        });
        groups[k].parts.push(crate::treemap::Part {
            name: it.map_or(format!("Item {id}"), |i| i.name.clone()),
            value: *n as f64,
            icon: icons.object(ui.ctx(), data, *id, 32),
            // weapons, abilities and armor by their type (rings and the rest as they are)
            cluster: it.filter(|_| k < 3).map_or(String::new(), |i| i.slot_name().to_string()),
        });
    }
    let cards: Vec<widgets::Card<'_, ()>> = vec![Box::new(|ui: &mut Ui, _: &mut ()| {
        heading(ui, p, "Loot by kind");
        ui.add_space(4.0);
        soft(ui, p, "Each item as big as how often it dropped.");
        ui.add_space(10.0);
        if loot.items.is_empty() {
            muted(ui, "No drops here yet.");
            return;
        }
        crate::treemap::treemap(ui, p, "loot", &groups, TREEMAP_H, &|n| plural(n as i64, "drop", "drops"));
    })];
    row(ui, p, GAP, &mut (), cards);
    ui.add_space(20.0);

    // --- radars and the hardest not completed ---
    // each axis wears the class's picture or the dungeon's portal
    let classes: Vec<crate::radar::Axis> = bag
        .top_classes(CLASSES)
        .into_iter()
        .map(|(c, ms)| crate::radar::Axis {
            name: c.to_string(),
            value: ms as f64,
            icon: data.classes.iter().find(|k| k.name == c).and_then(|k| icons.skin(ui.ctx(), data, k.id, 0, 0, 40)).map(|t| (t, 1.0)),
        })
        .collect();
    let dungeons: Vec<crate::radar::Axis> = bag
        .top_dungeons(DUNGEONS)
        .into_iter()
        .map(|(d, n)| crate::radar::Axis {
            name: d.to_string(),
            value: f64::from(n),
            icon: crate::fame_bonuses::portal_id(data, d).and_then(|id| icons.portal(ui.ctx(), data, id, 36.0)),
        })
        .collect();

    let hardest = bag.hardest_not_completed(&data.difficulty, HARDEST);
    // their portals, beside their names
    let hardest_icons: Vec<Option<(egui::TextureHandle, f32)>> = hardest
        .iter()
        .map(|(d, _, _)| crate::fame_bonuses::portal_id(data, d).and_then(|id| icons.portal(ui.ctx(), data, id, HARDEST_ICON)))
        .collect();
    let cards: Vec<widgets::Card<'_, ()>> = vec![
        Box::new(|ui: &mut Ui, _: &mut ()| {
            heading(ui, p, "Most played characters");
            ui.add_space(6.0);
            if classes.len() < 3 {
                muted(ui, "Play at least 3 classes to see them here.");
            } else {
                crate::radar::radar(ui, p, "classes", &classes, RADAR_H, &|ms| format!("{} played", duration(ms as i64)));
            }
        }),
        Box::new(|ui: &mut Ui, _: &mut ()| {
            heading(ui, p, "Most played dungeons");
            ui.add_space(6.0);
            if dungeons.len() < 3 {
                muted(ui, "Run at least 3 different dungeons to see them here.");
            } else {
                crate::radar::radar(ui, p, "dungeons", &dungeons, RADAR_H, &|n| plural(n as i64, "run", "runs"));
            }
        }),
    ];
    row(ui, p, GAP, &mut (), cards);
    ui.add_space(20.0);
    let cards: Vec<widgets::Card<'_, ()>> = vec![Box::new(|ui: &mut Ui, _: &mut ()| {
        heading(ui, p, "Hardest not completed yet");
        ui.add_space(6.0);
        if hardest.is_empty() {
            muted(ui, "You completed every dungeon you entered.");
            return;
        }
        hardest_grid(ui, p, &hardest, &hardest_icons);
    })];
    row(ui, p, GAP, &mut (), cards);
    ui.add_space(20.0);

    // --- the guild: who you play with, who plays with whom, everyone's dungeons per day ---
    heading(ui, p, "Playbag Guild");
    ui.add_space(12.0);
    // --- with whom you play (your runs, every guildmate seen) beside who plays with whom in the whole guild ---
    let online = app.server.user.is_some() && app.server.state == lg_app::server::State::Online;
    let palette = crate::chord::colours(p);
    let look = |icons: &mut crate::icons::Icons, m: &lg_app::playbag::Mate| {
        icons.skin(ui.ctx(), data, if m.skin > 0 { m.skin } else { m.class_type }, m.tex1, m.tex2, 40)
    };
    // yours: the guildmates in the most runs with you, the rest stacked; the colours after yours
    let hardest = props.get(WITH_KEY).is_some_and(|v| v.trim() == "1");
    let mine = together(ui, app, hardest);
    let me = mine.mates.iter().position(|m| m.me);
    let mut flows: Vec<(crate::chord::Node, u32, String)> = Vec::new();
    let mut you = crate::chord::Node { name: "You".into(), icon: None, colour: palette[0] };
    if let Some(me) = me {
        you.icon = look(icons, &mine.mates[me]);
        you.colour = crate::chord::colour_of(&mine.mates[me].name);
        for (j, m) in mine.mates.iter().enumerate() {
            let runs = mine.pairs[me][j];
            if j == me || runs == 0 {
                continue;
            }
            let stacked = mine.others > 0 && j + 1 == mine.mates.len();
            // the stacked rest without a name: it is no one to focus on
            let (node, name) = if stacked {
                (crate::chord::Node { name: format!("{} others", mine.others), icon: None, colour: p.ink_muted }, String::new())
            } else {
                (
                    crate::chord::Node { name: m.name.clone(), icon: look(icons, m), colour: crate::chord::colour_of(&m.name) },
                    m.name.clone(),
                )
            };
            flows.push((node, runs, name));
        }
        // the most runs first, the stacked rest last
        let rest = flows.iter().position(|f| f.2.is_empty()).map(|i| flows.remove(i));
        flows.sort_by_key(|f| std::cmp::Reverse(f.1));
        flows.extend(rest);
    }
    let mut flow_nodes = Vec::new();
    let mut flow_runs = Vec::new();
    let mut flow_names = Vec::new();
    for (n, r, name) in flows {
        flow_nodes.push(n);
        flow_runs.push(r);
        flow_names.push(name);
    }
    // the whole guild's, from the server
    let mut status: Option<String> = None;
    let guild: lg_app::playbag::Together = if online {
        crate::window::ask_later(ui.ctx(), crate::window::Ask::Server(crate::window::ServerAsk::TogetherLoad(CHORD_MOST)));
        match &app.server.guild_together {
            Some(Ok(t)) => t.clone(),
            Some(Err(e)) => {
                status = Some(e.clone());
                Default::default()
            }
            None => {
                status = Some("Asking the server for your guild's runs...".into());
                Default::default()
            }
        }
    } else {
        status = Some("Log in on the Server tab to see your whole guild.".into());
        Default::default()
    };
    // every Gobbler user's dungeons per day, from the server, counted in your time zone
    let daily: Option<Result<lg_app::playbag::Daily, String>> = if online {
        let now_s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        let tz = app.zone.offset(now_s) / 60;
        crate::window::ask_later(ui.ctx(), crate::window::Ask::Server(crate::window::ServerAsk::DailyLoad(DAILY_DAYS, tz)));
        app.server.guild_daily.clone()
    } else {
        None
    };
    let daily_names: Vec<String> = match &daily {
        Some(Ok(d)) => d.members.iter().map(|m| m.0.clone()).collect(),
        _ => Vec::new(),
    };
    let stacked = |i: usize| guild.others > 0 && i + 1 == guild.mates.len();
    // one colour per player over both charts: their own balloon's where known; the rest, by name, one of the balloon
    // colours, no two alike and none like a balloon shown
    let my_name = me.map(|m| mine.mates[m].name.clone());
    let mut everyone: Vec<String> = my_name
        .iter()
        .cloned()
        .chain(flow_names.iter().filter(|n| !n.is_empty()).cloned())
        .chain(guild.mates.iter().enumerate().filter(|(i, _)| !stacked(*i)).map(|(_, m)| m.name.clone()))
        .chain(daily_names.iter().cloned())
        .map(|n| n.trim().to_lowercase())
        .collect();
    everyone.sort();
    everyone.dedup();
    let balloons = balloon_colours(app);
    let rest: Vec<&str> = everyone.iter().filter(|n| !balloons.contains_key(*n)).map(String::as_str).collect();
    let shown_balloons: Vec<egui::Color32> = everyone.iter().filter_map(|n| balloons.get(n).copied()).collect();
    let mut colour_by: std::collections::HashMap<String, egui::Color32> =
        rest.iter().map(|n| n.to_string()).zip(crate::chord::colours_avoiding(&rest, &shown_balloons)).collect();
    colour_by.extend(balloons.iter().map(|(k, v)| (k.clone(), *v)));
    let colour_for = |name: &str| colour_by.get(&name.trim().to_lowercase()).copied();
    if let Some(c) = my_name.as_deref().and_then(colour_for) {
        you.colour = c;
    }
    for (node, name) in flow_nodes.iter_mut().zip(&flow_names) {
        if let Some(c) = colour_for(name) {
            node.colour = c;
        }
    }
    let nodes: Vec<crate::chord::Node> = guild
        .mates
        .iter()
        .enumerate()
        .map(|(i, m)| {
            // the last: everyone past the most played with, stacked
            if guild.others > 0 && i + 1 == guild.mates.len() {
                return crate::chord::Node { name: format!("{} others", guild.others), icon: None, colour: p.ink_muted };
            }
            crate::chord::Node {
                name: if m.me { format!("{} (you)", m.name) } else { m.name.clone() },
                icon: look(icons, m),
                colour: colour_for(&m.name).unwrap_or_else(|| crate::chord::colour_of(&m.name)),
            }
        })
        .collect();
    let cards: Vec<widgets::Card<'_, ()>> = vec![
        Box::new(|ui: &mut Ui, _: &mut ()| {
            let head = ui.cursor().min;
            heading(ui, p, "Who you play with");
            // counted overall, or by the hardest dungeons (each run weighted by its dungeon's difficulty)
            let sw = widgets::segmented_width(ui.painter(), &WITH_MODES, true);
            if let Some(k) =
                widgets::segmented(ui, p, pos2(ui.max_rect().right() - sw, head.y), 30.0, &WITH_MODES, usize::from(hardest), true, &[])
            {
                crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(WITH_KEY.into(), k.to_string()));
            }
            ui.add_space(4.0);
            soft(
                ui,
                p,
                if hardest {
                    "Your guildmates in your runs, each run counting as its dungeon's difficulty."
                } else {
                    "Your guildmates in your runs, Gobbler or not."
                },
            );
            ui.add_space(10.0);
            if flow_nodes.is_empty() {
                muted(ui, "Run dungeons with your guildmates to see them here.");
                return;
            }
            let said = |n: u32| {
                if hardest {
                    format!("{} weighted runs", num((f64::from(n) / 10.0).round() as i64))
                } else {
                    plural(n as i64, "run", "runs")
                }
            };
            let clicked = crate::sankey::sankey(ui, p, "with-you", &you, &flow_nodes, &flow_runs, CHORD_H, &said);
            crate::guide::mark(ui, "playbag.with_you", ui.min_rect());
            // a player clicked (not the stacked rest): a focus on them, and Battles shows your dungeons with them
            if let Some(name) = clicked.map(|i| &flow_names[i]).filter(|n| !n.is_empty()) {
                focus_on_mate(ui, props, name, true);
            }
        }),
        Box::new(|ui: &mut Ui, _: &mut ()| {
            heading(ui, p, "Who plays with whom in your guild");
            ui.add_space(4.0);
            soft(ui, p, "Every member's runs put together, with or without you.");
            ui.add_space(10.0);
            if let Some(s) = &status {
                muted(ui, s);
                crate::guide::mark(ui, "playbag.together", ui.min_rect());
                return;
            }
            if nodes.len() < 2 {
                muted(ui, "No runs of guildmates together yet.");
                crate::guide::mark(ui, "playbag.together", ui.min_rect());
                return;
            }
            crate::chord::chord(ui, p, "together", &nodes, &guild.pairs, CHORD_H, &|n| plural(n as i64, "run", "runs"));
            crate::guide::mark(ui, "playbag.together", ui.min_rect());
        }),
    ];
    row(ui, p, GAP, &mut (), cards);
    ui.add_space(20.0);
    let series: Vec<crate::daily::Series> = match &daily {
        Some(Ok(d)) => d
            .members
            .iter()
            .map(|(n, c)| crate::daily::Series {
                colour: colour_for(n).unwrap_or_else(|| crate::chord::colour_of(n)),
                name: n.clone(),
                counts: c.clone(),
            })
            .collect(),
        _ => Vec::new(),
    };
    let cards: Vec<widgets::Card<'_, ()>> = vec![Box::new(|ui: &mut Ui, _: &mut ()| {
        heading(ui, p, "Dungeons per day");
        ui.add_space(4.0);
        soft(ui, p, &format!("How many dungeons each Gobbler user ran per day, the last {DAILY_DAYS} days."));
        ui.add_space(10.0);
        match &daily {
            None if !online => {
                let _ = muted(ui, "Log in on the Server tab to see your whole guild.");
            }
            None => {
                let _ = muted(ui, "Asking the server for your guild's dungeons...");
            }
            Some(Err(e)) => {
                let _ = muted(ui, e);
            }
            Some(Ok(_)) if series.iter().all(|s| s.counts.iter().all(|c| *c == 0)) => {
                let _ = muted(ui, "No dungeons in these days yet.");
            }
            Some(Ok(d)) => crate::daily::daily(ui, p, "guild-daily", &app.zone, d.first, d.days, &series, DAILY_H),
        }
    })];
    row(ui, p, GAP, &mut (), cards);
    ui.add_space(28.0);

    // --- each dungeon's last runs ---
    let rows = bag.by_difficulty(&data.difficulty);
    let cards: Vec<widgets::Card<'_, ()>> = vec![Box::new(|ui: &mut Ui, _: &mut ()| {
        heading(ui, p, &format!("Your dungeons, last {LAST_RUNS} runs each"));
        ui.add_space(4.0);
        soft(ui, p, "The hardest first; at the same difficulty, the less damage you take the higher.");
        ui.add_space(10.0);
        if rows.is_empty() {
            muted(ui, "Run some dungeons to see them here.");
            return;
        }
        dungeon_table(ui, p, &rows);
    })];
    row(ui, p, GAP, &mut (), cards);
}

/// The viewpoints the page can look at you from, one at a time.
const VIEWPOINTS: [&str; 4] = ["Most played", "Levelling and 8/8", "Farming loot", "Exaltations"];
/// The setting keeping which is on: its name (unset: the first).
const VIEWPOINTS_KEY: &str = "playbagViewpoint";
/// The one before: the number of the one on, in the list as it was then.
const OLD_VIEWPOINTS_KEY: &str = "playbagViews";
const OLD_VIEWPOINTS: [&str; 5] = ["Most played", "Levelling and 8/8", "Levelling and 8/8", "Farming loot", "Exaltations"];

/// Which viewpoint is on.
fn viewpoint(props: &lg_app::properties::Properties) -> usize {
    let name = props.get(VIEWPOINTS_KEY).map(str::to_string).or_else(|| {
        let old = props.get(OLD_VIEWPOINTS_KEY)?.split(',').next()?.trim().parse::<usize>().ok()?;
        OLD_VIEWPOINTS.get(old).map(|s| s.to_string())
    });
    name.and_then(|n| VIEWPOINTS.iter().position(|v| *v == n)).unwrap_or(0)
}

/// The viewpoints as one wide pill, a selector: one section on at a time, its gold gliding over to the one clicked
/// (as the section tabs' bar does).
fn viewpoints(ui: &mut Ui, p: &Palette, props: &lg_app::properties::Properties) {
    const H: f32 = 40.0;
    let on = viewpoint(props);
    // as the hundreds' bar: the gold part can be dragged (the viewpoint under its middle picked as it goes) and glides
    // to its place once let go; a click picks the one clicked
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), H), Sense::click_and_drag());
    let painter = ui.painter();
    let round = (H / 2.0) as u8;
    painter.rect_filled(r, round, p.header);
    let n = VIEWPOINTS.len();
    let w = r.width() / n as f32;
    let f = text(18.0);
    let cell = |i: usize| egui::Rect::from_min_size(pos2(r.left() + i as f32 * w, r.top()), vec2(w, H));
    let anim = ui.scope_id().with("viewpoint-thumb");
    let grab_id = ui.scope_id().with("viewpoint-grab");
    let shown_x = ui.ctx().animate_value_with_time(anim, on as f32 * w, 0.28);
    let mut x = shown_x;
    let mut chosen = None;
    if resp.drag_started()
        && let Some(q) = resp.interact_pointer_pos()
    {
        let rel = q.x - r.left();
        // held where it was grabbed, or by its middle when grabbed off it
        let grab = if rel >= shown_x && rel <= shown_x + w { rel - shown_x } else { w / 2.0 };
        ui.data_mut(|d| d.insert_temp(grab_id, grab));
    }
    if resp.dragged()
        && let Some(q) = resp.interact_pointer_pos()
    {
        let grab: f32 = ui.data(|d| d.get_temp(grab_id)).unwrap_or(w / 2.0);
        x = (q.x - r.left() - grab).clamp(0.0, r.width() - w);
        ui.ctx().animate_value_with_time(anim, x, 0.0);
        let k = ((x / w).round() as usize).min(n - 1);
        if k != on {
            chosen = Some(k);
        }
    } else if resp.clicked()
        && let Some(q) = resp.interact_pointer_pos()
    {
        let k = (((q.x - r.left()) / w).floor().max(0.0) as usize).min(n - 1);
        if k != on {
            chosen = Some(k);
        }
    }
    let lit = egui::Rect::from_min_size(pos2(r.left() + x, r.top()), vec2(w, H)).shrink(3.0);
    let hover = resp.hover_pos().filter(|_| !resp.dragged());
    for i in 0..n {
        let c = cell(i);
        if i != on && hover.is_some_and(|q| c.contains(q)) {
            painter.rect_filled(c.shrink(3.0), round, p.gold.gamma_multiply(0.12));
        }
        if i > 0 && i != on && i != on + 1 {
            painter.line_segment([pos2(c.left(), r.top() + 8.0), pos2(c.left(), r.bottom() - 8.0)], egui::Stroke::new(1.0, p.line));
        }
    }
    painter.rect_filled(lit, round, if resp.dragged() { p.gold_hover } else { p.gold });
    for (i, name) in VIEWPOINTS.iter().enumerate() {
        let c = cell(i);
        // the words dark where the gold is under them
        let under = ((lit.right().min(c.right()) - lit.left().max(c.left())) / w).clamp(0.0, 1.0);
        let hovered = i != on && hover.is_some_and(|q| c.contains(q));
        let ink = crate::radar::mix(if hovered { p.gold_hover } else { p.ink_soft }, p.on_accent, under);
        crate::jtext::draw(painter, c.center(), Align2::CENTER_CENTER, &widgets::fit(painter, name, &f, w - 16.0), &f, ink);
    }
    painter.rect_stroke(r, round, egui::Stroke::new(1.5, p.gold.gamma_multiply(0.6)), egui::StrokeKind::Inside);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if let Some(i) = chosen {
        crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(VIEWPOINTS_KEY.into(), VIEWPOINTS[i].to_string()));
    }
}

/// A dead character's glowing halo over the head of its picture `pic` (drawn before the picture: behind the head);
/// `k` scales its glow's width.
pub(crate) fn halo(painter: &egui::Painter, pic: egui::Rect, k: f32) {
    let icon = pic.width();
    let at = pos2(pic.center().x, pic.top() - icon * 0.04);
    let radius = vec2(icon * 0.3, icon * 0.09);
    let halo = egui::Color32::from_rgb(0xFF, 0xF1, 0x9C);
    // `k`: the glow's widths against the fame chart's (1)
    // its glow all round the ring, inside as well as out
    painter.add(egui::Shape::ellipse_filled(at, radius, halo.gamma_multiply(0.12)));
    for (grow, width, alpha) in [(0.0, 11.0, 0.06), (0.0, 7.0, 0.12), (0.0, 4.5, 0.22), (-0.25, 3.0, 0.14), (-0.45, 2.5, 0.08)] {
        let rr = vec2(radius.x * (1.0 + grow), radius.y * (1.0 + grow));
        painter.add(egui::Shape::ellipse_stroke(at, rr, egui::Stroke::new(width * k, halo.gamma_multiply(alpha))));
    }
    painter.add(egui::Shape::ellipse_stroke(at, radius, egui::Stroke::new((2.0 * k).max(1.0), halo)));
}

/// The page's title: "Playbag (beta) - the Gobbler's understanding about you", the "you" in italics.
fn title(ui: &mut Ui, p: &Palette) {
    let font = widgets::head_px(38.0);
    let mut job = egui::text::LayoutJob::default();
    let part = |job: &mut egui::text::LayoutJob, t: &str, colour: egui::Color32, italics: bool| {
        job.append(t, 0.0, egui::TextFormat { font_id: font.clone(), color: colour, italics, ..Default::default() });
    };
    part(&mut job, "Playbag (beta)", p.gold, false);
    part(&mut job, " - the Gobbler's understanding about ", p.ink_soft, false);
    part(&mut job, "you", p.ink_soft, true);
    let galley = ui.painter().layout_job(job);
    let (r, _) = ui.allocate_exact_size(galley.size() + vec2(8.0, 0.0), Sense::hover());
    ui.painter().galley(r.min, galley, p.ink_soft);
}

/// The setting keeping which headline tile is open.
const TILE_KEY: &str = "playbagTile";

/// The headline tiles as the sets' cards: a click opens a bar under the row, joined to the tile clicked (the sets'
/// design: gold around both, the joint running down into the bar), opening and closing smoothly; another tile of the
/// row clicked keeps the bar open, its joint sliding over and its height easing to the new content; the same tile
/// again closes it. `row_top`, `w`: the row's top left and width; `n` tiles.
fn headline_bar(
    ui: &mut Ui,
    p: &Palette,
    app: &App,
    props: &lg_app::properties::Properties,
    icons: &mut crate::icons::Icons,
    row_top: egui::Pos2,
    w: f32,
    n: usize,
) {
    const TILE_GAP: f32 = 12.0;
    let row_bottom = ui.cursor().min.y;
    let cw = ((w - (n as f32 - 1.0) * TILE_GAP) / n as f32).floor();
    let card =
        |k: usize| egui::Rect::from_min_size(pos2(row_top.x + k as f32 * (cw + TILE_GAP), row_top.y), vec2(cw, row_bottom - row_top.y));
    let rid = egui::Id::unique(BAR_ID);
    // always one open: the one opened last (kept in the settings), at first the average's
    let saved = props.get(TILE_KEY).and_then(|v| v.trim().parse::<usize>().ok()).filter(|k| *k < n).unwrap_or(0);
    let mut sel: Option<usize> = ui.data(|d| d.get_temp(rid.with("sel"))).flatten().or(Some(saved));
    // the tours point at each tile
    const TILE_MARKS: [&str; 4] = ["playbag.tile.0", "playbag.tile.1", "playbag.tile.2", "playbag.tile.3"];
    for k in 0..n {
        let r = card(k);
        if let Some(name) = TILE_MARKS.get(k) {
            crate::guide::mark(ui, name, r);
        }
        let resp = ui
            .interact(r, rid.with(("tile", k)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(if sel == Some(k) { "Open below" } else { "Click to see more" });
        if resp.hovered() && sel != Some(k) {
            ui.painter().rect_stroke(r, 0.0, egui::Stroke::new(1.0, p.gold_hover), egui::StrokeKind::Inside);
        }
        if resp.clicked() && sel != Some(k) {
            sel = Some(k);
            crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(TILE_KEY.into(), k.to_string()));
        }
    }
    // the last one open stays drawn while the bar closes
    let last: Option<usize> = ui.data(|d| d.get_temp(rid.with("last"))).flatten();
    ui.data_mut(|d| {
        d.insert_temp(rid.with("sel"), sel);
        if sel.is_some() {
            d.insert_temp(rid.with("last"), sel);
        }
    });
    let t = ui.ctx().animate_bool_with_time(rid.with("open"), sel.is_some(), 0.22);
    let Some(k) = sel.or(last) else { return };
    if t <= 0.0 {
        return;
    }
    let glide = if t >= 1.0 { 0.22 } else { 0.0 };
    let t = t * t * (3.0 - 2.0 * t);
    let content_h: f32 = ui.data(|d| d.get_temp(rid.with(("h", k)))).unwrap_or(260.0);
    let full_h = ui.ctx().animate_value_with_time(rid.with("height"), content_h, glide);
    let painter = ui.painter().clone();
    let y = row_bottom + TILE_GAP;
    let br = egui::Rect::from_min_size(pos2(row_top.x, y), vec2(w, (full_h * t).round()));
    let real = card(k);
    // the joint's place within the row (not on the screen), so it moves with the page as that slides in
    let jx = row_top.x + ui.ctx().animate_value_with_time(rid.with("joint"), real.left() - row_top.x, glide);
    let joint = real.translate(vec2(jx - real.left(), 0.0));
    crate::inventory::bar_frame(&painter, p, real, joint, br, t, p.paper);
    // the content, clipped to the bar as it opens
    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(egui::Rect::from_min_size(br.min + vec2(18.0, 14.0), vec2(w - 36.0, f32::INFINITY)))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    inner.set_clip_rect(br.shrink(3.0).intersect(ui.clip_rect()));
    inner.spacing_mut().item_spacing = vec2(0.0, 0.0);
    match k {
        0 => average_history(&mut inner, p, app, props, icons),
        1 => performance_cell(&mut inner, p, app, icons),
        2 => potential_bars(&mut inner, p, app, props, icons),
        _ => death_cell(&mut inner, p, app, icons),
    }
    let h = inner.min_rect().height() + 28.0;
    if (h - content_h).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(rid.with(("h", k)), h));
        ui.ctx().request_repaint();
    }
    ui.allocate_exact_size(vec2(w, (TILE_GAP + full_h) * t), Sense::hover());
}

/// The average's bar: the average difficulty of each whole hundred of completed dungeons, a point each.
fn average_history(ui: &mut Ui, p: &Palette, app: &App, props: &lg_app::properties::Properties, icons: &mut crate::icons::Icons) {
    let bag = &app.playbag;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
    if bag.blocks.is_empty() {
        muted(ui, &format!("Your first point comes with your 100th completed dungeon ({} so far).", num(bag.recent.len() as i64)));
        if bag.forecast().is_none() {
            return;
        }
        ui.add_space(10.0);
    }
    let points: Vec<crate::line_chart::Point> = bag
        .blocks
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let day = app.zone.local_date_time(b.end).chars().take(10).collect::<String>();
            crate::line_chart::Point {
                label: ago(b.end, now),
                value: b.average,
                tip: format!(
                    "Dungeons {} to {}: average difficulty {:.2}\nthe hundredth on {day}",
                    num((i * lg_app::playbag::RECENT + 1) as i64),
                    num(((i + 1) * lg_app::playbag::RECENT) as i64),
                    b.average
                ),
                forecast: false,
            }
        })
        .collect();
    // the hundred under way, so far
    let mut points = points;
    let forecast = bag.forecast();
    if let Some((n, f)) = &forecast {
        let avg = f.average;
        let done = bag.blocks.len() * lg_app::playbag::RECENT;
        points.push(crate::line_chart::Point {
            label: "now".to_string(),
            value: avg,
            tip: format!(
                "Forecast: dungeons {} to {} so far ({n} of {}): average difficulty {avg:.2}",
                num((done + 1) as i64),
                num((done + n) as i64),
                lg_app::playbag::RECENT
            ),
            forecast: true,
        });
    }
    // each point's hover: the dungeons that pulled it up most (green, up) and down most (red, down) against the
    // average before it, by their portals
    let data = app.world.data();
    type Shown = Option<(String, u32, Option<(egui::TextureHandle, f32)>)>;
    let mut portal = |m: &Option<lg_app::playbag::Mover>| -> Shown {
        let m = m.as_ref()?;
        let icon = crate::fame_bonuses::portal_id(data, &m.dungeon).and_then(|id| icons.portal(ui.ctx(), data, id, MOVER_ICON));
        Some((m.dungeon.clone(), m.runs, icon))
    };
    let movers: Vec<(Shown, Shown)> =
        bag.blocks.iter().chain(forecast.iter().map(|(_, f)| f)).map(|b| (portal(&b.up), portal(&b.down))).collect();
    let detail = |ui: &mut Ui, i: usize| {
        let Some((up, down)) = movers.get(i) else { return };
        // both rows as wide, so the portals line up at the right
        let f = text(16.0);
        let count = |m: &Shown| m.as_ref().map_or(0.0, |m| crate::jtext::width(ui.painter(), &format!("{}x", m.1), &f));
        let col = count(up).max(count(down)).max(crate::jtext::width(ui.painter(), "-", &f));
        mover_row(ui, p, true, up, col);
        mover_row(ui, p, false, down, col);
    };
    // a point clicked: its period becomes a focus (added to the row), and Battles > Dungeons shows only its dungeons
    let chart_top = ui.cursor().min;
    let clicked = crate::line_chart::line_chart(ui, p, "playbag-history", &points, 220.0, &|v| format!("{v:.1}"), Some(&detail));
    // the tours point at the chart
    crate::guide::mark(ui, "playbag.history", egui::Rect::from_min_max(chart_top, pos2(ui.max_rect().right(), ui.cursor().min.y)));
    let block = clicked.and_then(|i| {
        bag.blocks.get(i).map(|b| (b.start, b.end)).or(forecast.as_ref().filter(|_| i == bag.blocks.len()).map(|(_, f)| (f.start, 0)))
    });
    if let Some((from, to)) = block {
        use crate::focus::{PERIODS_KEY, Period, period_value, periods, periods_value};
        use crate::window::{Ask, Step, after, ask_later};
        // as a person would, 0.45 s between the steps: (1) the new focus pops up in the row, not on yet; (2) Battles >
        // Dungeons opens; (3) the focus goes on. A focus already in the row skips (1), one already on also (3).
        let period = Period { from, to };
        let mut list = periods(props);
        let active = props.get(crate::focus::KEY) == Some(period_value(period).as_str());
        let new = !list.contains(&period);
        let focus_on = Step::Ask(Ask::Set(crate::focus::KEY.into(), period_value(period)));
        if new {
            list.push(period);
            ask_later(ui.ctx(), Ask::Set(PERIODS_KEY.into(), periods_value(&list)));
            // a place it held before (added once and taken out) is given up: it joins the row at the right end
            let order: Vec<i32> = props.get("focusOrder").unwrap_or("").split(',').filter_map(|s| s.trim().parse().ok()).collect();
            if order.contains(&period.id()) {
                let left: Vec<i32> = order.into_iter().filter(|o| *o != period.id()).collect();
                ask_later(ui.ctx(), Ask::Set("focusOrder".into(), crate::focus::chars_value(&left)));
            }
            after(ui.ctx(), 0.9, Step::Open("Battles".into()));
            after(ui.ctx(), 1.35, focus_on);
        } else if active {
            after(ui.ctx(), 0.0, Step::Open("Battles".into()));
        } else {
            after(ui.ctx(), 0.0, Step::Open("Battles".into()));
            after(ui.ctx(), 0.45, focus_on);
        }
    }
}

/// A player picked on the sankey becomes a focus, as a period does: as a person would, 0.45 s between the steps:
/// (1) their box pops up in the focus row, not on yet; (2) Battles opens; (3) the focus goes on, Battles showing only
/// your dungeons with them. A player already in the row skips (1), one already on also (3).
pub(crate) fn focus_on_mate(ui: &Ui, props: &lg_app::properties::Properties, name: &str, open_battles: bool) {
    use crate::focus::{MATES_KEY, mate_id, mate_value, mates, mates_value};
    use crate::window::{Ask, Step, after, ask_later};
    let mut list = mates(props);
    let active = props.get(crate::focus::KEY).is_some_and(|v| v.eq_ignore_ascii_case(&mate_value(name)));
    let new = !list.iter().any(|m| m.eq_ignore_ascii_case(name));
    let focus_on = Step::Ask(Ask::Set(crate::focus::KEY.into(), mate_value(name)));
    if new {
        list.push(name.to_string());
        ask_later(ui.ctx(), Ask::Set(MATES_KEY.into(), mates_value(&list)));
        // a place it held before is given up: it joins the row at the right end
        let order: Vec<i32> = props.get("focusOrder").unwrap_or("").split(',').filter_map(|s| s.trim().parse().ok()).collect();
        if order.contains(&mate_id(name)) {
            let left: Vec<i32> = order.into_iter().filter(|o| *o != mate_id(name)).collect();
            ask_later(ui.ctx(), Ask::Set("focusOrder".into(), crate::focus::chars_value(&left)));
        }
        if open_battles {
            after(ui.ctx(), 0.9, Step::Open("Battles".into()));
        }
        after(ui.ctx(), 1.35, focus_on);
    } else if active {
        if open_battles {
            after(ui.ctx(), 0.0, Step::Open("Battles".into()));
        }
    } else {
        if open_battles {
            after(ui.ctx(), 0.0, Step::Open("Battles".into()));
        }
        after(ui.ctx(), 0.45, focus_on);
    }
}

/// How big a dungeon's portal stands in a point's hover.
const MOVER_ICON: f32 = 28.0;

/// A row of a point's hover: a green triangle up (`up`) or a red one down, then how many runs the dungeon had there
/// ("4x", as the fame graph counts) and its portal; a dash when there is none.
/// `col`: the room for the count (the widest of the rows'), so the portals stand at the right, one above the other.
fn mover_row(ui: &mut Ui, p: &Palette, up: bool, mover: &Option<(String, u32, Option<(egui::TextureHandle, f32)>)>, col: f32) {
    let f = text(16.0);
    let count = mover.as_ref().map_or(String::new(), |m| format!("{}x", m.1));
    let (r, _) = ui.allocate_exact_size(vec2(18.0 + 6.0 + col + 4.0 + MOVER_ICON, MOVER_ICON), Sense::hover());
    let painter = ui.painter();
    let c = pos2(r.left() + 8.0, r.center().y);
    let (tip, base, colour) = if up { (-7.0, 5.0, fixed::GREEN) } else { (7.0, -5.0, fixed::RED) };
    painter.add(egui::Shape::convex_polygon(
        vec![pos2(c.x, c.y + tip), pos2(c.x + 7.0, c.y + base), pos2(c.x - 7.0, c.y + base)],
        colour,
        egui::Stroke::NONE,
    ));
    // the count right-aligned before the portal, a little low (the pixel font sits high in its line)
    let slot = egui::Rect::from_min_size(pos2(r.right() - MOVER_ICON, r.top()), vec2(MOVER_ICON, MOVER_ICON));
    let text_at = pos2(slot.left() - 4.0, c.y + 2.0);
    let Some((name, _, icon)) = mover else {
        crate::jtext::draw(painter, text_at, Align2::RIGHT_CENTER, "-", &f, p.ink_muted);
        return;
    };
    crate::jtext::draw(painter, text_at, Align2::RIGHT_CENTER, &count, &f, p.gold);
    match icon {
        Some((t, boost)) => {
            let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(t.id(), egui::Rect::from_center_size(slot.center(), slot.size() * *boost), uv, egui::Color32::WHITE);
        }
        None => {
            crate::jtext::draw(painter, slot.left_center(), Align2::LEFT_CENTER, &name.chars().take(3).collect::<String>(), &f, p.ink);
        }
    }
}

/// How long ago `at` was (ms), for the history's x axis: whole weeks rounded up ("2 weeks"), from the fifth week on
/// whole months rounded up ("2 months"); four weeks read as "1 month"; from a year on whole years ("2 years").
pub(crate) fn ago(at: i64, now: i64) -> String {
    const DAY: f64 = 86_400_000.0;
    let days = ((now - at).max(0) as f64 / DAY).max(0.0);
    let weeks = ((days / 7.0).ceil() as i64).max(1);
    match weeks {
        1 => "1 week".to_string(),
        2 | 3 => format!("{weeks} weeks"),
        4 => "1 month".to_string(),
        _ if days >= 365.0 => match (days / 365.25).floor() as i64 {
            1 => "1 year".to_string(),
            y => format!("{y} years"),
        },
        _ => format!("{} months", ((days / 30.44).ceil() as i64).max(2)),
    }
}

/// The potential's bar: the most fame each of your characters reached, the best first.
fn potential_bars(ui: &mut Ui, p: &Palette, app: &App, props: &lg_app::properties::Properties, icons: &mut crate::icons::Icons) {
    // two columns: your Hall of Fame, and the fame bonuses to get famous with
    const GAP: f32 = 32.0;
    let w = ui.available_width();
    let col = ((w - GAP) / 2.0).floor();
    let top = ui.cursor().min;
    let column = |ui: &mut Ui, x: f32| {
        let mut c = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(egui::Rect::from_min_size(pos2(x, top.y), vec2(col, f32::INFINITY)))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        c.spacing_mut().item_spacing = vec2(0.0, 0.0);
        c
    };
    let _ = props;
    let best = top_characters(app);
    let mut left = column(ui, top.x);
    hall_of_fame(&mut left, p, app, icons, &best);
    let mut right = column(ui, top.x + col + GAP);
    best_so_far(&mut right, p, app, icons, &best);
    let h = left.min_rect().height().max(right.min_rect().height());
    // a quiet line between the two
    ui.painter()
        .line_segment([pos2(top.x + col + GAP / 2.0, top.y), pos2(top.x + col + GAP / 2.0, top.y + h)], egui::Stroke::new(1.0, p.line));
    ui.allocate_exact_size(vec2(w, h), Sense::hover());
}

/// The potential's first column: the most fame each of your characters reached, the best first.
/// Your ten characters with the most fame (their most), in the order they last gained fame: (character, fame, when).
type Best<'a> = Vec<(&'a lg_app::characters::Char, i64, i64)>;

fn top_characters(app: &App) -> Best<'_> {
    let mut best: Vec<(&lg_app::characters::Char, i64, i64)> = app
        .characters
        .all()
        .map(|c| {
            let fame = c.samples.iter().map(|s| s.fame).fold(c.fame, i64::max);
            (c, fame, last_gain(c))
        })
        .filter(|r| r.1 > 0)
        .collect();
    best.sort_by_key(|r| std::cmp::Reverse(r.1));
    best.truncate(10);
    best.sort_by_key(|r| r.2);
    best
}

fn hall_of_fame(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, best: &Best<'_>) {
    heading(ui, p, "Your Hall of Fame");
    ui.add_space(4.0);
    wrapped_soft(ui, p, "Every life is an investment, every death is the outcome.");
    ui.add_space(10.0);
    if best.is_empty() {
        muted(ui, "No character known yet.");
        return;
    }
    fame_waterfall(ui, p, app, icons, best);
}

/// The potential's second column: the same characters' fame as bars, gold where one beat your best before it, grey
/// where not, an orange step line for your best so far, and an empty bar at its end for the next one to beat.
fn best_so_far(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, best: &Best<'_>) {
    heading(ui, p, "Beating your best");
    ui.add_space(4.0);
    wrapped_soft(ui, p, "Each character's fame, in the same order: did it beat your best so far?");
    ui.add_space(8.0);
    if best.is_empty() {
        muted(ui, "No character known yet.");
        return;
    }
    const H: f32 = 330.0;
    const AXIS_W: f32 = 54.0;
    const LABEL_H: f32 = 62.0;
    let new_best = egui::Color32::from_rgb(0xE8, 0xC2, 0x4A);
    let below = egui::Color32::from_rgb(0x8A, 0x84, 0x7A);
    let line = egui::Color32::from_rgb(0xF0, 0x7A, 0x2A);
    let painter = ui.painter().clone();
    let small = text(16.0);
    // the legend
    let w = ui.max_rect().width();
    let (lr, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
    let mut x = lr.left();
    for (colour, name, kind) in
        [(new_best, "New personal best", 0), (below, "Below your best then", 0), (line, "Best so far", 1), (p.gold, "Next to beat", 2)]
    {
        let c = pos2(x + 7.0, lr.center().y);
        match kind {
            0 => painter.rect_filled(egui::Rect::from_center_size(c, vec2(12.0, 12.0)), 2.0, colour),
            1 => painter.line_segment([c - vec2(7.0, 0.0), c + vec2(7.0, 0.0)], egui::Stroke::new(2.0, colour)),
            _ => painter.rect_stroke(
                egui::Rect::from_center_size(c, vec2(12.0, 12.0)),
                2.0,
                egui::Stroke::new(1.0, colour),
                egui::StrokeKind::Inside,
            ),
        };
        x += 20.0
            + crate::jtext::draw(&painter, pos2(x + 18.0, lr.center().y), Align2::LEFT_CENTER, name, &small, p.ink_soft).width()
            + 16.0;
    }
    ui.add_space(8.0);
    let (r, _) = ui.allocate_exact_size(vec2(w, H), Sense::hover());
    // room above for the character on the highest bar
    // room at the right for your best at the line's end
    let best_said = num(best.iter().map(|b| b.1).max().unwrap_or(0));
    let end_w = crate::jtext::width(&painter, &best_said, &small) + 14.0;
    let plot = egui::Rect::from_min_max(pos2(r.left() + AXIS_W, r.top() + 40.0), pos2(r.right() - end_w, r.bottom() - LABEL_H));
    let data = app.world.data();
    let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let top = best.iter().map(|b| b.1).max().unwrap_or(1).max(1) as f64;
    let step = [1_000.0, 2_000.0, 2_500.0, 5_000.0, 10_000.0, 20_000.0, 25_000.0, 50_000.0, 100_000.0, 250_000.0, 500_000.0]
        .into_iter()
        .find(|s| top / s <= 5.0)
        .unwrap_or(1_000_000.0);
    let max = (top / step).ceil() * step;
    let y = |f: f64| plot.bottom() - (f / max) as f32 * plot.height();
    let mut g = 0.0;
    while g <= max + 1e-9 {
        let gy = y(g);
        painter.line_segment(
            [pos2(plot.left(), gy), pos2(plot.right(), gy)],
            egui::Stroke::new(1.0, p.line.gamma_multiply(if g == 0.0 { 1.0 } else { 0.5 })),
        );
        crate::jtext::draw(&painter, pos2(plot.left() - 8.0, gy), Align2::RIGHT_CENTER, &num(g as i64), &small, p.ink_soft);
        g += step;
    }
    // the characters and a last slot for the next one
    let n = best.len() + 1;
    let col = plot.width() / n as f32;
    let bar_w = (col * 0.5).clamp(6.0, 34.0);
    let mut record = 0i64;
    let mut steps: Vec<(f32, f32, f32)> = Vec::new(); // (from x, to x, y) of the best-so-far line
    for (k, (c, fame, _)) in best.iter().enumerate() {
        let cx = plot.left() + (k as f32 + 0.5) * col;
        let beat = *fame > record;
        record = record.max(*fame);
        let bar = egui::Rect::from_min_max(pos2(cx - bar_w / 2.0, y(*fame as f64)), pos2(cx + bar_w / 2.0, plot.bottom()));
        let hover =
            ui.rect_contains_pointer(egui::Rect::from_min_max(pos2(cx - col / 2.0, plot.top()), pos2(cx + col / 2.0, plot.bottom())));
        let colour = if beat { new_best } else { below };
        painter.rect_filled(
            bar,
            egui::CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 },
            if hover { crate::radar::mix(colour, egui::Color32::WHITE, 0.2) } else { colour },
        );
        steps.push((cx - col / 2.0 + col * 0.15, cx + col / 2.0, y(record as f64)));
        // those who raised your best stand on their bars
        if beat {
            let size = (col * 0.8).clamp(16.0, 32.0);
            let skin = if c.skin > 0 { c.skin } else { c.class_type };
            if let Some(t) = icons.skin(ui.ctx(), data, skin, c.tex1, c.tex2, size as u32) {
                painter.image(
                    t.id(),
                    egui::Rect::from_center_size(pos2(cx, bar.top() - 4.0 - size / 2.0), vec2(size, size)),
                    uv,
                    egui::Color32::WHITE,
                );
            }
        }
        // its name, slanted under it
        let name = format!("{}. {}", k + 1, c.class_name);
        slanted_label(&painter, pos2(cx + 4.0, plot.bottom() + 6.0), &name, &small, p.ink_soft);
        if hover {
            let said = if beat { "a new personal best".to_string() } else { format!("{} below your best then", num(record - fame)) };
            widgets::quick_tip(ui, bar, ("best-bar", k), &format!("{}: {} fame, {said}", c.class_name, num(*fame)));
        }
    }
    // the next one: an empty bar up to the best to beat
    let cx = plot.left() + (n as f32 - 0.5) * col;
    // who is up next: your most played character lately (else the one played last), standing on an empty bar as high
    // as its fame now (none known: one up to your best)
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
    let up = app.characters.most_played(now).or_else(|| app.characters.last_played_char());
    let height = up.map_or(record, |c| c.fame.clamp(0, max as i64));
    let next =
        egui::Rect::from_min_max(pos2(cx - bar_w / 2.0, y(height as f64).min(plot.bottom() - 2.0)), pos2(cx + bar_w / 2.0, plot.bottom()));
    painter.rect_filled(next, 3.0, p.gold.gamma_multiply(0.08));
    painter.rect_stroke(next, 3.0, egui::Stroke::new(1.0, p.gold), egui::StrokeKind::Inside);
    match up {
        Some(c) => {
            let size = (col * 0.8).clamp(16.0, 32.0);
            let skin = if c.skin > 0 { c.skin } else { c.class_type };
            if let Some(t) = icons.skin(ui.ctx(), data, skin, c.tex1, c.tex2, size as u32) {
                painter.image(
                    t.id(),
                    egui::Rect::from_center_size(pos2(cx, next.top() - 4.0 - size / 2.0), vec2(size, size)),
                    uv,
                    egui::Color32::WHITE,
                );
            }
            slanted_label(&painter, pos2(cx + 4.0, plot.bottom() + 6.0), &format!("Current: {}", c.class_name), &small, p.ink_soft);
            if ui.rect_contains_pointer(next) {
                let said = if c.fame > record {
                    format!("{}: {} fame, already past your best of {}", c.class_name, num(c.fame), num(record))
                } else {
                    format!(
                        "{}: {} fame, {} more to beat your best of {}",
                        c.class_name,
                        num(c.fame),
                        num(record - c.fame + 1),
                        num(record)
                    )
                };
                widgets::quick_tip(ui, next, "best-next", &format!("Your current character (the most played lately). {said}"));
            }
        }
        None => {
            slanted_label(&painter, pos2(cx + 4.0, plot.bottom() + 6.0), "Next?", &small, p.ink_soft);
            if ui.rect_contains_pointer(next) {
                widgets::quick_tip(ui, next, "best-next", &format!("Your next character to beat {} fame", num(record)));
            }
        }
    }
    // the best so far, stepping up where it was beaten
    let stroke = egui::Stroke::new(2.0, line);
    let mut pts: Vec<egui::Pos2> = Vec::new();
    for (i, (a, b, ly)) in steps.iter().enumerate() {
        if i > 0 {
            pts.push(pos2(*a, steps[i - 1].2));
        }
        pts.push(pos2(*a, *ly));
        pts.push(pos2(*b, *ly));
    }
    if let Some(last) = steps.last() {
        pts.push(pos2(next.right() + 4.0, last.2));
        crate::jtext::draw(&painter, pos2(next.right() + 10.0, last.2), Align2::LEFT_CENTER, &best_said, &small, line);
    }
    painter.add(egui::Shape::line(pts, stroke));
}

/// Words slanted down-left from `at` (their end), as the chart's names under the bars.
fn slanted_label(painter: &egui::Painter, at: egui::Pos2, t: &str, font: &egui::FontId, colour: egui::Color32) {
    let galley = painter.layout_no_wrap(t.to_string(), font.clone(), colour);
    let angle = -0.5f32;
    let w = galley.size().x;
    // the end of the words at `at`: their start back along the slant
    let start = at - vec2(w * angle.cos(), w * angle.sin());
    let mut shape = egui::epaint::TextShape::new(start, galley, colour);
    shape.angle = angle;
    painter.add(shape);
}

/// When a character last gained fame: its last sample with more fame than the one before (its first sample when it
/// never grew), else when it was last played.
fn last_gain(c: &lg_app::characters::Char) -> i64 {
    let mut samples: Vec<&lg_app::characters::Sample> = c.samples.iter().collect();
    samples.sort_by_key(|s| s.t);
    let mut at = samples.first().map_or(c.last_played, |s| s.t);
    for w in samples.windows(2) {
        if w[1].fame > w[0].fame {
            at = w[1].t;
        }
    }
    at
}

/// The Hall of Fame as a waterfall: from the ground, each character a step by its fame, up (orange-brown) for the
/// dead (their fame banked) and down (gold) for the living (theirs still at stake); each bar wide enough for the
/// character in it.
fn fame_waterfall(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, best: &[(&lg_app::characters::Char, i64, i64)]) {
    const H: f32 = 350.0;
    const HEADROOM: f32 = 58.0;
    const AXIS_W: f32 = 54.0;
    const LABEL_H: f32 = 46.0;
    let up = egui::Color32::from_rgb(0xE8, 0xC2, 0x4A);
    let down = egui::Color32::from_rgb(0xB8, 0x62, 0x2E);
    let data = app.world.data();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
    let w = ui.max_rect().width();
    let (r, _) = ui.allocate_exact_size(vec2(w, H), Sense::hover());
    // room above for a character standing on the highest bar (and its halo)
    let plot = egui::Rect::from_min_max(pos2(r.left() + AXIS_W, r.top() + HEADROOM), pos2(r.right(), r.bottom() - LABEL_H));
    let painter = ui.painter().clone();
    let small = text(16.0);
    // the running total after each character, and a round scale around it and the ground
    let totals: Vec<i64> = best
        .iter()
        .scan(0i64, |t, (c, fame, _)| {
            *t += if c.alive { -fame } else { *fame };
            Some(*t)
        })
        .collect();
    let (hi, lo) = (totals.iter().copied().fold(0, i64::max) as f64, totals.iter().copied().fold(0, i64::min) as f64);
    let span = (hi - lo).max(1.0);
    let step = [1_000.0, 2_000.0, 2_500.0, 5_000.0, 10_000.0, 20_000.0, 25_000.0, 50_000.0, 100_000.0, 250_000.0, 500_000.0]
        .into_iter()
        .find(|s| span / s <= 5.0)
        .unwrap_or(1_000_000.0);
    let (min, max) = ((lo / step).floor() * step, (hi / step).ceil() * step);
    let max = if max - min < step { min + step } else { max };
    let y = |f: f64| plot.bottom() - ((f - min) / (max - min)) as f32 * plot.height();
    let mut g = min;
    while g <= max + 1e-9 {
        let gy = y(g);
        painter.line_segment(
            [pos2(plot.left(), gy), pos2(plot.right(), gy)],
            egui::Stroke::new(1.0, p.line.gamma_multiply(if g == 0.0 { 1.0 } else { 0.5 })),
        );
        crate::jtext::draw(&painter, pos2(plot.left() - 8.0, gy), Align2::RIGHT_CENTER, &num(g as i64), &small, p.ink_soft);
        g += step;
    }
    let n = best.len();
    let col = plot.width() / n as f32;
    let bar_w = (col * 0.78).floor();
    let icon = (bar_w - 8.0).clamp(16.0, 44.0);
    let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let mut before: Option<(i64, f32)> = None;
    for (k, (c, fame, at)) in best.iter().enumerate() {
        let cx = plot.left() + (k as f32 + 0.5) * col;
        let from = before.map_or(0, |b| b.0);
        let to = totals[k];
        let (a, b) = (y(from as f64), y(to as f64));
        let bar = egui::Rect::from_min_max(pos2(cx - bar_w / 2.0, a.min(b)), pos2(cx + bar_w / 2.0, a.max(b).max(a.min(b) + 2.0)));
        // the living gold, the dead orange-brown
        let colour = if c.alive { up } else { down };
        // the step from the bar before
        if let Some((_, right)) = before {
            painter.line_segment([pos2(right, a), pos2(bar.left(), a)], egui::Stroke::new(1.0, p.ink_soft.gamma_multiply(0.6)));
        }
        let hover =
            ui.rect_contains_pointer(egui::Rect::from_min_max(pos2(cx - col / 2.0, plot.top()), pos2(cx + col / 2.0, plot.bottom())));
        painter.rect_filled(
            bar,
            egui::CornerRadius::same(3),
            if hover { crate::radar::mix(colour, egui::Color32::WHITE, 0.2) } else { colour },
        );
        // the character in its bar (above it when the bar is too low for it)
        let skin = if c.skin > 0 { c.skin } else { c.class_type };
        if let Some(t) = icons.skin(ui.ctx(), data, skin, c.tex1, c.tex2, icon as u32) {
            let at_y = if bar.height() >= icon + 6.0 { bar.center().y } else { bar.top() - 4.0 - icon / 2.0 };
            let pic = egui::Rect::from_center_size(pos2(cx, at_y), vec2(icon, icon));
            // the dead with a glowing halo, behind their heads
            if !c.alive {
                halo(&painter, pic, 1.0);
            }
            painter.image(t.id(), pic, uv, egui::Color32::WHITE);
        }
        // its fame under it
        let said = format!("{}{}", if c.alive { "-" } else { "+" }, num(*fame));
        crate::jtext::draw(
            &painter,
            pos2(cx, bar.bottom() + 3.0),
            Align2::CENTER_TOP,
            &widgets::fit(&painter, &said, &small, col - 2.0),
            &small,
            p.ink,
        );
        crate::jtext::draw(
            &painter,
            pos2(cx, plot.bottom() + 26.0),
            Align2::CENTER_TOP,
            &widgets::fit(&painter, &ago(*at, now), &small, col - 2.0),
            &small,
            p.ink_soft,
        );
        if hover {
            let state = if c.alive { "alive" } else { "dead" };
            widgets::quick_tip(
                ui,
                bar,
                ("hof-bar", k),
                &format!("{} ({state}): {} fame, last gained {} ago; {} in all after it", c.class_name, num(*fame), ago(*at, now), num(to)),
            );
        }
        before = Some((to, bar.right()));
    }
}

/// How many completed dungeons back "something new" looks for the hardest you finished.
const TRIED_RUNS: usize = 200;
/// How much harder than that a dungeon must be to count as new.
const NEW_STEP: f64 = 1.5;

/// The potential's second column, "Get famous": the fame bonuses the character can take now (their dungeons left
/// all ones you completed before), what they bring together, and under a line the bonuses with a dungeon 1.5
/// harder than the hardest you tried in your last 200 dungeons.
pub(crate) fn get_famous(ui: &mut Ui, p: &Palette, app: &App, props: &lg_app::properties::Properties, icons: &mut crate::icons::Icons) {
    use lg_app::fame_bonus::SETS;
    // its title, bigger and in the middle
    let (tr, _) = ui.allocate_exact_size(vec2(ui.max_rect().width(), 46.0), Sense::hover());
    crate::jtext::draw(ui.painter(), tr.center(), Align2::CENTER_CENTER, "Get famous", &widgets::head_px(34.0), p.gold);
    ui.add_space(6.0);
    let Some(ch) = crate::fame_bonuses::character(app, props) else {
        muted(ui, "No character known yet.");
        return;
    };
    let data = app.world.data();
    // worked out once for what it depends on (counting the visits is too slow for every frame)
    let dv = &app.dungeon_visits;
    let sig = (
        ch.char_id,
        ch.fame,
        dv.visits.len(),
        dv.visits.last().map(|v| (v.start, v.victory, v.hidden)),
        dv.current.as_ref().map(|v| (v.start, v.victory)),
        dv.visits.iter().filter(|v| v.hidden).count(),
        app.playbag.dungeons.len(),
        app.playbag.recent.len(),
    );
    let id = egui::Id::unique("get-famous").with(sig);
    let f = match ui.ctx().data(|d| d.get_temp::<std::sync::Arc<Famous>>(id)) {
        Some(f) => f,
        None => {
            let f = std::sync::Arc::new(famous(app, ch, data));
            ui.ctx().data_mut(|d| d.insert_temp(id, f.clone()));
            f
        }
    };
    let now: Vec<(&lg_app::fame_bonus::Set, i64, f64)> = f.now.iter().map(|(i, g, pct)| (&SETS[*i], *g, *pct)).collect();
    let total: i64 = now.iter().map(|x| x.1).sum();
    let total_pct: f64 = now.iter().map(|x| x.2).sum();
    if now.is_empty() {
        muted(ui, "None to take with the dungeons you know yet.");
    } else {
        use lg_app::fame_bonus::{KEY, toggled, tracked};
        // what they bring together: what your character gets at the left, the bonuses summed big at the right
        let flat: i64 = now.iter().map(|x| crate::route::parse_bonus(x.0.bonus).1).sum();
        let track_value = props.get(KEY).unwrap_or("").to_string();
        let on_route = tracked(&track_value);
        let all_on = now.iter().all(|(s, ..)| on_route.iter().any(|t| t == s.name));
        let painter = ui.painter().clone();
        let w = ui.max_rect().width();
        let (f, big) = (text(18.0), widgets::head_px(34.0));
        let summed = format!("+{} fame + {}%", num(flat), difficulty(total_pct));
        let sw = crate::jtext::width(&painter, &summed, &big);
        let gives = widgets::fit(&painter, &format!("Give your {} {} fame", ch.class_name, num(total)), &f, (w - sw - 16.0).max(40.0));
        let (r, _) = ui.allocate_exact_size(vec2(w, crate::jtext::height(&painter, &big).max(30.0)), Sense::hover());
        crate::jtext::draw(&painter, pos2(r.left(), r.center().y), Align2::LEFT_CENTER, &gives, &f, p.ink);
        crate::jtext::draw(&painter, pos2(r.right(), r.center().y), Align2::RIGHT_CENTER, &summed, &big, p.ink);
        ui.add_space(10.0);
        // every one of them, none folded away
        for (s, g, _) in &now {
            bonus_row(ui, p, s, &format!("+{} fame", num(*g)), &[]);
        }
        // under them, in the middle: the button putting them all on the quest route (or, all on already, taking
        // them off again)
        ui.add_space(10.0);
        const LABEL: &str = "Activate Suggested";
        let (bw, bh) = (crate::jtext::width(&painter, LABEL, &widgets::small()) + 32.0, 32.0);
        let (row, _) = ui.allocate_exact_size(vec2(w, bh), Sense::hover());
        let br = egui::Rect::from_center_size(row.center(), vec2(bw, bh));
        if crate::guide::button(ui, p, br, LABEL, !all_on, true) {
            let mut v = track_value.clone();
            for (s, ..) in &now {
                let on = on_route.iter().any(|t| t == s.name);
                if all_on || !on {
                    v = toggled(&v, s.name);
                }
            }
            crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(KEY.into(), v));
        }
        ui.interact(br, egui::Id::unique("get-famous-activate-tip"), Sense::hover()).on_hover_text(if all_on {
            "These bonuses are on your quest route: click to take them off"
        } else {
            "Put these bonuses on your quest route"
        });
    }

    // --- something new ---
    ui.add_space(10.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.max_rect().width(), 1.0), Sense::hover());
    ui.painter().line_segment([r.left_center(), r.right_center()], egui::Stroke::new(1.0, p.line));
    ui.add_space(10.0);
    widgets::label(ui, "Wanna try something new?", &widgets::head_px(24.0), p.gold);
    ui.add_space(4.0);
    let hardest = f.hardest;
    if hardest <= 0.0 {
        muted(ui, "Run some dungeons first.");
        return;
    }
    let goal = hardest + NEW_STEP;
    wrapped_soft(
        ui,
        p,
        &format!(
            "Bonuses with dungeons you have never done, up to difficulty {}: {} above the hardest of your last {TRIED_RUNS} completed dungeons ({}).",
            difficulty(goal),
            difficulty(NEW_STEP),
            difficulty(hardest)
        ),
    );
    ui.add_space(8.0);
    if f.new.is_empty() {
        muted(ui, "No bonus with a dungeon new to you within reach.");
        return;
    }
    for (i, hard) in &f.new {
        let s = &SETS[*i];
        let portals: Vec<(String, Option<(egui::TextureHandle, f32)>)> = hard
            .iter()
            .take(4)
            .map(|d| (d.clone(), crate::fame_bonuses::portal_id(data, d).and_then(|id| icons.portal(ui.ctx(), data, id, 24.0))))
            .collect();
        bonus_row(ui, p, s, s.bonus, &portals);
    }
}

/// What "Get famous" shows, worked out: the bonuses to take now (their place in SETS, fame, percent), the hardest
/// dungeon of your last ones, and the bonuses with dungeons new to you (their place, the dungeons blocking them, the
/// hardest first).
struct Famous {
    now: Vec<(usize, i64, f64)>,
    hardest: f64,
    new: Vec<(usize, Vec<String>)>,
}

fn famous(app: &App, ch: &lg_app::characters::Char, data: &lg_gamedata::GameData) -> Famous {
    use lg_app::fame_bonus::{SETS, counts, left};
    let counts = counts(app, ch);
    let gain = |bonus: &str| {
        let (pct, flat) = crate::route::parse_bonus(bonus);
        ((ch.fame as f64 * pct / 100.0).round() as i64 + flat, pct)
    };
    // the ones to take now, the most fame first
    let mut now: Vec<(usize, i64, f64)> = SETS
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            let l = left(s, counts.as_ref());
            !l.is_empty() && l.iter().all(|d| app.playbag.completed(d))
        })
        .map(|(i, s)| {
            let (g, pct) = gain(s.bonus);
            (i, g, pct)
        })
        .collect();
    now.sort_by(|a, b| b.1.cmp(&a.1).then(SETS[a.0].name.cmp(SETS[b.0].name)));
    // only the runs you finished: a dungeon entered and left unfinished does not raise the bar
    let mut runs: Vec<&lg_app::dungeon_visits::Visit> = app
        .dungeon_visits
        .visits
        .iter()
        .filter(|v| !v.hidden && lg_app::dungeon_visits::completed(v, &app.dps_history, data) == Some(true))
        .collect();
    runs.sort_by_key(|v| std::cmp::Reverse(v.start));
    let hardest = runs.iter().take(TRIED_RUNS).filter_map(|v| data.difficulty.get(&v.dungeon).copied()).fold(0.0f64, f64::max);
    let goal = hardest + NEW_STEP;
    // (its place, how many new dungeons within reach, the dungeons blocking it: all it still wants that you never
    // completed, the hardest first)
    let mut new: Vec<(usize, usize, Vec<String>)> = SETS
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let reach = |d: &str| s.dungeons.iter().find(|x| x.0 == d).map_or(0.0, |x| data.difficulty.get(d).copied().unwrap_or(x.1));
            let mut blocking: Vec<String> = left(s, counts.as_ref()).into_iter().filter(|d| !app.playbag.completed(d)).collect();
            blocking.sort_by(|a, b| reach(b).total_cmp(&reach(a)).then(a.cmp(b)));
            // shown when one of them is new to you and within reach
            let near = blocking.iter().filter(|d| reach(d) > 0.0 && reach(d) <= goal + 1e-9).count();
            (near > 0).then_some((i, near, blocking))
        })
        .collect();
    new.sort_by(|a, b| b.1.cmp(&a.1).then(SETS[a.0].name.cmp(SETS[b.0].name)));
    let new: Vec<(usize, Vec<String>)> = new.into_iter().map(|(i, _, b)| (i, b)).collect();
    Famous { now, hardest, new }
}

/// A fame bonus in a list: its name, the portals given (the dungeons that make it new), and `right` at the right; a
/// click opens it on the Fame Bonuses page.
fn bonus_row(
    ui: &mut Ui,
    p: &Palette,
    set: &lg_app::fame_bonus::Set,
    right: &str,
    portals: &[(String, Option<(egui::TextureHandle, f32)>)],
) {
    let f = text(18.0);
    let w = ui.max_rect().width();
    let (r, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("{}: {}. Click to see its dungeons.", set.name, set.bonus));
    let painter = ui.painter();
    if resp.hovered() {
        painter.rect_filled(r, 3.0, p.gold.gamma_multiply(0.08));
    }
    let right_w = crate::jtext::width(painter, right, &f);
    crate::jtext::draw(painter, pos2(r.right() - 4.0, r.center().y), Align2::RIGHT_CENTER, right, &f, p.gold);
    let icons_w = portals.len() as f32 * 26.0;
    let name_room = (w - right_w - icons_w - 20.0).max(20.0);
    let name = widgets::fit(painter, set.name, &f, name_room);
    let nw = crate::jtext::draw(
        painter,
        pos2(r.left() + 4.0, r.center().y),
        Align2::LEFT_CENTER,
        &name,
        &f,
        if resp.hovered() { p.gold_hover } else { p.ink },
    )
    .width();
    let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    for (k, (_, icon)) in portals.iter().enumerate() {
        if let Some((t, boost)) = icon {
            let c = pos2(r.left() + 4.0 + nw + 10.0 + k as f32 * 26.0 + 12.0, r.center().y);
            painter.image(t.id(), egui::Rect::from_center_size(c, vec2(24.0, 24.0) * *boost), uv, egui::Color32::WHITE);
        }
    }
    if resp.clicked() {
        crate::window::open_later(ui.ctx(), format!("Profile:fame:{}", set.name));
    }
}

/// The deaths' bar: the dungeons you died in, each by its portal, the most first; the "%" button beside the heading
/// turns the counts into how often you died there of the times you went in.
/// The deaths' bar in two columns: how deadly each dungeon is for its difficulty (bubbles) and where you died
/// (bars).
fn death_cell(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons) {
    const GAP: f32 = 32.0;
    let w = ui.available_width();
    let col = ((w - GAP) / 2.0).floor();
    let top = ui.cursor().min;
    let column = |ui: &mut Ui, x: f32| {
        let mut c = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(egui::Rect::from_min_size(pos2(x, top.y), vec2(col, f32::INFINITY)))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        c.spacing_mut().item_spacing = vec2(0.0, 0.0);
        c
    };
    let mut left = column(ui, top.x);
    death_bubbles(&mut left, p, app, icons);
    let mut right = column(ui, top.x + col + GAP);
    death_bars(&mut right, p, app, icons);
    let h = left.min_rect().height().max(right.min_rect().height());
    ui.painter()
        .line_segment([pos2(top.x + col + GAP / 2.0, top.y), pos2(top.x + col + GAP / 2.0, top.y + h)], egui::Stroke::new(1.0, p.line));
    ui.allocate_exact_size(vec2(w, h), Sense::hover());
}

/// Each dungeon you died in as a bubble: across by its difficulty, up by how often you died there (of the times you
/// went in), as big as how many times you died there, its portal inside.
fn death_bubbles(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons) {
    heading(ui, p, "How deadly, for its difficulty");
    ui.add_space(4.0);
    wrapped_soft(ui, p, "Each dungeon you died in, by its difficulty and how often you died there; the bigger, the more deaths.");
    ui.add_space(10.0);
    let data = app.world.data();
    let mut dots: Vec<(&String, f64, f64, u32, u32)> = app
        .playbag
        .dungeons
        .iter()
        .filter(|(_, d)| d.deaths > 0)
        .filter_map(|(n, d)| {
            let diff = data.difficulty.get(n).copied().filter(|x| *x > 0.0)?;
            let rate = 100.0 * f64::from(d.deaths) / f64::from(d.runs.max(d.deaths).max(1));
            Some((n, diff, rate, d.runs.max(d.deaths), d.deaths))
        })
        .collect();
    if dots.is_empty() {
        muted(ui, "No deaths seen. Keep it that way.");
        return;
    }
    // the biggest drawn first, the small ones over them
    dots.sort_by(|a, b| b.4.cmp(&a.4).then(a.0.cmp(b.0)));
    const H: f32 = 340.0;
    const AXIS_W: f32 = 48.0;
    const LABEL_H: f32 = 44.0;
    const R_MAX: f32 = 30.0;
    const R_MIN: f32 = 9.0;
    let painter = ui.painter().clone();
    let small = text(16.0);
    let w = ui.max_rect().width();
    let (r, _) = ui.allocate_exact_size(vec2(w, H), Sense::hover());
    let plot =
        egui::Rect::from_min_max(pos2(r.left() + AXIS_W + R_MAX, r.top() + R_MAX), pos2(r.right() - R_MAX, r.bottom() - LABEL_H - R_MAX));
    // the scales: whole difficulties across, a round share up
    // across: every difficulty there is, the easiest dungeon's to the hardest's
    let (lo, hi) = difficulty_span(data);
    let top_rate = dots.iter().map(|d| d.2).fold(0.0f64, f64::max);
    let rate_step = [5.0, 10.0, 20.0, 25.0].into_iter().find(|s| top_rate / s <= 5.0).unwrap_or(25.0);
    let rate_max = ((top_rate / rate_step).ceil() * rate_step).max(rate_step).min(100.0);
    let x = |d: f64| plot.left() + ((d - lo) / (hi - lo)) as f32 * plot.width();
    let y = |v: f64| plot.bottom() - (v / rate_max) as f32 * plot.height();
    let mut g = 0.0;
    while g <= rate_max + 1e-9 {
        let gy = y(g);
        painter.line_segment(
            [pos2(r.left() + AXIS_W, gy), pos2(r.right(), gy)],
            egui::Stroke::new(1.0, p.line.gamma_multiply(if g == 0.0 { 1.0 } else { 0.5 })),
        );
        crate::jtext::draw(&painter, pos2(r.left() + AXIS_W - 8.0, gy), Align2::RIGHT_CENTER, &format!("{g:.0}%"), &small, p.ink_soft);
        g += rate_step;
    }
    let x_step = if hi - lo > 8.0 { 2.0 } else { 1.0 };
    let mut d = lo;
    while d <= hi + 1e-9 {
        crate::jtext::draw(&painter, pos2(x(d), plot.bottom() + R_MAX + 4.0), Align2::CENTER_TOP, &difficulty(d), &small, p.ink_soft);
        d += x_step;
    }
    crate::jtext::draw(&painter, pos2(plot.center().x, r.bottom()), Align2::CENTER_BOTTOM, "difficulty", &small, p.ink_muted);
    // as big as the deaths there
    let most = dots.iter().map(|d| d.4).max().unwrap_or(1).max(1) as f32;
    let radius = |deaths: u32| R_MIN + (R_MAX - R_MIN) * (deaths as f32 / most).sqrt();
    // the one under the pointer: the smallest whose circle holds it
    let pointer = ui.ctx().pointer_hover_pos().filter(|q| r.contains(*q));
    let lit = pointer.and_then(|q| {
        dots.iter()
            .enumerate()
            .filter(|(_, (_, dx, rt, _, deaths))| pos2(x(*dx), y(*rt)).distance(q) <= radius(*deaths))
            .min_by(|a, b| radius(a.1.4).total_cmp(&radius(b.1.4)))
            .map(|(i, _)| i)
    });
    let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    for (i, (name, dx, rate, runs, deaths)) in dots.iter().enumerate() {
        let c = pos2(x(*dx), y(*rate));
        let rad = radius(*deaths);
        let fill = p.gold.gamma_multiply(0.35);
        let edge = if Some(i) == lit { p.gold_hover } else { p.gold };
        painter.circle(c, rad, fill, egui::Stroke::new(if Some(i) == lit { 2.5 } else { 1.5 }, edge));
        let size = (rad * 1.3).max(14.0);
        if let Some((t, k)) = crate::fame_bonuses::portal_id(data, name).and_then(|id| icons.portal(ui.ctx(), data, id, size.round())) {
            painter.image(t.id(), egui::Rect::from_center_size(c, vec2(size, size) * k), uv, egui::Color32::WHITE);
        }
        if Some(i) == lit {
            widgets::quick_tip(
                ui,
                egui::Rect::from_center_size(c, vec2(rad * 2.0, rad * 2.0)),
                ("death-bubble", i),
                &format!(
                    "{name} (difficulty {}): died {} of {} ({rate:.0}%)",
                    difficulty(*dx),
                    plural(i64::from(*deaths), "time", "times"),
                    plural(i64::from(*runs), "run", "runs")
                ),
            );
        }
    }
}

/// The easiest and the hardest dungeon's difficulty (whole numbers around them).
fn difficulty_span(data: &lg_gamedata::GameData) -> (f64, f64) {
    let known = data.difficulty.values().copied().filter(|x| *x > 0.0);
    let lo = known.clone().fold(f64::MAX, f64::min);
    let hi = known.fold(0.0f64, f64::max);
    if hi <= 0.0 {
        return (0.0, 10.0);
    }
    (lo.floor(), hi.ceil().max(lo.floor() + 1.0))
}

/// A round step for a scale up to `max` with at most `lines` steps (1, 2, 2.5 or 5 times a power of ten).
fn nice_step(max: f64, lines: f64) -> f64 {
    let raw = (max / lines).max(1e-9);
    let pow = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().map(|m| m * pow).find(|s| *s >= raw).unwrap_or(10.0 * pow)
}

/// Child uis side by side, `n` of them, `gap` apart, starting at the cursor.
fn columns(ui: &mut Ui, n: usize, gap: f32) -> Vec<Ui> {
    let w = ui.available_width();
    let col = ((w - gap * (n as f32 - 1.0)) / n as f32).floor();
    let top = ui.cursor().min;
    (0..n)
        .map(|i| {
            let mut c = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(egui::Rect::from_min_size(pos2(top.x + i as f32 * (col + gap), top.y), vec2(col, f32::INFINITY)))
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            c.spacing_mut().item_spacing = vec2(0.0, 0.0);
            c
        })
        .collect()
}

/// After [`columns`]: a quiet line between them, and their room taken.
fn columns_done(ui: &mut Ui, p: &Palette, cols: &[Ui], gap: f32) {
    let top = ui.cursor().min;
    let h = cols.iter().map(|c| c.min_rect().height()).fold(0.0f32, f32::max);
    for c in cols.iter().skip(1) {
        let x = c.max_rect().left() - gap / 2.0;
        ui.painter().line_segment([pos2(x, top.y), pos2(x, top.y + h)], egui::Stroke::new(1.0, p.line));
    }
    ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
}

/// The performance's bar in three columns, for one hundred of your dungeons at a time (picked with the bar below
/// them, the latest at first): the damage dealt and taken by difficulty, how your performance went over the hundreds
/// (the one picked lit), and the dungeons that need your attention over your latest four hundred.
fn performance_cell(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons) {
    const GAP: f32 = 28.0;
    let all = windows(ui, app);
    if all.is_empty() {
        muted(ui, "Go into a few dungeons first.");
        return;
    }
    let key = egui::Id::unique("playbag-window");
    let last = all.len() - 1;
    // the hundred picked: kept while you stay on the latest, so a new hundred moves it along
    let picked: Option<usize> = ui.data(|d| d.get_temp(key)).flatten();
    let mut at = picked.filter(|i| *i < last).unwrap_or(last);
    let mut cols = columns(ui, 3, GAP);
    damage_chart(&mut cols[0], p, app, icons, &all[at]);
    if let Some(k) = hits_waterfall(&mut cols[1], p, app, &all, at) {
        at = k;
    }
    // always your latest four hundred, whichever hundred is picked
    attention_bars(&mut cols[2], p, app, icons, &all[last.saturating_sub(3)..]);
    columns_done(ui, p, &cols, GAP);
    ui.add_space(14.0);
    if let Some(k) = window_bar(ui, p, all.len(), at) {
        at = k;
    }
    ui.data_mut(|d| d.insert_temp(key, (at < last).then_some(at)));
}

/// The hundreds, worked out once for the visits and fights as they are (too slow for every frame).
fn windows(ui: &Ui, app: &App) -> std::sync::Arc<Vec<lg_app::playbag::Window>> {
    let dv = &app.dungeon_visits;
    let dps = &app.dps_history.runs;
    let sig = (
        dv.visits.len(),
        dv.visits.last().map(|v| (v.start, v.hidden)),
        dv.visits.iter().filter(|v| v.hidden).count(),
        dps.len(),
        dps.iter().filter(|r| r.hidden).count(),
        dps.last().map(|r| r.start),
    );
    let id = egui::Id::unique("playbag-windows").with(sig);
    if let Some(d) = ui.ctx().data(|d| d.get_temp(id)) {
        return d;
    }
    let d = std::sync::Arc::new(lg_app::playbag::windows(dv, &app.dps_history));
    ui.ctx().data_mut(|m| m.insert_temp(id, d.clone()));
    d
}

/// Dungeons from `from` to `to` (1-based) of the hundred `k` of `n`, the last one maybe under way.
fn window_name(k: usize) -> String {
    format!("dungeons {} to {}", k * 100 + 1, (k + 1) * 100)
}

/// The bar to pick a hundred with: a track of `n` steps, the one picked a gold thumb; a click or drag moves it.
fn window_bar(ui: &mut Ui, p: &Palette, n: usize, at: usize) -> Option<usize> {
    const H: f32 = 22.0;
    let w = ui.available_width();
    let small = text(16.0);
    let (r, resp) = ui.allocate_exact_size(vec2(w, H + 26.0), Sense::click_and_drag());
    crate::guide::mark(ui, "playbag.window_bar", r);
    let track = egui::Rect::from_min_size(r.min, vec2(w, H));
    let painter = ui.painter();
    painter.rect_filled(track, H / 2.0, p.header);
    painter.rect_stroke(track, H / 2.0, egui::Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
    let step = w / n as f32;
    for k in 1..n {
        let x = track.left() + k as f32 * step;
        painter.line_segment([pos2(x, track.top() + 6.0), pos2(x, track.bottom() - 6.0)], egui::Stroke::new(1.0, p.line));
    }
    // the thumb slides with the pointer while dragged (the hundred under its middle picked as it goes) and glides to
    // the hundred's place once let go or clicked
    let anim = egui::Id::unique("playbag-window-thumb");
    let grab_id = egui::Id::unique("playbag-window-grab");
    let shown_x = ui.ctx().animate_value_with_time(anim, at as f32 * step, 0.28);
    let mut picked = None;
    let mut x = shown_x;
    if resp.drag_started()
        && let Some(q) = resp.interact_pointer_pos()
    {
        let rel = q.x - track.left();
        // held where it was grabbed, or by its middle when grabbed off the thumb
        let grab = if rel >= shown_x && rel <= shown_x + step { rel - shown_x } else { step / 2.0 };
        ui.data_mut(|d| d.insert_temp(grab_id, grab));
    }
    if resp.dragged()
        && let Some(q) = resp.interact_pointer_pos()
    {
        let grab: f32 = ui.data(|d| d.get_temp(grab_id)).unwrap_or(step / 2.0);
        x = (q.x - track.left() - grab).clamp(0.0, w - step);
        ui.ctx().animate_value_with_time(anim, x, 0.0);
        let k = ((x / step).round() as usize).min(n - 1);
        if k != at {
            picked = Some(k);
        }
    } else if resp.clicked()
        && let Some(q) = resp.interact_pointer_pos()
    {
        let k = (((q.x - track.left()) / step).floor().max(0.0) as usize).min(n - 1);
        if k != at {
            picked = Some(k);
        }
    }
    let x = x + track.left();
    let thumb = egui::Rect::from_min_size(pos2(x, track.top()), vec2(step, H)).shrink(2.0);
    painter.rect_filled(thumb, H / 2.0, if resp.hovered() || resp.dragged() { p.gold_hover } else { p.gold });
    let shown = picked.unwrap_or(at);
    let label = if shown + 1 == n { format!("{} (the latest)", window_name(shown)) } else { window_name(shown) };
    let label = format!("{}{}", label[..1].to_uppercase(), &label[1..]);
    crate::jtext::draw(painter, pos2(r.center().x, track.bottom() + 6.0), Align2::CENTER_TOP, &label, &small, p.ink_soft);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if picked.is_some() {
        return picked;
    }
    None
}

/// Difficulty clusters, two difficulties each: up to 2, 3 to 4, 5 to 6, ...
fn cluster_of(d: f64) -> usize {
    if d <= 2.0 { 0 } else { ((d.ceil() as usize).saturating_sub(1)) / 2 }
}

fn cluster_name(k: usize) -> String {
    if k == 0 { "0-2".to_string() } else { format!("{}-{}", 2 * k + 1, 2 * k + 2) }
}

/// The damage in one hundred, by difficulty cluster (every cluster there is, the easiest at the left): your share
/// of the boss's life dealt (yellow) and the shots you dodged (red) side by side, each joined top to top by a
/// line. Hovering a cluster lists the dungeons you played in it.
fn damage_chart(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, w_: &lg_app::playbag::Window) {
    heading(ui, p, "Damage dealt and taken");
    ui.add_space(4.0);
    wrapped_soft(ui, p, "How much damage you dealt (yellow) and how many shots you dodged (red).");
    ui.add_space(8.0);
    let data = app.world.data();
    let (lo, hi) = difficulty_span(data);
    let (c_lo, c_hi) = (cluster_of(lo.max(0.0)), cluster_of(hi));
    let n = c_hi - c_lo + 1;
    // per cluster: dealt summed, fights, hits, their time (ms), the dungeons (name, runs)
    let mut clusters: Vec<(f64, u32, f64, i64, Vec<(String, u32)>)> = vec![(0.0, 0, 0.0, 0, Vec::new()); n];
    for r in &w_.rows {
        let Some(d) = data.difficulty.get(&r.dungeon).copied().filter(|x| *x > 0.0) else { continue };
        let c = &mut clusters[cluster_of(d).clamp(c_lo, c_hi) - c_lo];
        c.0 += r.dealt;
        c.1 += r.fights;
        c.2 += f64::from(r.hits);
        c.3 += r.hit_ms;
        c.4.push((r.dungeon.clone(), r.runs));
    }
    // the shots dodged, as Battles' Shots Dodged: hits a minute against the guild's baseline
    let baseline = app.server.guild_settings.baseline_hpm;
    let avg = |c: &(f64, u32, f64, i64, Vec<(String, u32)>)| {
        let hpm = if c.3 > 0 { c.2 / (c.3.max(1000) as f64 / 60_000.0) } else { 0.0 };
        let dodged = if c.3 > 0 { 100.0 - if hpm > 0.0 { 100.0 * hpm / (hpm + baseline) } else { 0.0 } } else { 0.0 };
        (if c.1 > 0 { c.0 / f64::from(c.1) } else { 0.0 }, dodged)
    };
    // Battles' colours for damage dealt and taken
    let dealt_c = crate::damage_graph::DEALT;
    let taken_c = crate::damage_graph::BAR;
    let painter = ui.painter().clone();
    let small = text(16.0);
    let w = ui.max_rect().width();
    let (lr, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
    let mut x = lr.left();
    for (colour, name) in [(dealt_c, "Damage dealt"), (taken_c, "Shots dodged")] {
        painter.rect_filled(egui::Rect::from_center_size(pos2(x + 7.0, lr.center().y), vec2(12.0, 12.0)), 2.0, colour);
        x += 34.0 + crate::jtext::draw(&painter, pos2(x + 18.0, lr.center().y), Align2::LEFT_CENTER, name, &small, p.ink_soft).width();
    }
    let _ = x;
    ui.add_space(8.0);
    const H: f32 = 300.0;
    const AXIS_W: f32 = 58.0;
    const LABEL_H: f32 = 50.0;
    let (r, _) = ui.allocate_exact_size(vec2(w, H), Sense::hover());
    let plot = egui::Rect::from_min_max(pos2(r.left() + AXIS_W, r.top() + 8.0), pos2(r.right(), r.bottom() - LABEL_H));
    let top = clusters
        .iter()
        .map(|c| {
            let (a, b) = avg(c);
            a.max(b)
        })
        .fold(1.0f64, f64::max);
    let step = nice_step(top, 5.0);
    let max = (top / step).ceil() * step;
    let y = |v: f64| plot.bottom() - (v / max) as f32 * plot.height();
    let mut g = 0.0;
    while g <= max + 1e-9 {
        let gy = y(g);
        painter.line_segment(
            [pos2(plot.left(), gy), pos2(plot.right(), gy)],
            egui::Stroke::new(1.0, p.line.gamma_multiply(if g == 0.0 { 1.0 } else { 0.5 })),
        );
        crate::jtext::draw(&painter, pos2(plot.left() - 8.0, gy), Align2::RIGHT_CENTER, &format!("{g:.0}%"), &small, p.ink_soft);
        g += step;
    }
    let col = plot.width() / n as f32;
    // two columns side by side in each cluster, a hair apart
    let bar_w = ((col * 0.5 - 3.0) / 2.0).max(2.0);
    let (mut dealt_tops, mut taken_tops): (Vec<egui::Pos2>, Vec<egui::Pos2>) = (Vec::new(), Vec::new());
    for (k, c) in clusters.iter().enumerate() {
        let cx = plot.left() + (k as f32 + 0.5) * col;
        crate::jtext::draw(&painter, pos2(cx, plot.bottom() + 6.0), Align2::CENTER_TOP, &cluster_name(c_lo + k), &small, p.ink_soft);
        if c.4.is_empty() {
            continue;
        }
        let (dealt, taken) = avg(c);
        let d_r = egui::Rect::from_min_max(pos2(cx - 1.5 - bar_w, y(dealt).min(plot.bottom() - 2.0)), pos2(cx - 1.5, plot.bottom()));
        let t_r = egui::Rect::from_min_max(pos2(cx + 1.5, y(taken).min(plot.bottom() - 2.0)), pos2(cx + 1.5 + bar_w, plot.bottom()));
        let hover =
            ui.rect_contains_pointer(egui::Rect::from_min_max(pos2(cx - col / 2.0, plot.top()), pos2(cx + col / 2.0, plot.bottom())));
        let lift = |c: egui::Color32| if hover { crate::radar::mix(c, egui::Color32::WHITE, 0.2) } else { c };
        let round = egui::CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 };
        painter.rect_filled(d_r, round, lift(dealt_c));
        painter.rect_filled(t_r, round, lift(taken_c));
        dealt_tops.push(pos2(d_r.center().x, d_r.top()));
        taken_tops.push(pos2(t_r.center().x, t_r.top()));
        if hover {
            cluster_tip(ui, p, icons, data, d_r.union(t_r), c_lo + k, dealt, taken, &c.4);
        }
    }
    // each series' tops joined by a line
    for (tops, colour) in [(&dealt_tops, dealt_c), (&taken_tops, taken_c)] {
        if tops.len() >= 2 {
            painter.add(egui::Shape::line(tops.clone(), egui::Stroke::new(2.0, colour)));
        }
        for q in tops.iter() {
            painter.circle(*q, 4.0, colour, egui::Stroke::new(1.5, p.paper));
        }
    }
    crate::jtext::draw(&painter, pos2(plot.center().x, r.bottom()), Align2::CENTER_BOTTOM, "difficulty", &small, p.ink_muted);
}

/// A cluster's hover box: its difficulties and shares, then each dungeon played in it (portal, name, runs).
#[allow(clippy::too_many_arguments)]
fn cluster_tip(
    ui: &Ui,
    p: &Palette,
    icons: &mut crate::icons::Icons,
    data: &lg_gamedata::GameData,
    bar: egui::Rect,
    k: usize,
    dealt: f64,
    taken: f64,
    dungeons: &[(String, u32)],
) {
    let mut list = dungeons.to_vec();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let tips: Vec<(Option<(egui::TextureHandle, f32)>, String)> = list
        .iter()
        .map(|(d, runs)| {
            (
                crate::fame_bonuses::portal_id(data, d).and_then(|id| icons.portal(ui.ctx(), data, id, 22.0)),
                format!("{d}: {}", plural(i64::from(*runs), "run", "runs")),
            )
        })
        .collect();
    let head = format!("Difficulty {}: {dealt:.0}% of the boss's life dealt, {taken:.0}% of the shots dodged", cluster_name(k));
    egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), egui::Id::unique("damage-cluster").with(k), egui::PopupAnchor::Pointer)
        .show(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            widgets::label(ui, &head, &text(16.0), p.gold);
            for (icon, t) in &tips {
                ui.horizontal(|ui| {
                    match icon {
                        Some((tex, b)) => {
                            ui.add(egui::Image::new((tex.id(), vec2(22.0, 22.0) * *b)));
                        }
                        None => {
                            ui.add_space(22.0);
                        }
                    }
                    widgets::label(ui, t, &text(16.0), p.ink);
                });
            }
        });
    let _ = bar;
}

/// A hundred's damage dealt (% of the boss's life, a fight's average) and shots dodged (%), each when known.
fn window_skills(baseline: f64, w: &lg_app::playbag::Window) -> (Option<f64>, Option<f64>) {
    let (dealt, fights, hits, ms) =
        w.rows.iter().fold((0.0, 0u32, 0u32, 0i64), |a, r| (a.0 + r.dealt, a.1 + r.fights, a.2 + r.hits, a.3 + r.hit_ms));
    ((fights > 0).then(|| dealt / f64::from(fights)), (ms > 0).then(|| dodged_of(baseline, hits, ms)))
}

/// The Dungeon Performance tile's verdict: the latest hundred's damage dealt and shots dodged against the hundred
/// before; the one that changed more (by its size) is named, strong when it went up, weak when down, the words taking
/// turns from hundred to hundred. (headline, the changes said, up).
fn skill_verdict(app: &App, all: &[lg_app::playbag::Window]) -> Option<(String, String, bool)> {
    let [.., before, now] = all else { return None };
    let baseline = app.server.guild_settings.baseline_hpm;
    let ((d0, s0), (d1, s1)) = (window_skills(baseline, before), window_skills(baseline, now));
    let dealt = d0.zip(d1).map(|(a, b)| b - a);
    let dodged = s0.zip(s1).map(|(a, b)| b - a);
    let (change, damage) = match (dealt, dodged) {
        (Some(a), Some(b)) => {
            if a.abs() >= b.abs() {
                (a, true)
            } else {
                (b, false)
            }
        }
        (Some(a), None) => (a, true),
        (None, Some(b)) => (b, false),
        (None, None) => return None,
    };
    const STRONG: [&str; 4] = ["Strong", "Sharp", "Rising", "Solid"];
    const WEAK: [&str; 4] = ["Weak", "Shaky", "Slipping", "Rusty"];
    const DAMAGE: [&str; 4] = ["Damaging Skills", "Damage Output", "Hitting Power", "Damage Dealing"];
    const DODGE: [&str; 4] = ["Dodging Skills", "Evasion", "Footwork", "Dodging"];
    let k = now.index;
    let up = change >= 0.0;
    let head =
        format!("{} {}", if up { STRONG[k % 4] } else { WEAK[k % 4] }, if damage { DAMAGE[(k / 4) % 4] } else { DODGE[(k / 4) % 4] });
    let signed = |x: Option<f64>| x.map_or("-".to_string(), |v| format!("{}{:.1}%", if v >= 0.0 { "+" } else { "-" }, v.abs()));
    let sub = format!("damage dealt {}, shots dodged {} against the 100 dungeons before", signed(dealt), signed(dodged));
    Some((head, sub, up))
}

/// The shots you dodged (%) with `hits` taken in `ms`, as Battles counts it against the guild's baseline.
fn dodged_of(baseline: f64, hits: u32, ms: i64) -> f64 {
    let hpm = f64::from(hits) / (ms.max(1000) as f64 / 60_000.0);
    100.0 - if hpm > 0.0 { 100.0 * hpm / (hpm + baseline) } else { 0.0 }
}

/// How far a dungeon is from a perfect run: (100 - min(100, damage dealt %)) + (100 - min(100, shots dodged %)); a
/// part not known adds nothing.
fn distance(dealt: Option<f64>, dodged: Option<f64>) -> f64 {
    dealt.map_or(0.0, |x| 100.0 - x.min(100.0)) + dodged.map_or(0.0, |x| 100.0 - x.min(100.0))
}

/// The ten dungeons furthest from a perfect run over `span` (the hundreds summed): a diverging bar each, the portal
/// in the middle, the damage dealt to the left and the shots dodged to the right, both against 100%; the bars as
/// 24 px tall with rounded corners, and only the coloured part drawn.
fn attention_bars(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, span: &[lg_app::playbag::Window]) {
    heading(ui, p, "Dungeons that need your attention");
    ui.add_space(4.0);
    wrapped_soft(ui, p, "These dungeons punish your scores the most! They have the lowest dodging and damaging stats so far.");
    ui.add_space(10.0);
    let data = app.world.data();
    let baseline = app.server.guild_settings.baseline_hpm;
    // each dungeon over the hundreds: (damage dealt, fights, hits, ms with the hits known)
    let mut sums: std::collections::BTreeMap<&str, (f64, u32, u32, i64)> = std::collections::BTreeMap::new();
    for r in span.iter().flat_map(|w| &w.rows) {
        let e = sums.entry(r.dungeon.as_str()).or_default();
        *e = (e.0 + r.dealt, e.1 + r.fights, e.2 + r.hits, e.3 + r.hit_ms);
    }
    let mut rows: Vec<(&str, Option<f64>, Option<f64>, f64)> = sums
        .into_iter()
        .filter(|(n, _)| data.difficulty.get(*n).is_some_and(|d| *d > 0.0))
        .filter_map(|(n, (dealt, fights, hits, ms))| {
            let dealt = (fights > 0).then(|| dealt / f64::from(fights));
            let dodged = (ms > 0).then(|| dodged_of(baseline, hits, ms));
            (dealt.is_some() || dodged.is_some()).then(|| (n, dealt, dodged, distance(dealt, dodged)))
        })
        .collect();
    rows.sort_by(|a, b| b.3.total_cmp(&a.3).then(a.0.cmp(b.0)));
    rows.truncate(10);
    if rows.is_empty() {
        muted(ui, "No runs with the damage or the hits known here yet.");
        return;
    }
    const ICON: f32 = 30.0;
    let f = text(16.0);
    let painter = ui.painter().clone();
    let w = ui.available_width();
    let (dealt_c, dodged_c) = (crate::damage_graph::DEALT, crate::damage_graph::BAR);
    // the sides' names over them, each at its side's outer end
    let (lr, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
    let swatch = |x: f32, c| painter.rect_filled(egui::Rect::from_center_size(pos2(x, lr.center().y), vec2(12.0, 12.0)), 2.0, c);
    swatch(lr.left() + 6.0, dealt_c);
    crate::jtext::draw(&painter, pos2(lr.left() + 18.0, lr.center().y), Align2::LEFT_CENTER, "Damage dealt", &f, p.ink_soft);
    swatch(lr.right() - 6.0, dodged_c);
    crate::jtext::draw(&painter, pos2(lr.right() - 18.0, lr.center().y), Align2::RIGHT_CENTER, "Shots dodged", &f, p.ink_soft);
    ui.add_space(6.0);
    let mid = lr.center().x;
    let room = (w / 2.0 - ICON / 2.0 - 8.0).max(20.0);
    let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let pc = |x: Option<f64>| x.map_or("-".to_string(), |v| format!("{v:.0}%"));
    for (i, (name, dealt, dodged, _)) in rows.iter().enumerate() {
        let (r, resp) = ui.allocate_exact_size(vec2(w, ICON + 6.0), Sense::hover());
        let cy = r.center().y;
        // bars 24 px tall (between the thin 12 and the full row), rounded
        let (top, bottom) = (cy - 12.0, cy + 12.0);
        let slot = egui::Rect::from_center_size(pos2(mid, cy), vec2(ICON, ICON));
        match crate::fame_bonuses::portal_id(data, name).and_then(|id| icons.portal(ui.ctx(), data, id, ICON)) {
            Some((t, k)) => {
                painter.image(t.id(), egui::Rect::from_center_size(slot.center(), slot.size() * k), uv, egui::Color32::WHITE);
            }
            None => {
                crate::jtext::draw(&painter, slot.center(), Align2::CENTER_CENTER, &name.chars().take(3).collect::<String>(), &f, p.ink);
            }
        }
        let (inner_l, inner_r) = (mid - ICON / 2.0 - 8.0, mid + ICON / 2.0 + 8.0);
        let left = dealt.map_or(0.0, |v| (v.min(100.0) / 100.0) as f32 * room);
        let right = dodged.map_or(0.0, |v| (v.min(100.0) / 100.0) as f32 * room);
        if dealt.is_some() {
            painter.rect_filled(egui::Rect::from_min_max(pos2(inner_l - left.max(2.0), top), pos2(inner_l, bottom)), 6.0, dealt_c);
        }
        if dodged.is_some() {
            painter.rect_filled(egui::Rect::from_min_max(pos2(inner_r, top), pos2(inner_r + right.max(2.0), bottom)), 6.0, dodged_c);
        }
        if resp.hovered() {
            let d = data.difficulty.get(*name).copied().unwrap_or(0.0);
            widgets::quick_tip(
                ui,
                r,
                ("playbag-attention", i),
                &format!(
                    "{name} (difficulty {}): {} of the boss's life dealt, {} of the shots dodged",
                    difficulty(d),
                    pc(*dealt),
                    pc(*dodged)
                ),
            );
        }
    }
}

/// Each hundred's reference value: over its dungeons, sum(distance), not divided by anything, on purpose. (value,
/// full, the hundred's place, its end); the hundreds with nothing known left out.
fn window_scores(app: &App, all: &[lg_app::playbag::Window]) -> Vec<(f64, bool, usize, i64)> {
    let baseline = app.server.guild_settings.baseline_hpm;
    let data = app.world.data();
    all.iter()
        .filter_map(|w| {
            let mut sum = 0.0f64;
            let mut any = false;
            for r in &w.rows {
                if !data.difficulty.get(&r.dungeon).is_some_and(|x| *x > 0.0) {
                    continue;
                }
                let dealt = (r.fights > 0).then(|| r.dealt / f64::from(r.fights));
                let dodged = (r.hit_ms > 0).then(|| dodged_of(baseline, r.hits, r.hit_ms));
                if dealt.is_none() && dodged.is_none() {
                    continue;
                }
                sum += distance(dealt, dodged);
                any = true;
            }
            any.then_some((sum, w.full, w.index, w.end))
        })
        .collect()
}

/// Your reference values over your hundreds of dungeons as a waterfall: the first hundred's from the ground, then
/// each next a step from the one before; a step up is better (gold), a step down worse (orange-brown); the one under
/// way open. A click picks a hundred.
fn hits_waterfall(ui: &mut Ui, p: &Palette, app: &App, all: &[lg_app::playbag::Window], at: usize) -> Option<usize> {
    heading(ui, p, "Performance over time");
    ui.add_space(4.0);
    wrapped_soft(
        ui,
        p,
        "Your average dungeon performance trend. Positive means you are getting better, negative means, you eat more bullets than you dodge and you don't deal damage.",
    );
    ui.add_space(8.0);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
    let steps = window_scores(app, all);
    if steps.is_empty() {
        muted(ui, "No runs with the damage or the hits known yet.");
        return None;
    }
    let mut picked = None;
    let better = egui::Color32::from_rgb(0xE8, 0xC2, 0x4A);
    let worse = egui::Color32::from_rgb(0xB8, 0x62, 0x2E);
    let painter = ui.painter().clone();
    let small = text(16.0);
    let w = ui.max_rect().width();
    let (lr, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
    let mut x = lr.left();
    for (colour, name) in [(better, "Better"), (worse, "Worse")] {
        painter.rect_filled(egui::Rect::from_center_size(pos2(x + 7.0, lr.center().y), vec2(12.0, 12.0)), 2.0, colour);
        x += 34.0 + crate::jtext::draw(&painter, pos2(x + 18.0, lr.center().y), Align2::LEFT_CENTER, name, &small, p.ink_soft).width();
    }
    ui.add_space(8.0);
    const H: f32 = 300.0;
    const AXIS_W: f32 = 56.0;
    const LABEL_H: f32 = 50.0;
    let (r, _) = ui.allocate_exact_size(vec2(w, H), Sense::hover());
    let plot = egui::Rect::from_min_max(pos2(r.left() + AXIS_W, r.top() + 20.0), pos2(r.right(), r.bottom() - LABEL_H));
    let top = steps.iter().map(|s| s.0).fold(1.0f64, f64::max);
    let step = nice_step(top, 5.0);
    let max = (top / step).ceil() * step;
    let y = |v: f64| plot.bottom() - (v / max) as f32 * plot.height();
    let mut g = 0.0;
    while g <= max + 1e-9 {
        let gy = y(g);
        painter.line_segment(
            [pos2(plot.left(), gy), pos2(plot.right(), gy)],
            egui::Stroke::new(1.0, p.line.gamma_multiply(if g == 0.0 { 1.0 } else { 0.5 })),
        );
        crate::jtext::draw(&painter, pos2(plot.left() - 8.0, gy), Align2::RIGHT_CENTER, &format!("{g:.0}"), &small, p.ink_soft);
        g += step;
    }
    let n = steps.len();
    let col = plot.width() / n as f32;
    let bar_w = (col * 0.7).min(70.0);
    let mut before: Option<(f64, f32)> = None;
    for (k, (hits, full, index, end)) in steps.iter().enumerate() {
        let cx = plot.left() + (k as f32 + 0.5) * col;
        let from = before.map_or(0.0, |b| b.0);
        let (a, b) = (y(from), y(*hits));
        let bar = egui::Rect::from_min_max(pos2(cx - bar_w / 2.0, a.min(b)), pos2(cx + bar_w / 2.0, a.max(b).max(a.min(b) + 2.0)));
        let colour = if before.is_none() {
            p.ink_muted
        } else if *hits >= from {
            better
        } else {
            worse
        };
        if let Some((_, right)) = before {
            painter.line_segment([pos2(right, a), pos2(bar.left(), a)], egui::Stroke::new(1.0, p.ink_soft.gamma_multiply(0.6)));
        }
        let fill = colour;
        if *full {
            painter.rect_filled(bar, 2.0, fill);
        } else {
            // the hundred under way: open
            painter.rect_filled(bar, 2.0, fill.gamma_multiply(0.25));
            painter.rect_stroke(bar, 2.0, egui::Stroke::new(1.5, fill), egui::StrokeKind::Inside);
        }
        // the hundred picked below, framed
        if *index == at {
            painter.rect_stroke(bar.expand(3.0), 4.0, egui::Stroke::new(2.0, p.gold_hover), egui::StrokeKind::Outside);
        }
        let column = egui::Rect::from_min_max(pos2(cx - col / 2.0, plot.top()), pos2(cx + col / 2.0, plot.bottom()));
        if ui
            .interact(column, egui::Id::unique("hits-step-click").with(k), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            picked = Some(*index);
        }
        // when, as the average's chart says it: weeks, months or years ago
        let label = if *full && *end < i64::MAX { ago(*end, now) } else { "now".to_string() };
        crate::jtext::draw(
            &painter,
            pos2(cx, plot.bottom() + 6.0),
            Align2::CENTER_TOP,
            &widgets::fit(&painter, &label, &small, col),
            &small,
            p.ink_soft,
        );
        before = Some((*hits, bar.right()));
    }
    crate::jtext::draw(&painter, pos2(plot.center().x, r.bottom()), Align2::CENTER_BOTTOM, "time", &small, p.ink_muted);
    picked
}

fn death_bars(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons) {
    let key = ui.make_persistent_id("playbag-death-share");
    let mut share: bool = ui.data(|d| d.get_temp(key)).unwrap_or(false);
    let head = heading(ui, p, "Where you died");
    // the "%" button just right of the heading, lit gold while on
    let f = text(18.0);
    let b = egui::Rect::from_min_size(pos2(head.rect.right() + 12.0, head.rect.center().y - 13.0), vec2(30.0, 26.0));
    crate::guide::mark(ui, "playbag.death.percent", b);
    let resp = ui.interact(b, key.with("button"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(if share {
        "Show how many times"
    } else {
        "Show how often, of the times you went in"
    });
    if resp.clicked() {
        share = !share;
        ui.data_mut(|d| d.insert_temp(key, share));
    }
    let (fill, ink, edge) = if share {
        (p.gold, p.paper, p.gold)
    } else if resp.hovered() {
        (p.paper, p.ink, p.gold_hover)
    } else {
        (p.paper, p.ink_soft, p.line)
    };
    ui.painter().rect_filled(b, 2.0, fill);
    ui.painter().rect_stroke(b, 2.0, egui::Stroke::new(2.0, edge), egui::StrokeKind::Inside);
    crate::jtext::draw(ui.painter(), b.center(), Align2::CENTER_CENTER, "%", &widgets::head_px(22.0), ink);
    ui.add_space(4.0);
    soft(
        ui,
        p,
        if share {
            "How often you died in each dungeon, of the times you went in."
        } else {
            "How many times you died in each dungeon, as the Gobbler saw it."
        },
    );
    ui.add_space(10.0);
    // every dungeon with a death, in both ways: (name, value, words) shown and the other way's words; all of them
    // glide (not just the ten shown), so one coming into the ten comes from where it was, not out of nowhere
    let mut rows: Vec<(&String, f64, String, String)> = app
        .playbag
        .dungeons
        .iter()
        .filter(|(_, d)| d.deaths > 0)
        .map(|(n, d)| {
            let pc = 100.0 * f64::from(d.deaths) / f64::from(d.runs.max(d.deaths).max(1));
            let pc_said = format!("{pc:.0}% of the times");
            let count_said = if d.deaths == 1 { "1 time".to_string() } else { format!("{} times", num(i64::from(d.deaths))) };
            if share { (n, pc, pc_said, count_said) } else { (n, f64::from(d.deaths), count_said, pc_said) }
        })
        .collect();
    rows.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    const SHOWN: usize = 10;
    if rows.is_empty() {
        muted(ui, "No deaths seen. Keep it that way.");
        return;
    }
    let data = app.world.data();
    const ICON: f32 = 30.0;
    let painter = ui.painter().clone();
    // room for the widest words of both ways, so the bars' room stays the same when the % is toggled
    let value_w =
        rows.iter().take(SHOWN).flat_map(|r| [&r.2, &r.3]).map(|s| crate::jtext::width(&painter, s, &f)).fold(0.0f32, f32::max) + 12.0;
    // the shares against all the times (100%), the counts against the most
    let max = if share { 100.0 } else { rows.iter().map(|r| r.1).fold(0.0f64, f64::max).max(1e-9) };
    let w = ui.available_width();
    let lead = ICON + 16.0;
    // the rows glide to their new places and their bars to their new lengths when the % is toggled
    const GLIDE: f32 = 0.35;
    let row_h = ICON + 6.0;
    let shown = rows.len().min(SHOWN);
    let (all, _) = ui.allocate_exact_size(vec2(w, row_h * shown as f32), Sense::hover());
    // a row gliding in or out of the ten is cut at the list's bottom
    let painter = painter.with_clip_rect(all.intersect(painter.clip_rect()));
    for (i, (name, v, said, _)) in rows.iter().enumerate() {
        let place = ui.ctx().animate_value_with_time(key.with(("row", name.as_str())), i as f32, GLIDE);
        let length = ui.ctx().animate_value_with_time(key.with(("len", name.as_str())), (*v / max) as f32, GLIDE);
        if place > shown as f32 - 0.01 {
            continue; // out of the ten, and not gliding through them
        }
        let r = egui::Rect::from_min_size(pos2(all.left(), all.top() + place * row_h), vec2(w, row_h));
        let resp = ui.interact(r, key.with(("row-hover", name.as_str())), Sense::hover());
        let cy = r.center().y;
        let slot = egui::Rect::from_center_size(pos2(r.left() + ICON / 2.0, cy), vec2(ICON, ICON));
        match crate::fame_bonuses::portal_id(data, name).and_then(|id| icons.portal(ui.ctx(), data, id, ICON)) {
            Some((t, k)) => {
                let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                painter.image(t.id(), egui::Rect::from_center_size(slot.center(), slot.size() * k), uv, egui::Color32::WHITE);
            }
            None => {
                crate::jtext::draw(&painter, slot.left_center(), Align2::LEFT_CENTER, &name.chars().take(3).collect::<String>(), &f, p.ink);
            }
        }
        if resp.hovered() && i < SHOWN {
            widgets::quick_tip(ui, r, ("playbag-death", i), &format!("{name}: {said}"));
        }
        let room = (w - lead - value_w).max(20.0);
        let bar = egui::Rect::from_min_size(pos2(r.left() + lead, cy - 6.0), vec2((room * length).max(2.0), 12.0));
        let colour = crate::radar::mix(p.gold, p.gold_dark, if shown > 1 { (place / (shown - 1) as f32).min(1.0) } else { 0.0 });
        painter.rect_filled(bar, 2.0, colour);
        // the words at the bar's end
        crate::jtext::draw(&painter, pos2(bar.right() + 10.0, cy), Align2::LEFT_CENTER, said, &f, p.ink_soft);
    }
}

/// The hardest dungeons not completed, three to a line: name and difficulty, below how often entered.
/// The size of a portal in the hardest not completed yet.
const HARDEST_ICON: f32 = 40.0;

fn hardest_grid(ui: &mut Ui, p: &Palette, hardest: &[(&str, f64, u32)], icons: &[Option<(egui::TextureHandle, f32)>]) {
    const COLS: usize = 3;
    let f = text(18.0);
    let painter = ui.painter().clone();
    let w = ui.available_width();
    let gap = 40.0;
    let col_w = (w - gap * (COLS - 1) as f32) / COLS as f32;
    let (lh, sh) = (crate::jtext::height(&painter, &f), crate::jtext::height(&painter, &f));
    let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let h = (lh + sh + 4.0).max(HARDEST_ICON);
    for (k, line) in hardest.chunks(COLS).enumerate() {
        ui.add_space(12.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let ty = r.center().y - (lh + sh + 4.0) / 2.0;
        for (i, (d, diff, runs)) in line.iter().enumerate() {
            let x = r.left() + i as f32 * (col_w + gap);
            // the dungeon's portal at the left, the name and how often entered beside it
            let slot = egui::Rect::from_min_size(pos2(x, r.center().y - HARDEST_ICON / 2.0), vec2(HARDEST_ICON, HARDEST_ICON));
            if let Some(Some((t, s))) = icons.get(k * COLS + i) {
                painter.image(t.id(), egui::Rect::from_center_size(slot.center(), slot.size() * *s), uv, egui::Color32::WHITE);
            }
            let tx = slot.right() + 10.0;
            crate::jtext::draw(&painter, pos2(tx, ty), Align2::LEFT_TOP, d, &f, p.ink);
            crate::jtext::draw(&painter, pos2(x + col_w, ty), Align2::RIGHT_TOP, &difficulty(*diff), &f, p.gold);
            let said = format!("entered {}, never completed", plural(*runs, "time", "times"));
            crate::jtext::draw(&painter, pos2(tx, ty + lh + 4.0), Align2::LEFT_TOP, &said, &f, p.ink_soft);
        }
    }
}

/// The table of the dungeons' last runs.
fn dungeon_table(ui: &mut Ui, p: &Palette, rows: &[(&str, f64, &lg_app::playbag::Dungeon)]) {
    let painter = ui.painter().clone();
    let f = text(18.0);
    let small = widgets::small();
    const HEADS: [&str; 7] = ["DIFF.", "RUNS", "DONE", "DEATHS", "AVG TIME", "AVG HITS", "AVG DMG TAKEN"];
    let opt = |v: Option<f64>, fmt: &dyn Fn(f64) -> String| v.map_or("-".to_string(), fmt);
    let cells: Vec<[String; 7]> = rows
        .iter()
        .map(|(_, diff, d)| {
            let l = &d.last;
            [
                difficulty(*diff),
                num(i64::from(l.runs)),
                num(i64::from(l.clears)),
                num(i64::from(l.deaths)),
                l.avg_time_ms().map_or("-".to_string(), clock),
                opt(l.avg_hits(), &|h| format!("{h:.1}")),
                opt(l.avg_damage(), &|x| num(x.round() as i64)),
            ]
        })
        .collect();
    let mut widths = [0.0f32; 7];
    for (i, h) in HEADS.iter().enumerate() {
        widths[i] = crate::jtext::width(&painter, h, &small);
        for c in &cells {
            widths[i] = widths[i].max(crate::jtext::width(&painter, &c[i], &f));
        }
    }
    let gap = 28.0;
    let w = ui.available_width();
    // the columns from the right, each right-aligned
    let mut rights = [0.0f32; 7];
    let mut x = w;
    for i in (0..7).rev() {
        rights[i] = x;
        x -= widths[i] + gap;
    }
    let line_h = crate::jtext::height(&painter, &f) + 10.0;
    let (r, _) = ui.allocate_exact_size(vec2(w, crate::jtext::height(&painter, &small) + 6.0), Sense::hover());
    crate::jtext::draw(&painter, r.left_top(), Align2::LEFT_TOP, "DUNGEON", &small, p.ink_muted);
    for (i, h) in HEADS.iter().enumerate() {
        crate::jtext::draw(&painter, pos2(r.left() + rights[i], r.top()), Align2::RIGHT_TOP, h, &small, p.ink_muted);
    }
    painter.line_segment([pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom())], egui::Stroke::new(1.0, p.line));
    for ((name, _, d), c) in rows.iter().zip(&cells) {
        let (r, _) = ui.allocate_exact_size(vec2(w, line_h), Sense::hover());
        let y = r.center().y;
        crate::jtext::draw(&painter, pos2(r.left(), y), Align2::LEFT_CENTER, name, &f, p.ink);
        for (i, t) in c.iter().enumerate() {
            let colour = match i {
                0 => p.gold,
                3 if d.last.deaths > 0 => fixed::RED,
                _ => p.ink_soft,
            };
            crate::jtext::draw(&painter, pos2(r.left() + rights[i], y), Align2::RIGHT_CENTER, t, &f, colour);
        }
        painter.line_segment([pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom())], egui::Stroke::new(1.0, p.line.gamma_multiply(0.5)));
    }
}

#[cfg(test)]
mod tests {
    use super::ago;

    #[test]
    fn weeks_then_months_rounded_up() {
        let day = 86_400_000;
        assert_eq!(ago(0, 2 * day), "1 week");
        assert_eq!(ago(0, 10 * day), "2 weeks");
        assert_eq!(ago(0, 26 * day), "1 month");
        assert_eq!(ago(0, 33 * day), "2 months");
        assert_eq!(ago(0, 80 * day), "3 months");
        assert_eq!(ago(0, 400 * day), "1 year");
        assert_eq!(ago(0, 800 * day), "2 years");
    }
}
