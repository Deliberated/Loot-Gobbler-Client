//! The Settings tab (Java `SettingsPanel`): sounds and pings, the startup sound, the item sounds, the ping lists,
//! the loot filter, the theme, logging and the Newcomer's Guide, each as kept in the settings file.

use crate::jtext;
use crate::profile::Ctx;
use crate::social::pixel_check;
use crate::theme::{Palette, fixed};
use crate::widgets::{self, small, text};
use egui::{Align2, Color32, Rect, Stroke, StrokeKind, Ui, pos2, vec2};
use lg_app::properties::Properties;

const STARTUP_IDS: [&str; 6] = ["off", "goblinCackle", "goblinGobble", "pm", "whitebag", "goldbag"];
const STARTUP_LABELS: [&str; 6] = ["Off", "Goblin cackle", "Goblin gobble", "PM ping", "White bag", "Gold bag"];
const MATRICES: [i32; 3] = [0x0483, 0x0484, 0x0485];
const REFINERY: i32 = 44495;
const ALIEN_GENERATOR: i32 = 48164;
const DEFAULT_VOLUME: i32 = 77;

/// An item sound (Java `ItemSound`): its setting, the item, the bundled sounds to pick from.
struct ItemSound {
    key: &'static str,
    item: &'static str,
    builtins: &'static [&'static str],
}

const ITEM_SOUNDS: [(ItemSound, &str, Option<bool>); 6] = [
    (
        ItemSound { key: "amuletSoundFile", item: "Amulet of Restoration broken", builtins: &["Amulet activation"] },
        "Played when your Amulet of Restoration breaks (it saved you).",
        Some(false),
    ),
    (
        ItemSound {
            key: "amuletReadySoundFile",
            item: "Amulet of Restoration recharged",
            builtins: &["Chain", "Dangle", "Pull", "Clasp", "Gleam"],
        },
        "Played when your Amulet of Restoration is charged again (1800 seconds after it saved you).",
        Some(true),
    ),
    (
        ItemSound { key: "refinerySoundFile", item: "Coral Juice Refinery", builtins: &["Bubble", "Chime", "Ping", "Droplet", "Shell"] },
        "Played when your Coral Juice Refinery can be used again (15 seconds after using it).",
        None,
    ),
    (
        ItemSound {
            key: "alienSoundFile",
            item: "Miniature Alien Generator",
            builtins: &["Warp", "Beacon", "Saucer", "Arpeggio", "Signal"],
        },
        "Played when your Miniature Alien Generator can be used again (45 seconds after using it).",
        None,
    ),
    (
        ItemSound {
            key: "matrixBreakSoundFile",
            item: "Protective Matrix broken",
            builtins: &["Pufferfish", "Core down", "Collapse", "Shatter", "Brownout", "Reactor"],
        },
        "Played when your Protective Matrix (Heavy, Magic or Fitted) breaks (it shielded you).",
        Some(false),
    ),
    (
        ItemSound {
            key: "matrixSoundFile",
            item: "Protective Matrix recharged",
            builtins: &["Pulse", "Zip", "Shield", "Recharge", "Lock"],
        },
        "Played when your Protective Matrix is charged again (180 seconds after it shielded you).",
        Some(true),
    ),
];

impl ItemSound {
    fn setting<'a>(&self, props: &'a Properties) -> &'a str {
        props.get(self.key).map_or("", str::trim)
    }

    fn volume(&self, props: &Properties) -> i32 {
        props.get(&format!("{}Volume", self.key)).and_then(|v| v.trim().parse::<i32>().ok()).map_or(100, |v| v.clamp(0, 100))
    }

    /// The bundled sound chosen (0 = the default), or None for your own file or off.
    fn builtin(&self, props: &Properties) -> Option<usize> {
        let s = self.setting(props);
        if s.is_empty() {
            return Some(0);
        }
        let name = s.strip_prefix("builtin:")?;
        Some(self.builtins.iter().position(|b| b.eq_ignore_ascii_case(name)).unwrap_or(0))
    }

    /// What the label beside the picker says.
    fn current(&self, props: &Properties) -> String {
        let s = self.setting(props);
        if s == "off" {
            "Off".into()
        } else if self.builtin(props).is_none() {
            std::path::Path::new(s).file_name().map_or(s.to_string(), |n| n.to_string_lossy().into_owned())
        } else if self.builtins.len() > 1 {
            String::new()
        } else {
            format!("Default ({})", self.builtins[0])
        }
    }
}

/// Where a click changes a setting, found while painting and answered after it.
enum Zone {
    /// A click sets the key to the value.
    Set(Rect, String, String),
    /// A click sets every key to its value (one zone: stacked zones only hand the click to the top one).
    SetAll(Rect, Vec<(String, String)>),
    /// A slider: the key gets the value under the pointer (track from, to; values min..max) when let go.
    Slider(Rect, String, f32, f32, i32, i32),
    /// Asked already (a picker was clicked).
    Now(String, String),
    /// A sound to play (a Play button).
    Play(String),
    /// Anything else asked of the app.
    Ask(crate::window::Ask),
}

