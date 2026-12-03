//! The Game Modes tab (Java: `GameModesView`, `RuleChips`): the categories (PPE, UPE) on the left; on the right the
//! chosen one: for a UPE its variant, the guild version and no-pet switches, the rules at a glance and in full, and
//! your characters playing it, able to start a run, or that lost theirs.

use crate::jtext;
use crate::profile::{Ctx, num};
use crate::theme::{Palette, fixed, mix};
use crate::widgets::{self, brighter, small, text, wrapped};
use egui::{Align2, Color32, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use lg_app::upe::{self, CATEGORY_INFO, GUILD_RULES, NO_PET_RULES, OWN_RULES, PREREQUISITE, UPE_VARIANTS};

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

pub struct GameModesView {
    pub category: String,
    pub variant: String,
    pub guild: bool,
    pub no_pet: bool,
    /// The wizard for a new run, while open.
    pub wizard: Option<crate::game_mode_wizard::Wizard>,
    /// C-UPE: the class looked at (None: the focused character's, else Priest) and its colour group picked (its
    /// place in `GROUPS`).
    pub colour: usize,
    /// C-UPE: a colour of your own (its place in `GROUPS` one past the last): its hue and how close an item must be.
    pub own_hue: f32,
    pub own_within: f32,
    pub class: Option<i32>,
}

impl Default for GameModesView {
    fn default() -> Self {
        GameModesView {
            category: "UPE".into(),
            variant: "UPE".into(),
            guild: false,
            no_pet: false,
            wizard: None,
            colour: 0,
            own_hue: 200.0,
            own_within: 20.0,
            class: None,
        }
    }
}

/// A rule tag (Java `RuleChips.Chip`): words, fill, edge, ink, allowed, and the shiny star.
pub(crate) struct Chip {
    text: &'static str,
    fill: Color32,
    edge: Color32,
    ink: Color32,
    allowed: bool,
    sparkle: bool,
}

fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn chip(text: &'static str, fill: u32, ink: Color32, allowed: bool) -> Chip {
    let f = rgb(fill);
    Chip { text, fill: f, edge: brighter(f), ink, allowed, sparkle: false }
}

/// What the loadout of a run in this mode may hold (Java `RuleChips.loadout`).
pub(crate) fn loadout_chips(mode: &str) -> Vec<Chip> {
    let (ut, st, tiered, divine) = (0x8E4FD0, 0xD9A21B, 0x5F6B7A, 0xF2C232);
    let w = Color32::WHITE;
    let st_ink = rgb(0x3A2604);
    let mut l = match upe::kind(mode) {
        upe::CUPE => vec![chip("UT of one colour group", ut, w, true), chip("ST", st, st_ink, false), chip("Tiered", tiered, w, false)],
        "PPE" => vec![chip("Tiered", tiered, w, true), chip("UT", ut, w, true), chip("ST", st, st_ink, true)],
        "PUPE" => vec![chip("UT", ut, w, true), chip("ST", st, st_ink, false), chip("Tiered", tiered, w, false)],
        "STPE" => vec![chip("ST", st, st_ink, true), chip("UT", ut, w, false), chip("Tiered", tiered, w, false)],
        "ShinyUPE" => vec![
            Chip { text: "UT", fill: rgb(0xFFC8E0), edge: w, ink: rgb(0x3A2350), allowed: true, sparkle: true },
            chip("ST", st, st_ink, false),
            chip("Tiered", tiered, w, false),
        ],
        "DivinePE" => vec![chip("Divine", divine, rgb(0x4A2E00), true), chip("Common to Legendary", tiered, w, false)],
        _ => vec![chip("UT", ut, w, true), chip("ST", st, st_ink, true), chip("Tiered", tiered, w, false)],
    };
    let darker =
        |c: Color32| Color32::from_rgb((f32::from(c.r()) * 0.7) as u8, (f32::from(c.g()) * 0.7) as u8, (f32::from(c.b()) * 0.7) as u8);
    let t0 = darker(rgb(tiered));
    l.push(Chip { text: "T0 start gear", fill: t0, edge: brighter(t0), ink: w, allowed: true, sparkle: false });
    l
}

/// Where what it equips may come from (Java `RuleChips.sources`).
pub(crate) fn source_chips(guild: bool) -> Vec<Chip> {
    let w = Color32::WHITE;
    vec![
        chip("Own drops", 0x3C9347, w, true),
        chip("Vault", 0x4D5A3A, w, false),
        if guild { chip("Guild trades", 0xB07D0A, w, true) } else { chip("Trades", 0x4D5A3A, w, false) },
        chip("Shop & rewards", 0x4D5A3A, w, false),
    ]
}

/// A row of tags after a caption (Java `RuleChips.row`); gives its height.
pub(crate) fn chip_row(painter: &egui::Painter, at: egui::Pos2, caption: &str, chips: &[Chip]) -> f32 {
    const H: f32 = 28.0;
    const PAD: f32 = 9.0;
    const MARK: f32 = 16.0;
    let f = text(16.0);
    let mut x = at.x + 6.0;
    let y = at.y + 2.0;
    jtext::draw(painter, pos2(x, y + (H + 2.0) / 2.0), Align2::LEFT_CENTER, caption, &f, fixed::MUTED);
    x += 90.0 + 6.0;
    for c in chips {
        let star = if c.sparkle { 14.0 + 4.0 } else { 0.0 };
        let mark = if c.allowed { 6.0 + MARK - 2.0 } else { 0.0 };
        let w = PAD + star + jtext::width(painter, c.text, &f) + mark + PAD;
        let plate = Rect::from_min_size(pos2(x + 0.5, y + 1.0), vec2(w - 1.0, H - 1.0));
        let fade = |col: Color32| if c.allowed { col } else { col.gamma_multiply(0.8) };
        painter.rect_filled(plate, 4.5, fade(c.fill));
        painter.rect_stroke(plate, 4.5, Stroke::new(1.0, fade(c.edge)), StrokeKind::Inside);
        let mut tx = x + PAD;
        if c.sparkle {
            let (cx, cy, r) = (x + PAD + 7.0, plate.center().y, 7.0);
            let k = r * 0.24;
            let pts = vec![
                pos2(cx, cy - r),
                pos2(cx + k, cy - k),
                pos2(cx + r, cy),
                pos2(cx + k, cy + k),
                pos2(cx, cy + r),
                pos2(cx - k, cy + k),
                pos2(cx - r, cy),
                pos2(cx - k, cy - k),
            ];
            painter.add(Shape::closed_line(pts.clone(), Stroke::new(1.4, rgb(0x4B2F8F))));
            painter.add(Shape::convex_polygon(vec![pts[0], pts[2], pts[4], pts[6]], Color32::WHITE, Stroke::NONE));
            tx += 14.0 + 4.0;
        }
        jtext::draw(painter, pos2(tx, plate.center().y), Align2::LEFT_CENTER, c.text, &f, fade(c.ink));
        if c.allowed {
            let (mx, my) = (x + w - 1.0 - PAD + 2.0 - MARK, y + 1.0 + (H - 1.0 - MARK) / 2.0);
            painter.circle_filled(pos2(mx + MARK / 2.0, my + MARK / 2.0), MARK / 2.0, rgb(0x2E8B3E));
            let s = Stroke::new(2.0, Color32::WHITE);
            painter.line_segment([pos2(mx + 4.0, my + 8.5), pos2(mx + 7.0, my + 11.5)], s);
            painter.line_segment([pos2(mx + 7.0, my + 11.5), pos2(mx + 12.0, my + 5.0)], s);
        } else {
            let (a, b) = (pos2(x + 3.0, y + H - 2.0), pos2(x + w - 4.0, y + 3.0));
            painter.line_segment([a, b], Stroke::new(4.6, rgb(0x5A1410)));
            painter.line_segment([a, b], Stroke::new(3.0, rgb(0xFF4A3D)));
        }
        x += w + 6.0;
    }
    H + 2.0 + 4.0
}

fn date(zone: &lg_app::localtime::Zone, t: i64) -> String {
    if t <= 0 {
        return "?".into();
    }
    let l = zone.local_date_time(t);
    format!("{} {} {}", l[8..10].trim_start_matches('0'), MONTHS[l[5..7].parse::<usize>().unwrap_or(1) - 1], &l[11..16])
}

impl GameModesView {
    fn mode(&self) -> String {
        if self.category == "UPE" && self.variant == upe::CUPE {
            // (a colour of your own is only looked at: the mode takes the first group then)
            let groups = &lg_gamedata::colours::GROUPS;
            return upe::with_colour(self.guild, groups.get(self.colour).unwrap_or(&groups[0]));
        }
        upe::with_guild(if self.category == "UPE" { &self.variant } else { &self.category }, self.guild)
    }

    pub fn show(&mut self, ui: &mut Ui, c: &mut Ctx) {
        let p = *c.p;
        let app = c.app;
        let all = ui.max_rect().shrink(8.0);
        let focused = crate::focus::current(app, c.props).map(|(r, _)| r.char_id);
        let mut runs: Vec<&upe::Run> = app.upe.runs.values().collect();
        runs.sort_by_key(|r| r.char_id);
        let alive = |id: i32| app.characters.get(id).is_some_and(|ch| ch.alive);
        // the categories on the left
        let list = Rect::from_min_size(all.min, vec2(290.0, all.height()));
        let mut picked = None;
        let mut open_wizard = false;
        widgets::section(
            ui,
            &p,
            list,
            "Game Modes",
            fixed::GOLD,
            |ui, head| {
                // the plus: a new game mode run, in the wizard (Java `GameModeWizard.plusButton`)
                let r = Rect::from_center_size(pos2(head.right() - 13.0, head.center().y), vec2(26.0, 26.0));
                let resp = ui
                    .interact(r, ui.scope_id().with("new-run"), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Start a new game mode run: pick a mode, then create its character");
                if resp.clicked() {
                    open_wizard = true;
                }
                let painter = ui.painter();
                let green = if resp.hovered() { crate::theme::mix(fixed::GREEN, Color32::WHITE, 0.25) } else { fixed::GREEN };
                painter.rect_filled(r.shrink(1.0), 3.0, green);
                let s = Stroke::new(2.5, Color32::WHITE);
                painter.line_segment([pos2(r.center().x - 5.0, r.center().y), pos2(r.center().x + 5.0, r.center().y)], s);
                painter.line_segment([pos2(r.center().x, r.center().y - 5.0), pos2(r.center().x, r.center().y + 5.0)], s);
            },
            |ui, r| {
                let painter = ui.painter().clone();
                let mut y = r.top() + 8.0;
                for m in &CATEGORY_INFO {
                    let playing = runs
                        .iter()
                        .filter(|x| upe::category(&x.mode) == m.code && x.marked && x.broken.is_none() && alive(x.char_id))
                        .count();
                    let ch = jtext::height(&painter, &text(24.0)).max(jtext::height(&painter, &text(14.0)));
                    let h = 8.0 + 2.0 * ch + 8.0;
                    let er = Rect::from_min_size(pos2(r.left() + 8.0, y), vec2(r.width() - 16.0, h));
                    if m.code == self.category {
                        painter.rect_filled(er, 0.0, mix(p.gold, p.paper, 0.25));
                        painter.rect_stroke(er, 0.0, Stroke::new(2.0, p.gold), StrokeKind::Inside);
                    }
                    jtext::draw(
                        &painter,
                        pos2(er.left() + 10.0, er.top() + 8.0 + ch / 2.0),
                        Align2::LEFT_CENTER,
                        m.code,
                        &text(24.0),
                        p.gold,
                    );
                    jtext::draw(
                        &painter,
                        pos2(er.left() + 10.0, er.top() + 8.0 + ch * 1.5),
                        Align2::LEFT_CENTER,
                        m.name,
                        &text(14.0),
                        p.ink,
                    );
                    if playing > 0 {
                        jtext::draw(
                            &painter,
                            pos2(er.right() - 10.0, er.center().y),
                            Align2::RIGHT_CENTER,
                            &playing.to_string(),
                            &small(),
                            fixed::GREEN,
                        );
                    }
                    if playing > 0 {
                        let cr = Rect::from_min_size(pos2(er.right() - 40.0, er.top()), vec2(40.0, er.height()));
                        widgets::tip(
                            ui,
                            cr,
                            ("playing", m.code),
                            &format!("{playing} character{} playing it", if playing == 1 { "" } else { "s" }),
                        );
                    }
                    widgets::tip(
                        ui,
                        Rect::from_min_max(pos2(er.left(), er.center().y), pos2(er.right() - 40.0, er.bottom())),
                        ("mode-name", m.code),
                        m.summary,
                    );
                    if ui.interact(er, ui.scope_id().with(("mode", m.code)), Sense::click()).clicked() {
                        picked = Some(m.code.to_string());
                    }
                    y += h + 6.0;
                }
            },
        );
        if let Some(m) = picked {
            self.category = m;
        }
        if open_wizard && self.wizard.is_none() {
            self.wizard = Some(crate::game_mode_wizard::Wizard::new());
        }
        // the chosen mode on the right
        let mode = self.mode();
        let info = upe::info(&mode);
        let title = format!(
            "{} · {}{}{}",
            upe::label(&mode),
            if self.guild { "Guild " } else { "" },
            info.name,
            if self.no_pet { " · no pet" } else { "" }
        );
        let detail = Rect::from_min_max(pos2(list.right() + 8.0, all.top()), all.max);
        let cat_summary = CATEGORY_INFO.iter().find(|m| m.code == self.category).map_or(CATEGORY_INFO[1].summary, |m| m.summary);
        let mut variant = None;
        let mut toggles = (self.guild, self.no_pet);
        let icons = &mut *c.icons;
        let category = self.category.clone();
        let cur_variant = self.variant.clone();
        let mut colour = self.colour;
        let mut own = (self.own_hue, self.own_within);
        let mut class = self
            .class
            .or_else(|| crate::focus::current(app, c.props).and_then(|(r, _)| app.characters.get(r.char_id)).map(|ch| ch.class_type));
        widgets::section(
            ui,
            &p,
            detail,
            &title,
            fixed::PURPLE,
            |_, _| {},
            |ui, r| {
                egui::ScrollArea::vertical().id_salt("game-modes").show(ui, |ui| {
                let painter = ui.painter().clone();
                let top = ui.cursor().min;
                let x = top.x + 16.0;
                let mut y = top.y + 12.0;
                let w = 640.0f32.min(r.width() - 32.0 - 12.0);
                y += wrapped(&painter, pos2(x, y), cat_summary, &text(18.0), w, p.ink);
                let heading = |painter: &egui::Painter, y: &mut f32, t: &str| {
                    let r = jtext::draw(painter, pos2(x, *y), Align2::LEFT_TOP, &t.to_uppercase(), &text(18.0), p.gold);
                    *y = r.bottom();
                };
                if category == "UPE" {
                    y += 12.0;
                    heading(&painter, &mut y, "Variant");
                    y += 4.0;
                    let names: Vec<String> = UPE_VARIANTS.iter().map(|v| upe::label(v)).collect();
                    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
                    let sel = UPE_VARIANTS.iter().position(|v| *v == cur_variant).unwrap_or(0);
                    // each variant's name and summary on hover
                    let mut vx = x + 6.0;
                    for (k, v) in UPE_VARIANTS.iter().enumerate() {
                        let vw = widgets::segmented_width(&painter, &refs[k..=k], false);
                        let info = upe::info(v);
                        widgets::tip(ui, Rect::from_min_size(pos2(vx, y), vec2(vw, 36.0)), ("variant", k), &format!("{}: {}", info.name, info.summary));
                        vx += vw;
                    }
                    if let Some(i) = widgets::segmented(ui, &p, pos2(x + 6.0, y), 36.0, &refs, sel, false, &[]) {
                        variant = Some(UPE_VARIANTS[i].to_string());
                    }
                    y += 36.0;
                }
                y += 10.0;
                for (k, label) in [format!("Guild version ({}): trade with Loot Gobbler guild mates on a guild run", upe::label(&upe::with_guild(&mode, true))), "No pet (NPE): the whole run without a pet".to_string()].iter().enumerate() {
                    let on = if k == 0 { toggles.0 } else { toggles.1 };
                    let lh = jtext::height(&painter, &text(15.0)).max(20.0);
                    let bx = Rect::from_min_size(pos2(x + 2.0, y + (lh - 15.0) / 2.0), vec2(15.0, 15.0));
                    painter.rect(bx, 0.0, if on { p.check } else { p.paper }, Stroke::new(1.0, p.line), StrokeKind::Inside);
                    if on {
                        painter.line_segment([pos2(bx.left() + 3.0, bx.center().y), pos2(bx.center().x - 1.0, bx.bottom() - 4.0)], Stroke::new(2.0, p.ink));
                        painter.line_segment([pos2(bx.center().x - 1.0, bx.bottom() - 4.0), pos2(bx.right() - 3.0, bx.top() + 3.0)], Stroke::new(2.0, p.ink));
                    }
                    let tr = jtext::draw(&painter, pos2(x + 24.0, y + lh / 2.0), Align2::LEFT_CENTER, label, &text(15.0), p.ink);
                    if ui.interact(Rect::from_min_max(bx.min, tr.max), ui.scope_id().with(("toggle", k)), Sense::click()).clicked() {
                        if k == 0 {
                            toggles.0 = !toggles.0;
                        } else {
                            toggles.1 = !toggles.1;
                        }
                    }
                    y += lh;
                }
                y += 8.0;
                y += chip_row(&painter, pos2(x, y), "Loadout", &loadout_chips(&mode));
                y += chip_row(&painter, pos2(x, y), "From", &source_chips(toggles.0));
                // the rules in full
                y += 8.0;
                y += wrapped(&painter, pos2(x, y), info.summary, &text(15.0), w, fixed::MUTED);
                if category == "UPE" && cur_variant == upe::CUPE {
                    y += 14.0;
                    y += colour_section(ui, &p, app, icons, &mut colour, &mut own, &mut class, pos2(x, y), r.width() - 32.0 - 12.0);
                }
                y += 12.0;
                heading(&painter, &mut y, "Before a run starts");
                y += wrapped(&painter, pos2(x, y), &format!("•  {PREREQUISITE}"), &text(15.0), w, p.ink);
                if self.no_pet {
                    y += wrapped(&painter, pos2(x, y), "•  It has no pet: the character list shows none following it.", &text(15.0), w, p.ink);
                }
                y += 12.0;
                heading(&painter, &mut y, "Rules");
                for rule in std::iter::once(info.first_rule).chain(OWN_RULES) {
                    y += wrapped(&painter, pos2(x, y), &format!("•  {rule}"), &text(15.0), w, p.ink);
                }
                if upe::guild(&mode) {
                    y += 8.0;
                    heading(&painter, &mut y, "Guild version");
                    for rule in GUILD_RULES {
                        y += wrapped(&painter, pos2(x, y), &format!("•  {rule}"), &text(15.0), w, p.ink);
                    }
                }
                if self.no_pet {
                    y += 8.0;
                    heading(&painter, &mut y, "No pet");
                    for rule in NO_PET_RULES {
                        y += wrapped(&painter, pos2(x, y), &format!("•  {rule}"), &text(15.0), w, p.ink);
                    }
                }
                // the characters: playing, could start, lost
                let mine: Vec<&&upe::Run> = runs.iter().filter(|x| upe::category(&x.mode) == category && app.characters.get(x.char_id).is_some()).collect();
                let playing: Vec<&upe::Run> = mine.iter().filter(|x| x.marked && x.broken.is_none() && alive(x.char_id)).map(|x| **x).collect();
                let could: Vec<&upe::Run> = runs.iter().filter(|x| app.characters.get(x.char_id).is_some() && x.potential() && alive(x.char_id)).copied().collect();
                let lost: Vec<&upe::Run> = mine.iter().filter(|x| x.marked && (x.broken.is_some() || !alive(x.char_id))).map(|x| **x).collect();
                let card_w = r.width() - 32.0 - 12.0;
                for (title, group, empty) in [
                    ("Playing", &playing, Some(format!("No character is playing a {category} run."))),
                    ("Could start", &could, Some("Create a character with the sniffer running and upgrades disabled: it can start a run until it breaks a rule.".to_string())),
                    ("Lost", &lost, None),
                ] {
                    if title == "Lost" && group.is_empty() {
                        continue;
                    }
                    y += 18.0;
                    heading(&painter, &mut y, &format!("{title}{}", if group.is_empty() { String::new() } else { format!("  ({})", group.len()) }));
                    y += 6.0;
                    if group.is_empty()
                        && let Some(e) = &empty
                    {
                        y += wrapped(&painter, pos2(x, y), e, &text(15.0), w, fixed::MUTED);
                    }
                    for run in group.iter() {
                        let ch = app.characters.get(run.char_id).expect("checked");
                        y += card(ui, &p, app, icons, run, ch, &mode, toggles.1, focused, Rect::from_min_size(pos2(x, y), vec2(card_w, 0.0))) + 6.0;
                    }
                }
                ui.allocate_exact_size(vec2(r.width() - 12.0, y + 16.0 - top.y), Sense::hover());
            });
            },
        );
        if let Some(v) = variant {
            self.variant = v;
        }
        self.colour = colour;
        (self.own_hue, self.own_within) = own;
        self.class = class;
        self.guild = toggles.0;
        self.no_pet = toggles.1;
    }
}

/// Your own colour's black and white: below and above the hues (they have none).
const OWN_BLACK: f32 = -1.0;
const OWN_WHITE: f32 = 361.0;

/// Whether an item fits your own colour: black or white (its colours as reviewed have it), or a hue within `within`.
fn own_fits(data: &lg_gamedata::GameData, id: i32, hue: f32, within: f32) -> bool {
    use lg_gamedata::colours::Colour;
    let Some(cs) = data.ut_colours.get(&id) else { return false };
    if hue <= OWN_BLACK {
        return cs.contains(&Colour::Black);
    }
    if hue >= OWN_WHITE {
        return cs.contains(&Colour::White);
    }
    lg_gamedata::colours::near_hue(cs, data.ut_hues.get(&id).map_or(&[][..], |v| v.as_slice()), hue, within)
}

/// C-UPE's items (see [`lg_gamedata::colours::counts`]) by colour group (its place in `GROUPS`) and slot type.
fn colour_pools(data: &lg_gamedata::GameData) -> std::collections::HashMap<(usize, i32), Vec<i32>> {
    let mut out: std::collections::HashMap<(usize, i32), Vec<i32>> = Default::default();
    for (id, cs) in &data.ut_colours {
        if let Some(it) = data.items.item(*id)
            && lg_gamedata::colours::counts(it)
        {
            for (gi, g) in lg_gamedata::colours::GROUPS.iter().enumerate() {
                if g.fits(cs) {
                    out.entry((gi, it.slot_type)).or_default().push(*id);
                }
            }
        }
    }
    for v in out.values_mut() {
        v.sort_unstable();
    }
    out
}

/// C-UPE: the class first, then the colours it can fill a loadout of (the most loadouts left), then its possible
/// loadouts in the colour picked; gives its height.
fn colour_section(
    ui: &mut Ui,
    p: &Palette,
    app: &lg_app::App,
    icons: &mut crate::icons::Icons,
    colour: &mut usize,
    own: &mut (f32, f32),
    class: &mut Option<i32>,
    at: egui::Pos2,
    w: f32,
) -> f32 {
    use lg_gamedata::colours::GROUPS;
    let data = app.world.data();
    let painter = ui.painter().clone();
    let mut pools = colour_pools(data);
    // a colour of your own: the items near it, as one more "group" past the last
    let mine = GROUPS.len();
    for id in data.ut_colours.keys() {
        if let Some(it) = data.items.item(*id)
            && lg_gamedata::colours::counts(it)
            && own_fits(data, *id, own.0, own.1)
        {
            pools.entry((mine, it.slot_type)).or_default().push(*id);
        }
    }
    for (k, v) in pools.iter_mut() {
        if k.0 == mine {
            v.sort_unstable();
        }
    }
    let classes: Vec<&lg_gamedata::Class> = data.classes.iter().filter(|c| c.slot_types.is_some()).collect();
    let count = |c: usize, slot: i32| pools.get(&(c, slot)).map_or(0, Vec::len);
    let loadouts = |c: usize, cl: &lg_gamedata::Class| -> Option<u64> {
        let s = cl.slot_types?;
        s.iter().map(|t| count(c, *t) as u64).try_fold(1u64, |acc, n| (n > 0).then_some(acc * n))
    };
    let heading = |y: f32, t: &str| jtext::draw(&painter, pos2(at.x, y), Align2::LEFT_TOP, t, &text(18.0), p.gold).bottom();
    // the class (the focused character's to start with, else Priest)
    let Some(cl) = class
        .and_then(|id| classes.iter().find(|c| c.id == id).copied())
        .or_else(|| classes.iter().find(|c| c.name == "Priest").copied())
        .or(classes.first().copied())
    else {
        return 0.0;
    };
    let mut y = heading(at.y, "CLASS") + 8.0;
    // each class its picture, big, and its name below
    let (bw, bh, gap) = (92.0, 86.0, 6.0);
    let per_row = ((w + gap) / (bw + gap)).floor().max(1.0) as usize;
    for (i, c) in classes.iter().enumerate() {
        let r = Rect::from_min_size(pos2(at.x + (i % per_row) as f32 * (bw + gap), y + (i / per_row) as f32 * (bh + gap)), vec2(bw, bh));
        let on = c.id == cl.id;
        let resp = ui.interact(r, ui.scope_id().with(("cupe-class", c.id)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if on || resp.hovered() {
            painter.rect(
                r,
                0.0,
                if on { mix(p.gold, p.paper, 0.25) } else { p.header },
                Stroke::new(if on { 2.5 } else { 1.0 }, if on { p.gold } else { Color32::BLACK }),
                StrokeKind::Inside,
            );
        }
        let ir = Rect::from_center_size(pos2(r.center().x, r.top() + 32.0), vec2(56.0, 56.0));
        if let Some(tx) = icons.object(ui.ctx(), data, c.id, 56) {
            painter.image(tx.id(), ir, crate::detail::uv(), Color32::WHITE);
        }
        let name = widgets::fit(&painter, &c.name, &text(15.0), bw - 6.0);
        jtext::draw(
            &painter,
            pos2(r.center().x, r.bottom() - 6.0),
            Align2::CENTER_BOTTOM,
            &name,
            &text(15.0),
            if on { p.gold } else { p.ink },
        );
        if resp.clicked() {
            *class = Some(c.id);
        }
    }
    y += classes.len().div_ceil(per_row) as f32 * (bh + gap) + 10.0;
    // every colour group as a long bar of its colours: those it can fill a loadout of first (the most loadouts first),
    // then, dimmed, those it cannot
    let mut all: Vec<(usize, Option<u64>)> = (0..GROUPS.len()).map(|g| (g, loadouts(g, cl))).collect();
    all.sort_by_key(|(g, n)| (n.is_none(), std::cmp::Reverse(n.unwrap_or(0)), *g));
    y = heading(y, "COLOURS") + 8.0;
    if *colour != mine && all.iter().all(|(g, _)| g != colour) {
        *colour = all[0].0;
    }
    let bar_w = w.min(620.0);
    for (i, (g, n)) in all.iter().enumerate() {
        let r = Rect::from_min_size(pos2(at.x, y + i as f32 * 42.0), vec2(bar_w, 36.0));
        let resp = ui.interact(r, ui.scope_id().with(("cupe-group", *g)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let note = match n {
            Some(n) => format!("{} loadouts", num(*n as i64)),
            None => "a slot without an item".to_string(),
        };
        crate::mode_badge::group_bar(&painter, r, &GROUPS[*g], *g == *colour, resp.hovered(), &note);
        if n.is_none() {
            painter.rect_filled(r, 0.0, Color32::from_black_alpha(140));
        }
        if resp.clicked() {
            *colour = *g;
        }
    }
    y += all.len() as f32 * 42.0 + 6.0;
    // a colour of your own: drag along the wheel (black at its left end, white at its right: they have no hue), and
    // how close an item must come
    y += 8.0;
    y = heading(y, "YOUR OWN COLOUR") + 8.0;
    const CAP: f32 = 34.0;
    let wheel = Rect::from_min_size(pos2(at.x, y), vec2(bar_w, 36.0));
    let hue_r = Rect::from_min_max(pos2(wheel.left() + CAP, wheel.top()), pos2(wheel.right() - CAP, wheel.bottom()));
    let (black_r, white_r) = (
        Rect::from_min_max(wheel.min, pos2(hue_r.left(), wheel.bottom())),
        Rect::from_min_max(pos2(hue_r.right(), wheel.top()), wheel.max),
    );
    let resp =
        ui.interact(wheel, ui.scope_id().with("cupe-own-hue"), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if (resp.clicked() || resp.dragged())
        && let Some(q) = ui.input(|i| i.pointer.latest_pos())
    {
        own.0 = if q.x < hue_r.left() {
            OWN_BLACK
        } else if q.x > hue_r.right() {
            OWN_WHITE
        } else {
            ((q.x - hue_r.left()) / hue_r.width()).clamp(0.0, 1.0) * 360.0
        };
        *colour = mine;
    }
    let hue_colour = |h: f32| match h {
        h if h <= OWN_BLACK => Color32::from_rgb(0x26, 0x26, 0x2A),
        h if h >= OWN_WHITE => Color32::from_rgb(0xE8, 0xE8, 0xE8),
        h => Color32::from(egui::ecolor::Hsva::new(h / 360.0, 0.72, 0.86, 1.0)),
    };
    let hue_x = |h: f32| hue_r.left() + hue_r.width() * h / 360.0;
    let steps = 72;
    let mut mesh = egui::Mesh::default();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let c = hue_colour(t * 360.0);
        let xq = hue_r.left() + hue_r.width() * t;
        mesh.colored_vertex(pos2(xq, wheel.top()), c);
        mesh.colored_vertex(pos2(xq, wheel.bottom()), mix(c, Color32::BLACK, 0.3));
        if i > 0 {
            let b = 2 * i as u32;
            mesh.add_triangle(b - 2, b - 1, b);
            mesh.add_triangle(b - 1, b + 1, b);
        }
    }
    painter.add(Shape::mesh(mesh));
    painter.rect_filled(black_r, 0.0, hue_colour(OWN_BLACK));
    painter.rect_filled(white_r, 0.0, hue_colour(OWN_WHITE));
    painter.line_segment([pos2(hue_r.left(), wheel.top()), pos2(hue_r.left(), wheel.bottom())], Stroke::new(1.0, Color32::BLACK));
    painter.line_segment([pos2(hue_r.right(), wheel.top()), pos2(hue_r.right(), wheel.bottom())], Stroke::new(1.0, Color32::BLACK));
    // how close: the span around the pick, lighter (around the wheel's ends too)
    if (0.0..=360.0).contains(&own.0) {
        let span = |a: f32, b: f32| {
            painter.rect_filled(
                Rect::from_min_max(pos2(hue_x(a), wheel.top()), pos2(hue_x(b), wheel.bottom())),
                0.0,
                Color32::from_white_alpha(46),
            );
        };
        let (lo, hi) = (own.0 - own.1, own.0 + own.1);
        span(lo.max(0.0), hi.min(360.0));
        if lo < 0.0 {
            span(360.0 + lo, 360.0);
        }
        if hi > 360.0 {
            span(0.0, hi - 360.0);
        }
    }
    // where a whole loadout of the class is possible (every slot an item within the distance picked): a thin sharp
    // oval at each such place, so you see where the hits are
    let slot_items: Vec<Vec<i32>> = cl
        .slot_types
        .unwrap_or_default()
        .iter()
        .map(|t| {
            data.ut_colours
                .keys()
                .copied()
                .filter(|id| data.items.item(*id).is_some_and(|it| it.slot_type == *t && lg_gamedata::colours::counts(it)))
                .collect()
        })
        .collect();
    let possible = |hue: f32| !slot_items.is_empty() && slot_items.iter().all(|ids| ids.iter().any(|id| own_fits(data, *id, hue, own.1)));
    let lens = |cx: f32, light: bool| {
        let (top, bottom, half) = (wheel.top() + 5.0, wheel.bottom() - 5.0, 1.6);
        let mid = (top + bottom) / 2.0;
        let pts: Vec<egui::Pos2> = (0..=12)
            .map(|k| {
                let a = k as f32 / 12.0 * std::f32::consts::PI;
                pos2(cx + a.sin() * half, mid - a.cos() * (bottom - top) / 2.0)
            })
            .chain((1..12).map(|k| {
                let a = k as f32 / 12.0 * std::f32::consts::PI;
                pos2(cx - a.sin() * half, mid + a.cos() * (bottom - top) / 2.0)
            }))
            .collect();
        let fill = if light { Color32::from_white_alpha(150) } else { Color32::from_black_alpha(150) };
        painter.add(Shape::convex_polygon(pts, fill, Stroke::NONE));
    };
    const STEP: f32 = 6.0;
    let mut hue = STEP / 2.0;
    while hue < 360.0 {
        if possible(hue) {
            lens(hue_x(hue), true);
        }
        hue += STEP;
    }
    if possible(OWN_BLACK) {
        lens(black_r.center().x, true);
    }
    if possible(OWN_WHITE) {
        lens(white_r.center().x, false);
    }
    let on = *colour == mine;
    painter.rect_stroke(wheel, 0.0, Stroke::new(if on { 3.0 } else { 1.0 }, if on { p.gold } else { Color32::BLACK }), StrokeKind::Inside);
    let kx = match own.0 {
        h if h <= OWN_BLACK => black_r.center().x,
        h if h >= OWN_WHITE => white_r.center().x,
        h => hue_x(h),
    };
    painter.rect(
        Rect::from_center_size(pos2(kx, wheel.center().y), vec2(10.0, 44.0)),
        2.0,
        hue_colour(own.0),
        Stroke::new(2.0, p.gold),
        StrokeKind::Inside,
    );
    let note = match loadouts(mine, cl) {
        Some(n) => format!("{} loadouts", num(n as i64)),
        None => "a slot without an item".to_string(),
    };
    let q = pos2(hue_r.right() - 10.0, wheel.center().y);
    jtext::draw(&painter, q + vec2(1.0, 1.0), Align2::RIGHT_CENTER, &note, &text(15.0), Color32::from_black_alpha(170));
    jtext::draw(&painter, q, Align2::RIGHT_CENTER, &note, &text(15.0), Color32::WHITE);
    // the colour picked, alone in a box right of the wheel
    let swatch = Rect::from_min_size(pos2(wheel.right() + 10.0, wheel.top()), vec2(wheel.height(), wheel.height()));
    painter.rect(
        swatch,
        0.0,
        hue_colour(own.0),
        Stroke::new(if on { 3.0 } else { 1.0 }, if on { p.gold } else { Color32::BLACK }),
        StrokeKind::Inside,
    );
    y = wheel.bottom() + 10.0;
    // how close an item's colour must come: a short track
    let lab = format!("How close: within {}°", own.1.round());
    jtext::draw(&painter, pos2(at.x, y + 12.0), Align2::LEFT_CENTER, &lab, &text(16.0), p.ink);
    let track = Rect::from_min_size(pos2(at.x + 190.0, y + 6.0), vec2(220.0, 12.0));
    let tr = ui.interact(track.expand2(vec2(8.0, 8.0)), ui.scope_id().with("cupe-own-within"), Sense::click_and_drag());
    if (tr.clicked() || tr.dragged())
        && let Some(q) = ui.input(|i| i.pointer.latest_pos())
    {
        own.1 = (5.0 + ((q.x - track.left()) / track.width()).clamp(0.0, 1.0) * 85.0).round();
        *colour = mine;
    }
    painter.rect(
        track,
        6.0,
        Color32::from_rgb(0x4A, 0x3C, 0x16),
        Stroke::new(1.5, Color32::from_rgb(0x28, 0x1E, 0x0C)),
        StrokeKind::Inside,
    );
    let kx = track.left() + track.width() * (own.1 - 5.0) / 85.0;
    painter.circle(
        pos2(kx, track.center().y),
        9.0,
        Color32::from_rgb(0xCD, 0xCD, 0xD2),
        Stroke::new(2.0, Color32::from_rgb(0x5A, 0x5A, 0x5F)),
    );
    y += 34.0;
    // its possible loadouts in the colour picked
    let slots = cl.slot_types.unwrap_or_default();
    let counts: Vec<usize> = slots.iter().map(|t| count(*colour, *t)).collect();
    let total: u64 = counts.iter().map(|n| *n as u64).product();
    let hy = heading(y, "POSSIBLE LOADOUTS");
    let sum = format!(
        "{} {}: {} = {} loadout{}",
        GROUPS.get(*colour).map_or_else(
            || match own.0 {
                h if h <= OWN_BLACK => "Your colour (black)".to_string(),
                h if h >= OWN_WHITE => "Your colour (white)".to_string(),
                h => format!("Your colour ({}°)", h.round()),
            },
            |g| g.label.to_string(),
        ),
        cl.name,
        counts.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" × "),
        num(total as i64),
        if total == 1 { "" } else { "s" }
    );
    jtext::draw(&painter, pos2(at.x + 200.0, y + 3.0), Align2::LEFT_TOP, &sum, &text(16.0), fixed::MUTED);
    y = hy + 10.0;
    let names = ["WEAPON", "ABILITY", "ARMOR", "RING"];
    let col_w = ((w - 12.0 * 3.0) / 4.0).floor();
    let (cell, per) = (46.0, ((col_w - 8.0) / 46.0).floor().max(1.0) as usize);
    let mut tallest: f32 = 0.0;
    for (k, t) in slots.iter().enumerate() {
        let cx = at.x + k as f32 * (col_w + 12.0);
        let head = Rect::from_min_size(pos2(cx, y), vec2(col_w, 30.0));
        painter.rect(head, 0.0, p.header, Stroke::new(1.0, Color32::BLACK), StrokeKind::Inside);
        painter.rect_filled(Rect::from_min_size(pos2(cx, head.bottom()), vec2(col_w, 2.0)), 0.0, p.gold);
        jtext::draw(
            &painter,
            pos2(cx + 10.0, head.center().y),
            Align2::LEFT_CENTER,
            &format!("{}  ({})", names[k], counts[k]),
            &text(16.0),
            p.gold,
        );
        let items = pools.get(&(*colour, *t)).cloned().unwrap_or_default();
        for (n, id) in items.iter().enumerate() {
            let ir = Rect::from_min_size(
                pos2(cx + 4.0 + (n % per) as f32 * cell, head.bottom() + 10.0 + (n / per) as f32 * cell),
                vec2(42.0, 42.0),
            );
            painter.rect(ir, 0.0, p.sand, Stroke::new(1.0, Color32::BLACK), StrokeKind::Inside);
            if let Some(tx) = icons.object(ui.ctx(), data, *id, 34) {
                painter.image(tx.id(), ir.shrink(4.0), crate::detail::uv(), Color32::WHITE);
            }
            let name =
                data.items.item(*id).map_or(String::new(), |i| if i.is_shiny() { format!("{} (shiny)", i.name) } else { i.name.clone() });
            widgets::quick_tip(ui, ir, ("cupe-item", *id), &name);
        }
        tallest = tallest.max(32.0 + 10.0 + (items.len().max(1).div_ceil(per)) as f32 * cell);
    }
    y += tallest + 6.0;
    y += wrapped(
        &painter,
        pos2(at.x, y),
        "Red, Orange, Yellow and Red, Orange, Pink take an item with any of their colours; Blue or Cyan, Green needs blue or cyan with green; Blue, Cyan, Purple two of them; Purple, Pink both; a rainbow red or orange, blue or cyan, yellow or orange and green; a colour alone just that one. Your own colour takes an item with a colour within the distance picked. Each item's colours were reviewed by hand; shiny items have their own.",
        &text(14.0),
        w,
        fixed::MUTED,
    );
    y - at.y
}

/// One character in a mode (Java `card`): its look, where it stands, what can be done with it; gives its height.
fn card(
    ui: &Ui,
    p: &Palette,
    app: &lg_app::App,
    icons: &mut crate::icons::Icons,
    r: &upe::Run,
    c: &lg_app::characters::Char,
    mode: &str,
    no_pet: bool,
    focused: Option<i32>,
    at: Rect,
) -> f32 {
    let painter = ui.painter().clone();
    let data = app.world.data();
    let zone = &app.zone;
    let lvl = if c.level < 20 { format!("Level {}", c.level.max(1)) } else { format!("{} Fame", num(c.fame)) };
    let name = format!(
        "{}   {lvl}{}",
        c.class_name,
        if r.marked { format!("   ·   {}{}", upe::named(&r.mode), if r.no_pet { " · no pet" } else { "" }) } else { String::new() }
    );
    let status = if !c.alive {
        format!("Died{}", r.broken.as_ref().map_or(String::new(), |b| format!(" (the run was lost before: {b})")))
    } else if let Some(b) = &r.broken {
        format!("Lost {}: {b}", date(zone, r.broken_at))
    } else if r.marked {
        format!("Playing since {}", date(zone, r.marked_at))
    } else {
        "Seen from its creation, nothing against the rules yet".to_string()
    };
    let n = r.gathered.len();
    let more = format!("{n} item{} gathered", if n == 1 { "" } else { "s" });

    // the buttons, right to left at the card's right edge
    use crate::window::Ask;
    let id = r.char_id;
    // each button: its label, primary, enabled, what it does (an ask, or a page to open)
    let mut buttons: Vec<(String, bool, bool, Result<Ask, String>)> = Vec::new();
    // the tooltips of the greyed out ones, and of Allow a pet (by label)
    let mut tips: Vec<(String, String)> = Vec::new();
    if c.alive && r.potential() {
        let ask = Ask::UpeMark { char_id: id, on: true, mode: Some(mode.to_string()), no_pet: Some(no_pet) };
        let label = format!("Start {}{}", upe::named(mode), if no_pet { " without pet" } else { "" });
        if !r.can_start(mode, no_pet) {
            tips.push((label.clone(), "It has a pet: a run without a pet cannot start while one follows it".into()));
        }
        buttons.push((label, true, r.can_start(mode, no_pet), Ok(ask)));
    }
    let is_focus = focused == Some(id);
    if c.alive && r.marked && r.broken.is_none() {
        // the focus: the whole app about this run (or everything again)
        let (label, value) = if is_focus { ("Leave focus", None) } else { ("Focus", Some(id)) };
        tips.push((
            label.into(),
            if is_focus {
                "Everything is shown again, as without a focus".into()
            } else {
                "The other tabs show what is this run's: its side of the forge, its own finds, the missions it can still do".into()
            },
        ));
        buttons.push((label.into(), !is_focus, true, Ok(Ask::Set(crate::focus::KEY.into(), crate::focus::value(value)))));
    }
    if c.alive && r.marked && r.broken.is_none() {
        let on = upe::guild(&r.mode);
        let other = upe::with_guild(&r.mode, !on);
        let label = format!("{}{}", if on { "Guild off: " } else { "Guild on: " }, upe::label(&other));
        if on && r.guild_locked {
            tips.push((label.clone(), format!("It equipped or used an item traded from a guild mate: it stays {}", upe::named(&r.mode))));
        }
        buttons.push((label, false, !(on && r.guild_locked), Ok(Ask::UpeMode(id, other))));
    }
    if c.alive && r.marked && r.broken.is_none() && r.no_pet {
        tips.push(("Allow a pet".into(), "Ends the no-pet part of the run: it cannot be turned on again".into()));
        buttons.push(("Allow a pet".into(), false, true, Ok(Ask::UpeNoPet(id, false))));
    }
    if c.alive && r.marked && r.broken.is_none() {
        buttons.push(("End run".into(), false, true, Ok(Ask::UpeMark { char_id: id, on: false, mode: None, no_pet: None })));
    }
    if r.marked {
        buttons.push(("Finds".into(), false, true, Err(format!("Inventory:upe:{id}"))));
    }
    buttons.push(("Open".into(), false, true, Err(format!("Characters:{id}"))));
    // what it gathered that this class can equip (each item once, first found first)
    let class_slots = data.classes.iter().find(|k| k.id == c.class_type).and_then(|k| k.slot_types);
    let mut usable: Vec<i32> = Vec::new();
    for g in &r.gathered {
        if usable.contains(&g.item) {
            continue;
        }
        if let (Some(it), Some(slots)) = (data.items.item(g.item), class_slots)
            && it.slot_type != 0
            && slots.contains(&it.slot_type)
        {
            usable.push(g.item);
        }
    }
    const USABLE_ICON: f32 = 32.0;
    let usable_h = if usable.is_empty() { 0.0 } else { jtext::height(&painter, &text(13.0)) + 4.0 + USABLE_ICON + 4.0 };
    // while the run stands: the missions it is solving alone, those still at 0% it could, and what it may take from
    // the gift chest (rewards of missions and quests it solved alone that fit its mode)
    let standing = r.marked && r.broken.is_none() && c.alive;
    let mut mission_lines: Vec<(String, Vec<crate::widgets::TipLine>)> = Vec::new();
    // its bank: the forge resources its character gained while playing the run (counted when the amounts rose)
    if let Some(bank) = app.resources.banks.get(&r.char_id).filter(|b| !b.is_empty()) {
        let mut parts: Vec<String> = Vec::new();
        use crate::inventory::{DUST_ORDER, MATERIAL_ORDER, place};
        let mut dust: Vec<_> = bank.dust.iter().filter(|(_, v)| **v > 0).collect();
        dust.sort_by_key(|(k, _)| place(&DUST_ORDER, **k));
        for (k, v) in dust {
            parts.push(format!("+{} {}", num(*v), crate::inventory::dust_name(*k)));
        }
        let mut materials: Vec<_> = bank.materials.iter().filter(|(_, v)| **v > 0).collect();
        materials.sort_by_key(|(k, _)| place(&MATERIAL_ORDER, **k));
        for (k, v) in materials {
            parts.push(format!("+{} {}", num(*v), crate::inventory::material_name(*k)));
        }
        if bank.forgefire > 0 {
            parts.push(format!("+{} Forgefire", num(bank.forgefire)));
        }
        let tip = vec![vec![(
            "What this run's character gained while playing it: its own, whatever the account's amounts are now".into(),
            None,
            false,
        )]];
        mission_lines.push((format!("Its own forge resources: {}", parts.join(", ")), tip));
    }
    if standing {
        let name_of = |k: &str| app.missions.by_key(k).and_then(|m| m.name.clone()).unwrap_or_else(|| format!("mission {k}"));
        let working: Vec<String> =
            app.upe.missions.iter().filter(|(_, m)| m.char_id == r.char_id && m.clean && m.from_zero).map(|(k, _)| name_of(k)).collect();
        if !working.is_empty() {
            let tip = working.iter().map(|n| vec![(n.clone(), None, false)]).collect();
            mission_lines.push((format!("Solving alone: {}", working.join(", ")), tip));
        }
        let now_s = app.world.now() / 1000;
        let untouched = app.missions.untouched(now_s);
        if app.missions.defs.is_some() {
            let mut tip: Vec<crate::widgets::TipLine> =
                vec![vec![("Still at 0%: done from the start by this character alone, their rewards are its own".into(), None, true)]];
            for (_, m) in untouched.iter().take(20) {
                let n = m.name.clone().unwrap_or_default();
                let d = m.desc.clone().unwrap_or_default();
                tip.push(vec![(n, None, false), (if d.is_empty() { String::new() } else { format!(": {d}") }, Some(fixed::MUTED), false)]);
            }
            if untouched.len() > 20 {
                tip.push(vec![(format!("and {} more", untouched.len() - 20), Some(fixed::MUTED), false)]);
            }
            mission_lines.push((format!("Missions it can still do alone: {} (hover for the list)", untouched.len()), tip));
        } else {
            mission_lines.push(("Missions: not loaded yet (they come with the game's login)".into(), Vec::new()));
        }
    }
    let gift: Vec<i32> = r.allowed.iter().filter_map(|g| g.first().copied()).collect();
    let gift_h = if gift.is_empty() { 0.0 } else { jtext::height(&painter, &text(13.0)) + 4.0 + USABLE_ICON + 4.0 };
    let mission_h = mission_lines.len() as f32 * (jtext::height(&painter, &text(13.0)) + 4.0);
    let lines = 3 + r.notes.len();
    let text_h = jtext::height(&painter, &text(22.0))
        + jtext::height(&painter, &text(15.0))
        + 4.0
        + (lines - 2) as f32 * (jtext::height(&painter, &text(13.0)) + 4.0)
        + usable_h
        + mission_h
        + gift_h;
    let h = 8.0 + text_h.max(56.0) + 8.0;
    let rect = Rect::from_min_size(at.min, vec2(at.width(), h));
    if is_focus {
        // the focus: lit, in a gold frame
        painter.rect_filled(rect, 0.0, p.header);
        painter.rect_stroke(rect, 0.0, Stroke::new(2.0, p.gold), StrokeKind::Inside);
    } else {
        painter.rect_filled(rect, 0.0, p.paper);
        painter.rect_stroke(rect, 0.0, Stroke::new(1.0, p.line), StrokeKind::Inside);
    }
    let skin = if c.skin > 0 { c.skin } else { c.class_type };
    if let Some(t) = icons.skin(ui.ctx(), data, skin, c.tex1, c.tex2, 56) {
        painter.image(
            t.id(),
            Rect::from_min_size(pos2(rect.left() + 10.0, rect.center().y - 28.0), vec2(56.0, 56.0)),
            crate::detail::uv(),
            if c.alive { Color32::WHITE } else { Color32::from_white_alpha(90) },
        );
    }
    let tx = rect.left() + 10.0 + 56.0 + 14.0;
    let mut ty = rect.top() + 8.0 + (h - 16.0 - text_h) / 2.0;
    let t = jtext::draw(&painter, pos2(tx, ty), Align2::LEFT_TOP, &name, &text(22.0), p.ink);
    ty = t.bottom();
    let t = jtext::draw(
        &painter,
        pos2(tx, ty + 2.0),
        Align2::LEFT_TOP,
        &status,
        &text(15.0),
        if r.broken.is_some() || !c.alive { fixed::MUTED } else { p.ink },
    );
    ty = t.bottom() + 2.0;
    for line in std::iter::once(more).chain(r.notes.iter().map(|n| format!("Worth a look: {n}"))) {
        let t = jtext::draw(&painter, pos2(tx, ty + 2.0), Align2::LEFT_TOP, &line, &text(13.0), fixed::MUTED);
        ty = t.bottom() + 2.0;
    }
    if !usable.is_empty() {
        let t = jtext::draw(
            &painter,
            pos2(tx, ty + 2.0),
            Align2::LEFT_TOP,
            &format!("Usable by this {} ({})", c.class_name, usable.len()),
            &text(13.0),
            p.ink,
        );
        ty = t.bottom() + 4.0;
        // as many as fit before the buttons; the rest counted
        let room = (rect.right() - 10.0 - 6.0 * 108.0 - tx).max(USABLE_ICON * 4.0);
        let fit = ((room / (USABLE_ICON + 4.0)) as usize).max(1);
        let shown = if usable.len() > fit { fit - 1 } else { usable.len() };
        for (k, id) in usable.iter().take(shown).enumerate() {
            let ir = Rect::from_min_size(pos2(tx + k as f32 * (USABLE_ICON + 4.0), ty), vec2(USABLE_ICON, USABLE_ICON));
            if let Some(t) = icons.object(ui.ctx(), data, *id, USABLE_ICON as u32) {
                painter.image(t.id(), ir, crate::detail::uv(), Color32::WHITE);
            }
            let slot = data.items.item(*id).map_or("", |it| it.slot_name());
            crate::widgets::item_tip(ui, ir, data, *id, None, slot);
        }
        if shown < usable.len() {
            jtext::draw(
                &painter,
                pos2(tx + shown as f32 * (USABLE_ICON + 4.0) + 4.0, ty + USABLE_ICON / 2.0),
                Align2::LEFT_CENTER,
                &format!("+{}", usable.len() - shown),
                &text(15.0),
                fixed::MUTED,
            );
        }
        ty += USABLE_ICON + 4.0;
    }
    for (k, (line, tip)) in mission_lines.iter().enumerate() {
        let t = jtext::draw(&painter, pos2(tx, ty + 2.0), Align2::LEFT_TOP, line, &text(13.0), p.ink);
        if !tip.is_empty() {
            crate::widgets::rich_tip(ui, t, ("mission-tip", r.char_id, k), tip);
        }
        ty = t.bottom() + 2.0;
    }
    if !gift.is_empty() {
        let t = jtext::draw(
            &painter,
            pos2(tx, ty + 2.0),
            Align2::LEFT_TOP,
            &format!("May take from the gift chest ({}): rewards it earned alone", gift.len()),
            &text(13.0),
            p.ink,
        );
        ty = t.bottom() + 4.0;
        for (k, id) in gift.iter().enumerate() {
            let ir = Rect::from_min_size(pos2(tx + k as f32 * (USABLE_ICON + 4.0), ty), vec2(USABLE_ICON, USABLE_ICON));
            if let Some(t) = icons.object(ui.ctx(), data, *id, USABLE_ICON as u32) {
                painter.image(t.id(), ir, crate::detail::uv(), Color32::WHITE);
            }
            let slot = data.items.item(*id).map_or("", |it| it.slot_name());
            crate::widgets::item_tip(ui, ir, data, *id, None, slot);
        }
    }
    let mut bx = rect.right() - 10.0;
    for (i, (label, primary, enabled, action)) in buttons.iter().enumerate().rev() {
        // FlatLaf buttons are at least 72 px wide, scaled
        let bw = (jtext::width(&painter, &label.to_uppercase(), &small()) + 32.0).max(108.0);
        bx -= bw;
        let br = Rect::from_min_size(pos2(bx, rect.center().y - 18.0), vec2(bw, 36.0));
        let clicked = if !*enabled {
            // greyed out, as a disabled button
            painter.rect(br, 0.0, p.header, Stroke::new(1.5, p.line), StrokeKind::Inside);
            jtext::draw(&painter, br.center(), Align2::CENTER_CENTER, &label.to_uppercase(), &small(), p.ink_muted);
            false
        } else if *primary {
            painter.rect(br, 0.0, p.gold, Stroke::new(1.5, Color32::BLACK), StrokeKind::Inside);
            jtext::draw(&painter, br.center(), Align2::CENTER_CENTER, &label.to_uppercase(), &small(), p.on_accent);
            ui.interact(br, ui.scope_id().with(("mode-start", r.char_id, i)), egui::Sense::click()).clicked()
        } else {
            crate::inventory::button(ui, p, br, label, false, &format!("mode-{}-{i}", r.char_id))
        };
        if let Some((_, t)) = tips.iter().find(|(l, _)| l == label) {
            crate::widgets::tip(ui, br, ("mode-tip", r.char_id, i), t);
        }
        if clicked {
            match action {
                Ok(ask) => crate::window::ask_later(ui.ctx(), ask.clone()),
                Err(spec) => crate::window::open_later(ui.ctx(), spec.clone()),
            }
        }
        bx -= 6.0;
    }
    h
}