/// What a changed setting lets you hear (Java plays it with every click): the ping or bag sound switched, the
/// volume (with the PM ping), the startup or item sound chosen.
fn preview(key: &str, value: &str) -> Option<String> {
    let file = match key {
        "chatPing" => "pm.wav",
        "chatPingParty" => "party.wav",
        "chatPingGuild" => "guild.wav",
        "whiteBagSound" => "whitebag.wav",
        "orangeBagSound" => "orangebag.wav",
        "redBagSound" => "redbag.wav",
        "goldBagSound" => "goldbag.wav",
        "eggBagSound" => "eggbag.wav",
        "blueBagSound" => "bluebag.wav",
        "tradePing" => "trade.wav",
        "soundVolume" => "pm.wav",
        "dupeAlertVolume" => return Some("dupe:alert".into()),
        "startupSound" => return Some(format!("startup:{value}")),
        k => {
            let item = k.strip_suffix("Volume").unwrap_or(k);
            return ITEM_SOUNDS.iter().any(|(s, _, _)| s.key == item).then(|| format!("item:{item}"));
        }
    };
    Some(file.into())
}

fn bool_prop(props: &Properties, key: &str, by_default: bool) -> bool {
    props.get(key).map_or(by_default, |v| v == "true")
}

/// A Java `JSlider` as the app's theme draws it: a thin track, gold up to the round thumb.
pub fn slider(painter: &egui::Painter, p: &Palette, x: f32, cy: f32, w: f32, frac: f32) {
    let track = Rect::from_min_max(pos2(x + 15.0, cy - 1.5), pos2(x + w - 15.0, cy + 1.5));
    painter.rect_filled(track, 1.5, p.line);
    let tx = track.left() + frac.clamp(0.0, 1.0) * track.width();
    painter.rect_filled(Rect::from_min_max(track.min, pos2(tx, track.bottom())), 1.5, Color32::from_rgb(0xE8, 0xB8, 0x3A));
    painter.circle_filled(pos2(tx, cy), 9.0, Color32::from_rgb(0xE8, 0xB8, 0x3A));
}

/// A check box with its text (Java `JCheckBox`); gives its right edge.
fn check(painter: &egui::Painter, p: &Palette, x: f32, cy: f32, label: &str, on: bool) -> Rect {
    let b = pixel_check(painter, p, pos2(x, cy - 9.5), on);
    if label.is_empty() {
        return b;
    }
    b.union(jtext::draw(painter, pos2(b.right() + 6.0, cy), Align2::LEFT_CENTER, label, &text(18.0), p.ink))
}

/// A button at its left edge, centred on `cy`; gives its rect.
fn button(ui: &Ui, p: &Palette, x: f32, cy: f32, label: &str) -> (Rect, bool) {
    // FlatLaf's buttons are at least 72 (x 1.5) wide
    let w = (jtext::width(ui.painter(), &label.to_uppercase(), &small()) + 32.0).max(108.0);
    let r = Rect::from_min_size(pos2(x, cy - 18.0), vec2(w, 36.0));
    let clicked = crate::inventory::button(ui, p, r, label, false, &format!("{label}-{x}-{cy}"));
    (r, clicked)
}

/// A drop-down (Java `JComboBox`) showing one entry.
fn combo(painter: &egui::Painter, p: &Palette, x: f32, cy: f32, w: f32, shown: &str) -> Rect {
    let r = Rect::from_min_size(pos2(x, cy - 16.0), vec2(w, 32.0));
    painter.rect(r, 0.0, p.paper, Stroke::new(1.0, p.line), StrokeKind::Inside);
    jtext::draw(painter, pos2(r.left() + 8.0, cy), Align2::LEFT_CENTER, shown, &text(18.0), p.ink);
    let ax = r.right() - 16.0;
    painter
        .add(egui::Shape::line(vec![pos2(ax - 5.0, cy - 2.5), pos2(ax, cy + 2.5), pos2(ax + 5.0, cy - 2.5)], Stroke::new(1.5, p.ink_soft)));
    r
}

/// Behind an item sound's name: down (red) when the item broke, up (green) when it is charged again (14 x 18).
fn arrow(painter: &egui::Painter, at: egui::Pos2, up: bool) {
    let color = if up { Color32::from_rgb(0x4C, 0xAF, 0x50) } else { Color32::from_rgb(0xE0, 0x53, 0x3D) };
    let pts = [(7.0, 1.0), (13.0, 8.0), (9.5, 8.0), (9.5, 17.0), (4.5, 17.0), (4.5, 8.0), (1.0, 8.0)];
    let pts: Vec<egui::Pos2> = pts.iter().map(|(x, y)| if up { at + vec2(*x, *y) } else { at + vec2(14.0 - x, 18.0 - y) }).collect();
    // the head and the shaft as two convex parts
    painter.add(egui::Shape::convex_polygon(vec![pts[0], pts[1], pts[6]], color, Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(vec![pts[2], pts[3], pts[4], pts[5]], color, Stroke::NONE));
    let dark = Color32::from_rgb((color.r() as f32 * 0.49) as u8, (color.g() as f32 * 0.49) as u8, (color.b() as f32 * 0.49) as u8);
    painter.add(egui::Shape::closed_line(pts, Stroke::new(1.0, dark)));
}

/// The settings' sections, in their order (the Settings tab shows them all, the account bar one at a time).
pub const SECTIONS: [&str; 8] =
    ["Sound & Pings", "Startup Sound", "Item Sounds", "Ping Lists", "Loot Filter", "Theme", "Logging", "Newcomer's Guide"];

pub fn show(ui: &mut Ui, c: &mut Ctx) {
    let p = *c.p;
    let props = c.props;
    let data = c.app.world.data();
    let icons = &mut *c.icons;
    let asks = &mut *c.asks;
    let all = ui.max_rect();
    let zones = std::cell::RefCell::new(Vec::<Zone>::new());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(all));
    egui::ScrollArea::vertical().id_salt("settings").show(&mut child, |ui| {
        let top = ui.cursor().min;
        let x0 = top.x + 8.0;
        let w = ui.available_width() - 16.0;
        let mut y = top.y + 8.0;
        for name in SECTIONS {
            let y0 = y;
            y += widgets::section_box(
                ui,
                &p,
                pos2(x0, y),
                w,
                name,
                fixed::GOLD,
                |_, _| {},
                |ui, r| body(ui, &p, props, data, icons, name, r, &zones),
            );
            if name == "Item Sounds" {
                crate::guide::mark(ui, "settings.itemSounds", Rect::from_min_size(pos2(x0, y0), vec2(w, y - y0)));
            }
        }
        ui.allocate_exact_size(vec2(w + 16.0, y - top.y), egui::Sense::hover());
        answer(ui, asks, zones.take());
    });
}

/// One section's contents (the account bar's settings): drawn from `r`'s top left within its width; its height.
pub fn section_body(ui: &mut Ui, c: &mut Ctx, name: &str, r: Rect) -> f32 {
    let p = *c.p;
    let zones = std::cell::RefCell::new(Vec::<Zone>::new());
    let h = body(ui, &p, c.props, c.app.world.data(), c.icons, name, r, &zones);
    answer(ui, c.asks, zones.take());
    h
}

/// The clicks on what was painted: settings saved (and the sound a setting is about played, as Java does on every
/// click), sounds played, things asked.
fn answer(ui: &Ui, asks: &mut Vec<crate::window::Ask>, zones: Vec<Zone>) {
    let set = |asks: &mut Vec<crate::window::Ask>, k: &str, v: &str| {
        asks.push(crate::window::Ask::Set(k.to_string(), v.to_string()));
        if let Some(sound) = preview(k, v) {
            asks.push(crate::window::Ask::Play(sound));
        }
    };
    for (k, z) in zones.into_iter().enumerate() {
        match z {
            Zone::Now(key, value) => set(asks, &key, &value),
            Zone::Play(what) => asks.push(crate::window::Ask::Play(what)),
            Zone::Ask(a) => asks.push(a),
            Zone::Set(rect, key, value) => {
                if ui.interact(rect, ui.scope_id().with(("set", k)), egui::Sense::click()).clicked() {
                    set(asks, &key, &value);
                }
            }
            Zone::SetAll(rect, sets) => {
                if ui.interact(rect, ui.scope_id().with(("set", k)), egui::Sense::click()).clicked() {
                    for (key, value) in sets {
                        set(asks, &key, &value);
                    }
                }
            }
            Zone::Slider(rect, key, from, to, min, max) => {
                let resp = ui.interact(rect, ui.scope_id().with(("slider", &key)), egui::Sense::click_and_drag());
                if (resp.clicked() || resp.drag_stopped())
                    && let Some(pos) = resp.interact_pointer_pos()
                {
                    let f = ((pos.x - from) / (to - from)).clamp(0.0, 1.0);
                    let v = min + (f * (max - min) as f32).round() as i32;
                    set(asks, &key, &v.to_string());
                }
            }
        }
    }
}

/// Toggle buttons as rows that fit `w` (one row when they do): the clicked one, and the rows' height.
fn segmented_rows(ui: &Ui, p: &Palette, at: egui::Pos2, w: f32, labels: &[&str], sel: usize) -> (Option<usize>, f32) {
    let painter = ui.painter();
    let mut rows: Vec<std::ops::Range<usize>> = Vec::new();
    let mut start = 0;
    for i in 1..=labels.len() {
        if i == labels.len() || widgets::segmented_width(painter, &labels[start..=i], true) > w {
            rows.push(start..i);
            start = i;
        }
    }
    let mut clicked = None;
    for (k, row) in rows.iter().enumerate() {
        let y = at.y + k as f32 * (36.0 + 6.0);
        let local = if row.contains(&sel) { sel - row.start } else { usize::MAX };
        if let Some(i) = widgets::segmented(ui, p, pos2(at.x, y), 36.0, &labels[row.clone()], local, true, &[]) {
            clicked = Some(row.start + i);
        }
    }
    (clicked, rows.len() as f32 * (36.0 + 6.0) - 6.0)
}

/// A section's contents from `r`'s top left, within its width (a narrow one, as the account bar's, stacks and wraps
/// what the tab's wide one puts side by side); its height. The clicks are found as `zones`, answered after.
#[allow(clippy::too_many_arguments)]
fn body(
    ui: &mut Ui,
    p: &Palette,
    props: &Properties,
    data: &lg_gamedata::GameData,
    icons: &mut crate::icons::Icons,
    name: &str,
    r: Rect,
    zones: &std::cell::RefCell<Vec<Zone>>,
) -> f32 {
    let p = *p;
    let f = text(18.0);
    let painter = ui.painter().clone();
    let ctx = ui.ctx().clone();
    let row_h = 36.0 + 8.0;
    let x = r.left() + 1.0;
    let right = r.right() + 1.0;
    // the width the tab's layout always had (its content and the 1 px beside it)
    let w = r.width() + 2.0;
    // a hint: FlowLayout's 6 px in and 4 above and below, wrapped where the room ends
    let hint =
        |painter: &egui::Painter, x: f32, y: f32, t: &str| widgets::wrapped(painter, pos2(x + 6.0, y + 2.0), t, &f, w - 12.0, p.ink) + 4.0;
    // check boxes in up to three columns (as many as fit)
    let grid_rows = |painter: &egui::Painter,
                     x: f32,
                     y: f32,
                     w: f32,
                     items: &[(String, bool, Option<i32>, &str)],
                     icons: &mut crate::icons::Icons|
     -> f32 {
        let cols = (((w - 12.0) + 24.0) / (190.0 + 24.0)).floor().clamp(1.0, 3.0) as usize;
        let cw = ((w - 12.0 - (cols as f32 - 1.0) * 24.0) / cols as f32).floor();
        let ch = 26.0;
        for (i, (label, on, bag, key)) in items.iter().enumerate() {
            let cx = x + 6.0 + (i % cols) as f32 * (cw + 24.0);
            let cy = y + 4.0 + (i / cols) as f32 * (ch + 4.0) + ch / 2.0;
            zones.borrow_mut().push(Zone::Set(
                Rect::from_min_size(pos2(cx, cy - ch / 2.0), vec2(cw, ch)),
                key.to_string(),
                (!on).to_string(),
            ));
            match bag {
                None => {
                    check(painter, &p, cx, cy, label, *on);
                }
                Some(id) => {
                    let r = check(painter, &p, cx + 2.0, cy, "", *on);
                    let ix = r.right() + 2.0 + 6.0;
                    if let Some(t) = icons.object(&ctx, data, *id, 22) {
                        painter.image(
                            t.id(),
                            Rect::from_min_size(pos2(ix, cy - 11.0), vec2(22.0, 22.0)),
                            crate::detail::uv(),
                            Color32::WHITE,
                        );
                    }
                    jtext::draw(painter, pos2(ix + 22.0 + 6.0, cy), Align2::LEFT_CENTER, label, &f, p.ink);
                }
            }
        }
        let rows = items.len().div_ceil(cols) as f32;
        4.0 + rows * ch + (rows - 1.0) * 4.0 + 8.0
    };
    let mut ty = r.top();
    match name {
        "Sound & Pings" => {
            // the one volume, and the duplicated dungeon alert's share of it
            let label_w = ["Volume", "Dupe alert"].iter().map(|l| jtext::width(&painter, l, &f)).fold(0.0, f32::max);
            for (label, key, by_default) in [("Volume", "soundVolume", DEFAULT_VOLUME), ("Dupe alert", "dupeAlertVolume", 100)] {
                let cy = ty + 4.0 + 15.0;
                jtext::draw(&painter, pos2(x + 6.0, cy), Align2::LEFT_CENTER, label, &f, p.ink);
                let vol = props.get(key).and_then(|v| v.parse::<i32>().ok()).unwrap_or(by_default);
                let sx = x + 6.0 + label_w + 6.0 + 24.0 + 6.0;
                let sw = (right - 6.0 - sx).min(300.0);
                slider(&painter, &p, sx, cy, sw, vol as f32 / 100.0);
                zones.borrow_mut().push(Zone::Slider(
                    Rect::from_min_size(pos2(sx, cy - 15.0), vec2(sw, 30.0)),
                    key.into(),
                    sx + 15.0,
                    sx + sw - 15.0,
                    0,
                    100,
                ));
                ty += 30.0 + 8.0;
            }
            let toggles = [
                ("PM ping", "chatPing", false),
                ("Party ping", "chatPingParty", false),
                ("Guild ping", "chatPingGuild", false),
                ("White bag", "whiteBagSound", true),
                ("Orange bag", "orangeBagSound", true),
                ("Red bag", "redBagSound", false),
                ("Gold bag", "goldBagSound", false),
                ("Egg bag", "eggBagSound", false),
                ("Blue bag", "blueBagSound", false),
                ("Trade", "tradePing", false),
            ];
            let items: Vec<(String, bool, Option<i32>, &str)> =
                toggles.iter().map(|(l, k, d)| (l.to_string(), bool_prop(props, k, *d), None, *k)).collect();
            ty += grid_rows(&painter, x, ty, w, &items, icons);
        }
        "Startup Sound" => {
            ty += hint(&painter, x, ty, "Played once when Loot Gobbler opens.");
            let saved = props.get("startupSound").filter(|s| STARTUP_IDS.contains(s)).unwrap_or("goldbag");
            let sel = STARTUP_IDS.iter().position(|s| *s == saved).unwrap_or(5);
            let play_w = 108.0 + 20.0;
            let one_row = widgets::segmented_width(&painter, &STARTUP_LABELS, true) + play_w <= w - 12.0;
            let room = if one_row { w - 12.0 } else { w - 12.0 - 0.0 };
            let (clicked, h) = segmented_rows(ui, &p, pos2(x + 6.0, ty + 4.0), room, &STARTUP_LABELS, sel);
            if let Some(i) = clicked {
                zones.borrow_mut().push(Zone::Now("startupSound".into(), STARTUP_IDS[i].into()));
            }
            if one_row {
                let sw = widgets::segmented_width(&painter, &STARTUP_LABELS, true);
                if button(ui, &p, x + 6.0 + sw + 6.0 + 8.0 + 6.0, ty + 4.0 + 18.0, "Play").1 {
                    zones.borrow_mut().push(Zone::Play(format!("startup:{saved}")));
                }
                ty += row_h;
            } else {
                ty += 4.0 + h + 8.0;
                if button(ui, &p, x + 6.0, ty + 18.0, "Play").1 {
                    zones.borrow_mut().push(Zone::Play(format!("startup:{saved}")));
                }
                ty += row_h;
            }
        }
        "Item Sounds" => {
            // narrow: the volume on a line of its own, the buttons on as many lines as they need
            let narrow = w < 640.0;
            for (k, (s, when, up)) in ITEM_SOUNDS.iter().enumerate() {
                if k > 0 {
                    ty += 14.0;
                }
                let head_h = 30.0 + 8.0;
                let cy = ty + head_h / 2.0;
                let tf = text(20.0);
                let nr = jtext::draw_bold(&painter, pos2(x + 6.0, cy), Align2::LEFT_CENTER, s.item, &tf, fixed::GOLD);
                let mut ix = nr.right() + 6.0;
                let items: Vec<i32> = match s.key {
                    "amuletSoundFile" | "amuletReadySoundFile" => vec![data.amulets.restoration],
                    "refinerySoundFile" => vec![REFINERY],
                    "alienSoundFile" => vec![ALIEN_GENERATOR],
                    _ => MATRICES.to_vec(),
                };
                for id in items.into_iter().filter(|id| *id >= 0) {
                    if let Some(t) = icons.fitted(ui.ctx(), data, id, 40, 24) {
                        painter.image(
                            t.id(),
                            Rect::from_min_size(pos2(ix, cy - 12.0), vec2(24.0, 24.0)),
                            crate::detail::uv(),
                            Color32::WHITE,
                        );
                    }
                    if let Some(n) = data.object_name(id) {
                        widgets::tip(ui, Rect::from_min_size(pos2(ix, cy - 12.0), vec2(24.0, 24.0)), ("sound-item", k, id), n);
                    }
                    ix += 24.0 + 2.0;
                }
                if let Some(up) = up {
                    arrow(&painter, pos2(ix + 2.0, cy - 9.0), *up);
                    let t = if *up { "Recharged" } else { "Broken" };
                    widgets::tip(ui, Rect::from_min_size(pos2(ix + 2.0, cy - 9.0), vec2(14.0, 18.0)), ("sound-arrow", k), t);
                }
                // the volume: at the right of the name (wide), or on its own line under it (narrow)
                let vol = s.volume(props);
                let lt = format!("{vol}%");
                let lw = jtext::width(&painter, "100%", &f) + 4.0;
                let vy = if narrow { ty + head_h + 16.0 } else { cy };
                let lx = right - 6.0 - lw;
                jtext::draw(&painter, pos2(lx, vy), Align2::LEFT_CENTER, &lt, &f, p.ink);
                let sx = lx - 6.0 - 150.0;
                slider(&painter, &p, sx, vy, 150.0, vol as f32 / 100.0);
                let sr = Rect::from_min_size(pos2(sx, vy - 15.0), vec2(150.0, 30.0));
                widgets::tip(ui, sr, ("sound-volume", k), "Volume of this sound");
                zones.borrow_mut().push(Zone::Slider(sr, format!("{}Volume", s.key), sx + 15.0, sx + 135.0, 0, 100));
                if narrow {
                    jtext::draw(&painter, pos2(x + 6.0, vy), Align2::LEFT_CENTER, "Volume", &f, p.ink);
                    ty += head_h + 32.0 + 4.0;
                } else {
                    jtext::draw(&painter, pos2(sx - 6.0, cy), Align2::RIGHT_CENTER, "Volume", &f, p.ink);
                    ty += head_h;
                }
                ty += hint(&painter, x, ty, when);
                // the bundled sounds, what is chosen, Play, Choose..., Default, Off (onto the next line where they
                // do not fit)
                let mut cy = ty + row_h / 2.0;
                let mut bx = x + 6.0;
                if s.builtins.len() > 1 {
                    let cw = s.builtins.iter().map(|b| jtext::width(&painter, b, &f)).fold(0.0, f32::max) + 62.0;
                    let shown = match (s.setting(props) == "off", s.builtin(props)) {
                        (false, Some(b)) => s.builtins[b],
                        _ => "",
                    };
                    let cr = combo(&painter, &p, bx, cy, cw, shown);
                    // a click opens the list of the bundled sounds under it; one picked is kept (and heard), a click
                    // anywhere else closes it
                    let id = egui::Id::unique("sound-combo").with(s.key);
                    let resp = ui.interact(cr, id, egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                    if resp.hovered() {
                        painter.rect_stroke(cr, 0.0, Stroke::new(1.0, p.gold_hover), StrokeKind::Inside);
                    }
                    let open_id = id.with("open");
                    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
                    if resp.clicked() {
                        open = !open;
                    }
                    if open {
                        let picked = s.builtin(props).filter(|_| s.setting(props) != "off");
                        let list = egui::Area::new(id.with("list"))
                            .order(egui::Order::Foreground)
                            .fixed_pos(pos2(cr.left(), cr.bottom() + 2.0))
                            .show(ui.ctx(), |ui| {
                                egui::Frame::NONE.fill(p.paper).stroke(Stroke::new(1.0, p.gold)).show(ui, |ui| {
                                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                                    for (bi, b) in s.builtins.iter().enumerate() {
                                        let (r, rr) = ui.allocate_exact_size(vec2(cw, 30.0), egui::Sense::click());
                                        let rr = rr.on_hover_cursor(egui::CursorIcon::PointingHand);
                                        if rr.hovered() {
                                            ui.painter().rect_filled(r, 0.0, p.gold.gamma_multiply(0.18));
                                        }
                                        let ink = if picked == Some(bi) { p.gold } else { p.ink };
                                        jtext::draw(ui.painter(), pos2(r.left() + 8.0, r.center().y), Align2::LEFT_CENTER, b, &f, ink);
                                        if rr.clicked() {
                                            zones.borrow_mut().push(Zone::Now(s.key.into(), format!("builtin:{b}")));
                                            open = false;
                                        }
                                    }
                                });
                            });
                        if open && !resp.clicked() && ui.input(|i| i.pointer.any_click()) && !list.response.contains_pointer() {
                            open = false;
                        }
                    }
                    ui.data_mut(|d| d.insert_temp(open_id, open));
                    bx = cr.right() + 6.0 + 8.0 + 6.0;
                }
                let cur = s.current(props);
                let cur = widgets::fit(&painter, &cur, &f, (right - 6.0 - bx).max(40.0));
                let cr = jtext::draw(&painter, pos2(bx, cy), Align2::LEFT_CENTER, &cur, &f, p.ink);
                let file = s.setting(props);
                if file.contains('/') || file.contains('\\') {
                    widgets::tip(ui, cr, ("sound-file", k), file);
                }
                bx = cr.right() + 6.0 + 12.0 + 6.0;
                for b in ["Play", "Choose...", "Default", "Off"] {
                    let bw = (jtext::width(&painter, &b.to_uppercase(), &small()) + 32.0).max(108.0);
                    if bx + bw > right - 6.0 {
                        ty += row_h;
                        cy += row_h;
                        bx = x + 6.0;
                    }
                    let (br, clicked) = button(ui, &p, bx, cy, b);
                    if clicked && b == "Choose..." {
                        zones.borrow_mut().push(Zone::Ask(crate::window::Ask::Choose {
                            key: s.key.into(),
                            title: format!("Sound for the {}", s.item),
                            folder: false,
                        }));
                    } else if clicked && b == "Play" {
                        zones.borrow_mut().push(Zone::Play(format!("item:{}", s.key)));
                    } else if clicked && b == "Default" {
                        zones.borrow_mut().push(Zone::Now(s.key.into(), String::new()));
                    } else if clicked && b == "Off" {
                        zones.borrow_mut().push(Zone::Now(s.key.into(), "off".into()));
                    }
                    bx = br.right() + 6.0;
                }
                ty += row_h;
            }
        }
        "Ping Lists" => {
            ty += hint(&painter, x, ty, "Play a sound when chat, items, enchants, entities or dungeons match your lists.");
            let gw = w - 12.0;
            let cols = ((gw + 8.0) / (170.0 + 8.0)).floor().clamp(1.0, 3.0) as usize;
            let cw = ((gw - (cols as f32 - 1.0) * 8.0) / cols as f32).floor();
            let names = ["Chat pings...", "Item pings...", "Enchant pings...", "Entity pings...", "Dungeon pings...", "Ping sounds..."];
            for (i, b) in names.iter().enumerate() {
                let bx = x + 6.0 + (i % cols) as f32 * (cw + 8.0);
                let by = ty + 4.0 + (i / cols) as f32 * (36.0 + 6.0);
                if crate::inventory::button(ui, &p, Rect::from_min_size(pos2(bx, by), vec2(cw, 36.0)), b, false, b) {
                    zones.borrow_mut().push(Zone::Ask(crate::window::Ask::OpenDialog(i)));
                }
            }
            let rows = names.len().div_ceil(cols) as f32;
            ty += 4.0 + rows * 36.0 + (rows - 1.0) * 6.0 + 4.0;
        }
        "Loot Filter" => {
            ty += hint(&painter, x, ty, "Which loot-bag colours appear in the logger.");
            let bags = [
                ("White bags", 1292, "filterWhiteBag", true),
                ("Orange bags", 1295, "filterOrangeBag", true),
                ("Red bags", 1708, "filterRedBag", true),
                ("Gold bags", 1294, "filterGoldBag", true),
                ("Egg bags", 1288, "filterEggBag", false),
                ("Blue bags", 1291, "filterBlueBag", false),
                ("Teal bags", 1289, "filterTealBag", true),
                ("Purple bags", 1287, "filterPurpleBag", false),
                ("Pink bags", 1286, "filterPinkBag", false),
                ("Brown bags", 1280, "filterBrownBag", false),
            ];
            let items: Vec<(String, bool, Option<i32>, &str)> =
                bags.iter().map(|(l, id, k, d)| (l.to_string(), bool_prop(props, k, *d), Some(*id), *k)).collect();
            ty += grid_rows(&painter, x, ty, w, &items, icons);
        }
        "Theme" => {
            let saved = props.get("theme");
            let key = crate::theme::THEMES.iter().find(|t| Some(t.0) == saved).map_or("treasureHoard", |t| t.0);
            let labels: Vec<&str> = crate::theme::THEMES.iter().map(|t| t.1).collect();
            let sel = crate::theme::THEMES.iter().position(|t| t.0 == key).unwrap_or(2);
            let (clicked, h) = segmented_rows(ui, &p, pos2(x, ty), w, &labels, sel);
            if let Some(i) = clicked {
                zones.borrow_mut().push(Zone::Now("theme".into(), crate::theme::THEMES[i].0.into()));
            }
            ty += h;
        }
        "Logging" => {
            ty += hint(
                &painter,
                x,
                ty,
                "Writes what the app reports, errors included, to one file per day. View and export them under Info > Logs.",
            );
            let on = props.get("logging") == Some("true");
            let cr = check(&painter, &p, x + 6.0, ty + 4.0 + 13.0, "Write log files", on);
            zones.borrow_mut().push(Zone::Set(cr, "logging".into(), (!on).to_string()));
            ty += 26.0 + 8.0;
            let cy = ty + row_h / 2.0;
            let dir = props
                .get("logDir")
                .map(str::to_string)
                .unwrap_or_else(|| std::env::current_dir().unwrap_or_default().join("logs").display().to_string());
            let lr = jtext::draw(&painter, pos2(x + 6.0, cy), Align2::LEFT_CENTER, "Folder", &f, p.ink);
            // the buttons after the folder, or on the next line where they do not fit
            let buttons_w = 2.0 * 108.0 + 6.0;
            let dx = lr.right() + 6.0 + 12.0 + 6.0;
            let together = dx + jtext::width(&painter, &dir, &f) + 20.0 + buttons_w <= right - 6.0;
            let shown = if together { dir.clone() } else { widgets::fit(&painter, &dir, &f, right - 6.0 - dx) };
            let dr = jtext::draw(&painter, pos2(dx, cy), Align2::LEFT_CENTER, &shown, &f, p.ink);
            if shown != dir {
                widgets::tip(ui, dr, "log-dir", &dir);
            }
            let (bx, by) = if together { (dr.right() + 6.0 + 8.0 + 6.0, cy) } else { (x + 6.0, cy + row_h) };
            let (b, change) = button(ui, &p, bx, by, "Change...");
            if change {
                zones.borrow_mut().push(Zone::Ask(crate::window::Ask::Choose {
                    key: "logDir".into(),
                    title: "Folder for log files".into(),
                    folder: true,
                }));
            }
            if button(ui, &p, b.right() + 6.0, by, "Default").1 {
                zones
                    .borrow_mut()
                    .push(Zone::Now("logDir".into(), std::env::current_dir().unwrap_or_default().join("logs").display().to_string()));
            }
            ty += row_h + if together { 0.0 } else { row_h };
            let cy = ty + (32.0 + 8.0) / 2.0;
            let keep = props.get("logKeepDays").and_then(|v| v.parse::<i32>().ok()).map_or(14, |v| v.max(0));
            let lr = jtext::draw(&painter, pos2(x + 6.0, cy), Align2::LEFT_CENTER, "Keep logs for", &f, p.ink);
            let sr = Rect::from_min_size(pos2(lr.right() + 6.0 + 12.0 + 6.0, cy - 15.0), vec2(100.0, 30.0));
            painter.rect(sr, 0.0, p.paper, Stroke::new(1.0, p.line), StrokeKind::Inside);
            jtext::draw(&painter, pos2(sr.right() - 26.0 - 6.0, cy), Align2::RIGHT_CENTER, &keep.to_string(), &f, p.ink);
            let ar = Rect::from_min_max(pos2(sr.right() - 24.0, sr.top()), sr.max);
            painter.rect_stroke(ar, 0.0, Stroke::new(1.0, p.line), StrokeKind::Inside);
            let (ax, ay) = (ar.center().x, ar.center().y);
            painter.add(egui::Shape::line(
                vec![pos2(ax - 4.0, ay - 2.0), pos2(ax, ay - 6.0), pos2(ax + 4.0, ay - 2.0)],
                Stroke::new(1.2, p.ink_soft),
            ));
            painter.add(egui::Shape::line(
                vec![pos2(ax - 4.0, ay + 2.0), pos2(ax, ay + 6.0), pos2(ax + 4.0, ay + 2.0)],
                Stroke::new(1.2, p.ink_soft),
            ));
            let days = widgets::fit(&painter, "days   (0 = keep all logs)", &f, (right - 6.0 - sr.right() - 6.0).max(30.0));
            let hr = jtext::draw(&painter, pos2(sr.right() + 6.0, cy), Align2::LEFT_CENTER, &days, &f, fixed::MUTED);
            // the spinner's arrows: one day more or less (0 to 3650, Java's)
            let up_r = Rect::from_min_max(ar.min, pos2(ar.right(), ar.center().y));
            let down_r = Rect::from_min_max(pos2(ar.left(), ar.center().y), ar.max);
            zones.borrow_mut().push(Zone::Set(up_r, "logKeepDays".into(), (keep + 1).min(3650).to_string()));
            zones.borrow_mut().push(Zone::Set(down_r, "logKeepDays".into(), (keep - 1).max(0).to_string()));
            let keep_tip = "Older log files are deleted when the app starts and at midnight (0 = keep all logs). Default: 14 days.";
            widgets::tip(ui, Rect::from_min_max(lr.min, hr.max), "keep-logs", keep_tip);
            ty += 32.0 + 8.0;
        }
        "Newcomer's Guide" => {
            ty += hint(&painter, x, ty, "The tour through Loot Gobbler. Info > Newcomer's Guide starts the quick tour at any time.");
            let next = props.get("guideDoneVersion") != Some("2");
            let label = widgets::fit(&painter, "Show the whole guide on the next start, as if never seen", &f, right - 6.0 - x - 40.0);
            let cr = check(&painter, &p, x + 6.0, ty + 4.0 + 13.0, &label, next);
            widgets::tip(
                ui,
                cr,
                "guide-next",
                "Show the whole guide on the next start, as if never seen. Switches off by itself once the guide was finished or skipped",
            );
            // Java `setOnNextStart`: on, it starts from the beginning
            let mut sets = vec![("guideDoneVersion".to_string(), if next { "2".to_string() } else { String::new() })];
            if !next {
                sets.push(("guideActive".into(), "false".into()));
                sets.push(("guideStep".into(), "0".into()));
            }
            zones.borrow_mut().push(Zone::SetAll(cr, sets));
            ty += 26.0 + 8.0;
        }
        _ => {}
    }
    ty - r.top() + 2.0
}
